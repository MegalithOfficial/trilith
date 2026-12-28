use gpui::{Hsla, Rgba, rgb};
use std::path::Path;

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Swatch {
    pub back: Hsla,
    pub ink: Hsla,
    pub accent: Hsla,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Palette {
    pub tiles: Vec<Swatch>,
}

impl Default for Palette {
    fn default() -> Self {
        Self::from_hues(&[115., 155., 25., 85.])
    }
}

fn oklch(l: f32, c: f32, h: f32) -> Hsla {
    let (sin, cos) = h.to_radians().sin_cos();
    let (a, b) = (c * cos, c * sin);
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let gamma = |x: f32| {
        let x = x.clamp(0., 1.);
        if x <= 0.003_130_8 {
            12.92 * x
        } else {
            1.055 * x.powf(1. / 2.4) - 0.055
        }
    };
    Rgba {
        r: gamma(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        g: gamma(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_4 * s_),
        b: gamma(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
        a: 1.,
    }
    .into()
}

fn linear(value: u8) -> f32 {
    let value = f32::from(value) / 255.;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn to_oklch([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let (r, g, b) = (linear(r), linear(g), linear(b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        a.hypot(b),
        b.atan2(a).to_degrees().rem_euclid(360.),
    )
}

fn apart(a: f32, b: f32) -> f32 {
    let distance = (a - b).abs() % 360.;
    distance.min(360. - distance)
}

impl Palette {
    fn from_hues(hues: &[f32]) -> Self {
        let mut hues: Vec<f32> = hues.iter().copied().take(4).collect();
        while hues.len() < 5 {
            let next = (0..72)
                .map(|step| step as f32 * 5.)
                .max_by(|&a, &b| {
                    let nearest = |hue: f32| {
                        hues.iter()
                            .map(|&other| apart(hue, other))
                            .fold(360., f32::min)
                    };
                    nearest(a).total_cmp(&nearest(b))
                })
                .expect("there are candidates");
            hues.push(next);
        }
        let ink: Hsla = rgb(0x17161c).into();
        let white: Hsla = gpui::white();
        let light = |l, c, hue, accent| Swatch {
            back: oklch(l, c, hue),
            ink,
            accent: oklch(0.36, 0.07, accent),
        };
        let dark = |back, accent| Swatch {
            back,
            ink: white,
            accent: oklch(0.93, 0.15, accent),
        };
        Self {
            tiles: vec![
                light(0.945, 0.028, hues[3], hues[1]),
                dark(oklch(0.37, 0.065, hues[1]), hues[0]),
                light(0.95, 0.145, hues[0], hues[1]),
                dark(ink, hues[0]),
                light(0.80, 0.10, hues[2], hues[1]),
                dark(oklch(0.46, 0.012, hues[2]), hues[0]),
                light(0.88, 0.055, hues[4], hues[1]),
            ],
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct Wallpaper {
    pixels: Vec<[u8; 3]>,
}

impl Wallpaper {
    pub fn read(path: &Path, aspect: f32) -> anyhow::Result<Self> {
        let picture = image::ImageReader::open(path)?
            .with_guessed_format()?
            .decode()?;
        let (w, h) = (picture.width() as f32, picture.height() as f32);
        let (cw, ch) = if w / h > aspect {
            (h * aspect, h)
        } else {
            (w, w / aspect)
        };
        let small = picture
            .crop_imm(
                ((w - cw) / 2.) as u32,
                ((h - ch) / 2.) as u32,
                (cw as u32).max(1),
                (ch as u32).max(1),
            )
            .thumbnail_exact(WIDTH, HEIGHT)
            .to_rgb8();
        Ok(Self {
            pixels: small.pixels().map(|pixel| pixel.0).collect(),
        })
    }

    /// The arguments are fractions of the screen.
    pub fn is_dark(&self, left: f32, top: f32, right: f32, bottom: f32) -> bool {
        let cell = |value: f32, count: u32| ((value * count as f32) as u32).min(count - 1);
        let (mut sum, mut count) = (0., 0.);
        for y in cell(top, HEIGHT)..=cell(bottom, HEIGHT) {
            for x in cell(left, WIDTH)..=cell(right, WIDTH) {
                sum += to_oklch(self.pixels[(y * WIDTH + x) as usize]).0;
                count += 1.;
            }
        }
        sum / count < 0.62
    }

    pub fn palette(&self) -> Palette {
        let mut weights = [0f32; 36];
        for &pixel in &self.pixels {
            let (_, chroma, hue) = to_oklch(pixel);
            if chroma > 0.02 {
                weights[(hue / 10.) as usize % 36] += chroma;
            }
        }
        let total: f32 = weights.iter().sum();
        let mut hues: Vec<f32> = Vec::new();
        let mut order: Vec<usize> = (0..36).collect();
        order.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
        for index in order {
            let hue = index as f32 * 10. + 5.;
            if weights[index] > total * 0.004 && hues.iter().all(|&other| apart(hue, other) >= 25.)
            {
                hues.push(hue);
            }
        }
        if hues.is_empty() {
            Palette::default()
        } else {
            Palette::from_hues(&hues)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_halves_are_told_apart() {
        let pixels = (0..WIDTH * HEIGHT)
            .map(|index| {
                if index % WIDTH < WIDTH / 2 {
                    [20, 40, 30]
                } else {
                    [220, 240, 130]
                }
            })
            .collect();
        let wallpaper = Wallpaper { pixels };
        assert!(wallpaper.is_dark(0., 0., 0.4, 1.));
        assert!(!wallpaper.is_dark(0.6, 0., 1., 1.));
        assert!(wallpaper.palette().tiles.len() >= 7);
    }
}
