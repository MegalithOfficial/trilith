//! Windows, buttons and fields for the Windows 95 designs, with all their colours.

use trilith_design::prelude::*;

/// Microsoft's fonts where they are installed. They can't come with Trilith.
pub const FONT: &str = "Microsoft Sans Serif, Trilith Arimo";
/// The one above has no bold.
pub const BOLD: &str = "Tahoma, Trilith Arimo";

pub const FACE: &str = "#3a372f";
pub const TEXT: &str = "#e4e6e2";
pub const QUIET: &str = "#aea48f";
/// Inside of fields and lists.
pub const FIELD: &str = "#1d1b16";
pub const TITLE: &str = "#7a5c2e";
pub const SELECT: &str = "#96703a";
pub const ACCENT: &str = "#d98a30";
pub const GOOD: &str = "#93c26c";
pub const BAD: &str = "#ee7f68";

const LIGHT: &str = "#9c947f";
const SOFT: &str = "#5a5547";
const SHADE: &str = "#1f1d18";
const DARK: &str = "#000000";

/// Where the inside of a window starts.
pub const TOP: f32 = 27.;

pub fn words(content: impl ToString) -> Layer {
    text(content)
        .font(FONT)
        .size(13.)
        .fill(TEXT)
        .anchor(Across::Start, Along::Middle)
}

pub fn bold(content: impl ToString) -> Layer {
    words(content).font(BOLD).weight(700.)
}

/// Two lines on every edge: outer and inner, lit from the upper left.
fn edges(w: f32, h: f32, lit: [&str; 2], dark: [&str; 2]) -> Vec<Layer> {
    let mut lines = Vec::new();
    for index in 0..2 {
        let i = index as f32;
        lines.push(rect(w - 2. * i, 1.).fill(lit[index]).at(i, i));
        lines.push(rect(1., h - 2. * i).fill(lit[index]).at(i, i));
        lines.push(rect(w - 2. * i, 1.).fill(dark[index]).at(i, h - 1. - i));
        lines.push(rect(1., h - 2. * i).fill(dark[index]).at(w - 1. - i, i));
    }
    lines
}

pub fn raised(w: f32, h: f32) -> Layer {
    let mut all = vec![rect(w, h).fill(FACE)];
    all.extend(edges(w, h, [LIGHT, SOFT], [DARK, SHADE]));
    group(all)
}

pub fn sunken(w: f32, h: f32) -> Layer {
    let mut all = vec![rect(w, h).fill(FIELD)];
    all.extend(edges(w, h, [SHADE, DARK], [LIGHT, SOFT]));
    group(all)
}

/// A part of a status bar.
pub fn panel(w: f32, h: f32, content: impl ToString) -> Layer {
    group([
        rect(w, 1.).fill(SHADE),
        rect(1., h).fill(SHADE),
        rect(w, 1.).fill(LIGHT).at(0., h - 1.),
        rect(1., h).fill(LIGHT).at(w - 1., 0.),
        words(content).size(12.).cut(w - 14.).at(7., h / 2.),
    ])
}

pub fn button(w: f32, h: f32, face: Layer, label: &str) -> Layer {
    group([raised(w, h), face.at(w / 2., h / 2.)])
        .label(label)
        .held(|to| to.by(1., 1.))
}

pub fn caption(content: &str) -> Layer {
    words(content).anchor(Across::Center, Along::Middle)
}

/// Blocks that light up from the left, in a sunken field.
pub fn progress(w: f32, h: f32, level: f32, color: &str) -> Layer {
    let count = ((w - 6. + 2.) / 10.).floor();
    let lit = (level.clamp(0., 1.) * count).round() as usize;
    let mut all = vec![sunken(w, h)];
    all.extend((0..lit).map(|index| rect(8., h - 6.).fill(color).at(3. + index as f32 * 10., 3.)));
    group(all)
}

/// The frame and title bar.
pub fn window(place: &Place, title: &str, shape: Icon) -> Scene {
    let (w, h) = (place.width, place.height);
    let mut scene = Scene::new()
        .add(raised(w, h))
        .add(rect(w - 6., 20.).fill(TITLE).at(3., 3.))
        .add(
            icon(shape, 13.)
                .style(Weight::Fill)
                .fill("#ffffff")
                .at(14., 13.),
        );
    let line = |x: f32, y: f32, w: f32, h: f32| rect(w, h).fill(TEXT).at(x, y);
    let cross = path(|p| p.start(4., 3.).line(11., 10.).start(11., 3.).line(4., 10.));
    let close = group([raised(16., 14.), cross.stroke(TEXT, 1.6)]);
    let mut taken = 22.;
    scene = scene.add(close.at(w - 21., 6.));
    if place.columns > 2 {
        taken = 56.;
        let most = [
            raised(16., 14.),
            line(3., 2., 9., 2.),
            line(3., 2., 1., 8.),
            line(11., 2., 1., 8.),
            line(3., 9., 9., 1.),
        ];
        scene = scene
            .add(group(most).at(w - 39., 6.))
            .add(group([raised(16., 14.), line(4., 9., 6., 2.)]).at(w - 55., 6.));
    }
    scene.add(
        bold(title)
            .size(12.)
            .fill("#ffffff")
            .cut(w - 26. - taken)
            .at(25., 13.),
    )
}

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
