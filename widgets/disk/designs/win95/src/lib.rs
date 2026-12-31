use std::f32::consts::{PI, TAU};
use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Disk {
    free: u64,
    total: u64,
}

const WIDE: f32 = 62.;
const HIGH: f32 = 25.;
const DEEP: f32 = 13.;

fn size(bytes: u64) -> String {
    let gigabytes = bytes as f64 / 1e9;
    if gigabytes < 1000. {
        format!("{gigabytes:.0} GB")
    } else {
        format!("{:.2} TB", gigabytes / 1000.)
    }
}

/// Along the edge, clockwise from the right.
fn edge(from: f32, to: f32, down: f32) -> Vec<(f32, f32)> {
    let steps = ((to - from) * 20.).ceil().max(2.) as usize;
    let turns = (0..=steps).map(|step| from + (to - from) * step as f32 / steps as f32);
    turns
        .map(|turn| (turn.cos() * WIDE, turn.sin() * HIGH + down))
        .collect()
}

fn shape(points: Vec<(f32, f32)>) -> Layer {
    path(|mut p| {
        for (index, (x, y)) in points.into_iter().enumerate() {
            p = if index == 0 {
                p.start(x, y)
            } else {
                p.line(x, y)
            };
        }
        p.close()
    })
}

/// The front below the edge.
fn side(from: f32, to: f32, color: &str) -> Layer {
    let mut points = edge(from, to, 0.);
    points.extend(edge(from, to, DEEP).into_iter().rev());
    shape(points).fill(color)
}

fn draw(disk: Disk, place: &Place) -> Scene {
    let w = place.width;
    let free = disk.free as f32 / disk.total.max(1) as f32;
    // The free part starts in front, where it can be seen.
    let from = PI * 0.12;
    let to = from + free.clamp(0.004, 1.) * TAU;
    let mut slice = vec![(0., 0.)];
    slice.extend(edge(from, to, 0.));
    let pie = group([
        side(0., PI, "#5e4523"),
        side(from, to.min(PI), "#8a5519"),
        shape(edge(0., TAU, 0.)).fill(SELECT).stroke("#000000", 1.),
        shape(slice).fill(ACCENT).stroke("#000000", 1.),
    ]);
    let line = |color: &str, name: &str, bytes: u64, y: f32| {
        group([
            sunken(13., 13.),
            rect(9., 9.).fill(color).at(2., 2.),
            words(name).at(21., 6.5),
            words(size(bytes))
                .anchor(Across::End, Along::Middle)
                .at(w - 26., 6.5),
        ])
        .at(13., y)
    };
    window(place, "Disk", Icon::HARD_DRIVES)
        .add(pie.at(w / 2., 60.))
        .add(line(
            SELECT,
            "Used",
            disk.total.saturating_sub(disk.free),
            110.,
        ))
        .add(line(ACCENT, "Free", disk.free, 129.))
        .add(line(FACE, "Capacity", disk.total, 150.))
        .add(rect(w - 26., 1.).fill("#000000").at(13., 145.))
}

trilith_design::design!(draw);
