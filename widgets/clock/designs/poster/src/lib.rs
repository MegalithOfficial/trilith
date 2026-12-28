use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Time {
    now: Now,
    hours24: bool,
}

#[derive(Deserialize)]
struct Now {
    hour: u8,
    minute: u8,
}

fn draw(Time { now, hours24 }: Time, place: &Place) -> Scene {
    let hour = match (now.hour, hours24) {
        (hour, true) => hour,
        (hour, false) => (hour + 11) % 12 + 1,
    };
    // Day and night swap the inks.
    let (paper, ink, over) = if (7..19).contains(&now.hour) {
        ("#f4c22b", "#d9361e", "#1a1716")
    } else {
        ("#1d2ad6", "#ff6a3c", "#f3efe4")
    };
    let (w, h) = (place.width, place.height);
    // As tall as the space, and then some: the edges cut them off.
    let size = h * 1.34;
    let digits = |content: String, name| {
        text(&content)
            // Another number is another layer, so it slides in.
            .name(format!("{name}{content}"))
            .font("Trilith Display")
            .weight(700.)
            .size(if place.columns < 4 { h * 0.86 } else { size })
            .spring(120., 17.)
    };
    let (hours, minutes) = if place.columns < 4 {
        (
            digits(hour.to_string(), "h").at(-w * 0.05, h * 0.53),
            digits(format!("{:02}", now.minute), "m")
                .anchor(Across::End, Along::Baseline)
                .at(w * 1.06, h * 1.04),
        )
    } else {
        (
            digits(hour.to_string(), "h").at(-w * 0.03, h * 0.86),
            digits(format!("{:02}", now.minute), "m")
                .anchor(Across::End, Along::Baseline)
                .at(w * 1.03, h * 1.12),
        )
    };
    Scene::new()
        .add(rect(w, h).fill(paper))
        .add(hours.fill(ink).enter(|from| from.at(-w * 0.03, -h * 0.2)))
        .add(
            minutes
                .fill(over)
                .enter(|from| from.at(w * 1.03, h * 2.3))
                .delay(80),
        )
}

trilith_design::design!(draw);
