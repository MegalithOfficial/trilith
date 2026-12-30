use super::*;
use std::collections::HashSet;

struct Columns {
    marked: bool,
    lead: f32,
    facts: Vec<f32>,
    value: f32,
    height: f32,
}

impl Draw<'_> {
    fn has_notes(items: &Items) -> bool {
        items.items.iter().any(|item| !item.note.is_empty())
    }

    pub(super) fn row_height(&self, items: &Items) -> f32 {
        let height = self.style.item.height;
        if Self::has_notes(items) {
            let lines = self.line_of(Role::Body) + self.line_of(Role::Quiet);
            return (lines + 8. * self.scale).max(height);
        }
        // What comes first in a line is larger than the rest.
        match items.items.iter().any(|item| !item.lead.is_empty()) {
            true => height * 1.25,
            false => height,
        }
    }

    pub(super) fn items(&mut self, items: &Items, window: &Window) -> AnyElement {
        if items.items.is_empty() {
            return self
                .typed(div(), self.style.text(Role::Quiet))
                .size_full()
                .flex()
                .items_center()
                .justify_center()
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
                .gap(self.px(12.))
                .children(columns)
                .into_any_element();
        }
        let body = self.style.text(Role::Body);
        let widest = |texts: &mut dyn Iterator<Item = &String>, kind: &Type| {
            texts
                .map(|text| self.measure(text, kind, kind.size, window).ceil())
                .fold(0., f32::max)
        };
        // Facts of all lines are below each other.
        let count = items.items.iter().map(|item| item.facts.len()).max();
        let facts: Vec<f32> = (0..count.unwrap_or(0))
            .map(|index| {
                let facts = items.items.iter().filter_map(|item| item.facts.get(index));
                widest(&mut facts.map(|fact| &fact.text), body)
            })
            .collect();
        let value = match facts.is_empty() {
            true => 0.,
            false => widest(&mut items.items.iter().map(|item| &item.value), body) + 2.,
        };
        let lead = widest(
            &mut items.items.iter().map(|item| &item.lead),
            self.style.text(Role::Title),
        );
        let columns = Columns {
            marked: items.items.iter().any(|item| item.mark != Mark::None),
            lead,
            facts,
            value,
            height: self.row_height(items),
        };
        // A line that is cut in half looks like a mistake.
        let step = columns.height + look.gap;
        let whole = ((self.room.height + look.gap) / step).floor().max(1.);
        let list = self.id("list");
        let mut names = HashSet::new();
        let lines: Vec<_> = items
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let line = self.item(item, &columns);
                let is_first = names.insert(&item.text);
                if !matches!(item.mark, Mark::Checkbox(_)) || !is_first {
                    return line;
                }
                // Finding its own place when the order changes.
                let spring = SpringAnimation::new(self.style.motion.spring()).to(index as f32);
                let id = ElementId::Name(item.text.clone().into());
                let line = div().relative().flex_none().child(line);
                line.with_spring(id, spring, move |line, at| {
                    line.top(px((at - index as f32) * step))
                })
                .into_any_element()
            })
            .collect();
        div()
            .id(list)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .max_h(px(whole * step - look.gap))
            .gap(px(look.gap))
            .overflow_y_scroll()
            .children(lines)
            .into_any_element()
    }

    pub(super) fn column(&mut self, item: &Item) -> AnyElement {
        let fill = filling(6. * self.scale, self.fill(item.tone)).w_full();
        let fill = self.animate(item.level.unwrap_or(0.), fill, |fill, level| {
            fill.h(relative(level))
        });
        let column = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(self.px(6.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .rounded(self.px(6.))
                    .overflow_hidden()
                    .bg(self.track())
                    .child(fill),
            )
            .child(
                div()
                    .text_size(self.px(14.))
                    .line_height(self.px(18.))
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

    fn item(&mut self, item: &Item, columns: &Columns) -> AnyElement {
        let look = &self.style.item;
        let boxed = look.level == Gauge::Fill;
        let body = self.style.text(Role::Body);
        let mut line = self
            .typed(div(), body)
            .relative()
            .flex_none()
            .h(px(columns.height))
            .w_full()
            .rounded(px(look.radius))
            .overflow_hidden();
        if boxed {
            line = line.bg(self.track());
        }
        if look.level == Gauge::Line {
            line = line.border_b_1().border_color(self.track());
        }
        if item.dim {
            line = line.opacity(0.66);
        }
        let mut gauge = None;
        match item.level {
            Some(level) if look.level == Gauge::Pixels => {
                gauge = Some(self.pixels(level, 140. * self.scale))
            }
            Some(level) if look.level == Gauge::Cells => {
                let fill = self.fill(item.tone);
                gauge = Some(self.cells(level, 140. * self.scale, fill));
            }
            Some(level) => {
                let ruled = look.level == Gauge::Line;
                let height = if ruled {
                    2. * self.scale
                } else {
                    columns.height
                };
                let fill = filling(look.radius.min(height / 2.), self.fill(item.tone));
                let fill = fill.h(px(height));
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
        let (ink, quiet) = (self.ink(), self.quiet());
        let bad = match item.tone {
            Tone::Plain => self.fill(Tone::Warning),
            _ => ink,
        };
        let mark = match item.mark {
            Mark::None if columns.marked => {
                Some(div().flex_none().size(self.px(16.)).into_any_element())
            }
            Mark::None => None,
            Mark::Good => {
                Some(icon("check", Weight::Bold, 16. * self.scale, quiet).into_any_element())
            }
            Mark::Bad => Some(icon("x", Weight::Bold, 16. * self.scale, bad).into_any_element()),
            Mark::Busy => {
                Some(icon("dot-outline", Weight::Fill, 16. * self.scale, quiet).into_any_element())
            }
            Mark::Checkbox(on) => Some(self.checkbox(on, &item.text)),
        };
        let facts = if self.width > 500. {
            item.facts.as_slice()
        } else {
            &[]
        };
        let accent = self.accent();
        let title = self.style.text(Role::Title);
        let lead = (columns.lead > 0.).then(|| {
            self.typed(div(), title)
                .flex_none()
                .w(px(columns.lead))
                .text_color(accent)
                .child(item.lead.clone())
        });
        let text = div().max_w_full().truncate().child(item.text.clone());
        let text = match item.mark {
            Mark::Checkbox(done) => self.struck(text, done, &item.text),
            _ => text.into_any_element(),
        };
        let note = (!item.note.is_empty()).then(|| {
            self.typed(div(), self.style.text(Role::Quiet))
                .truncate()
                .text_color(quiet)
                .child(item.note.clone())
        });
        let line = line.child(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .gap(self.px(10.))
                .when(boxed, |line| line.px(self.px(12.)))
                .children(mark)
                .children(lead)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(text)
                        .children(note),
                )
                .children(gauge)
                .children(
                    facts
                        .iter()
                        .zip(&columns.facts)
                        .filter(|(_, width)| **width > 0.)
                        .map(|(fact, width)| {
                            let color = match fact.tone {
                                Tone::Plain => quiet,
                                tone => self.fill(tone).alpha(1.),
                            };
                            div()
                                .flex_none()
                                .w(px(*width))
                                .text_right()
                                .text_color(color)
                                .child(fact.text.clone())
                        }),
                )
                .when(!item.value.is_empty(), |line| {
                    line.child(
                        div()
                            .flex_none()
                            .min_w(px(columns.value))
                            .text_right()
                            .when(
                                item.level.is_some()
                                    && matches!(look.level, Gauge::Pixels | Gauge::Cells),
                                |value| value.w(self.px(72.)).text_right(),
                            )
                            .font_weight(FontWeight::MEDIUM)
                            .child(item.value.clone()),
                    )
                }),
        );
        self.pressable(line, item.press)
    }

    /// The tick of `name`, which is drawn from its left end.
    fn checkbox(&mut self, on: bool, name: &str) -> AnyElement {
        const TICK: [(f32, f32); 3] = [(0.24, 0.53), (0.43, 0.71), (0.77, 0.32)];
        let radius = px(self.style.item.radius.min(6. * self.scale));
        let (accent, on_accent) = (self.accent(), self.on_accent());
        let edge = self.ink().alpha(0.6);
        let width = 2. * self.scale;
        let square = div().size(self.px(18.)).flex_none().rounded(radius);
        let spring = SpringAnimation::new(self.style.motion.spring()).to(f32::from(u8::from(on)));
        let id = ElementId::Name(format!("{name}, tick").into());
        square
            .with_spring(id, spring, move |square, drawn| {
                let drawn = drawn.clamp(0., 1.);
                let tick = canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let at = |(x, y): (f32, f32)| {
                            bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
                        };
                        let between = |from: (f32, f32), to: (f32, f32), part: f32| {
                            (
                                from.0 + (to.0 - from.0) * part,
                                from.1 + (to.1 - from.1) * part,
                            )
                        };
                        let mut path = steps::round_stroke(width);
                        path.move_to(at(TICK[0]));
                        path.line_to(at(between(TICK[0], TICK[1], (drawn * 3.).min(1.))));
                        if drawn > 1. / 3. {
                            path.line_to(at(between(TICK[1], TICK[2], drawn * 1.5 - 0.5)));
                        }
                        if drawn > 0.05
                            && let Ok(path) = path.build()
                        {
                            window.paint_path(path, on_accent);
                        }
                    },
                );
                square
                    .border_2()
                    .border_color(edge.blend(accent.opacity(drawn)))
                    .bg(accent.opacity(drawn))
                    .child(
                        tick.absolute()
                            .top(px(-2.))
                            .left(px(-2.))
                            .size(px(9. * width)),
                    )
            })
            .into_any_element()
    }

    /// A text with a line through it that is drawn when it is done.
    fn struck(&self, text: gpui::Div, done: bool, name: &str) -> AnyElement {
        let ink = self.ink();
        let height = self.px(1.5);
        let spring = SpringAnimation::new(self.style.motion.spring()).to(f32::from(u8::from(done)));
        let id = ElementId::Name(format!("{name}, line").into());
        div()
            .relative()
            .max_w_full()
            .child(text)
            .with_spring(id, spring, move |text, drawn| {
                let line = div()
                    .absolute()
                    .left_0()
                    .top(relative(0.54))
                    .h(height)
                    .bg(ink);
                text.child(line.w(relative(drawn.clamp(0., 1.))))
            })
            .into_any_element()
    }

    pub(super) fn tabs(&mut self, tabs: &[Tab], window: &Window) -> AnyElement {
        let (accent, on_accent, quiet) = (self.accent(), self.on_accent(), self.quiet());
        let body = self.style.text(Role::Body);
        let (height, gap) = (self.px(30.), self.px(4.));
        let mut left = 0.;
        let mut places = Vec::new();
        let mut labels = Vec::new();
        for tab in tabs {
            let label = match tab.count {
                Some(count) => format!("{} {count}", tab.name),
                None => tab.name.clone(),
            };
            let width = self.measure(&label, body, body.size, window).ceil() + 22. * self.scale;
            places.push((left, width));
            left += width + f32::from(gap);
            let element = self
                .typed(div(), body)
                .h(height)
                .w(px(width))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .whitespace_nowrap()
                .child(label);
            labels.push(self.pressable(element, Some(tab.press)));
        }
        let row = div().relative().flex().flex_none().gap(gap);
        let Some(selected) = tabs.iter().position(|tab| tab.selected) else {
            return row.text_color(quiet).children(labels).into_any_element();
        };
        let radius = px(self.style.item.radius);
        let spring = SpringAnimation::new(self.style.motion.spring()).to(selected as f32);
        row.with_spring(self.id("selected"), spring, move |row, at| {
            let at = at.clamp(0., (places.len() - 1) as f32);
            let (from, to) = (places[at.floor() as usize], places[at.ceil() as usize]);
            let between = |from: f32, to: f32| px(from + (to - from) * at.fract());
            let back = div()
                .absolute()
                .top_0()
                .left(between(from.0, to.0))
                .w(between(from.1, to.1))
                .h(height)
                .rounded(radius)
                .bg(accent);
            let labels = labels.into_iter().enumerate().map(|(index, label)| {
                let covered = (1. - (at - index as f32).abs()).max(0.);
                let color = quiet.blend(on_accent.alpha(on_accent.a * covered));
                div().flex_none().text_color(color).child(label)
            });
            row.child(back).children(labels)
        })
        .into_any_element()
    }
}
