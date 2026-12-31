use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Track {
    player: String,
    title: String,
    artist: String,
    cover: Option<u64>,
    position: f32,
    length: f32,
    playing: bool,
}

#[derive(Serialize)]
enum Msg {
    Toggle,
    Next,
    Previous,
}

fn time(seconds: f32) -> String {
    let seconds = seconds.max(0.) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn draw(track: Option<Track>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let there = track.is_some();
    let track = track.unwrap_or(Track {
        player: "No player".into(),
        title: "Start a song in any player".into(),
        artist: "Nothing is playing".into(),
        cover: None,
        position: 0.,
        length: 0.,
        playing: false,
    });
    let cover = match track.cover {
        Some(number) => picture(number, 156., 156.).fit(Fit::Cover).at(14., 35.),
        None => icon(Icon::DISC, 84.).fill(QUIET).at(92., 113.),
    };
    let right = 184.;
    let wide = w - right - 12.;
    let press = |shape: Icon, x: f32, label: &str, message: Msg| {
        let color = if there { TEXT } else { QUIET };
        let face = icon(shape, 18.).style(Weight::Fill).fill(color);
        let button = button(54., 38., face, label).at(x, 113.);
        if there { button.press(message) } else { button }
    };
    let (shape, label, status) = match track.playing {
        true => (Icon::PAUSE, "Pause", "Playing"),
        false if there => (Icon::PLAY, "Play", "Paused"),
        false => (Icon::PLAY, "Play", "Stopped"),
    };
    let line = |name: &str, content: &str, y: f32| {
        group([
            words(name).at(12., 13.),
            sunken(w - 74., 26.).at(62., 0.),
            words(content).cut(w - 92.).at(71., 13.),
        ])
        .at(0., y)
    };
    let part = (track.position / track.length.max(1.)).clamp(0., 1.);
    let slide = w - 24. - 12.;
    window(place, "CD Player", Icon::DISC)
        .add(sunken(160., 160.).at(12., 33.))
        .add(cover)
        .add(sunken(wide, 70.).at(right, 33.))
        .add(
            words(time(track.position))
                .size(42.)
                .fill(ACCENT)
                .shrink(wide - 20.)
                .anchor(Across::Center, Along::Middle)
                .at(right + wide / 2., 68.),
        )
        .add(press(Icon::SKIP_BACK, right, "Previous", Msg::Previous))
        .add(press(shape, right + 59., label, Msg::Toggle))
        .add(press(Icon::SKIP_FORWARD, right + 118., "Next", Msg::Next))
        .add(panel(wide, 26., status).at(right, 167.))
        .add(line("Artist:", &track.artist, 206.))
        .add(line("Title:", &track.title, 240.))
        .add(sunken(w - 24., 6.).at(12., 292.))
        .add(raised(12., 24.).at(12. + slide * part, 283.))
        .add(panel(w - 176., 24., &track.player).at(8., h - 32.))
        .add(
            panel(
                157.,
                24.,
                format!("{} of {}", time(track.position), time(track.length)),
            )
            .at(w - 165., h - 32.),
        )
}

trilith_design::design!(draw);
