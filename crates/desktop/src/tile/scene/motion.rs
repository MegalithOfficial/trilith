use super::*;

#[derive(Clone, Copy)]
pub(super) struct Moving {
    /// x, y, turn, scale, opacity and how much of the stroke is drawn.
    pub(super) values: [SpringState; 6],
    pub(super) began: f64,
    /// How far the cycle had moved it, if it had one.
    pub(super) cycled: Option<[f32; 6]>,
    /// Where it belongs without the pointer on it.
    pub(super) home: [f32; 6],
}

pub(super) const STILL: [f32; 6] = [0.05, 0.05, 0.0002, 0.001, 0.004, 0.0005];

pub(super) fn numbers(pose: &Pose, layer: &Layer) -> [f32; 6] {
    let drawn = layer.outline.as_ref().map_or(1., |stroke| stroke.drawn);
    [
        pose.at.x,
        pose.at.y,
        pose.turn,
        pose.scale,
        pose.opacity,
        drawn,
    ]
}

/// Whether it fades out before its edge.
fn is_soft(layer: &Layer) -> bool {
    let Some(Paint::Gradient(gradient)) = &layer.fill else {
        return false;
    };
    let last = gradient.stops.last();
    gradient.spread == Spread::Radial
        && layer.outline.is_none()
        && last.is_some_and(|stop| stop.at <= 1. && stop.color & 0xff == 0)
}

/// How many pixels a cycle moves the edge of a layer in a second, at most.
pub(super) fn pace(by: &[f32; 6], cycle: &wire::Cycle, layer: &Layer) -> f32 {
    let [x, y, turn, scale, opacity, drawn] = by.map(f32::abs);
    let reach = match &layer.content {
        Content::Block(block) => block.width.max(block.height),
        Content::Image(image) => image.block.width.max(image.block.height),
        // Their size isn't known here.
        _ => 400.,
    };
    let way = x.hypot(y) + reach * (turn * TAU + scale) + 128. * opacity + reach * 4. * drawn;
    // Without an edge to follow, larger steps look just as smooth.
    let way = if is_soft(layer) { way / 5. } else { way };
    let back = if cycle.back { 2. } else { 1. };
    let smooth = if cycle.smooth { 1.5 } else { 1. };
    way * back * smooth / cycle.seconds.max(0.01)
}

impl Moving {
    pub(super) fn at(values: [f32; 6], began: f64) -> Self {
        Self {
            values: values.map(|position| SpringState {
                position,
                velocity: 0.,
            }),
            began,
            cycled: None,
            home: values,
        }
    }

    /// Without a name it may be another layer than before, which must not come
    /// flying from there.
    pub(super) fn settle(&mut self, home: [f32; 6], cycled: Option<[f32; 6]>) {
        if self.home != home || self.cycled.is_some() != cycled.is_some() {
            *self = Self {
                cycled,
                ..Self::at(home, self.began)
            };
        }
    }

    /// Where the cycle has moved it. When a cycle starts or ends, the layer
    /// glides there from where it was.
    pub(super) fn cycle(&mut self, now: Option<[f32; 6]>) -> [f32; 6] {
        let by = now.unwrap_or_default();
        if now.is_some() != self.cycled.is_some() {
            let before = self.cycled.unwrap_or_default();
            for (index, value) in self.values.iter_mut().enumerate() {
                value.position += before[index] - by[index];
            }
        }
        self.cycled = now;
        by
    }

    pub(super) fn step(&mut self, mut target: [f32; 6], motion: Motion, seconds: f32) -> bool {
        // Turns the short way round.
        target[2] += (self.values[2].position - target[2]).round();
        let spring = SpringConfig::new(motion.stiffness, motion.damping, 1.);
        let mut moving = false;
        for (index, value) in self.values.iter_mut().enumerate() {
            *value = spring.step(*value, target[index], seconds);
            let still = STILL[index];
            if (value.position - target[index]).abs() < still && value.velocity.abs() < still * 10.
            {
                *value = SpringState {
                    position: target[index],
                    velocity: 0.,
                };
            } else {
                moving = true;
            }
        }
        moving
    }
}

#[derive(Clone, Copy)]
pub(super) struct Placed {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) turn: f32,
    pub(super) scale: f32,
    pub(super) opacity: f32,
    pub(super) drawn: f32,
    pub(super) clip: Option<Bounds<Pixels>>,
    pub(super) round: Option<(Bounds<Pixels>, Corners<Pixels>)>,
}

impl Placed {
    pub(super) const START: Self = Self {
        x: 0.,
        y: 0.,
        turn: 0.,
        scale: 1.,
        opacity: 1.,
        drawn: 1.,
        clip: None,
        round: None,
    };

    pub(super) fn inside(self, [x, y, turn, scale, opacity, drawn]: [f32; 6]) -> Self {
        let at = self.point(x, y);
        Self {
            x: at.x.into(),
            y: at.y.into(),
            turn: self.turn + turn,
            scale: self.scale * scale,
            opacity: self.opacity * opacity.clamp(0., 1.),
            drawn: drawn.clamp(0., 1.),
            clip: self.clip,
            round: self.round,
        }
    }

    pub(super) fn point(&self, x: f32, y: f32) -> Point<Pixels> {
        let (sin, cos) = (self.turn * TAU).sin_cos();
        let (x, y) = (x * self.scale, y * self.scale);
        point(
            px(self.x + x * cos - y * sin),
            px(self.y + x * sin + y * cos),
        )
    }

    pub(super) fn bounds(&self, block: &Block) -> Bounds<Pixels> {
        let scale = self.scale.abs();
        Bounds::new(
            point(
                px(self.x + block.left * scale),
                px(self.y + block.top * scale),
            ),
            size(px(block.width * scale), px(block.height * scale)),
        )
    }

    /// The block as far as a round clip lets it show.
    pub(super) fn cut(&self, block: &Block) -> (Bounds<Pixels>, Corners<Pixels>) {
        let (bounds, own) = (self.bounds(block), corners(block, self.scale.abs()));
        let Some((clip, round)) = self.round else {
            return (bounds, own);
        };
        let shown = bounds.intersect(&clip);
        let corner = |at: fn(&Bounds<Pixels>) -> Point<Pixels>, own, round| {
            let near = |other: Point<Pixels>| {
                let away = at(&shown) - other;
                away.x.abs() < px(0.1) && away.y.abs() < px(0.1)
            };
            match (near(at(&clip)), near(at(&bounds))) {
                (true, _) => round,
                (_, true) => own,
                _ => px(0.),
            }
        };
        let corners = Corners {
            top_left: corner(|b| b.origin, own.top_left, round.top_left),
            top_right: corner(|b| b.top_right(), own.top_right, round.top_right),
            bottom_right: corner(|b| b.bottom_right(), own.bottom_right, round.bottom_right),
            bottom_left: corner(|b| b.bottom_left(), own.bottom_left, round.bottom_left),
        };
        (shown, corners)
    }

    pub(super) fn is_straight(&self) -> bool {
        (self.turn - self.turn.round()).abs() < 1e-4 && self.scale > 0.
    }
}
