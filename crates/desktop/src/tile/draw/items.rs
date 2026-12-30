use super::*;

impl Draw<'_> {
    pub(super) fn items(&mut self, items: &Items, window: &Window) -> AnyElement {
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
                .gap(self.px(12.))
                .children(columns)
                .into_any_element();
        }
        // Facts of all lines are below each other.
        let count = items.items.iter().map(|item| item.facts.len()).max();
        let body = self.style.text(Role::Body);
        let widths: Vec<f32> = (0..count.unwrap_or(0))
            .map(|index| {
                let facts = items.items.iter().filter_map(|item| item.facts.get(index));
                facts
                    .map(|fact| self.measure(fact, body, body.size, window).ceil())
                    .fold(0., f32::max)
            })
            .collect();
        let value = match widths.is_empty() {
            true => 0.,
            false => {
                let values = items.items.iter().map(|item| &item.value);
                values
                    .map(|value| self.measure(value, body, body.size, window).ceil() + 2.)
                    .fold(0., f32::max)
            }
        };
        let marked = items.items.iter().any(|item| item.mark != Mark::None);
        let lines = items.items.iter();
        let lines: Vec<_> = lines
            .map(|item| self.item(item, marked, &widths, value))
            .collect();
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

    fn item(&mut self, item: &Item, marked: bool, widths: &[f32], value: f32) -> AnyElement {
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
                let height = if ruled { 2. * self.scale } else { look.height };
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
            Mark::None if marked => Some(div().flex_none().size(self.px(16.)).into_any_element()),
            Mark::None => None,
            Mark::Good => {
                Some(icon("check", Weight::Bold, 16. * self.scale, quiet).into_any_element())
            }
            Mark::Bad => Some(icon("x", Weight::Bold, 16. * self.scale, bad).into_any_element()),
            Mark::Busy => {
                Some(icon("dot-outline", Weight::Fill, 16. * self.scale, quiet).into_any_element())
            }
            Mark::Checkbox(on) => Some(self.checkbox(on)),
        };
        let facts = if self.width > 500. {
            item.facts.as_slice()
        } else {
            &[]
        };
        let line = line.child(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .gap(self.px(10.))
                .when(boxed, |line| line.px(self.px(12.)))
                .children(mark)
                .child(div().flex_1().min_w_0().truncate().child(item.text.clone()))
                .children(gauge)
                .children(
                    facts
                        .iter()
                        .zip(widths)
                        .filter(|(_, width)| **width > 0.)
                        .map(|(fact, width)| {
                            let fact = div().flex_none().w(px(*width)).child(fact.clone());
                            fact.text_right().text_color(quiet)
                        }),
                )
                .when(!item.value.is_empty(), |line| {
                    line.child(
                        div()
                            .flex_none()
                            .min_w(px(value))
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

    pub(super) fn checkbox(&self, on: bool) -> AnyElement {
        let square = div()
            .size(self.px(18.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(self.style.item.radius.min(6. * self.scale)));
        if on {
            let color = if is_light(self.ink()) {
                gpui::black()
            } else {
                gpui::white()
            };
            square
                .bg(self.ink())
                .child(icon("check", Weight::Bold, 14. * self.scale, color))
        } else {
            square.border_2().border_color(self.ink().alpha(0.6))
        }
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
        let spring = SpringAnimation::new(self.style.motion.spring(self.speed)).to(selected as f32);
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
