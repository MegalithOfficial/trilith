use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Track {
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

const RADIUS: f32 = 28.;

fn words(content: &str, size: f32, weight: f32, width: f32) -> Layer {
    text(content)
        .font("Trilith Bricolage")
        .size(size)
        .weight(weight)
        .fill("#ffffff")
        .cut(width)
}

fn time(seconds: f32) -> String {
    let seconds = seconds.max(0.) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn button(shape: Icon, label: &str, size: f32, message: Msg) -> Layer {
    group([
        circle(size).fill("#17151ce6"),
        icon(shape, size * 0.95).style(Weight::Fill).fill("#ffffff"),
    ])
    .label(label)
    .hover(|to| to.scale(1.07))
    .held(|to| to.scale(0.93))
    .press(message)
}

fn draw(track: Option<Track>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let Some(track) = track else {
        return Scene::new()
            .add(rect(w, h).radius(RADIUS).fill("#2b2733"))
            .add(
                icon(Icon::MUSIC_NOTES, h.min(w) * 0.3)
                    .style(Weight::Fill)
                    .fill("#ffffff40")
                    .at(w / 2., h * 0.42),
            )
            .add(
                words("Nothing is playing", 15., 500., w - 32.)
                    .anchor(Across::Center, Along::Baseline)
                    .at(w / 2., h - 24.),
            );
    };
    let song = format!("{} {}", track.title, track.artist);
    let cover = match track.cover {
        Some(number) => picture(number, w, h).fit(Fit::Cover),
        None => rect(w, h).fill(gradient("#f4a79d", "#7b4a6b")),
    };
    let part = (track.position / track.length.max(1.)).clamp(0., 1.);
    let (shape, label) = if track.playing {
        (Icon::PAUSE, "Pause")
    } else {
        (Icon::PLAY, "Play")
    };
    let large = place.rows >= 4;
    let (size, edge) = if large { (20., 24.) } else { (17., 18.) };
    let wide = place.columns >= 4;
    let from_right = |buttons: f32| w - edge - size - buttons * (2. * size + 8.);
    let timed = wide && track.length > 0.;
    let bottom = h - edge - 12.;

    Scene::new()
        .add(rect(w, h).radius(RADIUS).fill("#17151c"))
        .add(
            cover
                .radius(RADIUS)
                .name(format!("cover {song}"))
                .enter(|from| from.opacity(0.)),
        )
        .add(
            rect(w, h).radius(RADIUS).fill(
                gradient("#17151c00", "#17151ce6")
                    .stop(0.35, "#17151c0c")
                    .stop(0.6, "#17151c66"),
            ),
        )
        .add(
            words(
                &track.title,
                if large { 24. } else { 17. },
                700.,
                w - 2. * edge,
            )
            .at(edge, bottom - if large { 24. } else { 19. }),
        )
        .add(
            words(
                &track.artist,
                if large { 17. } else { 14. },
                500.,
                w - 2. * edge - if timed { 104. } else { 0. },
            )
            .opacity(0.8)
            .at(edge, bottom),
        )
        .add_if(timed, || {
            let (position, length) = (time(track.position.min(track.length)), time(track.length));
            words(&format!("{position} / {length}"), 14., 500., 100.)
                .anchor(Across::End, Along::Baseline)
                .opacity(0.8)
                .name("time")
                .at(w - edge, bottom)
        })
        .add(
            rect(w - 2. * edge, 3.)
                .radius(1.5)
                .fill("#ffffff40")
                .at(edge, h - edge),
        )
        .add(
            rect(((w - 2. * edge) * part).max(3.), 3.)
                .radius(1.5)
                .fill("#ffffff")
                .name("played")
                .at(edge, h - edge),
        )
        .add(
            button(shape, label, size, Msg::Toggle)
                .name("toggle")
                .at(from_right(if wide { 1. } else { 0. }), edge + size),
        )
        .add_if(wide, || {
            button(Icon::SKIP_FORWARD, "Next", size, Msg::Next)
                .name("next")
                .at(from_right(0.), edge + size)
        })
        .add_if(wide, || {
            button(Icon::SKIP_BACK, "Previous", size, Msg::Previous)
                .name("previous")
                .at(from_right(2.), edge + size)
        })
}

trilith_design::design!(draw);
