use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Track {
    title: String,
    artist: String,
    playing: bool,
}

#[derive(Serialize)]
enum Msg {
    Toggle,
}

/// One letter for each pixel.
const RUNNING: [&str; 8] = [
    ".............#.#.",
    "#............###.",
    "#...........##.##",
    "##.........######",
    ".##############..",
    "..############...",
    "..###########....",
    "..###########....",
];
/// Flying, landing on the front legs, gathering, pushing off with the hind ones.
const LEGS: [[&str; 3]; 4] = [
    [
        ".###......####...",
        "##...........##..",
        ".................",
    ],
    [
        "..###......##....",
        "...##......##....",
        "...........##....",
    ],
    [
        "...###...###.....",
        "....##...##......",
        ".................",
    ],
    [
        "..##......###....",
        "..##.......##....",
        "..##.............",
    ],
];
const SITTING: [&str; 11] = [
    "........#.#......",
    "........###......",
    ".......##.##.....",
    ".......######....",
    "......#####......",
    ".....######......",
    "....#######......",
    "...########......",
    "#..########......",
    "##.#####.##......",
    ".#######.###.....",
];
const PIXEL: f32 = 5.;
/// How long the four pictures of a stride take, in seconds.
const STRIDE: f32 = 0.44;

fn pixels(rows: &[&str], ink: &str) -> Layer {
    let mut runs = Vec::new();
    for (row, line) in rows.iter().enumerate() {
        // One rectangle for pixels in a row, or thin gaps show between them.
        let mut start = None;
        for (column, pixel) in line.chars().chain(['.']).enumerate() {
            match (pixel, start) {
                ('#', None) => start = Some(column),
                ('.', Some(from)) => {
                    runs.push(
                        rect((column - from) as f32 * PIXEL, PIXEL + 0.5)
                            .fill(ink)
                            .at(from as f32 * PIXEL, row as f32 * PIXEL),
                    );
                    start = None;
                }
                _ => {}
            }
        }
    }
    group(runs)
}

/// Shows a picture for a quarter of each stride. A very wide window rushes past
/// while the picture inside stays where it is.
fn flash(picture: Layer, index: usize) -> Layer {
    const WINDOW: f32 = 20000.;
    let phase = 1. - index as f32 / 4.;
    let picture = group([picture])
        .repeat(STRIDE, |to| to.by(4. * WINDOW, 0.))
        .phase(phase);
    group([picture])
        .clip(0., -PIXEL, WINDOW, 5. * PIXEL)
        .repeat(STRIDE, |to| to.by(-4. * WINDOW, 0.))
        .phase(phase)
}

fn draw(track: Option<Track>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let ink = if place.dark { "#ffffff" } else { "#17151c" };
    let runs = track.as_ref().is_some_and(|track| track.playing);
    let ground = h * 0.56;
    let (left, top) = (w * 0.5 - 8.5 * PIXEL, ground - 11. * PIXEL);

    let dog = if runs {
        let legs = LEGS.iter().enumerate();
        let legs = legs.map(|(index, rows)| flash(pixels(rows, ink), index));
        group([
            pixels(&RUNNING, ink),
            group(legs).at(0., RUNNING.len() as f32 * PIXEL),
        ])
        .name("running")
        .at(left, top - 4.)
        // Twice in a stride no paw is on the ground.
        .sway(STRIDE / 2., |to| to.by(0., 4.))
        .phase(0.75)
    } else {
        pixels(&SITTING, ink).name("sitting").at(left, top)
    };

    // Stones on the way, which come round again after one gap.
    let gap = w / 4.;
    let stones = (0..5).flat_map(|index| {
        [(0.1, 14., 8.), (0.45, 7., 14.), (0.75, 10., 6.)].map(|(at, length, down)| {
            let stone = rect(length, 2.5)
                .fill(ink)
                .at((index as f32 + at) * gap, ground + down);
            if runs {
                stone.repeat(1.1, |to| to.by(-gap, 0.))
            } else {
                stone
            }
        })
    });
    let words = |content: &str, weight: f32| {
        text(content)
            .font("Trilith Arimo")
            .size(17.)
            .weight(weight)
            .fill(ink)
            .cut(w - 60.)
    };
    let (title, artist) = match &track {
        Some(track) => (track.title.as_str(), track.artist.as_str()),
        None => ("Nothing is playing", "The dog is having a break."),
    };

    Scene::new()
        // Invisible, but it makes everything a button.
        .add(
            rect(w, h)
                .fill("#00000001")
                .label("Play or pause")
                .press(Msg::Toggle),
        )
        .add(rect(w, 2.5).fill(ink).at(0., ground))
        .add(group(stones).clip(0., 0., w, h))
        .add(dog)
        .add(words(title, 400.).at(2., h - 26.))
        .add(words(artist, 400.).opacity(0.75).at(2., h - 4.))
        .add_if(track.is_some(), || {
            icon(if runs { Icon::PAUSE } else { Icon::PLAY }, 26.)
                .style(Weight::Fill)
                .fill(ink)
                .at(w - 15., h - 22.)
        })
}

trilith_design::design!(draw);
