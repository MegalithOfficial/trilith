pub mod assets;
pub mod drag;
pub mod input;
pub mod round;

use crate::config::{self, Theme};
use gpui::{
    Animation, AnimationExt, App, Context, Div, FontWeight, Hsla, SharedString, Stateful, Svg,
    Window, WindowAppearance, div, ease_out_quint, prelude::*, px, rgb, rgba, svg,
};
use std::{borrow::Cow, time::Duration};
use trilith_icons::Weight;

pub const FONT: &str = "Inter";

const FONTS: [&[u8]; 3] = [
    include_bytes!("../../assets/inter/Inter-Regular.ttf"),
    include_bytes!("../../assets/inter/Inter-Medium.ttf"),
    include_bytes!("../../assets/inter/Inter-SemiBold.ttf"),
];

pub fn add_fonts(cx: &App) {
    let fonts = FONTS.map(Cow::Borrowed).into();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("trilith: couldn't add the font of the window: {error:#}");
    }
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub back: Hsla,
    pub floor: Hsla,
    /// Behind the names of the pages.
    pub side: Hsla,
    pub panel: Hsla,
    /// Above everything else.
    pub pop: Hsla,
    pub raised: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub quiet: Hsla,
    pub hover: Hsla,
    pub main: Hsla,
    pub on_main: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub danger: Hsla,
}

impl Colors {
    pub fn of(window: &Window) -> Self {
        let light = match config::theme() {
            Theme::Dark => false,
            Theme::Light => true,
            Theme::System => matches!(
                window.appearance(),
                WindowAppearance::Light | WindowAppearance::VibrantLight
            ),
        };
        if light {
            Self {
                back: rgba(0xf7f7f5f2).into(),
                floor: rgb(0xf7f7f5).into(),
                side: rgb(0xecece9).into(),
                panel: rgb(0xffffff).into(),
                pop: rgb(0xffffff).into(),
                raised: rgba(0x0000001a).into(),
                border: rgba(0x0000001a).into(),
                ink: rgb(0x1c1d1f).into(),
                quiet: rgb(0x5d6064).into(),
                hover: rgba(0x0000000d).into(),
                main: rgb(0x1c1d1f).into(),
                on_main: rgb(0xffffff).into(),
                accent: rgb(0x5f7a0c).into(),
                on_accent: rgb(0xffffff).into(),
                danger: rgb(0xb3261e).into(),
            }
        } else {
            Self {
                back: rgba(0x212225f2).into(),
                floor: rgb(0x1b1c1e).into(),
                side: rgb(0x212225).into(),
                panel: rgb(0x26282b).into(),
                pop: rgb(0x323438).into(),
                raised: rgba(0xffffff24).into(),
                border: rgba(0xffffff17).into(),
                ink: rgb(0xf3f3f1).into(),
                quiet: rgb(0xa9abae).into(),
                hover: rgba(0xffffff14).into(),
                main: rgb(0xf3f3f1).into(),
                on_main: rgb(0x191a1c).into(),
                accent: rgb(0xc4e05f).into(),
                on_accent: rgb(0x1b1c1e).into(),
                danger: rgb(0xff9d92).into(),
            }
        }
    }
}

/// Says why something can't be pressed.
pub struct Tip(pub SharedString);

impl Render for Tip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::of(window);
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(round::CONTROL))
            .border_1()
            .border_color(colors.border)
            .bg(colors.pop)
            .font_family(FONT)
            .text_size(px(13.))
            .text_color(colors.ink)
            .child(self.0.clone())
    }
}

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(assets::icon(name, Weight::Bold))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

pub fn button(
    id: impl Into<gpui::ElementId>,
    text: impl Into<SharedString>,
    back: Hsla,
    ink: Hsla,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(34.))
        .flex_none()
        .flex()
        .items_center()
        .px(px(14.))
        .rounded(px(round::CONTROL))
        .bg(back)
        .text_color(ink)
        .font_weight(FontWeight::MEDIUM)
        .hover(|style| style.opacity(0.85))
        .child(text.into())
}

pub fn switch(name: &str, on: bool, slides: bool, colors: Colors) -> impl IntoElement + use<> {
    let knob = div()
        .absolute()
        .top(px(3.))
        .size(px(18.))
        .rounded_full()
        .bg(if on {
            colors.on_accent
        } else {
            rgb(0xffffff).into()
        });
    let left = move |part: f32| px(3. + 16. * if on { part } else { 1. - part });
    let knob = if slides {
        knob.with_animation(
            SharedString::from(format!("knob {name} {on}")),
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
            move |knob, part| knob.left(left(part)),
        )
        .into_any_element()
    } else {
        knob.left(left(1.)).into_any_element()
    };
    div()
        .relative()
        .flex_none()
        .w(px(40.))
        .h(px(24.))
        .rounded_full()
        .bg(if on {
            colors.accent
        } else {
            colors.quiet.opacity(0.35)
        })
        .child(knob)
}
