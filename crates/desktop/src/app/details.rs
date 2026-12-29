use super::*;
use crate::{config, desk::looks::Preview, ui::icon};
use gpui::{AnyElement, Div, FontWeight, ObjectFit, Stateful, img, rgb, rgba, white};
use trilith_runtime::manifest::{Kind, Size};

const STAGE: (f32, f32) = (180., 320.);
const CORNER: f32 = 14.;
const SLOW: f32 = 0.2;
const LOOK: (f32, f32) = (100., 84.);

pub(super) fn fact(name: &'static str, value: String, colors: Colors) -> Div {
    div()
        .flex()
        .justify_between()
        .gap(px(12.))
        .py(px(9.))
        .border_t_1()
        .border_color(colors.border)
        .child(div().flex_none().text_color(colors.quiet).child(name))
        .child(div().min_w_0().truncate().child(value))
}

pub(super) fn heading(text: &'static str) -> Div {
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
            if self.tab == Tab::Desktop {
                return panel
                    .items_center()
                    .justify_center()
                    .gap(px(14.))
                    .child(heading("Your desktop has no widgets yet"))
                    .child(
                        self.button("installed", "Choose one", colors.accent, colors.on_accent)
                            .on_click(cx.listener(|shell, _, _, cx| shell.go(Tab::Installed, cx))),
                    )
                    .children(corners(colors))
                    .into_any_element();
            }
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
        let worn = slot.style.clone();
        let part = match self.part {
            Part::Settings if manifest.settings.is_empty() => Part::Look,
            part => part,
        };
        let usual = &cx.global::<Desk>().config.style;
        let other = slot.style.clone().filter(|style| style != usual);
        let everywhere = other.filter(|_| slot.design.is_none()).map(|style| {
            self.button(
                "everywhere",
                "Use this style everywhere",
                colors.hover,
                colors.ink,
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.wear_everywhere(style.clone(), cx);
            }))
        });
        let elsewhere: Vec<_> = match &self.page {
            Some(Page::Placed(instance)) => {
                let desk = cx.global::<Desk>();
                let slot = desk.slot(instance);
                let here = slot
                    .and_then(|slot| desk.screen_of(slot))
                    .map(|screen| &screen.name);
                let names = desk.screens.iter().map(|screen| screen.name.clone());
                names.filter(|name| Some(name) != here).collect()
            }
            _ => Vec::new(),
        };
        let elsewhere = elsewhere.into_iter().map(|name| {
            let label = SharedString::from(format!("Move to {name}"));
            self.button(label.clone(), label, colors.hover, colors.ink)
                .on_click(cx.listener(move |shell, _, _, cx| shell.move_to(&name, cx)))
        });
        let elsewhere: Vec<_> = elsewhere.collect();
        let content = match part {
            Part::Look => div()
                .child(self.looks(&slot, &manifest, &looks, colors, cx))
                .child(
                    div()
                        .mt(px(14.))
                        .flex()
                        .gap(px(8.))
                        .children(everywhere)
                        .children(elsewhere)
                        .child(
                            self.button("make", "Make your own style", colors.hover, colors.ink)
                                .on_click(cx.listener(move |shell, _, _, cx| {
                                    shell.new_style(worn.clone(), cx);
                                })),
                        ),
                ),
            Part::Settings => self.settings(&manifest, colors, window, cx),
            Part::About => self.about(&manifest, colors, cx),
        };
        panel
            .child(stage)
            .child(self.title(&manifest, part, colors, cx))
            .child(
                div()
                    .id("details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px(px(28.))
                    .pt(px(4.))
                    .pb(px(24.))
                    .child(content),
            )
            .children(self.question(colors, cx))
            .children(corners(colors))
            .into_any_element()
    }

    fn title(
        &self,
        manifest: &Manifest,
        part: Part,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_placed = matches!(self.page, Some(Page::Placed(_)));
        let remove = is_placed.then(|| {
            self.button("remove", "Remove from desktop", colors.hover, colors.ink)
                .on_click(cx.listener(|shell, _, _, cx| shell.remove(cx)))
        });
        let update = self
            .update_for(&manifest.id)
            .filter(|_| self.tab == Tab::Installed)
            .map(|release| self.get_button("update", &release.listing, colors, cx));
        let add = (!is_placed).then(|| {
            self.button("add", "Add to desktop", colors.accent, colors.on_accent)
                .on_click(cx.listener(|shell, _, _, cx| shell.add(cx)))
        });
        let parts = [
            ("Look", Part::Look),
            ("Settings", Part::Settings),
            ("About", Part::About),
        ];
        let parts = parts
            .into_iter()
            .filter(|(_, other)| *other != Part::Settings || !manifest.settings.is_empty())
            .map(|(name, other)| {
                let on = part == other;
                div()
                    .id(name)
                    .pb(px(8.))
                    .border_b_2()
                    .border_color(if on {
                        colors.accent
                    } else {
                        gpui::transparent_black()
                    })
                    .font_weight(FontWeight::MEDIUM)
                    .when(!on, |tab| {
                        tab.text_color(colors.quiet)
                            .hover(|style| style.text_color(colors.ink))
                    })
                    .on_click(cx.listener(move |shell, _, window, cx| {
                        shell.focus.focus(window, cx);
                        shell.show(other, cx);
                    }))
                    .child(name)
            })
            .collect::<Vec<_>>();
        div()
            .flex_none()
            .px(px(28.))
            .pt(px(18.))
            .pb(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(26.))
                                    .line_height(px(32.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(manifest.name.clone()),
                            )
                            .child(
                                div()
                                    .text_color(colors.quiet)
                                    .truncate()
                                    .child(manifest.about.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .children(remove)
                            .children(update)
                            .children(add),
                    ),
            )
            .children(self.trouble(colors, cx))
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .gap(px(22.))
                    .border_b_1()
                    .border_color(colors.border)
                    .children(parts),
            )
    }

    fn about(&self, manifest: &Manifest, colors: Colors, cx: &mut Context<Self>) -> Div {
        let origin = self
            .item(&manifest.id)
            .and_then(|item| item.origin.as_ref());
        let repository = origin
            .filter(|_| self.tab == Tab::Installed)
            .map(|origin| self.repository(&manifest.id, origin, colors, cx));
        div()
            .max_w(px(760.))
            .children(paragraphs(&manifest.description).map(|text| div().mb(px(12.)).child(text)))
            .children(repository)
            .child(self.facts(manifest, colors, cx))
            .child(self.uninstaller(manifest, colors, cx))
    }

    fn index(&self, cx: &App) -> usize {
        let pages = self.pages(cx);
        let at = pages
            .iter()
            .position(|page| Some(page) == self.page.as_ref());
        at.unwrap_or(0)
    }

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
        let tall = f32::from(window.viewport_size().height) * 0.55 - 142.;
        let tall = tall.clamp(STAGE.0, STAGE.1);
        let how = Preview {
            size,
            scale: ((tall - 48.) / height).min(room / width).min(1.),
            dark,
            index: self.index(cx),
        };
        let shown = Slot {
            settings: match &self.typing {
                Some(typing) => typing.before.clone(),
                None => slot.settings.clone(),
            },
            ..slot.clone()
        };
        let tile = self.previews.get("stage".into(), &shown, &usual, how, cx);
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
            .h(px(tall))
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

    fn fate(&self, manifest: &Manifest, size: Size, cx: &mut Context<Self>) -> Option<Div> {
        let Some(Page::Placed(name)) = &self.page else {
            return None;
        };
        if !self.is_changed(manifest) {
            return None;
        }
        let apply = if desk::room(name, &[size], cx).is_some() {
            pill("Apply", true)
                .on_click(cx.listener(|shell, _, _, cx| shell.apply(cx)))
                .into_any_element()
        } else {
            div()
                .px(px(13.))
                .text_color(white())
                .child(format!("No room for {size} where it is"))
                .into_any_element()
        };
        let reset = pill("Discard", false).on_click(cx.listener(|shell, _, _, cx| shell.reset(cx)));
        Some(bar([apply, reset.into_any_element()]).items_center())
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
            .ml(px(-5.))
            .flex()
            .flex_wrap()
            .gap(px(10.))
            .children(looks)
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
            (
                "Published in",
                self.item(&manifest.id)
                    .filter(|_| self.tab == Tab::Desktop)
                    .and_then(|item| Some(item.origin.as_ref()?.repository.clone())),
            ),
            ("Version", Some(manifest.version.clone())),
            ("Memory", running.map(|tile| memory(tile.widget.memory()))),
            ("Running for", running.map(|tile| age(tile.widget.age()))),
        ];
        let facts = facts.into_iter().filter_map(|(name, value)| {
            let value = value.filter(|value| !value.is_empty())?;
            Some(fact(name, value, colors))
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

    fn uninstaller(
        &self,
        manifest: &Manifest,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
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
            let uninstall =
                (self.tab == Tab::Installed && packages::is_own(&manifest.id)).then(|| {
                    self.button("uninstall", "Uninstall", colors.hover, colors.danger)
                        .on_click(cx.listener(|shell, _, _, cx| {
                            shell.uninstalling = true;
                            cx.notify();
                        }))
                });
            div().flex().children(uninstall)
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
