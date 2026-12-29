use gpui::{Task, Window};
use std::{
    cell::RefCell,
    collections::HashMap,
    ops::Range,
    time::{Duration, Instant},
};

/// How much of the colour is left of faint letters.
const FAINT: f32 = 0.35;
/// How many letters light up at the same time.
const EDGE: f32 = 2.;
const FRAME: Duration = Duration::from_millis(25);

/// A text whose letters aren't all as bright. Spaces don't count as letters,
/// since breaking lines changes them.
pub struct Lit {
    pub content: String,
    lighting: Range<usize>,
    time: Duration,
    pub progress: f32,
}

pub fn count(text: &str) -> usize {
    text.chars()
        .filter(|letter| !letter.is_whitespace())
        .count()
}

impl Lit {
    /// `clear U+0001 faint`, or
    /// `clear U+0001 milliseconds U+0002 lighting up U+0002 faint`.
    pub fn read(text: &str) -> Self {
        let Some((clear, rest)) = text.split_once('\u{1}') else {
            return Self {
                content: text.to_owned(),
                lighting: usize::MAX..usize::MAX,
                time: Duration::ZERO,
                progress: 1.,
            };
        };
        let mut parts = rest.splitn(3, '\u{2}');
        let (time, lighting, faint) = match (parts.next(), parts.next(), parts.next()) {
            (Some(time), Some(lighting), Some(faint)) => {
                (time.parse().unwrap_or(0), lighting, faint)
            }
            _ => (0, "", rest),
        };
        let start = count(clear);
        Self {
            content: format!("{clear}{lighting}{faint}"),
            lighting: start..start + count(lighting),
            time: Duration::from_millis(time),
            progress: 1.,
        }
    }

    pub fn is_even(&self) -> bool {
        self.lighting.start >= count(&self.content)
    }

    /// How much of the colour this letter has.
    pub fn at(&self, letter: usize) -> f32 {
        if letter < self.lighting.start {
            return 1.;
        }
        if letter >= self.lighting.end {
            return FAINT;
        }
        let front = self.progress * (self.lighting.len() as f32 + EDGE);
        let part = (front - (letter - self.lighting.start) as f32) / EDGE;
        FAINT + (1. - FAINT) * part.clamp(0., 1.)
    }
}

/// Remembers when each text began to light up, and draws again until it is done.
#[derive(Default)]
pub struct Glow {
    began: RefCell<HashMap<String, (Instant, bool)>>,
    nap: RefCell<Option<Task<()>>>,
}

impl Glow {
    pub fn read(&self, text: &str) -> Lit {
        let mut lit = Lit::read(text);
        if !lit.time.is_zero() {
            let mut began = self.began.borrow_mut();
            let (start, used) = began
                .entry(text.to_owned())
                .or_insert_with(|| (Instant::now(), true));
            *used = true;
            lit.progress = (start.elapsed().as_secs_f32() / lit.time.as_secs_f32()).min(1.);
        }
        lit
    }

    /// Goes after everything has been read.
    pub fn finish(&self, window: &mut Window, cx: &mut gpui::App) {
        let mut began = self.began.borrow_mut();
        began.retain(|_, (_, used)| std::mem::take(used));
        let busy = began
            .iter()
            .any(|(text, (start, _))| start.elapsed() < Lit::read(text).time);
        *self.nap.borrow_mut() = busy.then(|| {
            window.spawn(cx, async move |cx| {
                cx.background_executor().timer(FRAME).await;
                let _ = cx.update(|window, _| window.refresh());
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_light_up_one_after_another() {
        let mut lit = Lit::read("I \u{1}400\u{2}never \u{2}know");
        assert_eq!(lit.content, "I never know");
        lit.progress = 0.;
        assert_eq!((lit.at(0), lit.at(1)), (1., FAINT));
        lit.progress = 0.5;
        assert!(lit.at(1) > lit.at(3) && lit.at(3) > lit.at(5));
        lit.progress = 1.;
        assert_eq!((lit.at(5), lit.at(6)), (1., FAINT));
        assert!(Lit::read("no marks").is_even());
    }
}
