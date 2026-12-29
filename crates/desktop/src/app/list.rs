use super::*;
use crate::{config, desk::looks::Preview, ui::icon};
use gpui::{AnyElement, MouseButton};

const THUMB: f32 = 46.;

const AT_LOGIN: &str = "at login";

impl Shell {
    pub(super) fn header(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let control = |name: &'static str, act: fn(&mut Window)| {
            div()
                .id(name)
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(colors.hover)
                .hover(|style| style.bg(colors.border))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, _| act(window))
                .child(match name {
                    "minimize" => div()
                        .w(px(10.))
                        .h(px(1.5))
                        .bg(colors.ink)
                        .into_any_element(),
                    "maximize" => div()
                        .size(px(10.))
                        .rounded(px(2.))
                        .border(px(1.5))
                        .border_color(colors.ink)
                        .into_any_element(),
                    _ => icon("x", 14., colors.ink).into_any_element(),
                })
        };
        let inside = match self.tab {
            Tab::Desktop | Tab::Installed => false,
            Tab::Discover => self.discover.is_open(),
            Tab::Develop => self.icons.is_some() || self.editor.is_some() || self.develop.is_open(),
        };
        let back = inside.then(|| {
            self.button("back", "Back", colors.hover, colors.ink)
                .on_click(cx.listener(|shell, _, _, cx| {
                    match shell.tab {
                        Tab::Develop if shell.icons.is_some() => shell.icons = None,
                        Tab::Develop if shell.editor.is_some() => shell.close_editor(cx),
                        Tab::Develop => shell.develop.close(),
                        _ => {
                            shell.leave_listing();
                        }
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        let search = || {
            div()
                .w(px(216.))
                .h(px(34.))
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(11.))
                .rounded(px(9.))
                .bg(colors.hover)
                .child(icon("magnifying-glass", 15., colors.quiet))
                .child(self.filter.clone())
                .into_any_element()
        };
        let left = div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(back.or_else(|| (self.tab != Tab::Develop).then(search)));
        let tab = |name: &'static str, tab: Tab, cx: &mut Context<Self>| {
            let on = self.tab == tab;
            div()
                .id(name)
                .h(px(32.))
                .flex()
                .items_center()
                .px(px(18.))
                .rounded(px(9.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .when(on, |tab| tab.bg(colors.raised))
                .when(!on, |tab| tab.text_color(colors.quiet))
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.focus.focus(window, cx);
                    shell.go(tab, cx);
                    match tab {
                        Tab::Desktop | Tab::Installed => {}
                        Tab::Discover => shell.search(false, cx),
                        Tab::Develop => shell.develop.look_again(),
                    }
                    cx.notify();
                }))
                .child(name)
        };
        let tabs = div()
            .flex()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(12.))
            .bg(colors.hover)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(tab("Desktop", Tab::Desktop, cx))
            .child(tab("Installed", Tab::Installed, cx))
            .child(tab("Discover", Tab::Discover, cx))
            .child(tab("Develop", Tab::Develop, cx));
        div()
            .id("header")
            .h(px(56.))
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.))
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
            })
            .on_mouse_down(MouseButton::Right, |event, window, _| {
                window.show_window_menu(event.position);
            })
            .child(div().flex_1().flex().child(left))
            .child(tabs)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(control("minimize", |window| window.minimize_window()))
                    .child(control("maximize", |window| window.zoom_window()))
                    .child(control("close", |window| window.remove_window())),
            )
    }

    pub(super) fn button(
        &self,
        id: impl Into<gpui::ElementId>,
        text: impl Into<SharedString>,
        back: gpui::Hsla,
        ink: gpui::Hsla,
    ) -> gpui::Stateful<gpui::Div> {
        ui::button(id, text, back, ink)
    }

    pub(super) fn list(
        &mut self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let pages = self.pages(cx);
        let empty = pages.is_empty();
        let pages = pages.into_iter().enumerate().filter(|(_, page)| {
            let desk = cx.global::<Desk>();
            let id = match page {
                Page::Placed(name) => desk.slot(name).map(|slot| slot.id.as_str()),
                Page::Stored(id) => Some(id.as_str()),
            };
            let id = id.unwrap_or_default();
            let manifest = self.item(id).map(|item| &item.manifest);
            let texts = manifest.map_or([id, "", ""], |manifest| {
                [&manifest.name, &manifest.about, &manifest.author]
            });
            self.matches(&texts, cx)
        });
        let pages: Vec<_> = pages.collect();
        let nothing = pages.is_empty();
        let lines: Vec<_> = pages
            .into_iter()
            .filter_map(|(index, page)| self.line(index, page, colors, cx))
            .collect();
        div()
            .w(px(264.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(12.))
                    .pb(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .children(lines)
                    .when(nothing, |list| {
                        list.child(div().px(px(12.)).py(px(9.)).text_color(colors.quiet).child(
                            if empty {
                                "No widgets yet"
                            } else {
                                "Nothing found"
                            },
                        ))
                    }),
            )
            .children(self.newer.map(|version| {
                div()
                    .id("newer")
                    .mx(px(12.))
                    .mb(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(9.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .hover(|style| style.bg(colors.hover))
                    .on_click(move |_, _, cx| cx.open_url(&version.page()))
                    .child(icon("arrow-circle-up", 17., colors.accent))
                    .child(format!("Trilith {version} is available"))
            }))
            .child(
                div()
                    .id("at-login")
                    .mx(px(12.))
                    .mb(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(9.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .hover(|style| style.bg(colors.hover))
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.flipped = Some(AT_LOGIN.into());
                        if let Err(error) = startup::set_at_login(!shell.at_login) {
                            eprintln!("trilith: couldn't change what starts at login: {error:#}");
                        }
                        shell.at_login = startup::at_login();
                        cx.notify();
                    }))
                    .child("Start at login")
                    .child(ui::switch(
                        AT_LOGIN,
                        self.at_login,
                        self.flipped.as_deref() == Some(AT_LOGIN),
                        colors,
                    )),
            )
            .child(
                div().px(px(12.)).pb(px(12.)).child(
                    self.button("edit-desktop", "Edit desktop", colors.hover, colors.ink)
                        .justify_center()
                        .on_click(cx.listener(|_, _, _, cx| cx.defer(arrange::open))),
                ),
            )
    }

    fn line(
        &mut self,
        index: usize,
        page: Page,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let desk = cx.global::<Desk>();
        let usual = desk.config.style.clone();
        let (slot, problem) = match &page {
            Page::Placed(name) => {
                let open = desk.open.get(name);
                let stopped = open.is_none_or(|open| open.tile.read(cx).problem().is_some());
                (desk.slot(name)?.clone(), stopped)
            }
            Page::Stored(id) => (Slot::new(id, (0, 0)), false),
        };
        let item = self.item(&slot.id);
        let name: SharedString = match item {
            Some(item) => item.manifest.name.clone().into(),
            None => slot.id.clone().into(),
        };
        let look = item.and_then(|item| item.looks.iter().find(|look| look.is_on(&slot)));
        let size = desk::size_of(&slot, item.map(|item| &*item.manifest));
        let about: SharedString = match (&page, look) {
            _ if problem => "Stopped".into(),
            (Page::Stored(id), _) if self.update_for(id).is_some() => "Update available".into(),
            (Page::Stored(id), _) => {
                let placed = desk.config.widgets.iter();
                match placed.filter(|slot| slot.id == *id).count() {
                    0 => "Not on the desktop".into(),
                    1 => "On the desktop".into(),
                    count => format!("{count} on the desktop").into(),
                }
            }
            (_, Some(look)) => format!("{}, {size}", look.name).into(),
            (_, None) => size.to_string().into(),
        };
        let (width, height) = (config::width(size), config::height(size));
        let how = Preview {
            size,
            scale: (THUMB / width).min(THUMB / height),
            dark: desk.is_mostly_dark(),
            index,
        };
        let thumb = item.is_some().then(|| {
            self.previews
                .get(format!("list {page:?}"), &slot, &usual, how, cx)
        });
        let on = self.page.as_ref() == Some(&page);
        let placed = match &page {
            Page::Placed(name) => Some(name.clone()),
            Page::Stored(_) => None,
        };
        Some(
            div()
                .id(SharedString::from(format!("{page:?}")))
                .flex()
                .flex_none()
                .items_center()
                .gap(px(13.))
                .px(px(12.))
                .py(px(9.))
                .rounded(px(12.))
                .when(on, |line| line.bg(colors.accent.opacity(0.18)))
                .when(!on, |line| line.hover(|style| style.bg(colors.hover)))
                .on_hover(cx.listener(move |shell, over: &bool, _, cx| {
                    if *over {
                        shell.pointed = placed.clone();
                    } else if shell.pointed == placed {
                        shell.pointed = None;
                    }
                    cx.notify();
                }))
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.focus.focus(window, cx);
                    shell.turn_to(page.clone(), cx);
                }))
                .child(
                    div()
                        .size(px(THUMB))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(thumb.flatten().map(|tile| {
                            div()
                                .w(px(width * how.scale))
                                .h(px(height * how.scale))
                                .overflow_hidden()
                                .child(tile)
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(name),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .line_height(px(18.))
                                .text_color(if problem { colors.danger } else { colors.quiet })
                                .child(about),
                        ),
                )
                .into_any_element(),
        )
    }
}
