use std::{collections::HashMap, time::Instant};

pub const FADE: f32 = 0.22;
pub const TRAVEL: f32 = 0.56;

/// Values that glide to where they were last sent.
#[derive(Default)]
pub struct Motions {
    glides: HashMap<String, Glide>,
    pub fades: bool,
    pub travels: bool,
    moving: bool,
}

struct Glide {
    from: [f32; 4],
    to: [f32; 4],
    since: Instant,
    seconds: f32,
}

fn eased(part: f32) -> f32 {
    1. - (1. - part.clamp(0., 1.)).powi(4)
}

impl Glide {
    fn now(&self) -> ([f32; 4], bool) {
        let passed = self.since.elapsed().as_secs_f32();
        if passed >= self.seconds || self.from == self.to {
            return (self.to, false);
        }
        let part = passed / self.seconds;
        let share = eased(part);
        let at = std::array::from_fn(|at| self.from[at] + (self.to[at] - self.from[at]) * share);
        (at, true)
    }
}

impl Motions {
    /// Where the value is now. A new one is where it should be from the start.
    fn go(&mut self, name: &str, to: [f32; 4], seconds: f32) -> [f32; 4] {
        let Some(glide) = self.glides.get_mut(name) else {
            self.set(name, to);
            return to;
        };
        if glide.to != to {
            let (from, _) = glide.now();
            *glide = Glide {
                from,
                to,
                since: Instant::now(),
                seconds,
            };
        }
        let (at, moves) = glide.now();
        self.moving |= moves;
        at
    }

    pub fn travel(&mut self, name: &str, to: [f32; 4]) -> [f32; 4] {
        self.go(name, to, if self.travels { TRAVEL } else { 0. })
    }

    pub fn fade(&mut self, name: &str, to: f32) -> f32 {
        let seconds = if self.fades { FADE } else { 0. };
        self.go(name, [to, 0., 0., 0.], seconds)[0]
    }

    pub fn show(&mut self, name: &str, on: bool) -> f32 {
        self.fade(name, if on { 1. } else { 0. })
    }

    /// Fades in what wasn't there before.
    pub fn appear(&mut self, name: &str) -> f32 {
        if !self.glides.contains_key(name) {
            self.set(name, [0.; 4]);
        }
        self.fade(name, 1.)
    }

    /// Puts it there without a transition.
    pub fn set(&mut self, name: &str, at: [f32; 4]) {
        let glide = Glide {
            from: at,
            to: at,
            since: Instant::now(),
            seconds: 0.,
        };
        self.glides.insert(name.into(), glide);
    }

    pub fn now(&self, name: &str) -> f32 {
        self.glides.get(name).map_or(0., |glide| glide.now().0[0])
    }

    pub fn arrived(&self, name: &str) -> bool {
        self.glides.get(name).is_none_or(|glide| !glide.now().1)
    }

    /// Seconds since it was sent to where it goes.
    pub fn since(&self, name: &str) -> f32 {
        let since = self.glides.get(name).map(|glide| glide.since.elapsed());
        since.map_or(f32::MAX, |since| since.as_secs_f32())
    }

    pub fn goes_to(&self, name: &str, to: [f32; 4]) -> bool {
        self.glides.get(name).is_some_and(|glide| glide.to == to)
    }

    pub fn knows(&self, name: &str) -> bool {
        self.glides.contains_key(name)
    }

    pub fn forget(&mut self, start: &str) {
        self.glides.retain(|name, _| !name.starts_with(start));
    }

    /// Whether anything asked for since the last call is still on its way.
    pub fn take_moving(&mut self) -> bool {
        std::mem::take(&mut self.moving)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_glide_only_when_allowed() {
        let mut motions = Motions::default();
        assert_eq!(motions.travel("a", [1.; 4]), [1.; 4]);
        assert_eq!(motions.travel("a", [2.; 4]), [2.; 4]);
        assert!(!motions.take_moving());
        motions.travels = true;
        assert!(motions.travel("a", [9.; 4])[0] < 9.);
        assert!(motions.take_moving());
        assert_eq!(motions.appear("b"), 1.);
        motions.forget("a");
        assert!(!motions.knows("a"));
    }

    #[test]
    fn easing_ends_where_it_should() {
        assert_eq!((eased(0.), eased(1.), eased(4.)), (0., 1., 1.));
    }
}
