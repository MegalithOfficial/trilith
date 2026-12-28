//! Where layers are, and how they get there.

use super::*;

/// Everything about a layer that moves.
#[derive(Clone, Copy)]
pub(super) struct Moving {
    /// x, y, turn, scale, opacity and how much of the stroke is drawn.
    pub(super) values: [SpringState; 6],
    /// On the stage's clock.
    pub(super) began: f64,
}

/// Differences too small to see.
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

impl Moving {
    pub(super) fn at(values: [f32; 6], began: f64) -> Self {
        Self {
            values: values.map(|position| SpringState {
                position,
                velocity: 0.,
            }),
            began,
        }
    }

    /// One step towards `target`. Returns whether there is more to go.
    pub(super) fn step(&mut self, mut target: [f32; 6], motion: Motion, seconds: f32) -> bool {
        // The short way round.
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

/// Where a layer ends up on the tile, with its groups counted in.
#[derive(Clone, Copy)]
pub(super) struct Placed {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) turn: f32,
    pub(super) scale: f32,
    pub(super) opacity: f32,
    pub(super) drawn: f32,
    pub(super) clip: Option<Bounds<Pixels>>,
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

    /// Where a block goes, when it isn't turned.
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

    pub(super) fn is_straight(&self) -> bool {
        (self.turn - self.turn.round()).abs() < 1e-4 && self.scale > 0.
    }
}
