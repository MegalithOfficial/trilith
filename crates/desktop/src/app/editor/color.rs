use gpui::{Hsla, Rgba};

/// Hue, saturation and value, all from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv(pub f32, pub f32, pub f32);

impl Hsv {
    pub fn of(color: Hsla) -> Self {
        let value = color.l + color.s * color.l.min(1. - color.l);
        let saturation = if value > 0. {
            2. * (1. - color.l / value)
        } else {
            0.
        };
        Self(color.h, saturation, value)
    }

    pub fn color(self, alpha: f32) -> Hsla {
        let Self(h, saturation, value) = self;
        let l = value * (1. - saturation / 2.);
        let room = l.min(1. - l);
        let s = if room > 0. { (value - l) / room } else { 0. };
        Hsla { h, s, l, a: alpha }
    }
}

pub fn hex(color: Hsla) -> String {
    let Rgba { r, g, b, a } = color.into();
    let [r, g, b, a] = [r, g, b, a].map(|part| (part * 255.).round().clamp(0., 255.) as u8);
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

fn luminance(color: Hsla) -> f32 {
    let color = Rgba::from(color);
    let linear = |part: f32| {
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// From 1 to 21, as in WCAG.
pub fn contrast(one: Hsla, other: Hsla) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_a_color_gives_that_color() {
        for text in ["#f5f0e6", "#2a6fcc80", "#000000", "#ffffff", "#7ee787"] {
            let color: Hsla = Rgba::try_from(text).unwrap().into();
            assert_eq!(hex(Hsv::of(color).color(color.a)), text);
        }
        assert!((contrast(gpui::black(), gpui::white()) - 21.).abs() < 0.01);
    }
}
