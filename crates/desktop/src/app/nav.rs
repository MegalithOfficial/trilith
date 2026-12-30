use super::*;
use crate::ui::{assets::LOGO, icon};
use gpui::{AnyElement, Div, Font, FontWeight, MouseButton, Stateful, TextRun, img};

pub(super) const SIDE: f32 = 204.;
pub(super) const HEADER: f32 = 64.;
const LINE: f32 = 38.;
const APART: f32 = 42.;
/// Around the choices of a selector.
pub(super) const BORDER: f32 = 3.;
pub(super) const CHOICE_PAD: f32 = 6.;
const CHOICE_TALL: f32 = 28.;
const CHOICE_TEXT: f32 = 13.;

/// What a page puts into the window.
pub(super) struct View {
    pub title: AnyElement,
    pub tools: Vec<AnyElement>,
    pub body: AnyElement,
}

pub(super) fn title(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(20.))
        .line_height(px(28.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub(super) fn in_a_row(widths: impl Iterator<Item = f32>) -> Vec<[f32; 4]> {
    let mut end = 0.;
    widths
        .map(|width| {
            let left = end;
            end += width;
            [left, 0., width, CHOICE_TALL]
        })
        .collect()
}

pub(super) fn in_a_column(count: usize, width: f32) -> Vec<[f32; 4]> {
    let place = |index| [0., index as f32 * CHOICE_TALL, width, CHOICE_TALL];
    (0..count).map(place).collect()
}

/// How wide the text of a choice is.
pub(super) fn choice_width(text: &SharedString, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: Font {
            weight: FontWeight::MEDIUM,
            ..gpui::font(ui::FONT)
        },
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.clone(), px(CHOICE_TEXT), &[run], None);
    f32::from(line.width()).ceil()
}

impl Shell {
    pub(super) fn sidebar(
        &mut self,
        tall: f32,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = self.colors;
        let pages = [
            ("Desktop", "monitor", Tab::Desktop),
            ("Installed", "squares-four", Tab::Installed),
            ("Discover", "compass", Tab::Discover),
            ("Your styles", "pencil-simple", Tab::Styles),
        ];
        let last = tall - 60. - LINE - 12.;
        let at = match self.tab {
            Tab::Settings => last,
            tab => APART * pages.iter().position(|page| page.2 == tab).unwrap_or(0) as f32,
        };
        let [at, ..] = self.motion.travel("nav", [at, 0., 0., 0.]);
        let updates = self.count_updates();
        let pages = pages.map(|(name, picture, tab)| {
            let line = self.page_line(name, picture, tab, cx);
            let news = (tab == Tab::Installed && updates > 0).then(|| {
                div()
                    .min_w(px(20.))
                    .h(px(20.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(colors.raised)
                    .text_size(px(12.))
                    .text_color(colors.ink)
                    .child(updates.to_string())
            });
            line.child(div().flex_1()).children(news)
        });
        let newer = self.newer.map(|version| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(last - APART - 4.))
                .child(
                    div()
                        .id("newer")
                        .h(px(LINE))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(11.))
                        .rounded(px(round::CONTROL))
                        .hover(|style| style.bg(colors.hover))
                        .on_click(move |_, _, cx| cx.open_url(&version.page()))
                        .child(icon("arrow-circle-up", 17., colors.accent))
                        .child(format!("Trilith {version}")),
                )
        });
        div()
            .w(px(SIDE))
            .h_full()
            .flex_none()
            .bg(colors.side)
            .rounded_l(radius)
            .border_r_1()
            .border_color(colors.border)
            .px(px(12.))
            .child(
                movable("logo")
                    .h(px(60.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(img(LOGO).size(px(26.)))
                    .child("Trilith"),
            )
            .child(
                div()
                    .relative()
                    .h(px(tall - 60.))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(at))
                            .h(px(LINE))
                            .rounded(px(round::CONTROL))
                            .bg(colors.raised),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(APART - LINE))
                            .children(pages),
                    )
                    .children(newer)
                    .child(div().absolute().left_0().right_0().top(px(last)).child(
                        self.page_line("Settings", "sliders-horizontal", Tab::Settings, cx),
                    )),
            )
    }

    fn page_line(
        &self,
        name: &'static str,
        picture: &str,
        tab: Tab,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = self.colors;
        let on = self.tab == tab;
        let ink = if on { colors.ink } else { colors.quiet };
        div()
            .id(name)
            .h(px(LINE))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(11.))
            .rounded(px(round::CONTROL))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when(!on, |line| {
                line.hover(|style| style.text_color(colors.ink).bg(colors.hover))
            })
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.focus.focus(window, cx);
                shell.go(tab, cx);
            }))
            .child(icon(picture, 17., ink))
            .child(name)
    }

    /// Stays where it is while the page below it scrolls.
    pub(super) fn header(
        &self,
        title: AnyElement,
        tools: Vec<AnyElement>,
    ) -> impl IntoElement + use<> {
        let colors = self.colors;
        let control = |name: &'static str, act: fn(&mut Window)| {
            div()
                .id(name)
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(colors.hover)
                .hover(|style| style.bg(colors.raised))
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
                    _ => icon("x", 13., colors.ink).into_any_element(),
                })
        };
        movable("header")
            .h(px(HEADER))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(24.))
            .pr(px(18.))
            .child(div().flex_1().min_w_0().flex().child(title))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .children(tools),
            )
            .child(
                div()
                    .ml(px(16.))
                    .flex()
                    .gap(px(8.))
                    .child(control("minimize", |window| window.minimize_window()))
                    .child(control("maximize", |window| window.zoom_window()))
                    .child(control("close", |window| window.remove_window())),
            )
    }

    /// A few choices of the same width next to each other.
    pub(super) fn segments<T: PartialEq + Clone + 'static>(
        &mut self,
        name: &str,
        choices: &[(SharedString, T)],
        now: &T,
        width: f32,
        cx: &mut Context<Self>,
        pick: fn(&mut Self, T, &mut Context<Self>),
    ) -> Div {
        let at = choices.iter().position(|choice| choice.1 == *now);
        let choices = choices.iter().cloned();
        let (texts, values): (Vec<_>, Vec<_>) = choices.unzip();
        let places = in_a_row(texts.iter().map(|_| width));
        self.selector(name, &texts, &places, at, cx, move |shell, index, cx| {
            pick(shell, values[index].clone(), cx);
        })
    }

    /// Choices at their `places`, with a mark that slides to the chosen one.
    pub(super) fn selector(
        &mut self,
        name: &str,
        texts: &[SharedString],
        places: &[[f32; 4]],
        at: Option<usize>,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + 'static,
    ) -> Div {
        let colors = self.colors;
        let pick = Rc::new(pick);
        let put = |element: Div, [left, top, width, height]: [f32; 4]| {
            element
                .absolute()
                .left(px(BORDER + left))
                .top(px(BORDER + top))
                .w(px(width))
                .h(px(height))
                .rounded(px(round::inside(round::CONTROL, BORDER)))
        };
        let mark = at.map(|at| {
            let place = self.motion.travel(name, places[at]);
            put(div(), place).bg(colors.raised)
        });
        let choices = texts.iter().zip(places).enumerate();
        let choices = choices.map(|(index, (text, place))| {
            let pick = pick.clone();
            let on = at == Some(index);
            put(div(), *place)
                .id(SharedString::from(format!("{name} {text}")))
                .px(px(CHOICE_PAD))
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(CHOICE_TEXT))
                .text_color(if on { colors.ink } else { colors.quiet })
                .hover(|style| style.text_color(colors.ink))
                .child(div().truncate().child(text.clone()))
                .when(!on, |choice| {
                    choice.on_click(cx.listener(move |shell, _, _, cx| {
                        pick(shell, index, cx);
                        cx.notify();
                    }))
                })
        });
        let choices: Vec<_> = choices.collect();
        let end = |axis: usize| {
            let ends = places.iter().map(|place| place[axis] + place[axis + 2]);
            ends.fold(0., f32::max) + 2. * BORDER
        };
        div()
            .relative()
            .flex_none()
            .w(px(end(0)))
            .h(px(end(1)))
            .rounded(px(round::CONTROL))
            .bg(colors.hover)
            .children(mark)
            .children(choices)
    }

    pub(super) fn search_box(&self, input: &Entity<TextInput>) -> AnyElement {
        let colors = self.colors;
        div()
            .w(px(220.))
            .h(px(34.))
            .flex()
            .items_center()
            .gap(px(9.))
            .px(px(11.))
            .rounded(px(round::CONTROL))
            .bg(colors.hover)
            .overflow_hidden()
            .child(icon("magnifying-glass", 14., colors.quiet))
            .child(input.clone())
            .into_any_element()
    }

    pub(super) fn button(
        &self,
        id: impl Into<gpui::ElementId>,
        text: impl Into<SharedString>,
    ) -> Stateful<Div> {
        ui::button(id, text, self.colors.hover, self.colors.ink)
    }

    /// For what somebody most likely wants to do.
    pub(super) fn main_button(
        &self,
        id: impl Into<gpui::ElementId>,
        text: impl Into<SharedString>,
    ) -> Stateful<Div> {
        ui::button(id, text, self.colors.main, self.colors.on_main)
    }

    pub(super) fn toast(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = self.colors;
        let shows = self.toast.as_ref()?.shows;
        let share = match self.motion.knows("toast") {
            true => self.motion.show("toast", shows),
            false => self.motion.appear("toast"),
        };
        if !shows && share <= 0.01 {
            self.toast = None;
            return None;
        }
        let toast = self.toast.as_ref()?;
        let undo = (toast.undo && !self.past.is_empty()).then(|| {
            self.button("toast-undo", "Undo")
                .h(px(32.))
                .on_click(cx.listener(|shell, _, _, cx| shell.undo(cx)))
        });
        let low = if self.motion.travels { 14. } else { 0. };
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(10. - low * (1. - share)))
                .flex()
                .justify_center()
                .opacity(share)
                .child(
                    div()
                        .min_h(px(44.))
                        .pl(px(16.))
                        .pr(px(if undo.is_some() { 6. } else { 16. }))
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .rounded(px(round::around(round::CONTROL, 6.)))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.pop)
                        .shadow_lg()
                        .occlude()
                        .child(toast.text.clone())
                        .children(undo),
                )
                .into_any_element(),
        )
    }
}

fn movable(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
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
}
