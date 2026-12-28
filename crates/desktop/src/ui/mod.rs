//! What Trilith's own windows have in common.

pub mod assets;
pub mod input;

use gpui::{Hsla, Svg, Window, WindowAppearance, prelude::*, px, rgb, rgba, svg};

pub const FONT: &str = "IBM Plex Sans";

#[derive(Clone, Copy)]
pub struct Colors {
    pub back: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub quiet: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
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
                border: rgba(0x0000001f).into(),
                ink: rgb(0x1b1c1f).into(),
                quiet: rgba(0x1b1c1fb0).into(),
                hover: rgba(0x00000012).into(),
                accent: rgb(0x2f6fde).into(),
                on_accent: rgb(0xffffff).into(),
            }
        } else {
            Self {
                back: rgba(0x232529f2).into(),
                border: rgba(0xffffff1f).into(),
                ink: rgb(0xf3f3f4).into(),
                quiet: rgba(0xf3f3f4b0).into(),
                hover: rgba(0xffffff17).into(),
                accent: rgb(0x5c96f5).into(),
                on_accent: rgb(0x0b1a33).into(),
            }
        }
    }
}

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size))
        .flex_none()
        .text_color(color)
}
