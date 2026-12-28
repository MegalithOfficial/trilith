//! Turns a widget's tree of parts into elements, the way a style says.

mod charts;
mod items;
mod shapes;
mod text;

use crate::tile::style::{Gauge, Style, Surroundings, Type};
use crate::{tile::icons::Icons, ui::assets};
use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, ElementId, FontWeight, Hsla, Image, ImageFormat,
    PathBuilder, Pixels, Point, SharedString, SpringAnimation, Svg, TextRun, Window, canvas, div,
    font, img, point, prelude::*, px, relative, svg,
};
use shapes::*;
use std::{rc::Rc, sync::Arc};
use trilith_icons::Weight;
use trilith_runtime::view::{
    Align, Amount, Button, Chart, ChartKind, Drawing, Form, Item, Items, Mark, Message, Month,
    Paint, Part, Role, Sky, Tab, Text, Tone,
};
use trilith_runtime::{Node, Tree};

pub type Press = Rc<dyn Fn(Message, &mut Window, &mut App)>;

pub struct Draw<'a> {
    /// Already as large as `scale` says.
    pub style: &'a Style,
    pub around: Surroundings,
    /// Below 1 for a smaller picture of the tile.
    pub scale: f32,
    /// The size of the tile on screen.
    pub width: f32,
    pub height: f32,
    pub press: Press,
    pub picture: &'a dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
    /// Those the widget brings along.
    pub icons: &'a Icons,
    /// The text field, when there is one: it lives longer than a view.
    pub field: Option<AnyElement>,
    pub next: usize,
    /// Below 1 is slow motion.
    pub speed: f32,
    /// Whether everything that appears grows from nothing.
    pub grows: bool,
    pub moves: bool,
    /// Width that a hero has to leave for what stands beside it.
    pub beside: f32,
}

const ON_ACCENT_MIN: f32 = 0.6;

fn icon(name: &str, weight: Weight, size: f32, color: Hsla) -> Svg {
    svg()
        .path(assets::icon(name, weight))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

/// Whether text on `color` has to be dark.
fn is_light(color: Hsla) -> bool {
    let color = color.to_rgb();
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b > ON_ACCENT_MIN
}

impl Draw<'_> {
    /// A built-in icon as the style wants it, or one of the widget's own.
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

    /// Pixels of a tile at its full size.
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

    /// Ids follow the order of the parts, so a part keeps its animation while
    /// the view keeps its shape.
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

    /// Moves smoothly to `value`. A change midway keeps its speed.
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
            tile = tile.bg(back.on(&self.around));
        }
        let mut below = None;
        if let Some(level) = tree.tile.level {
            let fill = self.fill(tree.tile.tone);
            match look.gauge {
                Gauge::Fill | Gauge::Column => {
                    // GPUI clips to rectangles: the filling needs corners too.
                    let (height, radius) = (self.height, look.radius);
                    let bar = div().absolute().left_0().right_0().bottom_0().bg(fill);
                    tile = tile.child(self.animate(level, bar, move |bar, level| {
                        let filled = level * height;
                        let top = (radius - (height - filled)).max(0.);
                        bar.h(px(filled))
                            .rounded_b(px(radius.min(filled)))
                            .rounded_t(px(top))
                    }));
                }
                Gauge::Pie => {
                    let size = (self.height * 0.58).min(self.width * 0.42);
                    let pie = div()
                        .absolute()
                        .right(px(look.padding))
                        .bottom(px(look.padding))
                        .size(px(size));
                    let track = self.track();
                    // Only where there is room beside the number.
                    if self.width > self.height * 1.5 {
                        tile = tile.child(self.animate(level, pie, move |pie, level| {
                            pie.child(disc(level, fill, track))
                        }));
                    } else {
                        below = Some(self.bar(level, fill));
                    }
                }
                Gauge::Pixels => below = Some(self.pixels(level, self.width - look.padding * 2.)),
            }
        }
        let content = self.node(&tree.root, window);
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
        tile = tile.child(inside);
        if let Some(border) = look.border {
            // On top, or the filling would cover it.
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

    fn node(&mut self, node: &Node, window: &mut Window) -> AnyElement {
        let content = self.part(node, window);
        let mut outer = div().flex().flex_col().min_w_0();
        if node.grow {
            outer = outer.flex_1().min_h_0();
        }
        self.pressable(outer.child(content), node.press)
    }

    fn part(&mut self, node: &Node, window: &mut Window) -> AnyElement {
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
                let before = self.beside;
                self.beside = self.widths_beside_hero(node, gap(group.tight).into(), window);
                let children = self.children(node, window);
                self.beside = before;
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
                    .children(self.children(node, window))
                    .into_any_element()
            }
            Part::Stack(_) => {
                let mut stack = div().relative().flex_1().w_full();
                for (index, child) in self.children(node, window).into_iter().enumerate() {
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
                .children(self.children(node, window))
                .into_any_element(),
            Part::Spacer => div().into_any_element(),
            Part::Text(text) => self.text(text, window),
            Part::Icon(symbol) => {
                let color = match symbol.tone {
                    Tone::Plain => self.ink(),
                    tone => self.fill(tone),
                };
                // A line of text is higher than its letters, and so are icons.
                let text = self.style.text(symbol.role);
                let room = self.height - 2. * self.style.tile.padding;
                let size = (text.size * 1.25).min(room.max(1.));
                self.icon(&symbol.icon, size, color).into_any_element()
            }
            Part::Image(image) => self.image(image.picture),
            Part::Button(button) => self.button(button),
            Part::Field(_) => {
                let height = self.style.item.height.max(32. * self.scale);
                div()
                    .h(px(height))
                    .px(self.px(12.))
                    .flex()
                    .items_center()
                    .rounded(px(self.style.item.radius))
                    .bg(self.track())
                    .children(self.field.take())
                    .into_any_element()
            }
            Part::Level(amount) => {
                let fill = self.fill(amount.tone);
                let level = if self.style.item.level == Gauge::Pixels {
                    self.pixels(
                        amount.value,
                        (self.width - self.style.tile.padding * 2.).min(276. * self.scale),
                    )
                } else {
                    self.bar(amount.value, fill)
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
            Part::Items(items) => self.items(items),
            Part::Tabs(tabs) => self.tabs(tabs),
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

    fn children(&mut self, node: &Node, window: &mut Window) -> Vec<AnyElement> {
        node.children
            .iter()
            .map(|child| self.node(child, window))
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
        let frame = div().size_full().min_h_0().rounded(radius).bg(self.track());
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
                img(Arc::new(Image::from_bytes(format, bytes.to_vec())))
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
            (self.track(), self.ink())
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
