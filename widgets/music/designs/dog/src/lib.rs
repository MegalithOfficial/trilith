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
const DOG: [&str; 8] = [
    ".............#.#.",
    "#............###.",
    "#...........##.##",
    "##.........######",
    ".##############..",
    "..############...",
    "..###########....",
    "..###########....",
];
const PIXEL: f32 = 5.;
/// Where a leg is, and when in a step it moves.
const LEGS: [(f32, f32); 4] = [(2., 0.), (4., 0.5), (10., 0.25), (12., 0.75)];

fn draw(track: Option<Track>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let ink = if place.dark { "#ffffff" } else { "#17151c" };
    let runs = track.as_ref().is_some_and(|track| track.playing);
    let ground = h * 0.56;
    let (left, top) = (w * 0.5 - 8.5 * PIXEL, ground - 11. * PIXEL);

    let coat = DOG.iter().enumerate().flat_map(|(row, line)| {
        // One rectangle for pixels in a row, or thin gaps show between them.
        let mut runs = Vec::new();
        let mut start = None;
        for (column, pixel) in line.chars().chain(['.']).enumerate() {
            match (pixel, start) {
                ('#', None) => start = Some(column),
                ('.', Some(from)) => {
                    runs.push((from, column - from));
                    start = None;
                }
                _ => {}
            }
        }
        runs.into_iter().map(move |(from, length)| {
            rect(length as f32 * PIXEL, PIXEL + 0.5)
                .fill(ink)
                .at(from as f32 * PIXEL, row as f32 * PIXEL)
        })
    });
    let legs = LEGS.map(|(column, phase)| {
        let leg = rect(PIXEL * 1.4, PIXEL * 3.2)
            .fill(ink)
            .at(left + column * PIXEL, top + 7.8 * PIXEL);
        if runs {
            leg.turn(0.09).sway(0.36, |to| to.turn(-0.09)).phase(phase)
        } else {
            leg
        }
    });
    let body = group(coat).at(left, top);
    let body = if runs {
        body.sway(0.36, |to| to.by(0., -4.))
    } else {
        body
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
        .extend(legs)
        .add(body)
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
