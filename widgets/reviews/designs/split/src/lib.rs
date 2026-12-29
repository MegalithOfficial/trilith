use trilith_design::prelude::*;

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

const INK: &str = "#17151c";
const SIDE: f32 = 210.;
const LINE: f32 = 54.;

fn words(content: impl ToString, size: f32, weight: f32) -> Layer {
    text(content)
        .font("Trilith Bricolage")
        .size(size)
        .weight(weight)
}

fn ago(seconds: i64) -> String {
    match seconds.max(0) / 60 {
        minutes @ 0..60 => format!("{minutes}m"),
        minutes @ 60..1440 => format!("{}h", minutes / 60),
        minutes => format!("{}d", minutes / 1440),
    }
}

fn line(pull: &Pull, now: i64, width: f32) -> Layer {
    let (color, shape) = match pull.checks {
        Checks::Passed => ("#7fdcae", Icon::CHECK),
        Checks::Failed => ("#f4a79d", Icon::X),
        Checks::Running => ("#ffd479", Icon::CLOCK),
        Checks::None => ("#6d6879", Icon::GIT_PULL_REQUEST),
    };
    let state = match pull.why {
        _ if pull.draft => "draft".to_owned(),
        Why::Asked => "review".to_owned(),
        Why::AskedAgain => "review again".to_owned(),
        Why::Updated if pull.new_commits == 1 => "1 new commit".to_owned(),
        Why::Updated if pull.new_commits > 1 => format!("{} new commits", pull.new_commits),
        Why::Updated => "updated".to_owned(),
    };
    let about = format!(
        "{} #{}, {state}, +{} −{}",
        pull.repository, pull.number, pull.additions, pull.deletions
    );
    group([
        rect(width + 24., LINE - 4.)
            .radius(14.)
            .fill("#ffffff01")
            .at(-12., 2.),
        circle(13.).fill(color).at(13., LINE / 2.),
        icon(shape, 14.)
            .style(Weight::Bold)
            .fill(INK)
            .at(13., LINE / 2.),
        words(&pull.title, 15., 600.)
            .fill("#ffffff")
            .cut(width - 96.)
            .at(42., 24.),
        words(about, 13., 500.)
            .fill("#ffffffa6")
            .cut(width - 96.)
            .at(42., 42.),
        words(ago(now - pull.updated), 13., 500.)
            .fill("#ffffffa6")
            .anchor(Across::End, Along::Middle)
            .at(width, LINE / 2.),
    ])
    .opacity(if pull.draft { 0.55 } else { 1. })
    .label(format!("Open {}", pull.title))
    .hover(|to| to.by(5., 0.))
    .press(Msg::Open(pull.url.clone()))
}

fn draw(reviews: Reviews, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let nothing = if reviews.search.is_empty() {
        "Nothing to review"
    } else {
        "Nothing found"
    };
    let top = 22.;
    let left = SIDE + 26.;
    let lines = reviews.pulls.iter().enumerate();
    let lines = lines.map(|(index, pull)| {
        let y = top + index as f32 * LINE;
        line(pull, reviews.now, w - left - 26.)
            .at(left, y)
            .name(&pull.url)
            .enter(|from| from.at(left + 24., y).opacity(0.))
            .delay(index.min(7) as u32 * 45)
    });
    // Another name starts from the top again.
    let lines = group(lines)
        .clip(SIDE, 0., w - SIDE, h)
        .name(format!("found {}", reviews.search));
    let search = if reviews.search.is_empty() {
        field(SIDE - 72., 36., "Search", Msg::Search)
            .fill(INK)
            .at(36., 56.)
    } else {
        group([
            rect(SIDE - 48., 36.).fill("#ffffff01"),
            words(&reviews.search, 14., 600.)
                .fill(INK)
                .cut(SIDE - 96.)
                .at(12., 23.),
            icon(Icon::X, 14.)
                .style(Weight::Bold)
                .fill(INK)
                .at(SIDE - 66., 18.),
        ])
        .label("Clear the search")
        .press(Msg::Search(String::new()))
        .at(24., 56.)
    };

    Scene::new()
        .add(rect(w, h).radius(28.).fill(INK))
        .add(
            rect(SIDE, h)
                .corners([28., 0., 0., 28.])
                .fill("#edfb7c")
                .label("Open all reviews on GitHub")
                .press(Msg::OpenAll),
        )
        .add(words("Reviews", 16., 600.).fill(INK).at(24., 38.))
        .add(
            rect(SIDE - 48., 36.)
                .radius(12.)
                .fill("#17151c1a")
                .at(24., 56.),
        )
        .add(search)
        .add(
            words(reviews.pulls.len(), 118., 700.)
                .tracking(-6.)
                .shrink(SIDE - 40.)
                .fill(INK)
                .at(18., h - 78.),
        )
        .add(
            words(format!("{} to review", reviews.asked), 15., 600.)
                .fill(INK)
                .at(24., h - 43.),
        )
        .add(
            words(format!("{} updated", reviews.updated), 15., 600.)
                .fill(INK)
                .at(24., h - 23.),
        )
        .add_if(reviews.pulls.is_empty(), || {
            words(nothing, 17., 600.)
                .fill("#ffffffa6")
                .anchor(Across::Center, Along::Middle)
                .at((w + SIDE) / 2., h / 2.)
        })
        .add(lines)
}

trilith_design::design!(draw);
