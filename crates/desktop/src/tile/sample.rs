use super::draw::Draw;
pub use super::draw::Press;
use super::icons::Icons;
use super::style::{Style, Surroundings};
use crate::config;
use gpui::{AnyElement, Window, div, prelude::*, px};
use trilith_runtime::manifest::Size;
use trilith_runtime::view::{
    Align, Chart, ChartKind, Group, Item, Items, Mark, Month, Part, Role, Spacing, Symbol, Text,
    Tile, Tone,
};
use trilith_runtime::{Node, Tree};

/// Cells from the left and top, columns and rows.
const PLACES: [[u8; 4]; 6] = [
    [0, 0, 2, 2],
    [2, 0, 2, 2],
    [4, 0, 4, 4],
    [0, 2, 4, 2],
    [0, 4, 4, 2],
    [4, 4, 4, 2],
];

/// Pressing a text in a sample sends its position in here.
pub const ROLES: [Role; 5] = [
    Role::Hero,
    Role::Title,
    Role::Label,
    Role::Body,
    Role::Quiet,
];

fn node(part: Part, children: Vec<Node>) -> Node {
    Node {
        part,
        children,
        grow: false,
        press: None,
    }
}

fn text(content: &str, role: Role) -> Node {
    let part = Part::Text(Text {
        content: content.into(),
        role,
        tone: Tone::Plain,
        align: Align::Start,
    });
    let at = ROLES.iter().position(|other| *other == role);
    Node {
        press: at.map(|at| at as u32),
        ..node(part, Vec::new())
    }
}

fn group(align: Align, spread: bool, tight: bool) -> Group {
    Group {
        children: Vec::new(),
        align,
        spread,
        spacing: if tight {
            Spacing::Tight
        } else {
            Spacing::Normal
        },
    }
}

fn column(spread: bool, tight: bool, children: Vec<Node>) -> Node {
    node(Part::Column(group(Align::Start, spread, tight)), children)
}

fn grow(part: Part) -> Node {
    Node {
        grow: true,
        ..node(part, Vec::new())
    }
}

fn items(items: Vec<Item>) -> Part {
    Part::Items(Items {
        items,
        empty: String::new(),
    })
}

fn load(name: &str, level: f32) -> Item {
    Item {
        mark: Mark::None,
        lead: String::new(),
        text: name.into(),
        note: String::new(),
        value: format!("{:.0}%", level * 100.),
        facts: Vec::new(),
        level: Some(level),
        tone: Tone::Plain,
        dim: false,
        press: Some(3),
    }
}

fn reminder(text: &str, done: bool) -> Item {
    Item {
        mark: Mark::Checkbox(done),
        value: String::new(),
        level: None,
        dim: done,
        ..load(text, 0.)
    }
}

fn root(index: usize) -> Node {
    match index {
        0 => column(
            true,
            false,
            vec![
                text("Tuesday", Role::Label),
                column(
                    false,
                    true,
                    vec![text("11:12", Role::Hero), text("December 29", Role::Quiet)],
                ),
            ],
        ),
        1 => {
            let drive = Part::Icon(Symbol {
                icon: "hard-drive".into(),
                role: Role::Label,
                tone: Tone::Plain,
            });
            let head = Part::Row(group(Align::Center, true, false));
            let head = node(
                head,
                vec![text("Disk", Role::Label), node(drive, Vec::new())],
            );
            let number = Part::Row(group(Align::End, false, true));
            let number = node(
                number,
                vec![text("248", Role::Hero), text("GB", Role::Body)],
            );
            column(
                true,
                false,
                vec![
                    head,
                    column(
                        false,
                        true,
                        vec![number, text("free of 1022 GB", Role::Quiet)],
                    ),
                ],
            )
        }
        2 => column(
            false,
            false,
            vec![
                column(
                    false,
                    true,
                    vec![
                        text("Tuesday 29", Role::Title),
                        text("December, 2 days left", Role::Quiet),
                    ],
                ),
                grow(Part::Month(Month {
                    today: 29,
                    days: 31,
                    offset: 1,
                })),
            ],
        ),
        3 => column(
            false,
            false,
            vec![
                text("System", Role::Label),
                grow(items(vec![
                    load("Processor", 0.34),
                    load("Memory", 0.61),
                    load("Graphics", 0.18),
                ])),
            ],
        ),
        4 => column(
            false,
            false,
            vec![
                column(
                    false,
                    true,
                    vec![
                        text("Processor", Role::Label),
                        text("34% now, 71% at most", Role::Quiet),
                    ],
                ),
                grow(Part::Chart(Chart {
                    kind: ChartKind::Bars,
                    values: [
                        22, 30, 26, 41, 38, 29, 24, 33, 47, 58, 71, 64, 49, 36, 31, 27, 35, 44, 52,
                        46, 39, 30, 28, 34,
                    ]
                    .map(|value| value as f32)
                    .to_vec(),
                    labels: Vec::new(),
                    marked: Some(10),
                    most: None,
                })),
            ],
        ),
        _ => column(
            false,
            false,
            vec![
                text("Today", Role::Label),
                grow(items(vec![
                    reminder("Water the plants", true),
                    reminder("Reply to Sam", false),
                    reminder("Book train tickets", false),
                ])),
            ],
        ),
    }
}

fn size(columns: u8, rows: u8) -> Size {
    Size { columns, rows }
}

/// Width and height of all samples together.
pub fn extent() -> (f32, f32) {
    (config::width(size(8, 6)), config::height(size(8, 6)))
}

/// Made-up widgets that use every part of `style`.
pub fn samples(
    style: &Style,
    around: impl Fn(usize) -> Surroundings,
    scale: f32,
    replays: usize,
    press: &Press,
    window: &mut Window,
) -> Vec<AnyElement> {
    let draw = |index| one(style, index, around(index), scale, replays, press, window);
    (0..PLACES.len()).map(draw).collect()
}

pub fn one(
    style: &Style,
    index: usize,
    around: Surroundings,
    scale: f32,
    replays: usize,
    press: &Press,
    window: &mut Window,
) -> AnyElement {
    let [x, y, columns, rows] = PLACES[index];
    let style = style.scaled(scale);
    let icons = Icons::default();
    let size = size(columns, rows);
    let (width, height) = (config::width(size) * scale, config::height(size) * scale);
    let tree = Tree {
        tile: Tile {
            level: (index == 1).then_some(0.76),
            tone: Tone::Plain,
            sky: None,
            press: None,
        },
        root: Node {
            grow: true,
            ..root(index)
        },
    };
    let mut draw = Draw {
        style: &style,
        around,
        scale,
        width,
        height,
        press: press.clone(),
        picture: &|_| None,
        icons: &icons,
        glow: &Default::default(),
        past: &Default::default(),
        field: None,
        // GPUI restarts an animation when its id changes.
        next: replays * 10_000,
        grows: replays > 0,
        hovered: window.is_window_hovered(),
        room: gpui::Size::default(),
        turn: None,
        passing: None,
    };
    div()
        .id(("sample", index))
        .absolute()
        .left(px(f32::from(x) * config::PITCH * scale))
        .top(px(f32::from(y) * config::PITCH * scale))
        .w(px(width))
        .h(px(height))
        .child(draw.tile(&tree, window))
        .into_any_element()
}
