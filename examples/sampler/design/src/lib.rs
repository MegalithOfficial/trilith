use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Sample {
    presses: u32,
    said: String,
}

#[derive(Serialize)]
enum Msg {
    Press,
    Say(String),
}

const INK: &str = "#f4efe6";
const FACE: &str = "Trilith Display";

fn draw(sample: Sample, place: &Place) -> Scene {
    let note = |content: &str, x: f32, y: f32| {
        text(content)
            .font(FACE)
            .size(13.)
            .fill(Color::from(INK).alpha(0.7))
            .at(x, y)
    };
    let level = (sample.presses % 10) as f32 / 10. + 0.1;
    let wave: Vec<_> = (0..12)
        .map(|step| (step as f32 * 14., (step as f32 * 1.1).sin() * 18.))
        .collect();

    let button = group([
        rect(150., 48.)
            .centered()
            .radius(24.)
            .fill("#e8542f")
            .shadow("#00000066", 14., 6.),
        text(format!("Pressed {}", sample.presses))
            .font(FACE)
            .size(17.)
            .fill("#ffffff")
            .anchor(Across::Center, Along::Middle),
    ])
    .label("Press")
    .at(110., 320.)
    .hover(|to| to.scale(1.06).by(0., -3.))
    .held(|to| to.scale(0.94))
    .spring(500., 22.)
    .press(Msg::Press);

    Scene::new()
        .blur(36.)
        .add(rect(place.width, place.height).radius(36.).fill("#17141fd9"))
        // Colour.
        .add(circle(46.).fill(radial("#ffe08a", "#e8542f").stop(0.6, "#ff9a4d")).at(80., 80.))
        .add(circle(46.).fill(conic("#5ad1c8", "#5ad1c8").stop(0.5, "#6a4bd8")).at(190., 80.))
        .add(
            rect(92., 92.)
                .centered()
                .corners([46., 8., 46., 8.])
                .fill(gradient("#9be15d", "#00a3a3").stop(0.5, "#f7e463").turned(0.375))
                .at(300., 80.),
        )
        .add(note("radial", 62., 150.))
        .add(note("conic", 174., 150.))
        .add(note("three colours", 260., 150.))
        // Lines.
        .add(ring(40., 10., 1., Color::from(INK).alpha(0.15)).at(410., 80.))
        .add(ring(40., 10., level, "#9be15d").name("level").at(410., 80.))
        .add(polygon(6, 44.).stroke("#ffb35c", 4.).cap(Cap::Round).dashes(&[2., 9.]).at(520., 80.))
        .add(
            path(|p| p.through(&wave))
                .stroke(gradient("#5ad1c8", "#ff6fa8").turned(0.25), 5.)
                .cap(Cap::Round)
                .at(585., 80.),
        )
        .add(note("ring", 397., 150.))
        .add(note("dashes", 498., 150.))
        .add(note("a smooth line", 625., 150.))
        // Text.
        .add(
            text("Turned")
                .font(FACE)
                .size(54.)
                .fill(gradient("#ffe08a", "#ff6fa8"))
                .turn(-0.03)
                .at(34., 232.),
        )
        .add(text("OUTLINE").font(FACE).size(40.).stroke(INK, 1.5).tracking(3.).at(250., 226.))
        .add(
            text("This goes on in a new line when it gets too wide, and ends after three lines however much there is left to say.")
                .font(FACE)
                .size(14.)
                .fill(INK)
                .wrap(190., 3)
                .at(470., 200.),
        )
        // Pictures and motion.
        .add(
            image("leaf.svg", 64., 64.)
                .centered()
                .at(706., 214.)
                .sway(3., |to| to.by(0., -8.)),
        )
        .add(
            group((0..8).map(|dot| {
                let turn = dot as f32 / 8. * std::f32::consts::TAU;
                circle(4.)
                    .fill(INK)
                    .opacity((dot + 1) as f32 / 8.)
                    .at(turn.sin() * 18., -turn.cos() * 18.)
            }))
            .at(700., 320.)
            .repeat(1.6, |to| to.turn(1.)),
        )
        .add(
            icon(Icon::CLOUD_RAIN, 44.)
                .style(Weight::Duotone)
                .fill(gradient("#9ad8ff", "#5a8cff"))
                .at(484., 278.),
        )
        .add(icon(Icon::HEART, 36.).style(Weight::Fill).fill("#ff6f91").at(544., 278.).sway(1.2, |to| to.scale(1.15)))
        .add(
            icon(Icon::GEAR_SIX, 40.)
                .style(Weight::Thin)
                .stroke(INK, 1.)
                .drawn(1.)
                .at(604., 278.)
                .repeat(9., |to| to.turn(1.)),
        )
        // Things to use.
        .add(button)
        .add(rect(230., 48.).radius(24.).fill(Color::from(INK).alpha(0.12)).at(210., 296.))
        .add(
            field(190., 48., "Say something", Msg::Say)
                .font(FACE)
                .size(16.)
                .fill(INK)
                .at(230., 296.),
        )
        .add(
            text(format!("You said {}", sample.said))
                .font(FACE)
                .size(16.)
                .fill(INK)
                .cut(200.)
                .at(462., 326.),
        )
}

trilith_design::design!(draw);
