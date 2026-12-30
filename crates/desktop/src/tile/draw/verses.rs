use super::*;
use gpui::WrappedLine;

/// How bright lines are that aren't read now.
const OTHERS: f32 = 0.36;
/// How far down the line stays that is read, as a part of the height.
const EYES: f32 = 0.26;
/// Between two lines, as a part of the height of one.
const BETWEEN: f32 = 0.36;

/// A line and how bright its letters are when it is read: lengths in bytes.
struct Verse {
    text: SharedString,
    lights: Vec<(usize, f32)>,
}

#[derive(Clone)]
struct Look {
    font: Font,
    size: f32,
    line: f32,
    ink: Hsla,
}

impl Look {
    fn shape(
        &self,
        verse: &Verse,
        near: f32,
        whole: f32,
        width: Pixels,
        window: &Window,
    ) -> Vec<WrappedLine> {
        let runs: Vec<_> = verse
            .lights
            .iter()
            .map(|(len, light)| TextRun {
                len: *len,
                font: self.font.clone(),
                color: self.ink.opacity(whole * (OTHERS + (light - OTHERS) * near)),
                background_color: None,
                underline: None,
                strikethrough: None,
            })
            .collect();
        let text = window.text_system();
        let shaped = text.shape_text(verse.text.clone(), px(self.size), &runs, Some(width), None);
        shaped.map(|lines| lines.into_vec()).unwrap_or_default()
    }

    fn height(&self, lines: &[WrappedLine]) -> f32 {
        let line = px(self.line);
        let heights = lines.iter().map(|text| f32::from(text.size(line).height));
        heights.sum::<f32>().max(self.line) + self.line * BETWEEN
    }

    /// Draws them around the place `at`, which is between two lines while they
    /// move on.
    fn paint(
        &self,
        verses: &[Verse],
        at: f32,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(last) = verses.len().checked_sub(1) else {
            return;
        };
        let at = at.clamp(0., last as f32);
        let (first, whole) = (at.floor() as usize, f32::from(bounds.size.height));
        let shape = |index: usize, light: f32, window: &Window| {
            let near = (1. - (at - index as f32).abs()).max(0.);
            self.shape(&verses[index], near, light, bounds.size.width, window)
        };
        let height = |index: usize, window: &Window| self.height(&shape(index, 1., window));

        let mut start = first;
        let mut above = height(first, window) * at.fract();
        while start > 0 && above < whole * EYES + self.line {
            start -= 1;
            above += height(start, window);
        }
        // The first lines start at the top.
        let mut top = (whole * EYES).min(above) - above;
        for index in start..=last {
            if top >= whole {
                break;
            }
            let bottom = top + height(index, window);
            let over = (-top).max(bottom - self.line * BETWEEN - whole).max(0.);
            let light = (1. - over / (self.line * 0.8)).max(0.);
            for line in shape(index, light, window) {
                let origin = bounds.origin + point(px(0.), px(top));
                let _ = line.paint(origin, px(self.line), TextAlign::Left, None, window, cx);
                top += f32::from(line.size(px(self.line)).height);
            }
            top = bottom;
        }
    }
}

impl Draw<'_> {
    fn verse(&self, line: &str) -> Verse {
        let lit = self.glow.read(line);
        let mut lights: Vec<(usize, f32)> = Vec::new();
        for (at, letter) in lit.content.char_indices() {
            let light = lit.at(count(&lit.content[..at]));
            match lights.last_mut() {
                Some((len, same)) if *same == light => *len += letter.len_utf8(),
                _ => lights.push((letter.len_utf8(), light)),
            }
        }
        Verse {
            text: lit.content.into(),
            lights,
        }
    }

    pub(super) fn verses(&mut self, verses: &Verses) -> AnyElement {
        let kind = self.style.text(Role::Title);
        let wide = self.width > 600. * self.scale;
        let size = kind.size * if wide { 1.25 } else { 1. };
        let mut font = self.face(kind);
        font.weight = FontWeight(font.weight.0.max(FontWeight::SEMIBOLD.0));
        let look = Look {
            font,
            size,
            line: size * 1.32,
            ink: self.ink(),
        };
        let now = verses.now.unwrap_or(0) as f32;
        let mut lines: Vec<_> = verses.lines.iter().map(|line| self.verse(line)).collect();
        if verses.now.is_none() {
            lines
                .iter_mut()
                .for_each(|line| line.lights = vec![(line.text.len(), OTHERS)]);
        }
        let spring = SpringAnimation::new(self.style.motion.spring()).to(now);
        div()
            .flex_1()
            .size_full()
            .overflow_hidden()
            .with_spring(self.id("verses"), spring, move |whole, at| {
                let words = canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| look.paint(&lines, at, bounds, window, cx),
                );
                whole.child(words.size_full())
            })
            .into_any_element()
    }
}
