//! Runs real widgets. Build them first, with the command `wasm` gives.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{mpsc::UnboundedReceiver, watch};
use trilith_runtime::{
    Design, DesignManifest, Event, Manifest, Place, Runtime, Setting, State, Tree, Widget,
    scene::{Content, Scene},
    view::Part,
    web,
};

fn place(columns: u8) -> Place {
    Place {
        columns,
        rows: 2,
        width: 176.,
        height: 176.,
        dark: true,
        colors: Vec::new(),
    }
}

fn wasm(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/wasm32-wasip3/release")
        .join(format!("{name}.wasm"));
    assert!(
        path.exists(),
        "build the widgets first: cargo build --release --target wasm32-wasip3 -p disk -p rogue -p rogue-design ({} is missing)",
        path.display()
    );
    path
}

struct Bench {
    runtime: Runtime,
    events: UnboundedReceiver<(Arc<str>, Event)>,
    _folder: tempfile::TempDir,
}

fn bench() -> Bench {
    let folder = tempfile::tempdir().unwrap();
    let (runtime, events) = Runtime::new(folder.path(), web::secrets()).unwrap();
    Bench {
        runtime,
        events,
        _folder: folder,
    }
}

fn rogue(bench: &Bench, permissions: &str) -> Widget {
    let manifest = Manifest::parse(&format!(
        "id='rogue'\nname='Rogue'\nabout='Break things.'\nsizes=['2x2']\n[permissions]\n{permissions}"
    ))
    .unwrap();
    let package = bench.runtime.load(&wasm("rogue"), manifest).unwrap();
    bench
        .runtime
        .run("one", &package, None, place(2), &BTreeMap::new())
}

fn wait(state: &mut watch::Receiver<State>, test: impl Fn(&State) -> bool) -> State {
    let started = Instant::now();
    loop {
        let now = state.borrow().clone();
        if test(&now) {
            return now;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "still {now:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn texts(tree: &Tree) -> Vec<String> {
    tree.root
        .walk()
        .filter_map(|node| match &node.part {
            Part::Text(text) => Some(text.content.clone()),
            _ => None,
        })
        .collect()
}

fn said(state: &State) -> String {
    match state {
        State::Showing(tree) => texts(tree)[0].clone(),
        _ => String::new(),
    }
}

fn attempt(widget: &Widget, attempt: &str) -> String {
    let mut state = widget.state();
    let State::Showing(tree) = wait(&mut state, |state| matches!(state, State::Showing(_))) else {
        unreachable!()
    };
    let field = tree
        .root
        .walk()
        .find_map(|node| match &node.part {
            Part::Field(field) => Some(field.submit),
            _ => None,
        })
        .unwrap();
    let before = said(&State::Showing(tree));
    widget.act(field, Some(attempt.into()));
    let said = said(&wait(&mut state, |state| {
        let said = said(state);
        !said.is_empty() && said != before && said != "waiting"
    }));
    said.trim_start_matches(&format!("{attempt}: ")).to_owned()
}

#[test]
fn a_disk_widget_shows_this_disk() {
    let bench = bench();
    let manifest = Manifest::read(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../widgets/disk/widget.toml"),
    )
    .unwrap();
    let package = bench.runtime.load(&wasm("disk"), manifest).unwrap();
    let settings = BTreeMap::from([("path".into(), Setting::Text("/".into()))]);
    let widget = bench
        .runtime
        .run("one", &package, None, place(2), &settings);
    let State::Showing(tree) = wait(&mut widget.state(), |state| *state != State::Loading) else {
        panic!("it stopped")
    };
    assert_eq!(texts(&tree)[0], "Disk");
    let shares = tree.root.walk().find_map(|node| match &node.part {
        Part::Shares(shares) => Some(shares),
        _ => None,
    });
    assert!(shares.unwrap()[0].value > 0.);
}

#[test]
fn the_computer_is_out_of_reach() {
    let bench = bench();
    let widget = rogue(&bench, "");
    for try_ in ["read", "write", "list", "connect", "listen"] {
        let said = attempt(&widget, try_);
        assert!(said.starts_with("refused"), "{try_}: {said}");
    }
    assert_eq!(attempt(&widget, "environment"), "0 variables");
    assert!(!Path::new("/tmp/trilith-rogue").exists());
}

#[test]
fn the_web_is_limited_to_the_manifest() {
    let bench = bench();
    let widget = rogue(&bench, "hosts=['example.com']\nsecrets=['github']");
    let said = attempt(&widget, "https://example.org/");
    assert!(
        said.contains("doesn't list example.org under hosts"),
        "{said}"
    );
    // The manifest allows this host, but the secret doesn't.
    let said = attempt(&widget, "secret https://example.com/");
    assert!(said.contains("secret is not for example.com"), "{said}");
}

#[test]
fn memory_runs_out_without_harm() {
    let bench = bench();
    let widget = rogue(&bench, "");
    let said = attempt(&widget, "memory");
    let megabytes: u32 = said.trim_end_matches(" MB").parse().unwrap();
    assert!((40..=64).contains(&megabytes), "{said}");
}

#[test]
fn clicks_work_while_something_slow_runs() {
    let bench = bench();
    let widget = rogue(&bench, "");
    let mut state = widget.state();
    wait(&mut state, |state| said(state) == "ready");
    let numbers = |state: &State| match state {
        State::Showing(tree) => tree
            .root
            .walk()
            .filter_map(|node| match &node.part {
                Part::Field(field) => Some(field.submit),
                _ => node.press,
            })
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    widget.act(numbers(&state.borrow())[1], Some("slow".into()));
    let now = wait(&mut state, |state| said(state) == "waiting");

    let started = Instant::now();
    widget.act(numbers(&now)[0], None);
    let now = wait(
        &mut state,
        |state| matches!(state, State::Showing(tree) if texts(tree)[1] == "1"),
    );
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(said(&now), "waiting", "the slow task is still going");
    wait(&mut state, |state| said(state) == "slept");
}

#[test]
fn quick_clicks_all_count() {
    let bench = bench();
    let widget = rogue(&bench, "");
    let mut state = widget.state();
    let State::Showing(tree) = wait(&mut state, |state| said(state) == "ready") else {
        unreachable!()
    };
    let press = tree.root.walk().find_map(|node| node.press).unwrap();
    for _ in 0..6 {
        widget.act(press, None);
    }
    wait(
        &mut state,
        |state| matches!(state, State::Showing(tree) if texts(tree)[1] == "6"),
    );
}

#[test]
fn a_hanging_widget_is_stopped_and_starts_again() {
    let mut bench = bench();
    let widget = rogue(&bench, "");
    let mut state = widget.state();
    let field = |state: &State| match state {
        State::Showing(tree) => tree.root.walk().find_map(|node| match &node.part {
            Part::Field(field) => Some(field.submit),
            _ => None,
        }),
        _ => None,
    };
    for (attempt, reason) in [("hang", "took too long"), ("panic", "on purpose")] {
        let now = wait(&mut state, |state| said(state) == "ready");
        widget.act(field(&now).unwrap(), Some(attempt.into()));
        let (_, event) = bench.events.blocking_recv().unwrap();
        assert!(
            matches!(&event, Event::Log(_, text) if text.contains(reason)),
            "{event:?}"
        );
        std::thread::sleep(Duration::from_millis(1200));
    }
}

fn rogue_design(bench: &Bench) -> Design {
    let manifest = DesignManifest::parse(
        "id='rogue'\nfor='rogue'\nname='Rogue'\nabout='Break things.'\nsizes=['2x2']",
    )
    .unwrap();
    bench
        .runtime
        .load_design(&wasm("rogue_design"), manifest)
        .unwrap()
}

fn drawn(state: &State) -> Option<&Scene> {
    match state {
        State::Drawn(scene) => Some(scene),
        _ => None,
    }
}

#[test]
fn a_design_draws_the_data_and_reaches_nothing_else() {
    let bench = bench();
    let widget = rogue(&bench, "");
    let mut state = widget.state();
    wait(&mut state, |state| said(state) == "ready");
    widget.design(Some(rogue_design(&bench)));
    let now = wait(&mut state, |state| drawn(state).is_some());
    let scene = drawn(&now).unwrap();
    for layer in &scene.layers[..2] {
        assert!(matches!(&layer.content, Content::Text(text) if text.content == "refused"));
    }
    let Content::Block(block) = &scene.layers[2].content else {
        panic!("{scene:?}")
    };
    assert!(block.width.is_finite() && block.height.is_finite());

    widget.tell(scene.layers[2].press.as_ref().unwrap(), None);
    widget.design(None);
    wait(&mut state, |state| {
        said(state) == "environment: 0 variables"
    });
}

#[test]
fn a_broken_design_leaves_the_widget_standing() {
    let mut bench = bench();
    let widget = rogue(&bench, "");
    let mut state = widget.state();
    for (columns, reason) in [(13, "on purpose"), (14, "took too long")] {
        widget.place(place(2));
        widget.design(Some(rogue_design(&bench)));
        wait(&mut state, |state| drawn(state).is_some());
        widget.place(place(columns));
        wait(&mut state, |state| said(state) == "ready");
        let (_, event) = bench.events.blocking_recv().unwrap();
        assert!(
            matches!(&event, Event::Log(_, text) if text.contains(reason)),
            "{event:?}"
        );
    }
}

#[test]
fn a_design_for_other_facts_is_not_used() {
    let mut bench = bench();
    let manifest = DesignManifest::parse(
        "id='old'\nfor='rogue'\nfacts=2\nname='Old'\nabout=''\nsizes=['2x2']",
    )
    .unwrap();
    let design = bench
        .runtime
        .load_design(&wasm("rogue_design"), manifest)
        .unwrap();
    let widget = rogue(&bench, "");
    widget.design(Some(design));
    let (instance, event) = bench.events.blocking_recv().unwrap();
    assert_eq!(&*instance, "one");
    assert!(
        matches!(&event, Event::Log(_, text) if text.contains("version 2")),
        "{event:?}"
    );
    wait(&mut widget.state(), |state| said(state) == "ready");
}

#[test]
fn a_design_does_not_hide_that_there_is_no_data() {
    let bench = bench();
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../widgets/disk/widget.toml"),
    )
    .unwrap();
    let manifest = Manifest::parse(&text.replace("[\"disk\"]", "[]")).unwrap();
    let package = bench.runtime.load(&wasm("disk"), manifest).unwrap();
    let design =
        DesignManifest::parse("id='any'\nfor='disk'\nname='Any'\nabout=''\nsizes=['2x2']").unwrap();
    let design = bench
        .runtime
        .load_design(&wasm("rogue_design"), design)
        .unwrap();
    let widget = bench
        .runtime
        .run("one", &package, Some(design), place(2), &BTreeMap::new());
    let state = wait(&mut widget.state(), |state| *state != State::Loading);
    let State::Showing(tree) = &state else {
        panic!("{state:?}")
    };
    assert!(
        texts(tree)
            .iter()
            .any(|text| text.contains("doesn't list disk")),
        "{tree:?}"
    );
}

#[test]
fn new_data_can_start_work_without_a_click() {
    let bench = bench();
    let widget = rogue(&bench, "");
    assert_eq!(attempt(&widget, "woken"), "true");
}
