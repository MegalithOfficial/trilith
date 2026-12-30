use super::*;
use crate::ui::{Tip, icon};
use gpui::{AnyElement, Div, FontWeight};
use trilith_runtime::manifest::Size;

const PAD: f32 = 16.;
const LOOK: f32 = 58.;
const LEFT: f32 = 0.56;

pub(super) fn heading(text: &'static str) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text)
}

impl Shell {
    pub(super) fn inspector(
        &mut self,
        slot: &Slot,
        width: f32,
        can_grow: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.colors;
        let is_large = self.large && can_grow;
        let item = self.item(&slot.id);
        let known = item.map(|item| (item.manifest.clone(), item.looks.clone()));
        let name = known.as_ref().map(|(manifest, _)| manifest.name.clone());
        let name = name.unwrap_or_else(|| slot.id.clone());
        let inner = width - 2. * PAD - 2.;
        let content = match known {
            None => div()
                .child(
                    div()
                        .mb(px(14.))
                        .text_color(colors.quiet)
                        .child("This widget isn't installed any more."),
                )
                .child(self.remover(slot, cx)),
            Some((manifest, looks)) if is_large => {
                let left = (inner * LEFT).floor();
                let right = inner - left - 28.;
                let options = self.options_of(slot, &manifest, left, window, cx);
                let looks_width = if options.is_some() { right } else { left };
                let dresses = self.looks(slot, &manifest, &looks, looks_width, cx);
                let can = section("What it can do").child(info::grants(&manifest, colors));
                // The options get the wide side, or the looks if there are none.
                let (wide, narrow) = match options {
                    Some(options) => ([Some(options), Some(can)], dresses),
                    None => ([Some(dresses), None], can),
                };
                div().children(self.trouble(slot, cx)).child(
                    div()
                        .flex()
                        .gap(px(28.))
                        .child(
                            div()
                                .w(px(left))
                                .flex_none()
                                .children(wide.into_iter().flatten()),
                        )
                        .child(
                            div()
                                .w(px(right))
                                .flex_none()
                                .children(self.sizes(slot, &manifest, &looks, cx))
                                .children(self.places(slot, cx))
                                .child(narrow)
                                .child(self.about_line(&manifest, cx))
                                .child(self.remover(slot, cx)),
                        ),
                )
            }
            Some((manifest, looks)) => div()
                .children(self.trouble(slot, cx))
                .children(self.sizes(slot, &manifest, &looks, cx))
                .children(self.places(slot, cx))
                .children(self.options_of(slot, &manifest, inner, window, cx))
                .child(self.looks(slot, &manifest, &looks, inner, cx))
                .child(self.grants_fold(&manifest, cx))
                .child(self.about_line(&manifest, cx))
                .child(self.remover(slot, cx)),
        };
        let share = self
            .motion
            .appear(&format!("inspect {} {is_large}", slot.instance));
        div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(round::PANEL))
            .border_1()
            .border_color(colors.border)
            .bg(colors.panel)
            .overflow_hidden()
            .occlude()
            .child(self.inspector_head(name, is_large, can_grow, cx))
            .child(
                div()
                    .id(SharedString::from(format!("inspector {}", slot.instance)))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(PAD))
                    .pb(px(PAD))
                    .child(content.w(px(inner)).opacity(share)),
            )
            .into_any_element()
    }

    fn inspector_head(
        &self,
        name: String,
        is_large: bool,
        can_grow: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.colors;
        let tip = |button: gpui::Stateful<Div>, text: &'static str| {
            button.tooltip(move |_, cx| cx.new(|_| Tip(text.into())).into())
        };
        let step = |name: &str, by: isize, text, cx: &mut Context<Self>| {
            tip(map::small_icon(name, colors), text)
                .on_click(cx.listener(move |shell, _, _, cx| shell.step(by, cx)))
        };
        let grow = can_grow.then(|| {
            let (picture, text) = match is_large {
                true => ("arrows-in-simple", "Smaller"),
                false => ("arrows-out-simple", "More room"),
            };
            tip(map::small_icon(picture, colors), text).on_click(cx.listener(|shell, _, _, cx| {
                shell.large = !shell.large;
                cx.notify();
            }))
        });
        div()
            .h(px(54.))
            .flex_none()
            .pl(px(PAD))
            .pr(px(12.))
            .flex()
            .items_center()
            .gap(px(2.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name),
            )
            .child(step("caret-left", -1, "Previous widget", cx))
            .child(step("caret-right", 1, "Next widget", cx))
            .children(grow)
            .child(
                tip(map::small_icon("x", colors), "Back to the desktop")
                    .on_click(cx.listener(|shell, _, _, cx| shell.choose(None, cx))),
            )
    }

    fn sizes(
        &self,
        slot: &Slot,
        manifest: &Manifest,
        looks: &[Look],
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let colors = self.colors;
        let look = looks.iter().find(|look| look.is_on(slot));
        let sizes = look.map_or(&manifest.sizes, |look| &look.sizes);
        if sizes.len() < 2 {
            return None;
        }
        let now = desk::size_of(slot, Some(manifest));
        let buttons: Vec<_> = sizes
            .iter()
            .map(|size| {
                let (size, on) = (*size, *size == now);
                let fits = desk::room(&slot.instance, &[size], cx).is_some();
                let ink = if on { colors.ink } else { colors.quiet };
                let instance = slot.instance.clone();
                size_button(size, on, ink, colors)
                    .when(!fits, |button| {
                        button.opacity(0.4).tooltip(move |_, cx| {
                            let text = format!("No room for {} where it is", written(size));
                            cx.new(|_| Tip(text.into())).into()
                        })
                    })
                    .when(fits && !on, |button| {
                        button
                            .hover(|style| style.bg(colors.hover))
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.edit_slot(&instance, None, cx, |slot| {
                                    slot.size = Some(size.to_string());
                                });
                            }))
                    })
            })
            .collect();
        Some(section("Size").child(div().flex().flex_wrap().gap(px(6.)).children(buttons)))
    }

    fn places(&mut self, slot: &Slot, cx: &mut Context<Self>) -> Option<Div> {
        let colors = self.colors;
        let desk = cx.global::<Desk>();
        if desk.screens.len() < 2 {
            return None;
        }
        let here = desk.screen_of(slot).map(|screen| screen.name.clone());
        let screens: Vec<_> = desk
            .screens
            .iter()
            .map(|screen| screen.name.clone())
            .collect();
        let buttons = screens.into_iter().map(|name| {
            let on = Some(&name) == here.as_ref();
            let (instance, to) = (slot.instance.clone(), name.clone());
            let id = SharedString::from(format!("to {name}"));
            let back = if on { colors.raised } else { colors.hover };
            let button = ui::button(id, name, back, colors.ink).h(px(32.));
            button.when(!on, |button| {
                button.on_click(cx.listener(move |shell, _, _, cx| {
                    shell.move_to(&instance, &to, cx);
                }))
            })
        });
        let buttons: Vec<_> = buttons.collect();
        Some(section("Screen").child(div().flex().flex_wrap().gap(px(6.)).children(buttons)))
    }

    fn looks(
        &mut self,
        slot: &Slot,
        manifest: &Manifest,
        looks: &[Look],
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let worn = looks.iter().find(|look| look.is_on(slot)).cloned();
        let instance = slot.instance.clone();
        let (now, sizes) = (desk::size_of(slot, Some(manifest)), manifest.sizes.clone());
        let grid = self.look_grid(
            &slot.id,
            worn.as_ref(),
            looks,
            width,
            cx,
            move |shell, look, cx| {
                let wanted = match look.design.is_some() || look.sizes.contains(&now) {
                    true => &look.sizes,
                    false => &sizes,
                };
                let Some(size) = desk::room(&instance, wanted, cx) else {
                    let text = format!("There is no room for {} where it is", look.name);
                    return shell.say(text, cx);
                };
                shell.edit_slot(&instance, None, cx, |slot| {
                    look.put_on(slot);
                    slot.size = Some(size.to_string());
                });
            },
        );
        let usual = &cx.global::<Desk>().config.style;
        let other = slot.style.clone().filter(|style| style != usual);
        let everywhere = other.filter(|_| slot.design.is_none()).map(|style| {
            let text = format!("Use {} for every widget", self.dress_name(&style));
            self.button("everywhere", text)
                .mt(px(10.))
                .justify_center()
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.wear_everywhere(style.clone(), cx);
                }))
        });
        section("Look").child(grid).children(everywhere)
    }

    pub(super) fn look_grid(
        &mut self,
        id: &str,
        worn: Option<&Look>,
        looks: &[Look],
        width: f32,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &Look, &mut Context<Self>) + 'static,
    ) -> Div {
        let colors = self.colors;
        let desk = cx.global::<Desk>();
        let (usual, dark) = (desk.config.style.clone(), desk.is_mostly_dark());
        let index = self.items.iter().position(|item| item.manifest.id == id);
        let pick = Rc::new(pick);
        let columns = (((width + 8.) / 96.) as u16).max(2);
        let wide = (width - 8. * f32::from(columns - 1)) / f32::from(columns);
        let mut cards = Vec::new();
        for look in looks {
            let sizes = look.sizes.iter().copied();
            let least = sizes.min_by_key(|size| u16::from(size.columns) * u16::from(size.rows));
            let Some(size) = least else {
                continue;
            };
            let on = worn == Some(look);
            let (across, down) = (config::width(size), config::height(size));
            let how = Preview {
                size,
                scale: ((wide - 16.) / across).min((LOOK - 12.) / down),
                dark,
                index: index.unwrap_or(0),
            };
            let mut slot = Slot::new(id, (0, 0));
            look.put_on(&mut slot);
            let place = format!("look {id} {:?} {:?}", look.design, look.style);
            let tile = self.previews.get(place.clone(), &slot, &usual, how, cx);
            let tile = tile.map(|tile| {
                div()
                    .w(px(across * how.scale))
                    .h(px(down * how.scale))
                    .opacity(self.motion.appear(&format!("ready {place}")))
                    .child(tile)
            });
            let ring = if on {
                colors.accent
            } else {
                gpui::transparent_black()
            };
            let (pick, picked) = (pick.clone(), look.clone());
            cards.push(
                div()
                    .relative()
                    .min_w_0()
                    .child(
                        div()
                            .relative()
                            .h(px(LOOK))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.backdrop((wide, LOOK), round::CONTROL))
                            .children(tile)
                            .child(
                                div()
                                    .absolute()
                                    .inset(px(-3.))
                                    .rounded(px(round::around(round::CONTROL, 3.)))
                                    .border_2()
                                    .border_color(ring),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .truncate()
                            .text_center()
                            .text_size(px(12.5))
                            .line_height(px(17.))
                            .text_color(if on { colors.ink } else { colors.quiet })
                            .child(look.name.clone()),
                    )
                    .child(
                        shield(SharedString::from(place))
                            .rounded(px(round::CONTROL))
                            .when(!on, |card| {
                                card.hover(|style| style.bg(colors.hover))
                                    .on_click(cx.listener(move |shell, _, _, cx| {
                                        pick(shell, &picked, cx);
                                        cx.notify();
                                    }))
                            }),
                    ),
            );
        }
        div()
            .grid()
            .grid_cols(columns)
            .gap_x(px(8.))
            .gap_y(px(10.))
            .children(cards)
    }

    fn options_of(
        &mut self,
        slot: &Slot,
        manifest: &Manifest,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if manifest.settings.is_empty() {
            return None;
        }
        let rows = self.settings(slot, manifest, width, window, cx);
        Some(section("Options").child(rows))
    }

    fn grants_fold(&mut self, manifest: &Manifest, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let open = self.options.grants;
        let share = match open {
            true => self.motion.appear("grants"),
            false => {
                self.motion.forget("grants");
                0.
            }
        };
        div()
            .mt(px(14.))
            .border_t_1()
            .border_color(colors.border)
            .child(
                div()
                    .id("grants")
                    .h(px(44.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.options.grants = !shell.options.grants;
                        cx.notify();
                    }))
                    .child(heading("What it can do"))
                    .child(icon(
                        if open { "caret-down" } else { "caret-right" },
                        13.,
                        colors.quiet,
                    )),
            )
            .when(open, |fold| {
                fold.child(
                    div()
                        .pb(px(14.))
                        .opacity(share)
                        .child(info::grants(manifest, colors)),
                )
            })
    }

    fn about_line(&self, manifest: &Manifest, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let id = manifest.id.clone();
        div().border_t_1().border_color(colors.border).child(
            div()
                .id("about")
                .h(px(44.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.open_info(Info::widget(&id, None), cx);
                }))
                .child(heading("About this widget"))
                .child(icon("caret-right", 13., colors.quiet)),
        )
    }

    fn remover(&self, slot: &Slot, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let instance = slot.instance.clone();
        div().pt(px(10.)).flex().child(
            ui::button("remove", "Remove from desktop", colors.hover, colors.danger)
                .flex_1()
                .justify_center()
                .on_click(cx.listener(move |shell, _, _, cx| shell.remove(&instance, cx))),
        )
    }

    fn trouble(&self, slot: &Slot, cx: &mut Context<Self>) -> Option<Div> {
        let colors = self.colors;
        let open = cx.global::<Desk>().open.get(&slot.instance);
        let reason = match open {
            Some(open) => open.tile.read(cx).problem()?.to_owned(),
            None => "It didn't start.".into(),
        };
        let name = slot.instance.clone();
        Some(
            div()
                .mb(px(16.))
                .p(px(12.))
                .rounded(px(round::CONTROL))
                .bg(colors.danger.opacity(0.12))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.danger)
                        .child("It stopped"),
                )
                .child(div().line_clamp(6).child(reason))
                .child(div().mt(px(10.)).flex().child(
                    self.button("restart", "Start again").on_click(cx.listener(
                        move |_, _, _, cx| {
                            desk::restart(&name, cx);
                            cx.notify();
                        },
                    )),
                )),
        )
    }
}

fn section(name: &'static str) -> Div {
    div()
        .mb(px(18.))
        .flex()
        .flex_col()
        .child(heading(name).mb(px(9.)))
}

pub(super) fn written(size: Size) -> String {
    size.to_string().replace('x', "×")
}

pub(super) fn size_button(
    size: Size,
    on: bool,
    ink: gpui::Hsla,
    colors: Colors,
) -> gpui::Stateful<Div> {
    div()
        .id(SharedString::from(format!("size {size}")))
        .w(px(51.))
        .h(px(58.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .rounded(px(round::CONTROL))
        .bg(if on {
            colors.raised
        } else {
            gpui::transparent_black()
        })
        .child(
            div()
                .h(px(28.))
                .flex()
                .items_center()
                .child(map::shape_of(size, 5., ink)),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(14.))
                .text_color(ink)
                .child(written(size)),
        )
}
