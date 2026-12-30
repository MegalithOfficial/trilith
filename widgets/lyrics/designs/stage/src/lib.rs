use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Song {
    title: String,
    artist: String,
    cover: Option<u64>,
    colors: Vec<String>,
    background: String,
    playing: bool,
    note: String,
    sync: String,
    lines: Vec<Line>,
    now: Option<usize>,
    sung: Sung,
}

#[derive(Deserialize)]
struct Sung {
    until: usize,
    word: usize,
    milliseconds: u32,
}

#[derive(Deserialize)]
struct Line {
    text: String,
}

#[derive(Serialize)]
enum Msg {
    Here(usize),
}

const RADIUS: f32 = 28.;

fn words(content: &str, size: f32, weight: f32) -> Layer {
    text(content)
        .font("Trilith Bricolage")
        .size(size)
        .weight(weight)
}

/// About how wide a letter is, for a size of 1.
fn letter(letter: char) -> f32 {
    match letter {
        ' ' | 'i' | 'j' | 'l' | 't' | 'f' | 'r' | '\'' | ',' | '.' => 0.32,
        'm' | 'w' | 'M' | 'W' => 0.84,
        '\u{1100}'.. => 1.,
        letter if letter.is_uppercase() => 0.68,
        _ => 0.56,
    }
}

/// Where each row starts and ends. A design can't measure text, so this is a
/// guess, and rows that turn out longer shrink.
fn rows(text: &str, most: f32) -> Vec<(usize, usize)> {
    let mut rows = Vec::new();
    let (mut start, mut space, mut width, mut since_space) = (0, None, 0., 0.);
    for (at, next) in text.char_indices() {
        width += letter(next);
        since_space += letter(next);
        if next == ' ' {
            space = Some(at + 1);
            since_space = 0.;
        }
        if width > most && at > start {
            // Some languages don't put spaces between words.
            let (end, over) = match space.take() {
                Some(space) => (space, since_space),
                None => (at, letter(next)),
            };
            rows.push((start, end));
            (start, width, since_space) = (end, over, over);
        }
    }
    rows.push((start, text.len()));
    rows
}

/// Everything here is painted in these, which all come from the cover.
struct Colors {
    ink: Color,
    night: Color,
    spots: Vec<Color>,
}

impl Colors {
    fn new(cover: &[String], place: &Place) -> Self {
        // Until there is a cover, the wallpaper has to do.
        let first = match (cover.first(), place.colors.first()) {
            (Some(color), _) => color.as_str().into(),
            (_, Some(color)) => *color,
            _ => "#888".into(),
        };
        Self {
            ink: mix(first, "#fff", 0.88),
            night: mix(first, "#000", 0.84),
            spots: cover.iter().map(|color| deep(color)).collect(),
        }
    }
}

/// The same colour, but dark enough for light letters.
fn deep(color: &str) -> Color {
    let part = |at: usize| {
        let part = color.get(at..at + 2);
        part.and_then(|part| u8::from_str_radix(part, 16).ok())
            .map_or(0., f32::from)
    };
    let light = (0.3 * part(1) + 0.59 * part(3) + 0.11 * part(5)) / 255.;
    mix(color, "#000", 1. - 0.36 / light.max(0.36))
}

/// The colours of the cover, which drift into each other while the song plays.
fn flow(colors: &Colors, playing: bool, w: f32, h: f32) -> Layer {
    // Where each one is, how far it drifts, and the seconds that takes.
    const SPOTS: [([f32; 2], [f32; 2], f32); 4] = [
        ([0.1, 0.1], [0.55, 0.35], 23.),
        ([0.95, 0.85], [-0.5, -0.45], 29.),
        ([0.85, 0.05], [-0.4, 0.6], 19.),
        ([0.2, 1.], [0.45, -0.4], 31.),
    ];
    let Colors { night, spots, .. } = colors;
    if spots.is_empty() {
        return group([]);
    }
    let size = w.max(h) * 1.25;
    let ground = rect(w, h).fill(mix(spots[0], *night, 0.5));
    let spots = SPOTS.iter().enumerate().map(|(index, (at, by, seconds))| {
        let color = spots[index % spots.len()];
        let spot = rect(size, size)
            .fill(radial(color, color.alpha(0.)).stop(0.5, color.alpha(0.5)))
            .spring(12., 9.)
            .at(at[0] * w - size / 2., at[1] * h - size / 2.);
        let spot = if playing {
            spot.sway(*seconds, |to| to.by(by[0] * w, by[1] * h))
                .phase(index as f32 * 0.31)
        } else {
            spot
        };
        spot.name(format!("spot {index}"))
    });
    group(std::iter::once(ground).chain(spots))
        .clip(0., 0., w, h)
        .clip_radius(RADIUS)
}

fn draw(song: Option<Song>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let cover = song.as_ref().map_or(&[][..], |song| &song.colors);
    let colors = Colors::new(cover, place);
    let night = rect(w, h).radius(RADIUS).fill(colors.night);
    let Some(song) = song else {
        return Scene::new().add(night).add(
            words("Nothing is playing", 17., 600.)
                .fill(colors.ink)
                .opacity(0.7)
                .anchor(Across::Center, Along::Middle)
                .at(w / 2., h / 2.),
        );
    };
    let (size, edge) = match (place.columns >= 6, place.rows >= 4) {
        (true, true) => (34., 36.),
        (_, true) => (25., 26.),
        _ => (20., 22.),
    };
    let name = format!("{} {}", song.title, song.artist);
    let scene = Scene::new().add(night);
    let scene = match (song.background.as_str(), song.cover) {
        ("cover", Some(cover)) => scene
            .add(
                picture(cover, w, h)
                    .fit(Fit::Cover)
                    .radius(RADIUS)
                    .name(format!("cover {name}"))
                    .enter(|from| from.opacity(0.)),
            )
            .add(
                rect(w, h)
                    .radius(RADIUS)
                    .fill(gradient(colors.night.alpha(0.78), colors.night.alpha(0.94))),
            ),
        ("flow", _) => scene.add(flow(&colors, song.playing, w, h)),
        _ => scene,
    };
    if song.lines.is_empty() {
        return scene
            .add(
                words(&song.title, size, 700.)
                    .fill(colors.ink)
                    .cut(w - 2. * edge)
                    .at(edge, h / 2.),
            )
            .add(
                words(&song.note, 14., 500.)
                    .fill(colors.ink)
                    .opacity(0.7)
                    .wrap(w - 2. * edge, 2)
                    .at(edge, h / 2. + 24.),
            );
    }

    let (leading, gap) = (size * 1.18, size * 0.62);
    let timed = song.sync != "none";
    let line = |index: usize, line: &Line, y: f32| {
        let now = song.now == Some(index);
        let clear = if now || (song.now.is_none() && !timed) {
            1.
        } else {
            0.35
        };
        let (until, word) = if now && timed {
            (song.sung.until, song.sung.word)
        } else {
            (line.text.len(), line.text.len())
        };
        let rows = rows(&line.text, (w - 2. * edge) / size);
        let below = rows.len() as f32 * leading + gap;
        let rows = rows.into_iter().enumerate().map(|(row, (start, end))| {
            words(&line.text[start..end], size, 700.)
                .fill(colors.ink)
                .light_up(
                    until.clamp(start, end) - start,
                    word.clamp(start, end) - start,
                    song.sung.milliseconds,
                )
                .shrink(w - 2. * edge)
                .name(format!("{name} {index} {row}"))
                .at(0., size + row as f32 * leading)
        });
        let layer = group(rows)
            .name(format!("{name} {index}"))
            .opacity(clear)
            .at(edge, y);
        (layer, below)
    };

    let mut lines = Vec::new();
    if !timed {
        let mut y = edge - size * 0.2;
        for (index, text) in song.lines.iter().enumerate() {
            let (layer, below) = line(index, text, y);
            lines.push(layer.press(Msg::Here(index)));
            y += below;
        }
    } else {
        let now = song.now.unwrap_or(0);
        let middle = if place.rows >= 4 { h * 0.32 } else { h * 0.36 };
        let mut y = middle;
        for (index, text) in song.lines.iter().enumerate().skip(now) {
            if y > h + leading {
                break;
            }
            let (layer, below) = line(index, text, y);
            lines.push(layer);
            y += below;
        }
        y = middle;
        for (index, text) in song.lines.iter().enumerate().take(now).rev() {
            if y < -leading {
                break;
            }
            let (layer, below) = line(index, text, 0.);
            y -= below;
            lines.push(layer.by(0., y));
        }
    }
    let fade = h * 0.22;
    let edge_color = colors.night.alpha(match song.background.as_str() {
        "flow" => 0.45,
        _ => 0.9,
    });
    scene
        .add(
            group(lines)
                .clip(0., 0., w, h)
                .name(format!("lines {name}")),
        )
        .add(
            rect(w, fade)
                .corners([RADIUS, RADIUS, 0., 0.])
                .fill(gradient(edge_color, edge_color.alpha(0.)))
                .name("top"),
        )
        .add(
            rect(w, fade)
                .corners([0., 0., RADIUS, RADIUS])
                .fill(gradient(edge_color.alpha(0.), edge_color))
                .name("bottom")
                .at(0., h - fade),
        )
}

trilith_design::design!(draw);
