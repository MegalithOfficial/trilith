pub mod assets;
pub mod drag;
pub mod input;

use gpui::{
    Animation, AnimationExt, Div, FontWeight, Hsla, SharedString, Stateful, Svg, Window,
    WindowAppearance, div, ease_out_quint, prelude::*, px, rgb, rgba, svg,
};
use std::time::Duration;
use trilith_icons::Weight;

pub const FONT: &str = "IBM Plex Sans";

#[derive(Clone, Copy)]
pub struct Colors {
    pub back: Hsla,
    pub floor: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub quiet: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub danger: Hsla,
}

impl Colors {
    pub fn of(window: &Window) -> Self {
        let light = matches!(
            window.appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        if light {
            Self {
                back: rgba(0xf7f7f8f2).into(),
                floor: rgb(0xf0f1f2).into(),
                panel: rgb(0xffffff).into(),
                raised: rgb(0xffffff).into(),
                border: rgba(0x0000001f).into(),
                ink: rgb(0x1b1c1f).into(),
                quiet: rgba(0x1b1c1fb0).into(),
                hover: rgba(0x00000012).into(),
                accent: rgb(0x2f6fde).into(),
                on_accent: rgb(0xffffff).into(),
                danger: rgb(0xb3261e).into(),
            }
        } else {
            Self {
                back: rgba(0x232529f2).into(),
                floor: rgb(0x1b1d20).into(),
                panel: rgb(0x25272b).into(),
                raised: rgba(0xffffff29).into(),
                border: rgba(0xffffff1f).into(),
                ink: rgb(0xf3f3f4).into(),
                quiet: rgba(0xf3f3f4b0).into(),
                hover: rgba(0xffffff17).into(),
                accent: rgb(0x5c96f5).into(),
                on_accent: rgb(0x0b1a33).into(),
                danger: rgb(0xff8a80).into(),
            }
        }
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
        .rounded(px(9.))
        .bg(back)
        .text_color(ink)
        .font_weight(FontWeight::MEDIUM)
        .hover(|style| style.opacity(0.85))
        .child(text.into())
}

pub fn switch(name: &str, on: bool, slides: bool, colors: Colors) -> impl IntoElement + use<> {
    let knob = div()
        .absolute()
        .top(px(2.))
        .size(px(14.))
        .rounded_full()
        .bg(rgb(0xffffff));
    let left = move |part: f32| px(2. + 12. * if on { part } else { 1. - part });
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
        .w(px(30.))
        .h(px(18.))
        .rounded_full()
        .bg(if on {
            colors.accent
        } else {
            colors.quiet.opacity(0.35)
        })
        .child(knob)
}
