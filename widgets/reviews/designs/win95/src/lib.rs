use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Reviews {
    now: i64,
    asked: usize,
    updated: usize,
    search: String,
    pulls: Vec<Pull>,
}

#[derive(Deserialize)]
struct Pull {
    number: u64,
    title: String,
    url: String,
    repository: String,
    draft: bool,
    updated: i64,
    additions: u64,
    deletions: u64,
    why: Why,
    checks: Checks,
    new_commits: usize,
}

#[derive(Deserialize)]
enum Why {
    Asked,
    AskedAgain,
    Updated,
}

#[derive(Deserialize)]
enum Checks {
    None,
    Running,
    Passed,
    Failed,
}

#[derive(Serialize)]
enum Msg {
    Open(String),
    OpenAll,
    Search(String),
}

const LINE: f32 = 23.;
/// Name, start and width of the columns.
const COLUMNS: [(&str, f32, f32); 5] = [
    ("Name", 0., 372.),
    ("Status", 372., 78.),
    ("Changes", 450., 112.),
    ("Number", 562., 104.),
    ("Age", 666., 62.),
];

fn ago(seconds: i64) -> String {
    match seconds.max(0) / 60 {
        0 => "now".into(),
        minutes @ ..60 => format!("{minutes}m"),
        minutes @ ..1440 => format!("{}h", minutes / 60),
        minutes @ ..20160 => format!("{}d", minutes / 1440),
        minutes => format!("{}w", minutes / 10080),
    }
}

fn line(pull: &Pull, now: i64) -> Layer {
    let (shape, color) = match pull.checks {
        Checks::Passed => (Icon::CHECK, GOOD),
        Checks::Failed => (Icon::X, BAD),
        Checks::Running => (Icon::HOURGLASS, ACCENT),
        Checks::None => (Icon::FILE, QUIET),
    };
    let (status, status_color) = match pull.why {
        _ if pull.draft => ("Draft".to_owned(), QUIET),
        Why::Asked => ("Review".to_owned(), TEXT),
        Why::AskedAgain => ("Again".to_owned(), ACCENT),
        Why::Updated if pull.new_commits > 0 => (format!("{} new", pull.new_commits), ACCENT),
        Why::Updated => ("Updated".to_owned(), ACCENT),
    };
    let ink = if pull.draft { QUIET } else { TEXT };
    let cell = |index: usize, content: String, color: &str| {
        let (_, x, width) = COLUMNS[index];
        words(content)
            .fill(color)
            .cut(width - 12.)
            .at(x + 7., LINE / 2.)
    };
    let changes = format!("+{} −{}", pull.additions, pull.deletions);
    group([
        rect(728., LINE).fill("#ffffff01"),
        icon(shape, 13.)
            .style(Weight::Bold)
            .fill(color)
            .at(13., LINE / 2.),
        words(&pull.title).fill(ink).cut(338.).at(27., LINE / 2.),
        cell(1, status, status_color),
        cell(2, changes, QUIET),
        cell(3, format!("#{}", pull.number), QUIET),
        cell(4, ago(now - pull.updated), ink),
    ])
    .label(format!("Open {}: {}", pull.repository, pull.title))
    .press(Msg::Open(pull.url.clone()))
}

fn draw(reviews: Reviews, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let (top, high) = (66., h - 66. - 38.);
    let searching = !reviews.search.is_empty();
    let heads = COLUMNS.iter().map(|(name, x, width)| {
        group([raised(*width, 21.), words(name).at(8., 10.5)]).at(12. + x, top + 2.)
    });
    let lines = reviews
        .pulls
        .iter()
        .enumerate()
        .map(|(index, pull)| line(pull, reviews.now).at(12., top + 25. + index as f32 * LINE));
    let lines = group(lines).name(format!("found {}", reviews.search)).clip(
        12.,
        top + 23.,
        w - 24.,
        high - 25.,
    );
    let find = if searching {
        words(format!("Found: {}", reviews.search))
            .cut(284.)
            .at(18., 46.)
    } else {
        field(284., 26., "Find: title, repository or number", Msg::Search)
            .font(FONT)
            .size(13.)
            .fill(TEXT)
            .at(18., 33.)
    };
    window(place, "Reviews", Icon::GIT_PULL_REQUEST)
        .add(sunken(300., 26.).at(10., 33.))
        .add(find)
        .add_if(searching, || {
            button(70., 26., caption("Clear"), "Clear the search")
                .press(Msg::Search(String::new()))
                .at(316., 33.)
        })
        .add(
            button(124., 26., caption("Open on GitHub"), "Open all on GitHub")
                .press(Msg::OpenAll)
                .at(w - 134., 33.),
        )
        .add(sunken(w - 20., high).at(10., top))
        .extend(heads)
        .add(lines)
        .add_if(reviews.pulls.is_empty(), || {
            let nothing = if searching {
                "Nothing found"
            } else {
                "Nothing to review"
            };
            caption(nothing).fill(QUIET).at(w / 2., top + high / 2.)
        })
        .add(panel(240., 24., format!("{} pull requests", reviews.pulls.len())).at(10., h - 32.))
        .add(panel(240., 24., format!("{} to review", reviews.asked)).at(253., h - 32.))
        .add(panel(w - 506., 24., format!("{} updated", reviews.updated)).at(496., h - 32.))
}

trilith_design::design!(draw);
