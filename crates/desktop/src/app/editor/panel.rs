use super::*;
use crate::{
    tile::style::Gauge,
    ui::{
        assets,
        drag::{self, Step},
        round,
    },
};
use gpui::{
    Background, Bounds, Div, PathBuilder, Pixels, Stateful, canvas, linear_color_stop,
    linear_gradient, point, relative, svg, transparent_black, uniform_list, white,
};
use trilith_icons::Weight;

const HUES: usize = 6;
const MOST_BOUNCE: f32 = 0.8;

const GAUGES: [(&str, Gauge, Gauge); 6] = [
    ("fill", Gauge::Fill, Gauge::Fill),
    ("pie", Gauge::Pie, Gauge::Fill),
    ("column", Gauge::Pie, Gauge::Column),
    ("pixels", Gauge::Pixels, Gauge::Pixels),
    ("line", Gauge::Line, Gauge::Line),
    ("cells", Gauge::Cells, Gauge::Cells),
];

const ICONS: [(&str, Weight); 6] = [
    ("thin", Weight::Thin),
    ("light", Weight::Light),
    ("regular", Weight::Regular),
    ("bold", Weight::Bold),
    ("fill", Weight::Fill),
    ("duotone", Weight::Duotone),
];

pub(super) fn segments(colors: Colors) -> Div {
    div()
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(round::CONTROL))
        .bg(colors.hover)
}

pub(super) fn segment(name: &'static str, on: bool, colors: Colors) -> Stateful<Div> {
    div()
        .id(name)
        .h(px(28.))
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .px(px(11.))
        .rounded(px(round::inside(round::CONTROL, 3.)))
        .font_weight(FontWeight::MEDIUM)
        .when(on, |button| button.bg(colors.raised))
        .when(!on, |button| button.text_color(colors.quiet))
        .child(name)
}

fn heading(text: &'static str) -> Div {
    div()
        .mt(px(14.))
        .mb(px(6.))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}

fn capital(name: &str) -> String {
    name[..1].to_uppercase() + &name[1..]
}

/// Where a spring is after each of 60 steps of a second.
fn spring(stiffness: f32, damping: f32) -> Vec<f32> {
    let (mut at, mut speed) = (0f32, 0f32);
    let mut places = vec![0.];
    for step in 1..=480 {
        speed += ((1. - at) * stiffness - speed * damping) / 480.;
        at += speed / 480.;
        if step % 8 == 0 {
            places.push(at);
        }
    }
    places
}

impl Editor {
    pub(super) fn panel(
        &mut self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tabs = [
            ("Colors", Tab::Colors),
            ("Text", Tab::Text),
            ("Shape", Tab::Shape),
            ("Motion", Tab::Motion),
        ];
        let tabs = tabs.map(|(name, tab)| {
            segment(name, self.tab == tab, colors)
                .px(px(2.))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.tab = tab;
                    editor.last = None;
                    cx.notify();
                }))
        });
        let (name, content) = match self.tab {
            Tab::Colors => ("colors", self.colors(colors, cx)),
            Tab::Text => ("texts", self.texts(colors, cx)),
            Tab::Shape => ("shapes", self.shapes(colors, cx)),
            Tab::Motion => ("motion", self.motion(colors, cx)),
        };
        div()
            .w(px(PANEL))
            .flex_none()
            .flex()
            .flex_col()
            .rounded(px(round::PANEL))
            .bg(colors.panel)
            .p(px(12.))
            .child(segments(colors).flex_none().children(tabs))
            .child(
                div()
                    .id(name)
                    .flex_1()
                    .min_h_0()
                    .mt(px(8.))
                    .px(px(4.))
                    .overflow_y_scroll()
                    .child(div().flex().flex_col().pb(px(8.)).children(content)),
            )
            .children(self.warning(colors, cx))
    }

    fn warning(&self, colors: Colors, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        (self.tab == Tab::Colors && self.is_hard_to_read(cx)).then(|| {
            div()
                .mt(px(8.))
                .p(px(11.))
                .rounded(px(round::CONTROL))
                .bg(colors.hover)
                .child("Text is hard to read on this background.")
                .child(
                    div()
                        .id("fix")
                        .mt(px(4.))
                        .text_color(colors.accent)
                        .font_weight(FontWeight::SEMIBOLD)
                        .on_click(cx.listener(|editor, _, _, cx| editor.make_readable(cx)))
                        .child("Fix it"),
                )
        })
    }

    /// Runs `act` with where a control is dragged to.
    fn dragged<T: 'static>(
        cx: &mut Context<Self>,
        act: impl Fn(&mut Self, T, &mut Context<Self>) + 'static,
    ) -> impl Fn(T, Step, &mut Window, &mut App) + 'static {
        let editor = cx.weak_entity();
        move |at, step, _, cx| {
            let _ = editor.update(cx, |editor, cx| {
                if step == Step::Start {
                    editor.last = None;
                }
                act(editor, at, cx);
                if step == Step::End {
                    editor.last = None;
                    if editor.tab == Tab::Motion {
                        editor.replays += 1;
                    }
                    cx.notify();
                }
            });
        }
    }

    fn slider(
        &self,
        name: &'static str,
        (now, least, most): (f32, f32, f32),
        colors: Colors,
        cx: &mut Context<Self>,
        set: impl Fn(&mut Self, f32, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let act = Self::dragged(cx, move |editor, part: f32, cx| {
            set(editor, (least + part * (most - least)).round(), cx);
        });
        let part = (now - least) / (most - least);
        div()
            .mt(px(12.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().font_weight(FontWeight::MEDIUM).child(name))
                    .child(
                        div()
                            .text_color(colors.quiet)
                            .child(format!("{}", now.round())),
                    ),
            )
            .child(drag::slider(
                name,
                part,
                None,
                colors,
                self.held.clone(),
                act,
            ))
            .into_any_element()
    }

    fn colors(&mut self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let paints = [
            (Paint::Back, "Background", "Behind everything"),
            (Paint::Ink, "Text", "Numbers, titles and icons"),
            (Paint::Quiet, "Small text", "Dates and notes"),
            (Paint::Fill, "Levels", "Charts and how full it is"),
            (Paint::Accent, "Accent", "Today and what is active"),
            (Paint::Warning, "Warning", "When it is nearly full"),
        ];
        let mut lines = Vec::new();
        for (paint, name, about) in paints {
            let color = self.color(paint, cx);
            let follows = !matches!(self.paint(paint), None | Some(Color::Fixed(_)));
            let open = self.picking.is_some_and(|(picked, _)| picked == paint);
            let line = div()
                .id(name)
                .flex()
                .items_center()
                .gap(px(11.))
                .min_h(px(48.))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.picking = (!open).then_some((paint, Hsv::of(color)));
                    editor.last = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .size(px(32.))
                        .flex_none()
                        .rounded(px(round::CONTROL))
                        .bg(color)
                        .border_1()
                        .border_color(if open { colors.accent } else { colors.border }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::MEDIUM).child(name))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.5))
                                .line_height(px(16.))
                                .text_color(colors.quiet)
                                .child(about),
                        ),
                )
                .child(
                    div()
                        .id("wallpaper")
                        .flex_none()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(round::CONTROL))
                        .text_size(px(12.5))
                        .when(follows, |button| {
                            button.bg(colors.accent).text_color(colors.on_accent)
                        })
                        .when(!follows, |button| {
                            button.bg(colors.hover).text_color(colors.quiet)
                        })
                        .on_click(cx.listener(move |editor, _, _, cx| {
                            cx.stop_propagation();
                            editor.follow_wallpaper(paint, cx);
                        }))
                        .child("Wallpaper"),
                );
            lines.push(line.into_any_element());
            if let Some((_, hsv)) = self.picking.filter(|_| open) {
                lines.push(self.picker(paint, hsv, color, colors, cx));
            }
        }
        let grounds = [
            ("Wallpaper", Ground::Wallpaper),
            ("Dark", Ground::Dark),
            ("Light", Ground::Light),
        ];
        let grounds = grounds.map(|(name, ground)| {
            segment(name, self.ground == ground, colors)
                .px(px(2.))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.ground = ground;
                    cx.notify();
                }))
        });
        lines.push(heading("Preview").into_any_element());
        lines.push(segments(colors).children(grounds).into_any_element());
        lines
    }

    fn picker(
        &mut self,
        paint: Paint,
        hsv: Hsv,
        now: Hsla,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pick = move |editor: &mut Self, during, hsv: Hsv, alpha, cx: &mut Context<Self>| {
            editor.picking = Some((paint, hsv));
            editor.set_color(Some(during), paint, hsv.color(alpha), cx);
        };
        let hsv_now = move |editor: &Self| editor.picking.map_or(hsv, |(_, hsv)| hsv);
        // A fully transparent color would stay invisible whatever is picked.
        let alpha = if now.a == 0. { 1. } else { now.a };
        let shade = Self::dragged(cx, move |editor, at: gpui::Point<f32>, cx| {
            let hue = hsv_now(editor).0;
            pick(editor, "shade", Hsv(hue, at.x, 1. - at.y), alpha, cx);
        });
        let hue = Self::dragged(cx, move |editor, at: f32, cx| {
            let Hsv(_, saturation, value) = hsv_now(editor);
            pick(editor, "hue", Hsv(at, saturation, value), alpha, cx);
        });
        let opacity = Self::dragged(cx, move |editor, at: f32, cx| {
            let hsv = hsv_now(editor);
            pick(editor, "opacity", hsv, at, cx);
        });
        let across = |from: Hsla, to: Hsla| {
            linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.))
        };
        let down = linear_gradient(
            180.,
            linear_color_stop(transparent_black(), 0.),
            linear_color_stop(gpui::black(), 1.),
        );
        let pure = |hue: f32| Hsv(hue, 1., 1.).color(1.);
        let layer = |back: Background| {
            div()
                .absolute()
                .inset_0()
                .rounded(px(round::CONTROL))
                .bg(back)
        };
        let rainbow = div().h(px(12.)).flex().children((0..HUES).map(|index| {
            let at = |index: usize| pure(index as f32 / HUES as f32);
            div()
                .flex_1()
                .h_full()
                .when(index == 0, |part| part.rounded_l_full())
                .when(index + 1 == HUES, |part| part.rounded_r_full())
                .bg(across(at(index), at(index + 1)))
        }));
        let solid = hsv.color(1.);
        let fade = div()
            .h(px(12.))
            .bg(across(solid.alpha(0.), solid))
            .border_1()
            .border_color(colors.border);
        self.hex
            .update(cx, |input, _| input.placeholder = color::hex(now).into());
        div()
            .mb(px(10.))
            .child(
                div()
                    .relative()
                    .h(px(132.))
                    .cursor_crosshair()
                    .child(layer(across(white(), pure(hsv.0))))
                    .child(layer(down))
                    .child(
                        div()
                            .absolute()
                            .left(relative(hsv.1))
                            .top(relative(1. - hsv.2))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(-8.))
                                    .top(px(-8.))
                                    .size(px(16.))
                                    .rounded_full()
                                    .bg(solid)
                                    .border_2()
                                    .border_color(white())
                                    .shadow_sm(),
                            ),
                    )
                    .child(drag::area("shade", self.held.clone(), shade)),
            )
            .child(div().mt(px(6.)).child(drag::slider(
                "hue",
                hsv.0,
                Some(rainbow),
                colors,
                self.held.clone(),
                hue,
            )))
            .child(drag::slider(
                "opacity",
                now.a,
                Some(fade),
                colors,
                self.held.clone(),
                opacity,
            ))
            .child(
                div()
                    .mt(px(6.))
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .px(px(11.))
                    .rounded(px(round::CONTROL))
                    .bg(colors.hover)
                    .child(self.hex.clone()),
            )
            .into_any_element()
    }

    fn texts(&mut self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let used: SharedString = self.style.font.clone().into();
        let (fonts, chosen) = (self.fonts.clone(), used.clone());
        let list = uniform_list(
            "fonts",
            fonts.len(),
            cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                let line = |index: usize| {
                    let name: SharedString = fonts[index].clone();
                    let font = name.clone();
                    let on = name == chosen;
                    div()
                        .id(("font", index))
                        .w_full()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .px(px(10.))
                        .rounded(px(round::CONTROL))
                        .when(on, |line| {
                            line.bg(colors.accent).text_color(colors.on_accent)
                        })
                        .when(!on, |line| line.hover(|style| style.bg(colors.hover)))
                        .on_click(cx.listener(move |editor, _, _, cx| editor.set_font(&font, cx)))
                        .child(
                            div()
                                .truncate()
                                .font_family(name.clone())
                                .child(name.trim_start_matches("Trilith ").to_owned()),
                        )
                };
                range.map(line).collect::<Vec<_>>()
            }),
        )
        .h(px(240.));
        let borrowed = !self.own_fonts.contains(&used);
        let names = ["Number", "Title", "Label", "Text", "Small text"];
        let limits = [(24., 200.), (14., 44.), (10., 30.), (10., 26.), (10., 26.)];
        let roles = names.iter().zip(sample::ROLES).map(|(name, role)| {
            let kind = self.style.text(role);
            let font = kind.font.clone().unwrap_or_else(|| self.style.font.clone());
            let on = self.role == role;
            div()
                .id(*name)
                .h(px(36.))
                .flex()
                .items_center()
                .justify_between()
                .px(px(10.))
                .rounded(px(round::CONTROL))
                .when(on, |line| line.bg(colors.raised))
                .when(!on, |line| line.hover(|style| style.bg(colors.hover)))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.role = role;
                    editor.last = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .font_family(font)
                        .font_weight(kind.weight())
                        .text_size(px(kind.size.min(22.)))
                        .child(*name),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(colors.quiet)
                        .child(format!("{:.0}, {:.0}", kind.size, kind.weight)),
                )
        });
        let roles: Vec<_> = roles.collect();
        let at = sample::ROLES.iter().position(|role| *role == self.role);
        let (least, most) = limits[at.unwrap_or(0)];
        let kind = self.style.text(self.role).clone();
        let role = role_name(self.role);
        vec![
            div()
                .flex()
                .items_center()
                .justify_between()
                .mb(px(6.))
                .child(div().font_weight(FontWeight::MEDIUM).child("Font"))
                .child(
                    ui::button("add-font", "Add font", colors.hover, colors.ink)
                        .h(px(30.))
                        .on_click(cx.listener(|editor, _, _, cx| editor.add_font(cx))),
                )
                .into_any_element(),
            div()
                .id("font")
                .h(px(36.))
                .flex()
                .items_center()
                .justify_between()
                .px(px(11.))
                .rounded(px(round::CONTROL))
                .bg(colors.hover)
                .on_click(cx.listener(|editor, _, _, cx| {
                    editor.choosing_font = !editor.choosing_font;
                    cx.notify();
                }))
                .child(
                    div()
                        .truncate()
                        .font_family(used.clone())
                        .child(used.trim_start_matches("Trilith ").to_owned()),
                )
                .child(ui::icon(
                    if self.choosing_font {
                        "caret-up"
                    } else {
                        "caret-down"
                    },
                    14.,
                    colors.quiet,
                ))
                .into_any_element(),
            div()
                .when(self.choosing_font, |place| {
                    place.mt(px(4.)).occlude().child(list)
                })
                .into_any_element(),
            div()
                .mt(px(6.))
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(colors.quiet)
                .child(if borrowed {
                    "This font is only on your computer. Add its file before you share the style."
                } else {
                    "Add a TTF or OTF file to use your own font."
                })
                .into_any_element(),
            heading("Text").into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(roles)
                .into_any_element(),
            self.slider(
                "Size",
                (kind.size, least, most),
                colors,
                cx,
                move |editor, size, cx| {
                    let kind = editor.style.text(editor.role).clone();
                    editor.edit(Some("Size"), cx, |document| {
                        put(document, &["text", role, "size"], number(size));
                        if kind.line >= 4. {
                            let line = number(size * kind.line / kind.size);
                            put(document, &["text", role, "line"], line);
                        }
                    });
                },
            ),
            self.slider(
                "Weight",
                (kind.weight, 100., 900.),
                colors,
                cx,
                move |editor, weight, cx| {
                    let weight = number((weight / 100.).round() * 100.);
                    editor.edit(Some("Weight"), cx, |document| {
                        put(document, &["text", role, "weight"], weight);
                    });
                },
            ),
        ]
    }

    fn shapes(&mut self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (tile, item) = (self.style.tile.clone(), self.style.item.clone());
        let lengths = [
            ("Corners", ["tile", "radius"], tile.radius, 60.),
            ("Corners in lists", ["item", "radius"], item.radius, 20.),
            ("Space at the edge", ["tile", "padding"], tile.padding, 32.),
            ("Space between parts", ["tile", "gap"], tile.gap, 28.),
        ];
        let mut parts: Vec<_> = lengths
            .into_iter()
            .map(|(name, path, now, most)| {
                self.slider(name, (now, 0., most), colors, cx, move |editor, now, cx| {
                    editor.edit(Some(name), cx, |document| put(document, &path, number(now)));
                })
            })
            .collect();
        let switch = |name: &'static str, on: bool| {
            div()
                .id(name)
                .h(px(40.))
                .flex()
                .items_center()
                .justify_between()
                .font_weight(FontWeight::MEDIUM)
                .child(name)
                .child(ui::switch(name, on, false, colors))
        };
        let border = tile.border.is_some();
        parts.push(
            switch("Border", border)
                .mt(px(8.))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    let line = editor.color(Paint::Ink, cx).alpha(0.13);
                    editor.edit(None, cx, |document| {
                        if border {
                            if let Some(tile) = document["tile"].as_table_like_mut() {
                                tile.remove("border");
                            }
                        } else {
                            put(document, &["tile", "border"], color::hex(line));
                        }
                    });
                }))
                .into_any_element(),
        );
        parts.push(
            switch("Blur what is behind", tile.blur)
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.edit(None, cx, |document| {
                        put(document, &["tile", "blur"], !tile.blur);
                    });
                }))
                .into_any_element(),
        );
        parts.push(heading("Levels").into_any_element());
        let choice = |name: &'static str, on: bool| {
            div()
                .id(name)
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .rounded(px(round::CONTROL))
                .border_2()
                .border_color(if on { colors.accent } else { colors.hover })
                .bg(colors.hover)
        };
        for row in GAUGES.chunks(3) {
            let row = row.iter().map(|&(name, whole, line)| {
                let on = item.level == line && (tile.gauge == whole || line == Gauge::Column);
                let text = |gauge| match gauge {
                    Gauge::Fill => "fill",
                    Gauge::Pie => "pie",
                    Gauge::Column => "column",
                    Gauge::Pixels => "pixels",
                    Gauge::Line => "line",
                    Gauge::Cells => "cells",
                };
                choice(name, on)
                    .pt(px(9.))
                    .pb(px(4.))
                    .on_click(cx.listener(move |editor, _, _, cx| {
                        editor.edit(None, cx, |document| {
                            put(document, &["tile", "gauge"], text(whole));
                            put(document, &["item", "level"], text(line));
                        });
                        editor.replays += 1;
                    }))
                    .child(gauge(name, colors))
                    .child(div().text_size(px(12.5)).child(capital(name)))
            });
            let row: Vec<_> = row.collect();
            parts.push(
                div()
                    .flex()
                    .gap(px(6.))
                    .mb(px(6.))
                    .children(row)
                    .into_any_element(),
            );
        }
        parts.push(heading("Icons").into_any_element());
        let icons = ICONS.map(|(name, weight)| {
            choice(name, self.style.icons == weight)
                .py(px(7.))
                .on_click(cx.listener(move |editor, _, _, cx| {
                    editor.edit(None, cx, |document| put(document, &["icons"], name));
                }))
                .child(
                    svg()
                        .path(assets::icon("cloud", weight))
                        .size(px(22.))
                        .text_color(colors.ink),
                )
        });
        parts.push(div().flex().gap(px(5.)).children(icons).into_any_element());
        parts
    }

    fn motion(&mut self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let motion = self.style.motion;
        let bounce = |stiffness: f32, damping: f32| {
            (1. - damping / (2. * stiffness.max(1.).sqrt())).clamp(0., MOST_BOUNCE)
        };
        let set = |editor: &mut Self, name, stiffness: f32, bounce: f32, cx: &mut Context<Self>| {
            let damping = 2. * stiffness.sqrt() * (1. - bounce);
            editor.edit(Some(name), cx, |document| {
                put(document, &["motion", "stiffness"], number(stiffness));
                let damping = f64::from((damping * 10.).round()) / 10.;
                put(document, &["motion", "damping"], damping);
            });
        };
        let places = spring(motion.stiffness, motion.damping);
        let line = canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, (), window, _| {
                let place = |index: usize, value: f32| {
                    point(
                        bounds.origin.x + bounds.size.width * (index as f32 / 60.),
                        bounds.origin.y + bounds.size.height * (1. - value / 1.65),
                    )
                };
                let goal = Bounds::new(place(0, 1.), gpui::size(bounds.size.width, px(1.)));
                window.paint_quad(gpui::fill(goal, colors.border));
                let mut path = PathBuilder::stroke(px(2.5));
                path.move_to(place(0, 0.));
                for (index, value) in places.iter().enumerate().skip(1) {
                    path.line_to(place(index, *value));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, colors.accent);
                }
            },
        )
        .size_full();
        let now = bounce(motion.stiffness, motion.damping);
        vec![
            div()
                .h(px(130.))
                .p(px(12.))
                .rounded(px(round::CONTROL))
                .bg(colors.hover)
                .child(line)
                .into_any_element(),
            self.slider(
                "Speed",
                (motion.stiffness, 60., 900.),
                colors,
                cx,
                move |editor, stiffness, cx| {
                    let motion = editor.style.motion;
                    let bounce = bounce(motion.stiffness, motion.damping);
                    set(editor, "Speed", stiffness, bounce, cx);
                },
            ),
            self.slider(
                "Bounce",
                (now * 100., 0., MOST_BOUNCE * 100.),
                colors,
                cx,
                move |editor, bounce, cx| {
                    let stiffness = editor.style.motion.stiffness;
                    set(editor, "Bounce", stiffness, bounce / 100., cx);
                },
            ),
            div()
                .mt(px(14.))
                .flex()
                .child(
                    ui::button("replay", "Replay", colors.hover, colors.ink).on_click(cx.listener(
                        |editor, _, _, cx| {
                            editor.replays += 1;
                            cx.notify();
                        },
                    )),
                )
                .into_any_element(),
        ]
    }
}

fn gauge(name: &'static str, colors: Colors) -> impl IntoElement {
    let (lit, all) = (colors.ink, colors.ink.opacity(0.22));
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, _| {
            let mut draw = |[x, y, w, h]: [f32; 4], color: Hsla| {
                let at = bounds.origin + point(px(x), px(y));
                let area = Bounds::new(at, gpui::size(px(w), px(h)));
                window.paint_quad(gpui::fill(area, color));
            };
            match name {
                "fill" => {
                    draw([9., 0., 28., 26.], all);
                    draw([9., 9., 28., 17.], lit);
                }
                "column" => {
                    for (x, height) in [(6., 12.), (15., 20.), (24., 7.), (33., 16.)] {
                        draw([x, 0., 7., 26.], all);
                        draw([x, 26. - height, 7., height], lit);
                    }
                }
                "pixels" => {
                    for index in 0..6u8 {
                        let height = if index < 4 { 16. } else { 4. };
                        let x = 1. + f32::from(index) * 7.5;
                        draw([x, 24. - height, 5.5, height], lit);
                    }
                }
                "line" => {
                    draw([1., 13., 44., 1.], all);
                    draw([1., 12., 28., 2.5], lit);
                }
                "cells" => {
                    for index in 0..8u8 {
                        let x = 1. + f32::from(index) * 5.6;
                        draw([x, 8., 4., 11.], if index < 5 { lit } else { all });
                    }
                }
                _ => {
                    let center = bounds.origin + point(px(23.), px(13.));
                    for (part, color) in [(1., all), (0.7, lit)] {
                        let mut path = PathBuilder::fill();
                        path.move_to(center);
                        for step in 0..=40u8 {
                            let turn = f32::from(step) / 40. * part * std::f32::consts::TAU;
                            let edge = point(px(turn.sin() * 13.), px(turn.cos() * -13.));
                            path.line_to(center + edge);
                        }
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, color);
                        }
                    }
                }
            }
        },
    )
    .w(px(46.))
    .h(px(26.))
}
