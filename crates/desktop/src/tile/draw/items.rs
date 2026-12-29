use super::*;

impl Draw<'_> {
    pub(super) fn items(&mut self, items: &Items) -> AnyElement {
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

    pub(super) fn column(&mut self, item: &Item) -> AnyElement {
        let fill = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(self.fill(item.tone));
        let fill = fill.rounded(self.px(6.));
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

    pub(super) fn item(&mut self, item: &Item) -> AnyElement {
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
                let fill = div()
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .map(|fill| match ruled {
                        true => fill.h(self.px(2.)),
                        false => fill.top_0(),
                    })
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
            Mark::Good => {
                Some(icon("check", Weight::Bold, 16. * self.scale, ink).into_any_element())
            }
            Mark::Bad => Some(icon("x", Weight::Bold, 16. * self.scale, ink).into_any_element()),
            Mark::Busy => {
                Some(icon("dot-outline", Weight::Fill, 16. * self.scale, ink).into_any_element())
            }
            Mark::Checkbox(on) => Some(self.checkbox(on)),
        };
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
                .gap(self.px(10.))
                .when(boxed, |line| line.px(self.px(12.)))
                .children(mark)
                .child(div().flex_1().min_w_0().truncate().child(item.text.clone()))
                .children(gauge)
                .children(
                    facts
                        .iter()
                        .map(|fact| div().text_color(quiet).child(fact.clone())),
                )
                .when(!item.value.is_empty(), |line| {
                    line.child(
                        div()
                            .flex_none()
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

    pub(super) fn tabs(&mut self, tabs: &[Tab]) -> AnyElement {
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
                    .h(self.px(30.))
                    .px(self.px(11.))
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
        div()
            .flex()
            .gap(self.px(4.))
            .children(tabs)
            .into_any_element()
    }
}
