use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Timer {
    left: i64,
    total: i64,
    running: bool,
    rest: bool,
}

#[derive(Serialize)]
enum Msg {
    Toggle,
}

fn draw(timer: Timer, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let (ground, slice) = if timer.rest {
        ("#bfe0f2", "#1b4a34")
    } else {
        ("#edfb7c", "#17151c")
    };
    let part = timer.left as f32 / timer.total.max(1) as f32;
    let radius = w * 0.27;
    let center = (w - radius - 14., h - radius - 14.);
    let name = match (timer.running, timer.rest) {
        (true, true) => "Break",
        (true, false) => "Focus",
        (false, _) if timer.left == timer.total => "Start",
        (false, _) => "Paused",
    };
    let words = |layer: Layer| layer.font("Trilith Bricolage").fill("#17151c");

    Scene::new()
        .add(
            rect(w, h)
                .radius(28.)
                .name("ground")
                .fill(ground)
                .label("Start or pause")
                .press(Msg::Toggle),
        )
        .add(
            circle(radius)
                .fill(Color::from(slice).alpha(0.12))
                .at(center.0, center.1),
        )
        // A stroke as wide as the circle fills it like a pie.
        .add(
            ring(radius / 2., radius, part, slice)
                .name("pie")
                .at(center.0, center.1)
                .opacity(if timer.running { 1. } else { 0.45 })
                .spring(60., 16.),
        )
        .add(words(text(name).size(15.).weight(600.)).at(18., 31.))
        .add(
            words(text(format!("{}:{:02}", timer.left / 60, timer.left % 60)))
                .size(32.)
                .weight(700.)
                .tracking(-1.)
                .at(17., 64.),
        )
}

trilith_design::design!(draw);
