//! Draw a Trilith widget your own way.
//!
//! A design gets the data of one widget and returns a [`Scene`]: layers of
//! shapes, text and pictures, with any colour, font and position. It never
//! draws frames. It says where things are now, and layers with the same name
//! move there.
//!
//! ```ignore
//! use trilith_design::prelude::*;
//!
//! /// Only the fields this design draws.
//! #[derive(Deserialize)]
//! struct Disk {
//!     free: u64,
//! }
//!
//! fn draw(disk: Disk, place: &Place) -> Scene {
//!     Scene::new()
//!         .add(rect(place.width, place.height).radius(40.).fill("#e8442e"))
//!         .add(text(disk.free / 1_000_000_000).size(90.).fill("#fff").at(20., 80.))
//! }
//!
//! trilith_design::design!(draw);
//! ```

#[doc(hidden)]
pub mod bindings {
    #![allow(clippy::too_many_arguments)]
    wit_bindgen::generate!({
        path: "wit",
        world: "design",
        pub_export_macro: true,
        export_macro_name: "export_design",
        default_bindings_module: "trilith_design::bindings",
        generate_all,
    });
}

use bindings::trilith::widget::scene as wire;
pub use trilith_icons::Icon;
pub use wire::{Across, Along, Cap, Fit, Weight};

#[doc(hidden)]
pub use serde_json;

pub mod prelude {
    pub use crate::{
        Across, Along, Cap, Color, Fit, Icon, Layer, Outline, Paint, Place, Scene, Weight, arc,
        circle, conic, field, gradient, group, icon, image, mix, path, picture, polygon, radial,
        rect, ring, text,
    };
    pub use serde::{Deserialize, Serialize};
}

/// `"#fff"`, `"#1b4a34"` or `"#1b4a34cc"`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(u32);

impl From<&str> for Color {
    fn from(text: &str) -> Self {
        let hex = text.trim_start_matches('#');
        let value = u32::from_str_radix(hex, 16);
        match (value, hex.len()) {
            (Ok(value), 8) => Self(value),
            (Ok(value), 6) => Self(value << 8 | 0xff),
            (Ok(value), 3) => {
                let wide = |shift: u32| (value >> shift & 0xf) * 0x11;
                Self(wide(8) << 24 | wide(4) << 16 | wide(0) << 8 | 0xff)
            }
            _ => panic!("\"{text}\" isn't a colour like \"#1b4a34\""),
        }
    }
}

impl Color {
    pub fn alpha(self, alpha: f32) -> Self {
        Self(self.0 & 0xffff_ff00 | (alpha.clamp(0., 1.) * 255.).round() as u32)
    }

    fn channels(self) -> [f32; 4] {
        self.0.to_be_bytes().map(f32::from)
    }
}

/// `part` of the way from one colour to another.
pub fn mix(from: impl Into<Color>, to: impl Into<Color>, part: f32) -> Color {
    let (from, to) = (from.into().channels(), to.into().channels());
    let part = part.clamp(0., 1.);
    let mixed: [u8; 4] =
        std::array::from_fn(|index| (from[index] + (to[index] - from[index]) * part).round() as u8);
    Color(u32::from_be_bytes(mixed))
}

/// A colour or a [`gradient`].
#[derive(Clone)]
pub struct Paint(wire::Paint);

impl<C: Into<Color>> From<C> for Paint {
    fn from(color: C) -> Self {
        Self(wire::Paint::Solid(color.into().0))
    }
}

fn spread(spread: wire::Spread, turn: f32, stops: Vec<wire::Stop>) -> Paint {
    Paint(wire::Paint::Gradient(wire::Gradient {
        spread,
        turn,
        stops,
    }))
}

fn two(from: impl Into<Color>, to: impl Into<Color>) -> Vec<wire::Stop> {
    vec![
        wire::Stop {
            at: 0.,
            color: from.into().0,
        },
        wire::Stop {
            at: 1.,
            color: to.into().0,
        },
    ]
}

/// From the top to the bottom. See [`Paint::turned`] for other directions and
/// [`Paint::stop`] for more colours.
pub fn gradient(top: impl Into<Color>, bottom: impl Into<Color>) -> Paint {
    spread(wire::Spread::Linear, 0.5, two(top, bottom))
}

/// From the centre outwards.
pub fn radial(center: impl Into<Color>, edge: impl Into<Color>) -> Paint {
    spread(wire::Spread::Radial, 0., two(center, edge))
}

/// Around the centre, clockwise from the top.
pub fn conic(from: impl Into<Color>, to: impl Into<Color>) -> Paint {
    spread(wire::Spread::Conic, 0., two(from, to))
}

impl Paint {
    /// Turns a gradient: 0.25 runs from left to right.
    pub fn turned(mut self, turn: f32) -> Self {
        if let wire::Paint::Gradient(gradient) = &mut self.0 {
            gradient.turn = turn;
        }
        self
    }

    /// Adds a colour on the way, `at` between 0 and 1.
    pub fn stop(mut self, at: f32, color: impl Into<Color>) -> Self {
        if let wire::Paint::Gradient(gradient) = &mut self.0 {
            gradient.stops.push(wire::Stop {
                at,
                color: color.into().0,
            });
            gradient.stops.sort_by(|a, b| a.at.total_cmp(&b.at));
        }
        self
    }
}

/// The space there is to draw in.
#[derive(Clone, Debug)]
pub struct Place {
    pub width: f32,
    pub height: f32,
    /// In grid cells, to tell small from large.
    pub columns: u8,
    pub rows: u8,
    /// Whether the wallpaper behind it is dark.
    pub dark: bool,
    /// The wallpaper's own colours, most common first.
    pub colors: Vec<Color>,
}

/// One thing in a [`Scene`]. It has an origin, put somewhere with
/// [`at`](Layer::at), around which it turns and scales.
#[derive(Clone)]
pub struct Layer {
    wire: wire::Layer,
    children: Vec<Layer>,
}

const CALM: wire::Motion = wire::Motion {
    stiffness: 170.,
    damping: 26.,
    delay: 0,
};

fn layer(content: wire::Content) -> Layer {
    Layer {
        wire: wire::Layer {
            name: String::new(),
            parent: None,
            content,
            fill: None,
            outline: None,
            shadows: Vec::new(),
            clip: None,
            pose: wire::Pose {
                at: wire::Point { x: 0., y: 0. },
                turn: 0.,
                scale: 1.,
                opacity: 1.,
            },
            enter: None,
            hover: None,
            held: None,
            motion: None,
            cycle: None,
            press: None,
            label: String::new(),
        },
        children: Vec::new(),
    }
}

fn round(radius: f32) -> wire::Corners {
    wire::Corners {
        top_left: radius,
        top_right: radius,
        bottom_right: radius,
        bottom_left: radius,
    }
}

fn block(width: f32, height: f32) -> wire::Block {
    wire::Block {
        left: 0.,
        top: 0.,
        width,
        height,
        radius: round(0.),
    }
}

/// Layers that move, turn, fade and react to the pointer as one.
pub fn group(layers: impl IntoIterator<Item = Layer>) -> Layer {
    let mut group = layer(wire::Content::Group);
    group.children = layers.into_iter().collect();
    group
}

/// The origin is the top left corner; see [`Layer::centered`].
pub fn rect(width: f32, height: f32) -> Layer {
    layer(wire::Content::Block(block(width, height)))
}

/// The origin is the centre.
pub fn circle(radius: f32) -> Layer {
    rect(radius * 2., radius * 2.).centered().radius(radius)
}

/// A line around the origin from one part of a turn to another, clockwise from
/// the top. Give it a [`stroke`](Layer::stroke).
pub fn arc(radius: f32, from: f32, to: f32) -> Layer {
    let point = |turn: f32| {
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        (sin * radius, -cos * radius)
    };
    let pieces = ((to - from).abs() * 8.).ceil().clamp(1., 64.);
    let step = (to - from) / pieces;
    // The usual constant for an arc as a Bézier curve.
    let reach = 4. / 3. * (step * std::f32::consts::TAU / 4.).tan();
    path(|mut p| {
        let (x, y) = point(from);
        p = p.start(x, y);
        for index in 0..pieces as usize {
            let (a, b) = (from + step * index as f32, from + step * (index + 1) as f32);
            let ((ax, ay), (bx, by)) = (point(a), point(b));
            p = p.curve(
                (ax - ay * reach, ay + ax * reach),
                (bx + by * reach, by - bx * reach),
                (bx, by),
            );
        }
        p
    })
}

/// A circle that is drawn as far as `level`, from 0 to 1, and moves there.
pub fn ring(radius: f32, width: f32, level: f32, paint: impl Into<Paint>) -> Layer {
    arc(radius, 0., 1.)
        .stroke(paint, width)
        .cap(Cap::Round)
        .drawn(level)
}

/// A shape with straight sides around the origin, standing on a flat side when
/// it has an even number of them.
pub fn polygon(sides: usize, radius: f32) -> Layer {
    let sides = sides.max(3);
    let half = if sides.is_multiple_of(2) { 0.5 } else { 0. };
    path(|mut p| {
        for side in 0..sides {
            let turn = (side as f32 + half) / sides as f32 * std::f32::consts::TAU;
            let (x, y) = (turn.sin() * radius, -turn.cos() * radius);
            p = if side == 0 {
                p.start(x, y)
            } else {
                p.line(x, y)
            };
        }
        p.close()
    })
}

/// The origin is the left end of the baseline; see [`Layer::anchor`].
pub fn text(content: impl ToString) -> Layer {
    layer(wire::Content::Text(wire::Text {
        content: content.to_string(),
        family: String::new(),
        size: 14.,
        weight: 400.,
        italic: false,
        tracking: 0.,
        leading: 1.25,
        across: Across::Start,
        along: Along::Baseline,
        width: None,
        overflow: wire::Overflow::Cut,
        lines: 1,
    }))
}

fn image_from(source: wire::ImageSource, width: f32, height: f32) -> Layer {
    let block = block(width, height);
    layer(wire::Content::Image(wire::Image {
        source,
        block,
        fit: Fit::Cover,
    }))
}

/// A PNG, JPEG, WebP or SVG in the design's `images` folder.
pub fn image(name: &str, width: f32, height: f32) -> Layer {
    image_from(wire::ImageSource::File(name.into()), width, height)
}

/// A picture from the widget's data, such as an album cover.
pub fn picture(number: u64, width: f32, height: f32) -> Layer {
    image_from(wire::ImageSource::Picture(number), width, height)
}

/// One of the built-in icons. The origin is its centre. Give it a
/// [`fill`](Layer::fill), which can be a gradient, or draw its
/// [`stroke`](Layer::stroke) bit by bit.
///
/// `icon(Icon::CLOUD_RAIN, 48.).style(Weight::Duotone).fill("#fff")`
pub fn icon(icon: Icon, size: f32) -> Layer {
    layer(wire::Content::Icon(wire::Icon {
        name: icon.name().into(),
        size,
        weight: Weight::Regular,
    }))
}

/// A text field: `field(200., 32., "Add a task", Msg::Add)`.
pub fn field<M: serde::Serialize>(
    width: f32,
    height: f32,
    placeholder: &str,
    submit: impl FnOnce(String) -> M,
) -> Layer {
    layer(wire::Content::Field(wire::Field {
        block: block(width, height),
        placeholder: placeholder.into(),
        family: String::new(),
        size: 14.,
        color: 0xff,
        // The runtime replaces U+0001 with what was typed.
        submit: serde_json::to_vec(&submit("\u{1}".into())).unwrap_or_default(),
    }))
}

/// Any shape: `path(|p| p.start(0., 0.).line(10., 0.).line(5., 8.).close())`.
pub fn path(draw: impl FnOnce(Outline) -> Outline) -> Layer {
    layer(wire::Content::Path(draw(Outline(Vec::new())).0))
}

pub struct Outline(Vec<wire::Step>);

impl Outline {
    fn step(mut self, step: wire::Step) -> Self {
        self.0.push(step);
        self
    }

    pub fn start(self, x: f32, y: f32) -> Self {
        self.step(wire::Step::MoveTo(wire::Point { x, y }))
    }

    pub fn line(self, x: f32, y: f32) -> Self {
        self.step(wire::Step::LineTo(wire::Point { x, y }))
    }

    /// A curve that leaves towards `a` and arrives from `b`.
    pub fn curve(self, a: (f32, f32), b: (f32, f32), to: (f32, f32)) -> Self {
        let point = |(x, y)| wire::Point { x, y };
        self.step(wire::Step::CurveTo((point(a), point(b), point(to))))
    }

    /// A smooth line through all of these points.
    pub fn through(mut self, points: &[(f32, f32)]) -> Self {
        let at = |index: isize| points[index.clamp(0, points.len() as isize - 1) as usize];
        for index in 0..points.len() as isize {
            if index == 0 {
                let (x, y) = at(0);
                self = if self.0.is_empty() {
                    self.start(x, y)
                } else {
                    self.line(x, y)
                };
                continue;
            }
            let (before, from, to, after) =
                (at(index - 2), at(index - 1), at(index), at(index + 1));
            self = self.curve(
                (
                    from.0 + (to.0 - before.0) / 6.,
                    from.1 + (to.1 - before.1) / 6.,
                ),
                (
                    to.0 - (after.0 - from.0) / 6.,
                    to.1 - (after.1 - from.1) / 6.,
                ),
                to,
            );
        }
        self
    }

    pub fn close(self) -> Self {
        self.step(wire::Step::Close)
    }
}

impl Layer {
    fn block(mut self, change: impl FnOnce(&mut wire::Block)) -> Self {
        match &mut self.wire.content {
            wire::Content::Block(block) => change(block),
            wire::Content::Image(image) => change(&mut image.block),
            wire::Content::Field(field) => change(&mut field.block),
            _ => {}
        }
        self
    }

    fn text(mut self, change: impl FnOnce(&mut wire::Text)) -> Self {
        if let wire::Content::Text(text) = &mut self.wire.content {
            change(text);
        }
        self
    }

    /// Draws what comes after this many bytes faintly, such as words that
    /// haven't been sung yet.
    pub fn faint_from(self, at: usize) -> Self {
        self.text(|text| {
            let at = text.content.floor_char_boundary(at);
            text.content.insert(at, '\u{1}');
        })
    }

    /// Lights up the letters between these two positions one after another in
    /// this many milliseconds. What comes after them is faint.
    pub fn light_up(self, from: usize, to: usize, milliseconds: u32) -> Self {
        self.text(|text| {
            let (from, to) = (
                text.content.floor_char_boundary(from),
                text.content.floor_char_boundary(to),
            );
            if from < to {
                text.content.insert(to, '\u{2}');
                text.content
                    .insert_str(from, &format!("\u{1}{milliseconds}\u{2}"));
            } else {
                text.content.insert(from, '\u{1}');
            }
        })
    }

    fn line(mut self, change: impl FnOnce(&mut wire::Stroke)) -> Self {
        if let Some(stroke) = &mut self.wire.outline {
            change(stroke);
        }
        self
    }

    /// Lets the layer move here from where a layer of the same name was.
    pub fn name(mut self, name: impl ToString) -> Self {
        self.wire.name = name.to_string();
        self
    }

    /// What a screen reader says for this layer.
    pub fn label(mut self, label: impl ToString) -> Self {
        self.wire.label = label.to_string();
        self
    }

    /// The poses it goes to, such as with [`hover`](Self::hover), move along.
    pub fn at(self, x: f32, y: f32) -> Self {
        let now = self.wire.pose.at;
        self.by(x - now.x, y - now.y)
    }

    /// Moves it from where it is.
    pub fn by(mut self, x: f32, y: f32) -> Self {
        let layer = &mut self.wire;
        let others = [&mut layer.enter, &mut layer.hover, &mut layer.held];
        let others = others.into_iter().flatten();
        let cycle = layer.cycle.as_mut().map(|cycle| &mut cycle.to);
        for pose in others.chain(cycle).chain([&mut layer.pose]) {
            pose.at.x += x;
            pose.at.y += y;
        }
        self
    }

    /// In whole turns, clockwise. It moves there the short way round.
    pub fn turn(mut self, turn: f32) -> Self {
        self.wire.pose.turn = turn;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.wire.pose.scale = scale;
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.wire.pose.opacity = opacity;
        self
    }

    /// Rounds the corners of the [`clip`](Self::clip). They only cut blocks and
    /// pictures, not text or paths.
    pub fn clip_radius(mut self, radius: f32) -> Self {
        if let Some(clip) = &mut self.wire.clip {
            clip.radius = round(radius);
        }
        self
    }

    /// Shows only what is inside this rectangle, which doesn't turn. A group
    /// scrolls if something to press is below it.
    pub fn clip(mut self, left: f32, top: f32, width: f32, height: f32) -> Self {
        self.wire.clip = Some(wire::Block {
            left,
            top,
            width,
            height,
            radius: round(0.),
        });
        self
    }

    pub fn fill(mut self, paint: impl Into<Paint>) -> Self {
        let paint = paint.into().0;
        if let (wire::Content::Field(field), wire::Paint::Solid(color)) =
            (&mut self.wire.content, &paint)
        {
            field.color = *color;
        }
        self.wire.fill = Some(paint);
        self
    }

    pub fn stroke(mut self, paint: impl Into<Paint>, width: f32) -> Self {
        self.wire.outline = Some(wire::Stroke {
            paint: paint.into().0,
            width,
            cap: Cap::Butt,
            dashes: Vec::new(),
            drawn: 1.,
        });
        self
    }

    pub fn cap(self, cap: Cap) -> Self {
        self.line(|stroke| stroke.cap = cap)
    }

    pub fn dashes(self, dashes: &[f32]) -> Self {
        self.line(|stroke| stroke.dashes = dashes.into())
    }

    /// Draws only this part of the stroke, from 0 to 1, and moves there.
    pub fn drawn(self, part: f32) -> Self {
        self.line(|stroke| stroke.drawn = part)
    }

    /// Can be used more than once.
    pub fn shadow(mut self, color: impl Into<Color>, blur: f32, down: f32) -> Self {
        let color = color.into().0;
        self.wire.shadows.push(wire::Shadow {
            color,
            blur,
            spread: 0.,
            across: 0.,
            down,
        });
        self
    }

    /// Light all around, for things that shine.
    pub fn glow(mut self, color: impl Into<Color>, blur: f32, spread: f32) -> Self {
        let color = color.into().0;
        self.wire.shadows.push(wire::Shadow {
            color,
            blur,
            spread,
            across: 0.,
            down: 0.,
        });
        self
    }

    pub fn radius(self, radius: f32) -> Self {
        self.block(|block| block.radius = round(radius))
    }

    /// Clockwise from the top left.
    pub fn corners(self, [top_left, top_right, bottom_right, bottom_left]: [f32; 4]) -> Self {
        self.block(|block| {
            block.radius = wire::Corners {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            };
        })
    }

    /// Puts the origin in the middle of a rectangle, picture or field.
    pub fn centered(self) -> Self {
        self.block(|block| {
            block.left = -block.width / 2.;
            block.top = -block.height / 2.;
        })
    }

    /// Moves a rectangle, picture or field away from its origin.
    pub fn offset(self, x: f32, y: f32) -> Self {
        self.block(|block| {
            block.left += x;
            block.top += y;
        })
    }

    pub fn fit(mut self, fit: Fit) -> Self {
        if let wire::Content::Image(image) = &mut self.wire.content {
            image.fit = fit;
        }
        self
    }

    /// How thick the lines of an icon are, or whether it is filled.
    pub fn style(mut self, weight: Weight) -> Self {
        if let wire::Content::Icon(icon) = &mut self.wire.content {
            icon.weight = weight;
        }
        self
    }

    pub fn font(mut self, family: &str) -> Self {
        if let wire::Content::Field(field) = &mut self.wire.content {
            field.family = family.into();
        }
        self.text(|text| text.family = family.into())
    }

    pub fn size(mut self, size: f32) -> Self {
        if let wire::Content::Field(field) = &mut self.wire.content {
            field.size = size;
        }
        if let wire::Content::Icon(icon) = &mut self.wire.content {
            icon.size = size;
        }
        self.text(|text| text.size = size)
    }

    pub fn weight(self, weight: f32) -> Self {
        self.text(|text| text.weight = weight)
    }

    pub fn italic(self) -> Self {
        self.text(|text| text.italic = true)
    }

    /// Extra space between letters, in pixels.
    pub fn tracking(self, tracking: f32) -> Self {
        self.text(|text| text.tracking = tracking)
    }

    /// The height of a line as a multiple of the size.
    pub fn leading(self, leading: f32) -> Self {
        self.text(|text| text.leading = leading)
    }

    /// Which part of the text sits at the origin.
    pub fn anchor(self, across: Across, along: Along) -> Self {
        self.text(|text| {
            text.across = across;
            text.along = along;
        })
    }

    fn overflow(self, width: f32, overflow: wire::Overflow, lines: u32) -> Self {
        self.text(|text| {
            text.width = Some(width);
            text.overflow = overflow;
            text.lines = lines;
        })
    }

    /// Cuts the text off with an ellipsis at this width.
    pub fn cut(self, width: f32) -> Self {
        self.overflow(width, wire::Overflow::Cut, 1)
    }

    /// Continues in new lines at this width; 0 `lines` is no limit.
    pub fn wrap(self, width: f32, lines: u32) -> Self {
        self.overflow(width, wire::Overflow::Wrap, lines)
    }

    /// Makes the text smaller until it fits this width.
    pub fn shrink(self, width: f32) -> Self {
        self.overflow(width, wire::Overflow::Shrink, 1)
    }

    fn pose(&self, change: impl FnOnce(Self) -> Self) -> Option<wire::Pose> {
        let mut plain = self.clone();
        plain.children.clear();
        Some(change(plain).wire.pose)
    }

    /// How it moves: `stiffness` pulls, `damping` calms. 170 and 26 are calm,
    /// 600 and 18 swing past the end.
    pub fn spring(mut self, stiffness: f32, damping: f32) -> Self {
        let delay = self.wire.motion.map_or(0, |motion| motion.delay);
        self.wire.motion = Some(wire::Motion {
            stiffness,
            damping,
            delay,
        });
        self
    }

    /// Appears from another pose: `.enter(|from| from.opacity(0.).scale(0.9))`.
    /// Like the other poses, it starts from the pose the layer has so far.
    pub fn enter(mut self, from: impl FnOnce(Self) -> Self) -> Self {
        self.wire.enter = self.pose(from);
        self
    }

    /// Waits before appearing.
    pub fn delay(mut self, milliseconds: u32) -> Self {
        self.wire.motion.get_or_insert(CALM).delay = milliseconds;
        self
    }

    /// Goes to another pose while the pointer is on it.
    pub fn hover(mut self, to: impl FnOnce(Self) -> Self) -> Self {
        self.wire.hover = self.pose(to);
        self
    }

    /// Goes to another pose while it is held down.
    pub fn held(mut self, to: impl FnOnce(Self) -> Self) -> Self {
        self.wire.held = self.pose(to);
        self
    }

    fn cycle(mut self, seconds: f32, back: bool, to: impl FnOnce(Self) -> Self) -> Self {
        self.wire.cycle = self.pose(to).map(|to| wire::Cycle {
            to,
            seconds,
            back,
            smooth: back,
            phase: 0.,
        });
        self
    }

    /// Goes to another pose at an even speed and starts over, again and again:
    /// `.repeat(2., |to| to.turn(1.))`. Keeps the graphics card busy, so use it
    /// for what is worth looking at.
    pub fn repeat(self, seconds: f32, to: impl FnOnce(Self) -> Self) -> Self {
        self.cycle(seconds, false, to)
    }

    /// Goes to another pose and gently comes back, again and again.
    pub fn sway(self, seconds: f32, to: impl FnOnce(Self) -> Self) -> Self {
        self.cycle(seconds, true, to)
    }

    /// Where in a [`repeat`](Self::repeat) or [`sway`](Self::sway) to start,
    /// so that many layers don't move in step.
    pub fn phase(mut self, phase: f32) -> Self {
        if let Some(cycle) = &mut self.wire.cycle {
            let steps = (cycle.phase / 1000.).floor();
            cycle.phase = steps * 1000. + phase.rem_euclid(1.);
        }
        self
    }

    /// Makes a [`repeat`](Self::repeat) or [`sway`](Self::sway) jump this many
    /// times instead of moving evenly, as in old games. It is drawn only when it
    /// jumps, which saves a lot of work.
    pub fn steps(mut self, steps: u32) -> Self {
        if let Some(cycle) = &mut self.wire.cycle {
            cycle.phase = steps.min(1000) as f32 * 1000. + cycle.phase % 1000.;
        }
        self
    }

    /// Sends a message to the widget. It has to look like one of the widget's
    /// own, so declare those you use: `enum Msg { Toggle }`.
    pub fn press(mut self, message: impl serde::Serialize) -> Self {
        self.wire.press = serde_json::to_vec(&message).ok();
        self
    }

    fn flatten(self, parent: Option<u32>, layers: &mut Vec<wire::Layer>) {
        let number = layers.len() as u32;
        layers.push(wire::Layer {
            parent,
            ..self.wire
        });
        for child in self.children {
            child.flatten(Some(number), layers);
        }
    }
}

/// Layers from back to front.
#[derive(Default)]
pub struct Scene {
    layers: Vec<Layer>,
    blur: Option<f32>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, layer: Layer) -> Self {
        self.layers.push(layer);
        self
    }

    pub fn extend(mut self, layers: impl IntoIterator<Item = Layer>) -> Self {
        self.layers.extend(layers);
        self
    }

    pub fn add_if(self, wanted: bool, layer: impl FnOnce() -> Layer) -> Self {
        if wanted { self.add(layer()) } else { self }
    }

    /// Blurs the desktop behind the whole widget, with corners this round.
    pub fn blur(mut self, radius: f32) -> Self {
        self.blur = Some(radius);
        self
    }
}

#[doc(hidden)]
pub fn run<D: serde::de::DeserializeOwned>(
    draw: fn(D, &Place) -> Scene,
    facts: &[u8],
    place: bindings::Place,
) -> Result<bindings::Scene, String> {
    let facts = serde_json::from_slice(facts)
        .map_err(|error| format!("the widget's data isn't what this design expects: {error}"))?;
    let place = Place {
        width: place.width,
        height: place.height,
        columns: place.columns,
        rows: place.rows,
        dark: place.dark,
        colors: place.colors.into_iter().map(Color).collect(),
    };
    let scene = draw(facts, &place);
    let mut layers = Vec::new();
    for layer in scene.layers {
        layer.flatten(None, &mut layers);
    }
    Ok(bindings::Scene {
        layers,
        blur: scene.blur,
    })
}

/// Turns a drawing function into the component Trilith loads.
#[macro_export]
macro_rules! design {
    ($draw:path) => {
        const _: () = {
            struct Component;

            impl $crate::bindings::Guest for Component {
                fn draw(
                    facts: Vec<u8>,
                    place: $crate::bindings::Place,
                ) -> Result<$crate::bindings::Scene, String> {
                    $crate::run($draw, &facts, place)
                }
            }

    $crate::bindings::export_design!(Component with_types_in $crate::bindings);
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_poses_move_along() {
        let layer = circle(5.).hover(|to| to.by(3., 0.)).at(40., 20.);
        let hover = layer.wire.hover.unwrap().at;
        assert_eq!((hover.x, hover.y), (43., 20.));
    }
}
