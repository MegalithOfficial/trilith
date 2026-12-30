use super::*;
use gpui::Context;
use std::time::Duration;

const TIP_DELAY: Duration = Duration::from_millis(120);

/// Tells more about what the pointer is on.
#[derive(Clone)]
struct Tip {
    text: SharedString,
    font: String,
    size: f32,
    back: Hsla,
    ink: Hsla,
    radius: f32,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(self.size * 0.6))
            .py(px(self.size * 0.25))
            .rounded(px(self.radius))
            .bg(self.back)
            .text_color(self.ink)
            .font_family(self.font.clone())
            .text_size(px(self.size))
            .child(self.text.clone())
    }
}

impl Draw<'_> {
    pub(super) fn bar(&mut self, level: f32, height: f32, fill: Hsla) -> AnyElement {
        let track = self.track();
        let line = self.style.tile.gauge == Gauge::Line;
        let height = self.scale * if line { 2. } else { height };
        let inner = filling(height / 2., fill).h_full();
        div()
            .relative()
            .h(px(height))
            .w_full()
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .bg(track)
            .child(self.animate(level, inner, |bar, level| bar.w(relative(level))))
            .into_any_element()
    }

    pub(super) fn pixels(&mut self, level: f32, width: f32) -> AnyElement {
        let ink = self.ink();
        let count = ((width / self.scale + 4.) / 14.).floor().max(1.) as usize;
        let row = div()
            .flex()
            .flex_none()
            .items_end()
            .gap(self.px(4.))
            .h(self.px(20.));
        let scale = self.scale;
        self.animate(level, row, move |row, level| {
            let lit = level * count as f32;
            row.children((0..count).map(|index| {
                let part = (lit - index as f32).clamp(0., 1.);
                let height = 4. + (part * 4.).round() * 4.;
                div().w(px(10. * scale)).h(px(height * scale)).bg(ink)
            }))
        })
    }

    pub(super) fn cells(&mut self, level: f32, width: f32, fill: Hsla) -> AnyElement {
        let track = self.track();
        let count = ((width / self.scale + 3.) / 11.).floor().max(1.) as usize;
        let row = div().flex().flex_none().gap(self.px(3.)).h(self.px(12.));
        let cell = self.px(8.);
        self.animate(level, row, move |row, level| {
            let lit = (level * count as f32).round() as usize;
            row.children((0..count).map(|index| {
                let color = if index < lit { fill } else { track };
                div().w(cell).h_full().bg(color)
            }))
        })
    }

    pub(super) fn chart(&mut self, chart: &Chart) -> AnyElement {
        let highest = chart.values.iter().copied().fold(0f32, f32::max);
        let highest = chart.most.unwrap_or(highest).max(f32::EPSILON);
        let (fill, ink, accent) = (self.fill(Tone::Plain), self.ink(), self.accent());
        let scale = self.scale;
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
                            .min_h(self.px(2.))
                            .rounded(px(self.style.item.radius.min(2. * self.scale)))
                            .bg(if marked { accent } else { ink.opacity(0.35) });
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
                    .gap(self.px(3.))
                    .flex_1()
                    .min_h_0()
                    .children(bars)
                    .into_any_element()
            }
            ChartKind::Line => {
                let values: Vec<_> = chart.values.iter().map(|value| value / highest).collect();
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| line(&values, bounds, scale, ink, fill, window),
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
            .gap(self.px(6.))
            .child(plot)
            .children(labels)
            .into_any_element()
    }

    pub(super) fn month(&mut self, month: &Month) -> AnyElement {
        let (days, offset, today) = (
            i32::from(month.days),
            i32::from(month.offset),
            i32::from(month.today),
        );
        let weeks = (offset + days + 6) / 7;
        let small = self.room.width < 260. * self.scale;
        let head = if small { 16. } else { 24. } * self.scale;
        let height = (self.room.height - head) / weeks as f32;
        let round = height.min(if small { 21. } else { 34. } * self.scale);
        let radius = px(self.style.item.radius.min(round / 2.));
        let (ink, quiet, accent, on_accent) =
            (self.ink(), self.quiet(), self.accent(), self.on_accent());
        let band = self.track().opacity(0.7);
        let is_here = today > 0 && today <= days;

        let cell = || {
            div()
                .relative()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
        };
        let size = px(if small { 12. } else { 13. } * self.scale);
        let names = div().flex().flex_none().h(px(head)).text_size(size);
        let names = names
            .text_color(quiet)
            .children(["M", "T", "W", "T", "F", "S", "S"].map(|name| cell().child(name)));
        let weeks = (0..weeks).map(|week| {
            let cells = (0..7).map(|column| {
                let day = week * 7 + column - offset + 1;
                if day < 1 || day > days {
                    return cell();
                }
                if day == today {
                    let mark = div()
                        .size(px(round))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(radius)
                        .bg(accent)
                        .text_color(on_accent)
                        .font_weight(FontWeight::BOLD);
                    return cell().child(mark.child(day.to_string()));
                }
                let is_quiet = day < today || column > 4;
                cell()
                    .text_color(if is_quiet { quiet } else { ink })
                    .child(day.to_string())
            });
            let is_now = is_here && (offset + today - 1) / 7 == week;
            let band = is_now.then(|| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px((height - round) / 2.))
                    .h(px(round))
                    .rounded(radius)
                    .bg(band)
            });
            div()
                .relative()
                .flex()
                .flex_none()
                .h(px(height))
                .children(band)
                .children(cells.collect::<Vec<_>>())
        });
        self.typed(div(), self.style.text(Role::Body))
            .when(small, |month| month.text_size(self.px(12.5)))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(names)
            .children(weeks)
            .into_any_element()
    }

    pub(super) fn heat(&mut self, heat: &Heat) -> AnyElement {
        let ink = self.ink();
        let hot = self.style.colors.heat;
        let hot = hot.map_or(ink, |heat| heat.on(&self.around));
        let radius = px(self.style.item.radius.min(3. * self.scale));
        let edge = self.px(1.5);
        let today = heat
            .weeks
            .iter()
            .map(Vec::len)
            .sum::<usize>()
            .checked_sub(1);
        let whole = self.id("heat");
        let mut day = 0;
        let weeks: Vec<_> = heat
            .weeks
            .iter()
            .map(|week| {
                let days = week.iter().map(|&count| {
                    let strength = [0.09, 0.26, 0.46, 0.7, 1.][usize::from(count.min(4))];
                    let note = heat.notes.get(day).cloned();
                    let is_today = today == Some(day);
                    day += 1;
                    div()
                        .id(day)
                        .h(self.px(11.))
                        .rounded(radius)
                        .bg(if count == 0 { ink } else { hot }.alpha(strength))
                        .when(is_today, |day| {
                            day.shadow(vec![
                                BoxShadow::new(px(0.), px(0.), ink).spread_radius(edge),
                            ])
                        })
                        .when_some(note, |day, note| {
                            let tip = self.tip(note);
                            day.hover(move |day| day.border_1().border_color(ink))
                                .tooltip_show_delay(TIP_DELAY)
                                .tooltip(move |_, cx| cx.new(|_| tip.clone()).into())
                        })
                });
                let days: Vec<_> = days.collect();
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(self.px(3.))
                    .children(days)
            })
            .collect();
        div()
            .id(whole)
            .flex()
            .flex_1()
            .w_full()
            .gap(self.px(3.))
            .children(weeks)
            .into_any_element()
    }

    fn tip(&self, text: String) -> Tip {
        Tip {
            text: text.into(),
            font: self.style.font.clone(),
            size: self.style.text(Role::Quiet).size,
            back: self.ink().alpha(1.),
            ink: if is_light(self.ink()) {
                gpui::black()
            } else {
                gpui::white()
            },
            radius: self.style.item.radius.min(7. * self.scale),
        }
    }

    pub(super) fn drawing(&self, drawing: &Drawing) -> AnyElement {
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
