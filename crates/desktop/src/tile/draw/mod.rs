mod charts;
mod items;
mod shapes;
mod text;
mod turn;

use crate::tile::{
    glow::{Glow, count},
    style::{Gauge, Style, Surroundings, Type},
};
use crate::{tile::icons::Icons, ui::assets};
use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, BoxShadow, ElementId, FontWeight, HighlightStyle,
    Hsla, Image, ImageFormat, PathBuilder, Pixels, Point, SharedString, SpringAnimation,
    StyledText, Svg, TextRun, Window, canvas, div, font, img, linear_color_stop, linear_gradient,
    point, prelude::*, px, relative, svg,
};
use shapes::*;
use std::{rc::Rc, sync::Arc};
use trilith_icons::Weight;
use trilith_runtime::view::{
    Align, Amount, Button, Chart, ChartKind, Drawing, Form, Item, Items, Mark, Message, Month,
    Paint, Part, Role, Sky, Tab, Text, Tone,
};
use trilith_runtime::{Node, Tree};
use turn::Passing;
pub use turn::Turn;

pub type Press = Rc<dyn Fn(Message, &mut Window, &mut App)>;

pub struct Draw<'a> {
    pub style: &'a Style,
    pub around: Surroundings,
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    pub press: Press,
    pub picture: &'a dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
    pub icons: &'a Icons,
    pub glow: &'a Glow,
    pub field: Option<AnyElement>,
    pub next: usize,
    pub speed: f32,
    pub grows: bool,
    pub moves: bool,
    pub beside: f32,
    pub turn: Option<Turn<'a>>,
    pub passing: Option<Passing>,
}

const ON_ACCENT_MIN: f32 = 0.6;

fn icon(name: &str, weight: Weight, size: f32, color: Hsla) -> Svg {
    svg()
        .path(assets::icon(name, weight))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

fn is_light(color: Hsla) -> bool {
    let color = color.to_rgb();
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b > ON_ACCENT_MIN
}

/// The part of a bar that is full. GPUI gives a shape that is too short for its
/// corners smaller ones, which don't fit the bar, so this cuts off a longer one.
fn filling(radius: f32, fill: Hsla) -> gpui::Div {
    let shape = div()
        .absolute()
        .left_0()
        .bottom_0()
        .size_full()
        .min_w(px(2. * radius))
        .min_h(px(2. * radius))
        .rounded(px(radius))
        .bg(fill);
    div()
        .absolute()
        .left_0()
        .bottom_0()
        .overflow_hidden()
        .child(shape)
}

impl Draw<'_> {
    fn icon(&self, name: &str, size: f32, color: Hsla) -> Svg {
        match self.icons.get(name) {
            Some(file) => svg()
                .data(&file)
                .size(px(size))
                .flex_none()
                .text_color(color),
            None => icon(name, self.style.icons, size, color),
        }
    }

    fn px(&self, length: f32) -> Pixels {
        px(length * self.scale)
    }

    fn ink(&self) -> Hsla {
        self.style.colors.ink.on(&self.around)
    }

    fn quiet(&self) -> Hsla {
        self.style.colors.quiet.on(&self.around)
    }

    fn accent(&self) -> Hsla {
        self.style.colors.accent.on(&self.around)
    }

    /// Behind buttons and text fields. Some styles have a solid track, on which
    /// they couldn't be read.
    fn well(&self) -> Hsla {
        let track = self.track();
        if track.a < 1. {
            track
        } else {
            self.ink().alpha(0.16)
        }
    }

    fn track(&self) -> Hsla {
        self.style.colors.track.on(&self.around)
    }

    fn on_accent(&self) -> Hsla {
        if is_light(self.accent()) {
            gpui::black()
        } else {
            gpui::white()
        }
    }

    fn fill(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Plain => self.style.colors.fill.on(&self.around),
            Tone::Active => self.accent(),
            Tone::Warning => self.style.colors.warning.on(&self.around),
        }
    }

    /// Ids are the order of the parts. GPUI keeps animations by id, so they
    /// carry on while the view has the same structure.
    fn id(&mut self, name: &'static str) -> ElementId {
        self.next += 1;
        (name, self.next).into()
    }

    fn pressable(&mut self, element: gpui::Div, message: Option<Message>) -> AnyElement {
        let Some(message) = message else {
            return element.into_any_element();
        };
        let press = self.press.clone();
        element
            .id(self.id("press"))
            .cursor_pointer()
            .hover(|style| style.opacity(0.88))
            .active(|style| style.opacity(0.7))
            .on_click(move |_, window, cx| press(message, window, cx))
            .into_any_element()
    }

    fn animate(
        &mut self,
        value: f32,
        element: gpui::Div,
        apply: impl FnOnce(gpui::Div, f32) -> gpui::Div + 'static,
    ) -> AnyElement {
        self.moves = true;
        let mut spring = SpringAnimation::new(self.style.motion.spring(self.speed)).to(value);
        if self.grows {
            spring = spring.from(0.);
        }
        element
            .with_spring(self.id("level"), spring, move |element, value| {
                apply(element, value.clamp(0., 1.))
            })
            .into_any_element()
    }

    pub fn tile(&mut self, tree: &Tree, window: &mut Window) -> AnyElement {
        let style = self.style;
        let look = &style.tile;
        let mut tile = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(look.radius))
            .font_family(style.font.clone())
            .text_color(self.ink());
        if let Some(back) = look.back {
            let back = back.on(&self.around);
            let fade = look.fade.map_or(back, |fade| fade.on(&self.around));
            tile = tile.bg(linear_gradient(
                170.,
                linear_color_stop(back, 0.),
                linear_color_stop(fade, 1.),
            ));
        }
        let shade = |down: f32, blur: f32, color: Hsla| {
            BoxShadow::new(px(0.), self.px(down), color).blur_radius(self.px(blur))
        };
        if let Some(shadow) = look.shadow.filter(|_| !look.blur) {
            let shadow = shadow.on(&self.around);
            // Together they stay within `desk::ROOM`.
            tile = tile.shadow(vec![
                shade(3., 5., shadow),
                shade(1., 2., shadow.opacity(0.5)),
            ]);
        }
        let shine = look.shine.map(|shine| {
            let shine = shine.on(&self.around);
            div()
                .absolute()
                .inset_0()
                .rounded(px(look.radius))
                .shadow(vec![
                    shade(1., 1., shine).inset(),
                    shade(8., 22., shine.opacity(0.35)).inset(),
                ])
        });
        let mut below = None;
        if let Some(level) = tree.tile.level {
            let fill = self.fill(tree.tile.tone);
            match look.gauge {
                Gauge::Fill | Gauge::Column => {
                    // As tall as the tile, so it fits the corners at any level.
                    let whole = div()
                        .absolute()
                        .bottom_0()
                        .w_full()
                        .h(px(self.height))
                        .rounded(px(look.radius))
                        .bg(fill);
                    let bar = div()
                        .absolute()
                        .bottom_0()
                        .w_full()
                        .overflow_hidden()
                        .child(whole);
                    tile =
                        tile.child(self.animate(level, bar, |bar, level| bar.h(relative(level))));
                }
                Gauge::Pie => {
                    let size = (self.height * 0.58).min(self.width * 0.42);
                    let pie = div()
                        .absolute()
                        .right(px(look.padding))
                        .bottom(px(look.padding))
                        .size(px(size));
                    let track = self.track();
                    if self.width > self.height * 1.5 {
                        tile = tile.child(self.animate(level, pie, move |pie, level| {
                            pie.child(disc(level, fill, track))
                        }));
                    } else {
                        below = Some(self.bar(level, fill));
                    }
                }
                Gauge::Line => below = Some(self.bar(level, fill)),
                Gauge::Pixels => below = Some(self.pixels(level, self.width - look.padding * 2.)),
                Gauge::Cells => {
                    below = Some(self.cells(level, self.width - look.padding * 2., fill));
                }
            }
        }
        let content = self.node(&tree.root, self.turn.map(|turn| turn.before), window);
        let mut inside = div()
            .relative()
            .size_full()
            .p(px(look.padding))
            .flex()
            .flex_col()
            .gap(px(look.gap))
            .child(content);
        if let Some(below) = below {
            inside = inside.child(below);
        }
        tile = tile.child(inside).children(shine);
        if let Some(border) = look.border {
            tile = tile.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(look.radius))
                    .border_1()
                    .border_color(border.on(&self.around)),
            );
        }
        self.pressable(div().size_full().child(tile), tree.tile.press)
    }

    /// `before` is what was in its place until the last press.
    fn node(&mut self, node: &Node, before: Option<&Node>, window: &mut Window) -> AnyElement {
        if let (Some(before), Some(turn)) = (before, self.turn)
            && !turn::alike(before, node)
        {
            return self.swap(before, node, turn, window);
        }
        let content = self.part(node, before, window);
        let mut outer = div().flex().flex_col().min_w_0();
        if node.grow {
            outer = outer.flex_1().min_h_0();
        } else if matches!(node.part, Part::Image(_)) {
            outer = outer.h_full().flex_none().aspect_square();
        }
        if let Some(passing) = self.passing
            && node.children.is_empty()
            && !matches!(node.part, Part::Field(_))
        {
            outer = outer.opacity(passing.opacity);
        }
        self.pressable(outer.child(content), node.press)
    }

    fn part(&mut self, node: &Node, before: Option<&Node>, window: &mut Window) -> AnyElement {
        let gap = |tight| {
            px(if tight {
                self.style.tile.tight
            } else {
                self.style.tile.gap
            })
        };
        match &node.part {
            Part::Row(group) => {
                let mut row = div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .gap(gap(group.tight));
                row = match group.align {
                    Align::Start => row.items_stretch(),
                    Align::Center => row.items_center(),
                    Align::End => row.items_baseline(),
                };
                if group.spread {
                    row = row.justify_between();
                }
                let beside = self.beside;
                self.beside = self.widths_beside_hero(node, gap(group.tight).into(), window);
                let children = self.children(node, before, window);
                self.beside = beside;
                row.children(children).into_any_element()
            }
            Part::Column(group) => {
                let mut column = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .gap(gap(group.tight));
                column = match group.align {
                    Align::Start => column.items_stretch(),
                    Align::Center => column.items_center(),
                    Align::End => column.items_end(),
                };
                if group.spread {
                    column = column.justify_between();
                }
                column
                    .children(self.children(node, before, window))
                    .into_any_element()
            }
            Part::Stack(_) => {
                let mut stack = div().relative().flex_1().w_full();
                for (index, child) in self.children(node, before, window).into_iter().enumerate() {
                    stack = if index == 0 {
                        stack.child(child)
                    } else {
                        stack.child(div().absolute().inset_0().flex().flex_col().child(child))
                    };
                }
                stack.into_any_element()
            }
            Part::Grid(grid) => div()
                .grid()
                .grid_cols(grid.columns.into())
                .gap(gap(false))
                .w_full()
                .children(self.children(node, before, window))
                .into_any_element(),
            Part::Spacer => div().into_any_element(),
            Part::Text(text) => self.text(text, window),
            Part::Icon(symbol) => {
                let color = match symbol.tone {
                    Tone::Plain => self.ink(),
                    tone => self.fill(tone),
                };
                let text = self.style.text(symbol.role);
                let room = self.height - 2. * self.style.tile.padding;
                let size = (text.size * 1.25).min(room.max(1.));
                self.icon(&symbol.icon, size, color).into_any_element()
            }
            Part::Image(image) => self.image(image.picture),
            Part::Button(button) => self.button(button),
            Part::Field(_) => self.text_field(),
            Part::Level(amount) => {
                let fill = self.fill(amount.tone);
                let width = (self.width - self.style.tile.padding * 2.).min(276. * self.scale);
                let level = match self.style.item.level {
                    Gauge::Pixels => self.pixels(amount.value, width),
                    Gauge::Cells => self.cells(amount.value, width, fill),
                    _ => self.bar(amount.value, fill),
                };
                self.captioned(level, amount)
            }
            Part::Ring(amount) => {
                let (fill, track) = (self.fill(amount.tone), self.track());
                let scale = self.scale;
                let ring = div().size(self.px(64.)).flex_none();
                let ring = self.animate(amount.value, ring, move |ring, level| {
                    ring.child(arc(level, scale, fill, track))
                });
                self.captioned(ring, amount)
            }
            Part::Chart(chart) => self.chart(chart),
            Part::Items(items) => self.items(items, window),
            Part::Tabs(tabs) => self.tabs(tabs, window),
            Part::Month(month) => self.month(month),
            Part::Heat(weeks) => self.heat(weeks),
            Part::Sky((sky, night)) => {
                let ink = self.ink();
                div()
                    .size(self.px(56.))
                    .child(weather(*sky, *night, ink))
                    .into_any_element()
            }
            Part::Drawing(drawing) => self.drawing(drawing),
        }
    }

    fn children(
        &mut self,
        node: &Node,
        before: Option<&Node>,
        window: &mut Window,
    ) -> Vec<AnyElement> {
        let children = node.children.iter().enumerate();
        children
            .map(|(index, child)| {
                let before = before.and_then(|before| before.children.get(index));
                self.node(child, before, window)
            })
            .collect()
    }

    fn captioned(&self, part: AnyElement, amount: &Amount) -> AnyElement {
        if amount.caption.is_empty() {
            return part;
        }
        div()
            .flex()
            .flex_col()
            .gap(self.px(4.))
            .child(part)
            .child(
                self.typed(div(), self.style.text(Role::Quiet))
                    .child(amount.caption.clone()),
            )
            .into_any_element()
    }

    fn image(&self, picture: Option<u64>) -> AnyElement {
        let radius = px((self.style.tile.radius - 8. * self.scale).max(0.));
        let bytes = picture.and_then(self.picture);
        let frame = div()
            .relative()
            .size_full()
            .min_h_0()
            .rounded(radius)
            .bg(self.track());
        let Some(bytes) = bytes else {
            return frame.into_any_element();
        };
        let format = match bytes.get(..4) {
            Some([0x89, b'P', ..]) => ImageFormat::Png,
            Some([b'R', b'I', b'F', b'F']) => ImageFormat::Webp,
            _ => ImageFormat::Jpeg,
        };
        frame
            .child(
                // Out of the flow, where its own size would stretch the row.
                img(Arc::new(Image::from_bytes(format, bytes.to_vec())))
                    .absolute()
                    .size_full()
                    .rounded(radius)
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .into_any_element()
    }

    fn button(&mut self, button: &Button) -> AnyElement {
        let (back, color) = if button.active {
            (self.accent(), self.on_accent())
        } else {
            (self.well(), self.ink())
        };
        let mut element = div()
            .min_w(self.px(36.))
            .h(self.px(36.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(self.style.item.radius))
            .bg(back)
            .text_color(color);
        element = match &button.icon {
            Some(name) => {
                let size = 18. * self.scale;
                element.child(self.icon(name, size, color))
            }
            None => element.px(self.px(12.)).child(button.label.clone()),
        };
        self.pressable(element, Some(button.press))
    }
}
