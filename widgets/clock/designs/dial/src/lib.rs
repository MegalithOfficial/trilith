use std::f32::consts::TAU;
use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Time {
    now: Now,
    seconds: bool,
}

#[derive(Deserialize)]
struct Now {
    hour: u8,
    minute: u8,
    second: u8,
    day: u8,
}

const ENAMEL: &str = "#fbfaf5";
const INK: &str = "#15171a";
const RED: &str = "#e23b26";

fn draw(Time { now, seconds }: Time, place: &Place) -> Scene {
    // Leaves room for the shadow, as nothing shows outside the widget.
    let radius = place.width.min(place.height) / 2. - 10.;
    let (x, y) = (place.width / 2., place.height / 2. - 2.);
    let on_ring = |turn: f32, distance: f32| {
        let (sin, cos) = (turn * TAU).sin_cos();
        (x + sin * distance * radius, y - cos * distance * radius)
    };
    let minute = f32::from(now.minute) / 60.;
    let hour = (f32::from(now.hour % 12) + minute) / 12.;

    // A bar standing on the centre, with a short tail.
    let hand = |name, width: f32, length: f32| {
        rect(width, length * radius)
            .offset(-width / 2., -length * radius * 0.84)
            .radius(width / 2.)
            .name(name)
            .at(x, y)
            .enter(|from| from.turn(0.))
            .spring(90., 13.)
    };

    let ticks = (0..60).map(|tick| {
        let turn = tick as f32 / 60.;
        let (at_x, at_y) = on_ring(turn, 0.92);
        let (width, length) = if tick % 5 == 0 {
            (0.028, 0.11)
        } else {
            (0.012, 0.05)
        };
        rect(width * radius, length * radius)
            .offset(-width * radius / 2., 0.)
            .fill(if tick % 5 == 0 { INK } else { "#9a9c9f" })
            .at(at_x, at_y)
            .turn(turn)
    });
    // Large faces have room for numbers.
    let numbers = (1..=12).filter(|_| place.rows >= 4).map(|number| {
        let (at_x, at_y) = on_ring(number as f32 / 12., 0.68);
        text(number)
            .font("IBM Plex Sans")
            .weight(600.)
            .size(radius * 0.17)
            .anchor(Across::Center, Along::Middle)
            .fill(INK)
            .at(at_x, at_y)
    });

    let (date_x, date_y) = on_ring(0.5, 0.42);
    Scene::new()
        .add(
            circle(radius)
                .fill(ENAMEL)
                .at(x, y)
                .shadow("#00000059", 10., 3.),
        )
        .extend(ticks)
        .extend(numbers)
        .add(
            text(now.day)
                .font("IBM Plex Sans")
                .weight(600.)
                .size((radius * 0.15).max(12.))
                .anchor(Across::Center, Along::Middle)
                .fill(RED)
                .at(date_x, date_y),
        )
        .add(hand("hour", radius * 0.075, 0.62).fill(INK).turn(hour))
        .add(hand("minute", radius * 0.05, 0.98).fill(INK).turn(minute))
        .add_if(seconds, || {
            hand("second", radius * 0.022, 1.02)
                .fill(RED)
                .turn(f32::from(now.second) / 60.)
                // Swings past a little, like a quartz movement.
                .spring(900., 24.)
        })
        .add(
            circle(radius * 0.055)
                .fill(if seconds { RED } else { INK })
                .at(x, y),
        )
}

trilith_design::design!(draw);
