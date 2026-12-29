use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Year {
    today: u32,
    streak: usize,
    weeks: Vec<Vec<u8>>,
}

#[derive(Serialize)]
enum Msg {
    Open,
}

const LEAVES: [(f32, &str); 5] = [
    (1.2, "#4d8064"),
    (3.6, "#7fae5c"),
    (4.6, "#a9cf5f"),
    (5.6, "#cfea68"),
    (6.6, "#edfb7c"),
];

fn draw(year: Year, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let (left, top, step) = (24., 58., 14.6);
    let fits = ((w - 2. * left) / step) as usize + 1;
    let step = (w - 2. * left) / (fits - 1) as f32;
    let first = year.weeks.len().saturating_sub(fits);
    let weeks = year.weeks.iter().skip(first).enumerate();
    let leaves = weeks.flat_map(|(column, week)| {
        week.iter().enumerate().map(move |(row, level)| {
            let (size, color) = LEAVES[usize::from(*level).min(4)];
            // No two leaves next to each other point the same way.
            let turn = ((column * 7 + row * 3) as f32 * 0.618).fract();
            let shape = if *level == 0 {
                circle(size)
            } else {
                rect(size * 2., size * 2.).centered().corners([
                    size * 1.9,
                    size * 0.5,
                    size * 1.9,
                    size * 0.5,
                ])
            };
            shape
                .fill(color)
                .at(left + column as f32 * step, top + row as f32 * 15.8)
                .turn(turn)
                .name(format!("{column} {row}"))
                .enter(|from| from.scale(0.).turn(turn - 0.3))
                .spring(140., 11.)
                .delay(column as u32 * 22 + row as u32 * 9)
        })
    });
    let words = |content: String| {
        text(content)
            .font("Trilith Bricolage")
            .size(15.)
            .weight(600.)
            .fill("#edfb7c")
    };
    let streak = match year.streak {
        1 => "1 day in a row".to_owned(),
        days => format!("{days} days in a row"),
    };

    Scene::new()
        .add(
            rect(w, h)
                .radius(28.)
                .fill("#1b4a34")
                .label("Open your profile on GitHub")
                .press(Msg::Open),
        )
        .add(words(streak).at(20., 33.))
        .add(
            words(format!("{} today", year.today))
                .anchor(Across::End, Along::Baseline)
                .at(w - 20., 33.),
        )
        .extend(leaves)
}

trilith_design::design!(draw);
