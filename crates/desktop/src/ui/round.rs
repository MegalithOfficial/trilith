//! Corners follow Apple's rule that shapes inside each other share a center:
//! the inner radius is the outer one without the space between them.

pub const WINDOW: f32 = 20.;
/// The space between the window and what lies along its edge.
pub const INSET: f32 = 8.;
pub const PANEL: f32 = inside(WINDOW, INSET);
/// Of buttons and fields, which are too far inside of anything to follow it.
pub const CONTROL: f32 = 8.;

pub const fn inside(outer: f32, space: f32) -> f32 {
    (outer - space).max(0.)
}

pub const fn around(inner: f32, space: f32) -> f32 {
    inner + space
}
