//! Turns a widget's tree of parts into elements, the way a style says.

use crate::style::{Gauge, Style, Surroundings, Type};
use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, ElementId, FontWeight, Hsla, Image, ImageFormat,
    PathBuilder, Pixels, Point, SharedString, SpringAnimation, Svg, TextRun, Window, canvas, div,
    font, img, point, prelude::*, px, relative, svg,
};
use std::{rc::Rc, sync::Arc};
use trilith_runtime::view::{
    Align, Amount, Button, Chart, ChartKind, Drawing, Form, Icon, Item, Items, Mark, Message,
    Month, Paint, Part, Role, Sky, Tab, Text, Tone,
};
use trilith_runtime::{Node, Tree};

pub type Press = Rc<dyn Fn(Message, &mut Window, &mut App)>;

pub struct Draw<'a> {
    pub style: &'a Style,
    pub around: Surroundings,
    /// The size of the tile.
    pub width: f32,
    pub height: f32,
    pub press: Press,
    pub picture: &'a dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
    /// The text field, when there is one: it lives longer than a view.
    pub field: Option<AnyElement>,
    pub next: usize,
    /// Width that a hero has to leave for what stands beside it.
    pub beside: f32,
}

const ON_ACCENT_MIN: f32 = 0.6;

fn icon(icon: Icon, size: f32, color: Hsla) -> Svg {
    let name = match icon {
        Icon::Add => "plus",
        Icon::Check => "check",
        Icon::Close => "x",
        Icon::Dot => "dot-fill",
        Icon::Link => "link-external",
        Icon::Next => "next",
        Icon::Pause => "pause",
        Icon::Pin => "pin",
        Icon::Play => "play",
        Icon::Previous => "previous",
        Icon::Refresh => "sync",
        Icon::Search => "search",
        Icon::Settings => "gear",
    };
    svg()
        .path(format!("icons/{name}.svg"))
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
        let spring = SpringAnimation::new(self.style.motion.spring()).to(value);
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

    fn bar(&mut self, level: f32, fill: Hsla) -> AnyElement {
        let inner = div().h_full().rounded_full().bg(fill);
        let track = self.track();
        div()
            .h(px(8.))
            .w_full()
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .bg(track)
            .child(self.animate(level, inner, |bar, level| bar.w(relative(level))))
            .into_any_element()
    }

    /// A row of blocks that stand up as far as the level goes.
    fn pixels(&mut self, level: f32, width: f32) -> AnyElement {
        let ink = self.ink();
        let count = ((width + 4.) / 14.).floor().max(1.) as usize;
        let row = div().flex().flex_none().items_end().gap(px(4.)).h(px(20.));
        self.animate(level, row, move |row, level| {
            let lit = level * count as f32;
            row.children((0..count).map(|index| {
                let part = (lit - index as f32).clamp(0., 1.);
                // Whole pixels only: they are blocks, not a curve.
                let height = 4. + (part * 4.).round() * 4.;
                div().w(px(10.)).h(px(height)).bg(ink)
            }))
        })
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
            Part::Icon((shape, tone)) => {
                let color = match tone {
                    Tone::Plain => self.ink(),
                    tone => self.fill(*tone),
                };
                icon(*shape, 18., color).into_any_element()
            }
            Part::Image(image) => self.image(image.picture),
            Part::Button(button) => self.button(button),
            Part::Field(_) => {
                let height = self.style.item.height.max(32.);
                div()
                    .h(px(height))
                    .px(px(12.))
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
                        (self.width - self.style.tile.padding * 2.).min(276.),
                    )
                } else {
                    self.bar(amount.value, fill)
                };
                self.captioned(level, amount)
            }
            Part::Ring(amount) => {
                let (fill, track) = (self.fill(amount.tone), self.track());
                let ring = div().size(px(64.)).flex_none();
                let ring = self.animate(amount.value, ring, move |ring, level| {
                    ring.child(arc(level, fill, track))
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
                    .size(px(56.))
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
            .gap(px(4.))
            .child(part)
            .child(
                self.typed(div(), self.style.text(Role::Quiet))
                    .child(amount.caption.clone()),
            )
            .into_any_element()
    }

    fn typed(&self, element: gpui::Div, kind: &Type) -> gpui::Div {
        let element = element
            .text_size(px(kind.size))
            .line_height(px(kind.line(kind.size)))
            .font_weight(kind.weight());
        match &kind.font {
            Some(font) => element.font_family(font.clone()),
            None => element,
        }
    }

    fn text(&self, text: &Text, window: &mut Window) -> AnyElement {
        let kind = self.style.text(text.role);
        let color = match text.tone {
            Tone::Plain if text.role == Role::Quiet => self.quiet(),
            Tone::Plain => self.ink(),
            tone => self.fill(tone).alpha(1.),
        };
        let mut element = self.typed(div(), kind).text_color(color);
        if kind.fit {
            let size = self.fit(&text.content, kind, window);
            element = element.text_size(px(size)).line_height(px(kind.line(size)));
        }
        element = match text.align {
            Align::Start => element,
            Align::Center => element.text_center(),
            Align::End => element.text_right(),
        };
        if text.role == Role::Hero {
            element = element.whitespace_nowrap();
        } else if text.role != Role::Body {
            element = element.truncate();
        }
        element.child(text.content.clone()).into_any_element()
    }

    fn measure(&self, content: &str, kind: &Type, size: f32, window: &Window) -> f32 {
        let mut face = font(kind.font.clone().unwrap_or_else(|| self.style.font.clone()));
        face.weight = kind.weight();
        let line: SharedString = content.lines().next().unwrap_or_default().to_owned().into();
        let run = TextRun {
            len: line.len(),
            font: face,
            color: self.ink(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(line, px(size), &[run], None)
            .width
            .into()
    }

    /// The width of the texts that share a row with a hero.
    fn widths_beside_hero(&self, row: &Node, gap: f32, window: &Window) -> f32 {
        let texts = || {
            row.children.iter().filter_map(|child| match &child.part {
                Part::Text(text) => Some(text),
                _ => None,
            })
        };
        if !texts().any(|text| text.role == Role::Hero) {
            return self.beside;
        }
        texts()
            .filter(|text| text.role != Role::Hero)
            .map(|text| {
                let kind = self.style.text(text.role);
                // Rounded up, as a hair too little already cuts the text off.
                self.measure(&text.content, kind, kind.size, window).ceil() + gap + 1.
            })
            .sum()
    }

    /// The largest size at which a hero fits with a label above it and a note
    /// and a gauge below.
    fn fit(&self, content: &str, kind: &Type, window: &Window) -> f32 {
        const TRIED: f32 = 100.;
        let look = &self.style.tile;
        let line = |role| {
            let kind = self.style.text(role);
            kind.line(kind.size)
        };
        let width = self.width - look.padding * 2. - self.beside;
        let gauge = if look.gauge == Gauge::Pixels { 20. } else { 8. } + look.gap;
        let height = self.height
            - look.padding * 2.
            - line(Role::Label)
            - line(Role::Quiet)
            - look.tight
            - gauge;
        let shaped = self.measure(content, kind, TRIED, window).max(1.) / TRIED;
        kind.size
            .min(width / shaped)
            .min(height / kind.line(1.))
            .max(12.)
    }

    fn image(&self, picture: Option<u64>) -> AnyElement {
        let radius = px((self.style.tile.radius - 8.).max(0.));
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
            .min_w(px(36.))
            .h(px(36.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(self.style.item.radius))
            .bg(back)
            .text_color(color);
        element = match button.icon {
            Some(shape) => element.child(icon(shape, 18., color)),
            None => element.px(px(12.)).child(button.label.clone()),
        };
        self.pressable(element, Some(button.press))
    }

    fn chart(&mut self, chart: &Chart) -> AnyElement {
        let highest = chart
            .values
            .iter()
            .copied()
            .fold(0f32, f32::max)
            .max(f32::EPSILON);
        let (fill, ink) = (self.fill(Tone::Plain), self.ink());
        let plot = match chart.kind {
            ChartKind::Bars => {
                let bars: Vec<_> = chart
                    .values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let marked = chart.marked == Some(index as u32);
                        let bar = div()
                            .w_full()
                            .min_h(px(2.))
                            .rounded(px(self.style.item.radius.min(6.)))
                            .bg(if marked { ink } else { fill });
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .justify_end()
                            .child(self.animate((value / highest).max(0.), bar, |bar, level| {
                                bar.h(relative(level))
                            }))
                    })
                    .collect();
                div()
                    .flex()
                    .gap(px(3.))
                    .flex_1()
                    .min_h_0()
                    .children(bars)
                    .into_any_element()
            }
            ChartKind::Line => {
                let values: Vec<_> = chart.values.iter().map(|value| value / highest).collect();
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| line(&values, bounds, ink, fill, window),
                )
                .flex_1()
                .w_full()
                .into_any_element()
            }
        };
        let labels = (!chart.labels.is_empty()).then(|| {
            self.typed(div(), self.style.text(Role::Quiet))
                .flex()
                .justify_between()
                .text_color(self.quiet())
                .children(chart.labels.iter().cloned())
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(6.))
            .child(plot)
            .children(labels)
            .into_any_element()
    }

    fn items(&mut self, items: &Items) -> AnyElement {
        if items.items.is_empty() {
            return self
                .typed(div(), self.style.text(Role::Quiet))
                .text_color(self.quiet())
                .child(items.empty.clone())
                .into_any_element();
        }
        let look = &self.style.item;
        let columns = look.level == Gauge::Column
            && items.items.len() <= 6
            && items.items.iter().all(|item| item.level.is_some());
        if columns {
            let columns: Vec<_> = items.items.iter().map(|item| self.column(item)).collect();
            return div()
                .flex()
                .flex_1()
                .min_h_0()
                .gap(px(12.))
                .children(columns)
                .into_any_element();
        }
        let lines: Vec<_> = items.items.iter().map(|item| self.item(item)).collect();
        div()
            .id(self.id("list"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(look.gap))
            .overflow_y_scroll()
            .children(lines)
            .into_any_element()
    }

    fn column(&mut self, item: &Item) -> AnyElement {
        let fill = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(self.fill(item.tone));
        let fill = fill.rounded(px(6.));
        let fill = self.animate(item.level.unwrap_or(0.), fill, |fill, level| {
            fill.h(relative(level))
        });
        let column = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .bg(self.track())
                    .child(fill),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .line_height(px(18.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(item.text.clone()),
                    )
                    .child(div().truncate().child(item.value.clone())),
            );
        self.pressable(column, item.press)
    }

    fn item(&mut self, item: &Item) -> AnyElement {
        let look = &self.style.item;
        let boxed = look.level == Gauge::Fill;
        let body = self.style.text(Role::Body);
        let mut line = self
            .typed(div(), body)
            .relative()
            .flex_none()
            .h(px(look.height))
            .w_full()
            .rounded(px(look.radius))
            .overflow_hidden();
        if boxed {
            line = line.bg(self.track());
        }
        if item.dim {
            line = line.opacity(0.66);
        }
        let mut pixels = None;
        match item.level {
            Some(level) if look.level == Gauge::Pixels => pixels = Some(self.pixels(level, 140.)),
            Some(level) => {
                let fill = div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .rounded(px(look.radius))
                    .bg(self.fill(item.tone));
                line = line.child(self.animate(level, fill, |fill, level| fill.w(relative(level))));
            }
            None if item.tone != Tone::Plain && boxed => {
                line = line.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(look.radius))
                        .bg(self.fill(item.tone)),
                );
            }
            None => {}
        }
        let ink = self.ink();
        let mark = match item.mark {
            Mark::None => None,
            Mark::Good => Some(icon(Icon::Check, 16., ink).into_any_element()),
            Mark::Bad => Some(icon(Icon::Close, 16., ink).into_any_element()),
            Mark::Busy => Some(icon(Icon::Dot, 16., ink).into_any_element()),
            Mark::Checkbox(on) => Some(self.checkbox(on)),
        };
        // Facts only where they don't squeeze the text.
        let facts = if self.width > 500. {
            item.facts.as_slice()
        } else {
            &[]
        };
        let quiet = self.quiet();
        let line = line.child(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .when(boxed, |line| line.px(px(12.)))
                .children(mark)
                .child(div().flex_1().min_w_0().truncate().child(item.text.clone()))
                .children(pixels)
                .children(
                    facts.iter().map(|fact| div().text_color(quiet).child(fact.clone())),
                )
                .when(!item.value.is_empty(), |line| {
                    line.child(
                        div()
                            .flex_none()
                            // Keeps the gauges of all lines in one column.
                            .when(look.level == Gauge::Pixels, |value| value.w(px(72.)).text_right())
                            .font_weight(FontWeight::MEDIUM).child(item.value.clone()),
                    )
                }),
        );
        self.pressable(line, item.press)
    }

    fn checkbox(&self, on: bool) -> AnyElement {
        let square = div()
            .size(px(18.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(self.style.item.radius.min(6.)));
        if on {
            let color = if is_light(self.ink()) {
                gpui::black()
            } else {
                gpui::white()
            };
            square.bg(self.ink()).child(icon(Icon::Check, 14., color))
        } else {
            square.border_2().border_color(self.ink().alpha(0.6))
        }
        .into_any_element()
    }

    fn tabs(&mut self, tabs: &[Tab]) -> AnyElement {
        let (accent, on_accent, quiet) = (self.accent(), self.on_accent(), self.quiet());
        let tabs: Vec<_> = tabs
            .iter()
            .map(|tab| {
                let label = match tab.count {
                    Some(count) => format!("{} {count}", tab.name),
                    None => tab.name.clone(),
                };
                let element = self
                    .typed(div(), self.style.text(Role::Body))
                    .h(px(30.))
                    .px(px(11.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .rounded(px(self.style.item.radius))
                    .child(label);
                let element = if tab.selected {
                    element.bg(accent).text_color(on_accent)
                } else {
                    element.text_color(quiet)
                };
                self.pressable(element, Some(tab.press))
            })
            .collect();
        div().flex().gap(px(4.)).children(tabs).into_any_element()
    }

    fn month(&mut self, month: &Month) -> AnyElement {
        let boxed = self.style.item.level == Gauge::Fill;
        let radius = px(self.style.item.radius);
        let (ink, quiet, accent, on_accent) =
            (self.ink(), self.quiet(), self.accent(), self.on_accent());
        let past = self.fill(Tone::Plain);
        let kind = self.style.text(Role::Body);
        let cell = || div().flex_1().flex().items_center().justify_center();
        let week = |cells: Vec<gpui::Div>| div().flex().flex_1().children(cells);
        let days = ["M", "T", "W", "T", "F", "S", "S"];
        let head = week(
            days.iter()
                .map(|day| cell().text_size(px(12.)).text_color(quiet).child(*day))
                .collect(),
        );
        let weeks = (i32::from(month.offset) + i32::from(month.days) + 6) / 7;
        let rows = (0..weeks).map(|row| {
            week(
                (0..7)
                    .map(|column| {
                        let day = row * 7 + column - i32::from(month.offset) + 1;
                        if day < 1 || day > i32::from(month.days) {
                            return cell();
                        }
                        let text = cell().child(day.to_string());
                        if day == i32::from(month.today) {
                            return text
                                .bg(accent)
                                .text_color(on_accent)
                                .rounded(radius)
                                .font_weight(FontWeight::SEMIBOLD);
                        }
                        if day > i32::from(month.today) {
                            return text.text_color(ink);
                        }
                        if !boxed {
                            return text.text_color(ink.alpha(0.66));
                        }
                        // Days that are over read as filled bars.
                        let text = text.bg(past);
                        let text = if column == 0 || day == 1 {
                            text.rounded_l(radius)
                        } else {
                            text
                        };
                        if column == 6 {
                            text.rounded_r(radius)
                        } else {
                            text
                        }
                    })
                    .collect(),
            )
        });
        self.typed(div(), kind)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(3.))
            .child(head)
            .children(rows)
            .into_any_element()
    }

    fn heat(&self, weeks: &[Vec<u8>]) -> AnyElement {
        let ink = self.ink();
        let radius = px(self.style.item.radius.min(3.));
        div()
            .flex()
            .flex_1()
            .w_full()
            .gap(px(3.))
            .children(weeks.iter().map(|week| {
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .children(week.iter().map(|&day| {
                        let strength = [0.09, 0.26, 0.46, 0.7, 1.][usize::from(day.min(4))];
                        div().h(px(11.)).rounded(radius).bg(ink.alpha(strength))
                    }))
            }))
            .into_any_element()
    }

    fn drawing(&self, drawing: &Drawing) -> AnyElement {
        let ground = match self.style.tile.back {
            Some(back) => back.on(&self.around),
            None => gpui::transparent_black(),
        };
        let shapes: Vec<_> = drawing
            .shapes
            .iter()
            .map(|shape| {
                let color = match shape.paint {
                    Paint::Ink => self.ink(),
                    Paint::Quiet => self.quiet(),
                    Paint::Accent => self.accent(),
                    Paint::Warning => self.fill(Tone::Warning),
                    Paint::Ground => ground,
                };
                (shape.form.clone(), shape.outline, color)
            })
            .collect();
        let (width, height) = (drawing.width, drawing.height);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let scale = (w / width).min(h / height);
                let left = bounds.origin.x + px((w - width * scale) / 2.);
                let top = bounds.origin.y + px((h - height * scale) / 2.);
                let place = |x: f32, y: f32| point(left + px(x * scale), top + px(y * scale));
                for (form, outline, color) in shapes {
                    let mut path = match outline {
                        Some(width) => PathBuilder::stroke(px(width * scale)),
                        None => PathBuilder::fill(),
                    };
                    match form {
                        Form::Box((at, w, h, radius)) if outline.is_none() => {
                            let size = gpui::size(px(w * scale), px(h * scale));
                            let bounds = Bounds::new(place(at.x, at.y), size);
                            let quad = gpui::fill(bounds, color).corner_radii(px(radius * scale));
                            window.paint_quad(quad);
                            continue;
                        }
                        Form::Box((at, w, h, _)) => {
                            path.move_to(place(at.x, at.y));
                            path.line_to(place(at.x + w, at.y));
                            path.line_to(place(at.x + w, at.y + h));
                            path.line_to(place(at.x, at.y + h));
                            path.close();
                        }
                        Form::Circle((at, radius)) => {
                            circle(&mut path, place(at.x, at.y), radius * scale);
                        }
                        Form::Line(points) => {
                            for (index, at) in points.iter().enumerate() {
                                if index == 0 {
                                    path.move_to(place(at.x, at.y));
                                } else {
                                    path.line_to(place(at.x, at.y));
                                }
                            }
                        }
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                }
            },
        )
        .size_full()
        .into_any_element()
    }
}

fn on_circle(center: Point<Pixels>, radius: f32, turn: f32) -> Point<Pixels> {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    point(center.x + px(radius * sin), center.y - px(radius * cos))
}

fn circle(path: &mut PathBuilder, center: Point<Pixels>, radius: f32) {
    let radii = point(px(radius), px(radius));
    path.move_to(on_circle(center, radius, 0.));
    path.arc_to(radii, px(0.), false, true, on_circle(center, radius, 0.5));
    path.arc_to(radii, px(0.), false, true, on_circle(center, radius, 1.));
    path.close();
}

/// A pie that is `level` full.
fn disc(level: f32, fill: Hsla, track: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let radius = f32::from(bounds.size.width) / 2.;
            let mut back = PathBuilder::fill();
            circle(&mut back, center, radius);
            if let Ok(path) = back.build() {
                window.paint_path(path, track);
            }
            let mut slice = PathBuilder::fill();
            if level > 0.999 {
                circle(&mut slice, center, radius);
            } else {
                slice.move_to(center);
                slice.line_to(on_circle(center, radius, 0.));
                slice.arc_to(
                    point(px(radius), px(radius)),
                    px(0.),
                    level > 0.5,
                    true,
                    on_circle(center, radius, level),
                );
                slice.close();
            }
            if let Ok(path) = slice.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size_full()
}

fn arc(level: f32, fill: Hsla, track: Hsla) -> impl IntoElement {
    const THICK: f32 = 8.;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let radius = f32::from(bounds.size.width) / 2. - THICK / 2.;
            let mut back = PathBuilder::stroke(px(THICK));
            circle(&mut back, bounds.center(), radius);
            if let Ok(path) = back.build() {
                window.paint_path(path, track);
            }
            // A full turn ends where it starts, which would draw nothing.
            let level = level.min(0.999);
            let mut front = PathBuilder::stroke(px(THICK));
            front.move_to(on_circle(bounds.center(), radius, 0.));
            front.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                level > 0.5,
                true,
                on_circle(bounds.center(), radius, level),
            );
            if let Ok(path) = front.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size_full()
}

fn line(values: &[f32], bounds: Bounds<Pixels>, ink: Hsla, fill: Hsla, window: &mut Window) {
    if values.len() < 2 {
        return;
    }
    let step = f32::from(bounds.size.width) / (values.len() - 1) as f32;
    let height = f32::from(bounds.size.height) - 4.;
    let at = |index: usize| {
        point(
            bounds.origin.x + px(step * index as f32),
            bounds.origin.y + px(2. + height * (1. - values[index].clamp(0., 1.))),
        )
    };
    let mut area = PathBuilder::fill();
    let mut top = PathBuilder::stroke(px(2.));
    area.move_to(point(bounds.origin.x, bounds.bottom()));
    top.move_to(at(0));
    for index in 0..values.len() {
        area.line_to(at(index));
        if index > 0 {
            top.line_to(at(index));
        }
    }
    area.line_to(point(bounds.right(), bounds.bottom()));
    area.close();
    if let Ok(path) = area.build() {
        window.paint_path(path, fill.alpha(fill.a.min(0.25)));
    }
    if let Ok(path) = top.build() {
        window.paint_path(path, ink);
    }
}

fn weather(sky: Sky, night: bool, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let unit = f32::from(bounds.size.width) / 20.;
            let place = |x: f32, y: f32| {
                point(
                    bounds.origin.x + px(x * unit),
                    bounds.origin.y + px(y * unit),
                )
            };
            let mut round = |x, y, radius: f32, color| {
                let mut path = PathBuilder::fill();
                circle(&mut path, place(x, y), radius * unit);
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            match sky {
                Sky::Clear => round(10., 10., if night { 5. } else { 7. }, ink),
                Sky::Partly => round(14., 6., 4., ink.alpha(0.6)),
                _ => {}
            }
            if sky != Sky::Clear {
                for (x, y, radius) in [(6., 11., 3.5), (11., 8.5, 4.5), (15., 11.5, 3.)] {
                    round(x, y, radius, ink);
                }
            }
            if matches!(sky, Sky::Rain | Sky::Snow | Sky::Storm) {
                for x in [6., 10., 14.] {
                    round(x, 17.5, if sky == Sky::Snow { 1. } else { 0.7 }, ink);
                }
            }
        },
    )
    .size_full()
}
