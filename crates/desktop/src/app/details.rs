use super::*;
use crate::{config, desk::looks::Preview, ui::icon};
use gpui::{AnyElement, Div, FontWeight, ObjectFit, Stateful, img, rgb, rgba, white};
use trilith_runtime::manifest::{Kind, Size};

const STAGE: f32 = 320.;
const CORNER: f32 = 14.;
const SLOW: f32 = 0.2;
const LOOK: (f32, f32) = (100., 84.);

fn heading(text: &'static str) -> Div {
    div()
        .text_size(px(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

pub(super) fn panel(colors: Colors) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .mr(px(12.))
        .mb(px(12.))
        .bg(colors.panel)
        .relative()
        .overflow_hidden()
        .flex()
        .flex_col()
}

/// Makes the panel round, on top of what is in it. GPUI clips to rectangles, so
/// the corners are covered up instead.
pub(super) fn corners(colors: Colors) -> [Div; 2] {
    let around = div()
        .absolute()
        .inset(px(-CORNER))
        .rounded(px(CORNER * 2.))
        .border(px(CORNER))
        .border_color(colors.floor);
    let line = div()
        .absolute()
        .inset_0()
        .rounded(px(CORNER))
        .border_1()
        .border_color(colors.border);
    [around, line]
}

fn bar(controls: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div()
        .absolute()
        .flex()
        .gap(px(2.))
        .p(px(4.))
        .rounded(px(12.))
        .bg(rgba(0x000000a0))
        .block_mouse_except_scroll()
        .children(controls)
}

fn pill(name: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let name = name.into();
    div()
        .id(name.clone())
        .h(px(32.))
        .flex()
        .items_center()
        .px(px(13.))
        .rounded(px(9.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on { rgb(0x17181a) } else { rgb(0xffffff) })
        .when(on, |pill| pill.bg(rgb(0xffffff)))
        .when(!on, |pill| pill.hover(|style| style.bg(rgba(0xffffff30))))
        .child(name)
}

pub(super) fn paragraphs(text: &str) -> impl Iterator<Item = String> {
    text.split("\n\n")
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|part| !part.is_empty())
}

pub(super) fn grants(manifest: &Manifest, colors: Colors) -> Div {
    let can = manifest.permissions.describe();
    let grant = |name: &str, text: String| {
        div()
            .flex()
            .gap(px(11.))
            .child(
                div()
                    .h(px(21.))
                    .flex()
                    .items_center()
                    .child(icon(name, 16., colors.accent)),
            )
            .child(div().flex_1().min_w_0().child(text))
    };
    let can: Vec<_> = if can.is_empty() {
        let text = "Only show things. It can't reach your files, the web or anything \
                        about your computer.";
        vec![grant("lock", text.into())]
    } else {
        can.into_iter()
            .map(|access| {
                let name = match access.kind {
                    Kind::Web => "globe",
                    Kind::Account => "key",
                    Kind::Computer => "cpu",
                    Kind::Media => "play",
                    Kind::Notify => "bell",
                };
                grant(name, access.text)
            })
            .collect()
    };
    div().flex().flex_col().gap(px(7.)).children(can)
}

fn memory(bytes: usize) -> String {
    format!("{:.1} MB", bytes as f64 / 1e6)
}

fn age(age: Duration) -> String {
    let seconds = age.as_secs();
    let (number, unit) = match seconds {
        0..60 => return "Less than a minute".into(),
        60..3600 => (seconds / 60, "minute"),
        3600..86400 => (seconds / 3600, "hour"),
        _ => (seconds / 86400, "day"),
    };
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {unit}{more}")
}

impl Shell {
    pub(super) fn details(
        &mut self,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel = panel(colors);
        let Some(slot) = self.slot().cloned() else {
            return panel
                .items_center()
                .justify_center()
                .gap(px(6.))
                .child(heading("Nothing is installed yet"))
                .child(
                    div()
                        .text_color(colors.quiet)
                        .child("Install a widget with: trilith install <folder>"),
                )
                .children(corners(colors))
                .into_any_element();
        };
        let item = self.item(&slot.id);
        let Some((manifest, looks)) = item.map(|item| (item.manifest.clone(), item.looks.clone()))
        else {
            return panel
                .items_center()
                .justify_center()
                .gap(px(14.))
                .child(heading("This widget isn't installed any more"))
                .child(
                    self.button("remove", "Remove from desktop", colors.hover, colors.ink)
                        .on_click(cx.listener(|shell, _, _, cx| shell.remove(cx))),
                )
                .children(corners(colors))
                .into_any_element();
        };
        let stage = self.stage(&slot, &manifest, &looks, window, cx);
        let content = div()
            .px(px(28.))
            .py(px(22.))
            .flex()
            .items_start()
            .gap(px(40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(30.))
                            .line_height(px(36.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(manifest.name.clone()),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .text_color(colors.quiet)
                            .child(manifest.about.clone()),
                    )
                    .children(self.trouble(colors, cx))
                    .children(
                        paragraphs(&manifest.description)
                            .map(|text| div().mt(px(10.)).max_w(px(620.)).child(text)),
                    )
                    .child(self.looks(&slot, &manifest, &looks, colors, cx))
                    .child(self.settings(&slot, &manifest, colors, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pt(px(6.))
                    .child(self.facts(&manifest, colors, cx))
                    .child(self.actions(&manifest, colors, cx)),
            );
        panel
            .child(
                div()
                    .id("details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(stage)
                    .child(content),
            )
            .children(corners(colors))
            .into_any_element()
    }

    /// Where it is among the widgets, which decides on its colours.
    fn index(&self, cx: &App) -> usize {
        let pages = self.pages(cx);
        let at = pages
            .iter()
            .position(|page| Some(page) == self.page.as_ref());
        at.unwrap_or(0)
    }

    /// The widget as large as it is on the desktop, if there is room.
    fn stage(
        &mut self,
        slot: &Slot,
        manifest: &Manifest,
        looks: &[Look],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let desk = cx.global::<Desk>();
        let (usual, dark) = (desk.config.style.clone(), desk.is_mostly_dark());
        let behind = desk.palette.tiles[1].back;
        let size = desk::size_of(slot, Some(manifest));
        let (width, height) = (config::width(size), config::height(size));
        let room = f32::from(window.viewport_size().width) - 264. - 100.;
        let how = Preview {
            size,
            scale: ((STAGE - 48.) / height).min(room / width).min(1.),
            dark,
            index: self.index(cx),
        };
        let tile = self.previews.get("stage".into(), slot, &usual, how, cx);
        let problem = self.previews.problem("stage").map(|problem| {
            div()
                .max_w(px(520.))
                .p(px(16.))
                .rounded(px(12.))
                .bg(rgba(0x000000d9))
                .text_color(white())
                .line_clamp(6)
                .child(format!("It can't be shown: {problem}"))
        });
        let mut motion = Vec::new();
        if let Some(tile) = &tile {
            let speed = if self.slow { SLOW } else { 1. };
            tile.update(cx, |tile, cx| tile.set_speed(speed, cx));
            if tile.read(cx).moves() {
                let again = tile.clone();
                motion.push(
                    pill("Replay", false).on_click(cx.listener(move |_, _, _, cx| {
                        again.update(cx, |tile, cx| tile.replay(cx));
                    })),
                );
                motion.push(pill("Slow motion", self.slow).on_click(cx.listener(
                    |shell, _, _, cx| {
                        shell.slow = !shell.slow;
                        cx.notify();
                    },
                )));
            }
        }
        let fate = self.fate(manifest, size, cx);
        // The one from before may have had another size.
        let tile = tile.map(|tile| {
            let (size, scale) = (tile.read(cx).size, tile.read(cx).scale);
            div()
                .w(px(config::width(size) * scale))
                .h(px(config::height(size) * scale))
                .overflow_hidden()
                .child(tile)
        });
        let sizes = looks
            .iter()
            .find(|look| look.is_on(slot))
            .map_or(&manifest.sizes, |look| &look.sizes);
        let sizes: Vec<_> = sizes
            .iter()
            .map(|other| self.size(*other, *other == size, cx))
            .collect();
        div()
            .h(px(STAGE))
            .flex_none()
            .relative()
            .bg(behind)
            .overflow_hidden()
            .children(self.picture.clone().map(|picture| {
                img(picture)
                    .absolute()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
            }))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(tile)
                    .children(problem),
            )
            .child(div().absolute().size_full().block_mouse_except_scroll())
            .when(!motion.is_empty(), |stage| {
                stage.child(bar(motion).left(px(16.)).bottom(px(16.)))
            })
            .when(sizes.len() > 1, |stage| {
                stage.child(bar(sizes).right(px(16.)).bottom(px(16.)))
            })
            .children(fate.map(|fate| fate.right(px(16.)).top(px(16.))))
    }

    /// What can become of a widget that looks different on the desktop.
    fn fate(&self, manifest: &Manifest, size: Size, cx: &mut Context<Self>) -> Option<Div> {
        let Some(Page::Placed(name)) = &self.page else {
            return None;
        };
        if !self.is_changed(manifest) {
            return None;
        }
        let name = name.clone();
        let alike = self.alike(cx);
        let apply = if alike.len() > 1 {
            pill("Apply", true)
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.applying = match shell.applying {
                        Some(_) => None,
                        None => Some([name.clone()].into()),
                    };
                    cx.notify();
                }))
                .into_any_element()
        } else if desk::room(&name, &[size], cx).is_some() {
            pill("Apply", true)
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.apply(&[name.clone()].into(), cx);
                }))
                .into_any_element()
        } else {
            div()
                .px(px(13.))
                .text_color(white())
                .child(format!("No room for {size} where it is"))
                .into_any_element()
        };
        let reset = pill("Reset", false).on_click(cx.listener(|shell, _, _, cx| shell.reset(cx)));
        let buttons = bar([apply, reset.into_any_element()]).items_center();
        let Some(chosen) = &self.applying else {
            return Some(buttons);
        };
        let choice = self.choice(manifest, size, &alike, chosen, cx);
        Some(
            div()
                .absolute()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(8.))
                .child(buttons.relative())
                .child(choice),
        )
    }

    /// Asks which of several widgets of the same kind to change.
    fn choice(
        &self,
        manifest: &Manifest,
        size: Size,
        alike: &[Slot],
        chosen: &BTreeSet<String>,
        cx: &mut Context<Self>,
    ) -> Div {
        let looks = self.item(&manifest.id).map(|item| &item.looks);
        let row = |id: String, text: String, note: Option<String>, on: bool| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(9.))
                .hover(|style| style.bg(rgba(0xffffff24)))
                .child(
                    div()
                        .size(px(18.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(5.))
                        .when(on, |square| {
                            square
                                .bg(white())
                                .child(icon("check", 13., rgb(0x17181a).into()))
                        })
                        .when(!on, |square| {
                            square.border(px(1.5)).border_color(rgba(0xffffffa0))
                        }),
                )
                .child(div().child(text))
                .children(note.map(|note| div().text_color(rgba(0xffffffb0)).child(note)))
        };
        let everything: BTreeSet<_> = alike.iter().map(|slot| slot.instance.clone()).collect();
        let all = *chosen == everything;
        let rows: Vec<_> = alike
            .iter()
            .map(|slot| {
                let name = slot.instance.clone();
                let now = desk::size_of(slot, Some(manifest));
                let look = looks.and_then(|looks| looks.iter().find(|look| look.is_on(slot)));
                let place = desk::whereabouts(slot, cx);
                let text = match look {
                    Some(look) => format!("{place}, {} {now}", look.name),
                    None => format!("{place}, {now}"),
                };
                let fits = desk::room(&name, &[size], cx).is_some();
                let note = (!fits).then(|| format!("no room for {size}"));
                let on = chosen.contains(&name);
                row(format!("apply {name}"), text, note, on).on_click(cx.listener(
                    move |shell, _, _, cx| {
                        if let Some(chosen) = &mut shell.applying
                            && !chosen.remove(&name)
                        {
                            chosen.insert(name.clone());
                        }
                        cx.notify();
                    },
                ))
            })
            .collect();
        let every = row("apply all".into(), "All".into(), None, all).on_click(cx.listener(
            move |shell, _, _, cx| {
                shell.applying = Some(if all {
                    BTreeSet::new()
                } else {
                    everything.clone()
                });
                cx.notify();
            },
        ));
        let count = chosen.len();
        let text = match count {
            0 => "Choose at least one".to_owned(),
            1 => "Apply to 1 widget".to_owned(),
            _ => format!("Apply to {count} widgets"),
        };
        let chosen = chosen.clone();
        div()
            .p(px(6.))
            .rounded(px(14.))
            .bg(rgba(0x000000d9))
            .text_color(white())
            .block_mouse_except_scroll()
            .flex()
            .flex_col()
            .child(every)
            .child(
                div()
                    .id("alike")
                    // The stage has only so much room.
                    .max_h(px(136.))
                    .overflow_y_scroll()
                    .children(rows),
            )
            .child(
                pill(text, count > 0)
                    .mt(px(6.))
                    .justify_center()
                    .when(count > 0, |button| {
                        button.on_click(cx.listener(move |shell, _, _, cx| {
                            shell.apply(&chosen, cx);
                        }))
                    }),
            )
    }

    fn size(&self, size: Size, on: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        pill(size.to_string(), on).when(!on, |pill| {
            pill.on_click(cx.listener(move |shell, _, _, cx| {
                shell.change(cx, |slot| slot.size = Some(size.to_string()));
            }))
        })
    }

    fn trouble(&self, colors: Colors, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let Some(Page::Placed(name)) = self.page.clone() else {
            return None;
        };
        let open = cx.global::<Desk>().open.get(&name)?;
        let reason = open.tile.read(cx).problem()?.to_owned();
        Some(
            div()
                .mt(px(16.))
                .p(px(14.))
                .rounded(px(12.))
                .bg(colors.danger.opacity(0.12))
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors.danger)
                                .child("It stopped"),
                        )
                        .child(div().line_clamp(6).child(reason)),
                )
                .child(
                    self.button("restart", "Start again", colors.hover, colors.ink)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            desk::restart(&name, cx);
                            cx.notify();
                        })),
                ),
        )
    }

    fn looks(
        &mut self,
        slot: &Slot,
        manifest: &Manifest,
        looks: &[Look],
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let desk = cx.global::<Desk>();
        let (usual, back) = (desk.config.style.clone(), desk.palette.tiles[1].back);
        let index = self.index(cx);
        let looks: Vec<_> = looks
            .iter()
            .map(|look| {
                let on = look.is_on(slot);
                // It stays as large as it is if the look can fill that.
                let now = desk::size_of(slot, Some(manifest));
                let same = look.sizes.contains(&now);
                let chosen = if same { now } else { look.sizes[0] };
                let size = look
                    .sizes
                    .iter()
                    .min_by_key(|size| u16::from(size.columns) * u16::from(size.rows));
                let size = *size.expect("manifests are checked for it");
                let (width, height) = (config::width(size), config::height(size));
                let how = Preview {
                    size,
                    scale: ((LOOK.0 - 18.) / width).min((LOOK.1 - 18.) / height),
                    dark: true,
                    index,
                };
                let mut worn = Slot::new(&slot.id, (0, 0));
                look.put_on(&mut worn);
                let place = format!("look {} {:?} {:?}", slot.id, look.design, look.style);
                let tile = self.previews.get(place, &worn, &usual, how, cx);
                let picture = div()
                    .w(px(LOOK.0))
                    .h(px(LOOK.1))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(13.))
                    .bg(back)
                    .children(tile.map(|tile| {
                        div()
                            .w(px(width * how.scale))
                            .h(px(height * how.scale))
                            .overflow_hidden()
                            .child(tile)
                    }));
                let look = look.clone();
                div()
                    .id(SharedString::from(format!(
                        "{:?}{:?}",
                        look.design, look.style
                    )))
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .p(px(3.))
                            .rounded(px(18.))
                            .border_2()
                            .border_color(if on {
                                colors.accent
                            } else {
                                gpui::transparent_black()
                            })
                            .child(picture),
                    )
                    .child(div().mt(px(3.)).text_size(px(14.)).child(look.name.clone()))
                    .when(!on, |choice| {
                        choice.on_click(cx.listener(move |shell, _, _, cx| {
                            shell.change(cx, |slot| {
                                look.put_on(slot);
                                slot.size = Some(chosen.to_string());
                            });
                        }))
                    })
                    .child(div().absolute().size_full())
            })
            .collect();
        div()
            .mt(px(16.))
            .ml(px(-5.))
            .flex()
            .flex_wrap()
            .gap(px(10.))
            .children(looks)
    }

    fn settings(
        &self,
        slot: &Slot,
        manifest: &Manifest,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let line = |label: SharedString, note: SharedString| {
            div()
                .min_h(px(46.))
                .py(px(6.))
                .flex()
                .items_center()
                .gap(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(label)
                        .when(!note.is_empty(), |label| {
                            label.child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(17.))
                                    .text_color(colors.quiet)
                                    .child(note),
                            )
                        }),
                )
        };
        let mut lines = Vec::new();
        for (name, declared) in &manifest.settings {
            let (label, note) = (declared.label.clone().into(), declared.note.clone().into());
            let Some(now) = looks::setting(manifest, slot, name) else {
                continue;
            };
            if let Setting::Toggle(on) = now {
                let slides = self.flipped.as_ref() == Some(name);
                let name = name.clone();
                lines.push(
                    line(label, note)
                        .id(SharedString::from(format!("setting {name}")))
                        .child(ui::switch(&name, on, slides, colors))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.flipped = Some(name.clone());
                            shell.set(&name, Value::Toggle(!on), cx);
                        }))
                        .into_any_element(),
                );
            } else if !declared.choices.is_empty() {
                let now = match &now {
                    Setting::Text(text) => text.clone(),
                    Setting::Number(number) => number.to_string(),
                    Setting::Toggle(_) => String::new(),
                };
                let choices = declared.choices.iter().map(|choice| {
                    let (name, text) = (name.clone(), choice.clone());
                    let on = *choice == now;
                    div()
                        .id(SharedString::from(format!("{name} {choice}")))
                        .px(px(11.))
                        .py(px(4.))
                        .rounded(px(8.))
                        .when(on, |button| {
                            button.bg(colors.accent).text_color(colors.on_accent)
                        })
                        .when(!on, |button| button.hover(|style| style.bg(colors.hover)))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.submit(&name, text.clone(), cx);
                        }))
                        .child(choice.clone())
                });
                let choices: Vec<_> = choices.collect();
                lines.push(
                    line(label, note)
                        .child(div().flex().flex_wrap().gap(px(4.)).children(choices))
                        .into_any_element(),
                );
            }
        }
        for (_, label, note, input) in &self.fields {
            lines.push(
                line(label.clone(), note.clone())
                    .child(
                        div()
                            .w(px(200.))
                            .h(px(34.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .px(px(11.))
                            .rounded(px(9.))
                            .bg(colors.hover)
                            .child(input.clone()),
                    )
                    .into_any_element(),
            );
        }
        div()
            .mt(px(14.))
            .max_w(px(620.))
            .flex()
            .flex_col()
            .children(lines)
    }

    fn facts(&self, manifest: &Manifest, colors: Colors, cx: &App) -> impl IntoElement + use<> {
        let running = match &self.page {
            Some(Page::Placed(name)) => cx.global::<Desk>().open.get(name),
            _ => None,
        };
        let running = running
            .map(|open| open.tile.read(cx))
            .filter(|tile| tile.problem().is_none());
        let facts = [
            ("Made by", Some(manifest.author.clone())),
            // Unlike the name above, this can't be made up.
            (
                "Published in",
                self.item(&manifest.id)
                    .and_then(|item| item.repository.clone()),
            ),
            ("Version", Some(manifest.version.clone())),
            ("Memory", running.map(|tile| memory(tile.widget.memory()))),
            ("Running for", running.map(|tile| age(tile.widget.age()))),
        ];
        let facts = facts.into_iter().filter_map(|(name, value)| {
            let value = value.filter(|value| !value.is_empty())?;
            Some(
                div()
                    .flex()
                    .justify_between()
                    .gap(px(12.))
                    .py(px(9.))
                    .border_t_1()
                    .border_color(colors.border)
                    .child(div().flex_none().text_color(colors.quiet).child(name))
                    .child(div().min_w_0().truncate().child(value)),
            )
        });
        div()
            .child(heading("What it can do"))
            .child(
                div()
                    .mt(px(10.))
                    .mb(px(18.))
                    .child(grants(manifest, colors)),
            )
            .children(facts)
    }

    fn actions(
        &self,
        manifest: &Manifest,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let clear = gpui::transparent_black();
        let buttons = if self.uninstalling {
            div()
                .child(div().mb(px(10.)).child(format!(
                    "Delete {} with its designs? It goes from the desktop too.",
                    manifest.name
                )))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            self.button("yes", "Uninstall", colors.danger, colors.panel)
                                .on_click(cx.listener(|shell, _, _, cx| shell.uninstall(cx))),
                        )
                        .child(
                            self.button("no", "Keep it", colors.hover, colors.ink)
                                .on_click(cx.listener(|shell, _, _, cx| {
                                    shell.uninstalling = false;
                                    cx.notify();
                                })),
                        ),
                )
        } else {
            let main = match &self.page {
                Some(Page::Placed(_)) => self
                    .button("remove", "Remove from desktop", colors.hover, colors.ink)
                    .on_click(cx.listener(|shell, _, _, cx| shell.remove(cx))),
                _ => self
                    .button("add", "Add to desktop", colors.accent, colors.on_accent)
                    .on_click(cx.listener(|shell, _, _, cx| shell.add(cx))),
            };
            let uninstall = packages::is_own(&manifest.id).then(|| {
                self.button("uninstall", "Uninstall", clear, colors.danger)
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.uninstalling = true;
                        cx.notify();
                    }))
            });
            div().flex().gap(px(4.)).child(main).children(uninstall)
        };
        let problem = self.problem.clone();
        div()
            .mt(px(16.))
            .children(problem.map(|text| div().mb(px(10.)).text_color(colors.danger).child(text)))
            .child(buttons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions_can_be_wrapped() {
        let text = "One\nline.\n\nAnother  one.\n";
        assert_eq!(
            paragraphs(text).collect::<Vec<_>>(),
            ["One line.", "Another one."]
        );
        assert_eq!(paragraphs("").count(), 0);
    }

    #[test]
    fn ages_are_easy_to_read() {
        for (seconds, text) in [
            (5, "Less than a minute"),
            (60, "1 minute"),
            (7300, "2 hours"),
            (86400, "1 day"),
        ] {
            assert_eq!(age(Duration::from_secs(seconds)), text);
        }
    }
}
