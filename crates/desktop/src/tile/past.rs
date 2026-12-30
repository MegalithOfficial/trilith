use gpui::Window;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    mem,
    time::Instant,
};

/// Seconds that a change takes.
const CHANGE: f32 = 0.34;

struct Change<T> {
    before: Option<T>,
    now: T,
    since: Instant,
}

/// What a tile showed before, by the order of its parts. Digits and pictures
/// need both to go from one to the other.
#[derive(Default)]
pub struct Past {
    texts: RefCell<HashMap<usize, Change<String>>>,
    pictures: RefCell<HashMap<usize, Change<Option<u64>>>>,
    pub still: Cell<bool>,
}

fn changed<T: Clone + PartialEq>(
    all: &RefCell<HashMap<usize, Change<T>>>,
    part: usize,
    now: T,
) -> Option<(T, f32)> {
    let mut all = all.borrow_mut();
    let change = all.entry(part).or_insert_with(|| Change {
        before: None,
        now: now.clone(),
        since: Instant::now(),
    });
    if change.now != now {
        change.before = Some(mem::replace(&mut change.now, now));
        change.since = Instant::now();
    }
    let share = change.since.elapsed().as_secs_f32() / CHANGE;
    if share >= 1. {
        change.before = None;
    }
    let eased = 1. - (1. - share).max(0.).powi(3);
    change.before.clone().map(|before| (before, eased))
}

impl Past {
    fn moves<T>(&self, change: Option<T>, window: &Window) -> Option<T> {
        let change = change.filter(|_| !self.still.get());
        if change.is_some() {
            window.request_animation_frame();
        }
        change
    }

    /// The text before, and how far it has turned into this one.
    pub fn text(&self, part: usize, now: &str, window: &Window) -> Option<(String, f32)> {
        self.moves(changed(&self.texts, part, now.to_owned()), window)
    }

    pub fn picture(
        &self,
        part: usize,
        now: Option<u64>,
        window: &Window,
    ) -> Option<(Option<u64>, f32)> {
        self.moves(changed(&self.pictures, part, now), window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_remembered_until_it_is_over() {
        let all = RefCell::default();
        assert_eq!(
            changed(&all, 1, "6:58"),
            None,
            "the first one is just there"
        );
        let (before, share) = changed(&all, 1, "6:59").unwrap();
        assert!(before == "6:58" && share < 0.5);
        all.borrow_mut().get_mut(&1).unwrap().since -= std::time::Duration::from_secs(1);
        assert_eq!(changed(&all, 1, "6:59"), None);
    }
}
