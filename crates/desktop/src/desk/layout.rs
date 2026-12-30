use crate::config::{self, scale};
use trilith_runtime::manifest::Size;

/// On the desktop, where all widgets may be larger or smaller than usual.
pub fn width(size: Size) -> f32 {
    config::width(size) * scale()
}

pub fn height(size: Size) -> f32 {
    config::height(size) * scale()
}

pub fn gap() -> f32 {
    config::GAP * scale()
}

pub fn pitch() -> f32 {
    config::PITCH * scale()
}

/// Cells from the left and top, or from the right and bottom when negative.
pub type Spot = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

pub fn margin(cells: i32) -> f32 {
    gap() + (if cells < 0 { -cells - 1 } else { cells }) as f32 * pitch()
}

impl Area {
    pub fn new((x, y): Spot, size: Size, screen: (f32, f32)) -> Self {
        let along = |cells: i32, length: f32, screen: f32| {
            if cells < 0 {
                screen - margin(cells) - length
            } else {
                margin(cells)
            }
        };
        let left = along(x, width(size), screen.0);
        let top = along(y, height(size), screen.1);
        Self {
            left,
            top,
            right: left + width(size),
            bottom: top + height(size),
        }
    }

    pub fn size(&self) -> (f32, f32) {
        (self.right - self.left, self.bottom - self.top)
    }

    pub fn contains(&self, other: &Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }

    pub fn shifted(&self, (x, y): (f32, f32)) -> Self {
        Self {
            left: self.left + x,
            top: self.top + y,
            right: self.right + x,
            bottom: self.bottom + y,
        }
    }

    fn is_free(&self, others: &[Self]) -> bool {
        let gap = gap() - 0.5;
        !others.iter().any(|other| {
            self.left < other.right + gap
                && other.left < self.right + gap
                && self.top < other.bottom + gap
                && other.top < self.bottom + gap
        })
    }

    pub fn fits(&self, others: &[Self], screen: (f32, f32)) -> bool {
        self.left >= 0.
            && self.top >= 0.
            && self.right <= screen.0
            && self.bottom <= screen.1
            && self.is_free(others)
    }
}

/// The free cell closest to `left` and `top`. Cells that line up with another
/// widget are preferred, even if they are a bit further away.
pub fn snap(
    (left, top): (f32, f32),
    size: Size,
    others: &[Area],
    screen: (f32, f32),
) -> Option<Spot> {
    let reach = 2.5 * pitch();
    const DETOUR: f32 = 20.;
    let axis = |wanted: f32, length: f32, screen: f32, edges: Vec<(f32, f32)>| {
        let count = (screen / pitch()) as i32;
        let wanted = wanted.min(screen - gap() - length).max(gap());
        let far = wanted + length / 2. > screen / 2.;
        (-count..count)
            .filter_map(|cells| {
                let start = if cells < 0 {
                    screen - margin(cells) - length
                } else {
                    margin(cells)
                };
                let mut away = (start - wanted).abs();
                if start < 0. || start + length > screen || away > reach {
                    return None;
                }
                let lines_up = |edge: f32| (start - edge).abs() < 0.5;
                if edges
                    .iter()
                    .any(|(from, to)| lines_up(*from) || lines_up(to - length))
                {
                    away -= DETOUR;
                }
                if (cells < 0) != far {
                    away += DETOUR / 2.;
                }
                Some((cells, start, away))
            })
            .collect::<Vec<_>>()
    };
    let across = others.iter().map(|other| (other.left, other.right));
    let down = others.iter().map(|other| (other.top, other.bottom));
    let xs = axis(left, width(size), screen.0, across.collect());
    let ys = axis(top, height(size), screen.1, down.collect());
    let mut best = None;
    for (x, left, across) in &xs {
        for (y, top, down) in &ys {
            let away = across.max(0.).hypot(down.max(0.)) + (across + down) * 0.01;
            if best.is_some_and(|(least, _)| least <= away) {
                continue;
            }
            let area = Area {
                left: *left,
                top: *top,
                right: left + width(size),
                bottom: top + height(size),
            };
            if area.is_free(others) {
                best = Some((away, (*x, *y)));
            }
        }
    }
    best.map(|(_, spot)| spot)
}

/// The place after a resize. The corner across from the dragged one stays where
/// it is.
pub fn stretch((x, y): Spot, from: Size, to: Size, right: bool, bottom: bool) -> Option<Spot> {
    let axis = |cells: i32, more: i32, end: bool| {
        let moved = match (cells < 0, end) {
            (false, true) | (true, false) => cells,
            (false, false) => cells - more,
            (true, true) => cells + more,
        };
        ((moved < 0) == (cells < 0)).then_some(moved)
    };
    let more = |from: u8, to: u8| i32::from(to) - i32::from(from);
    Some((
        axis(x, more(from.columns, to.columns), right)?,
        axis(y, more(from.rows, to.rows), bottom)?,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub upright: bool,
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

pub fn guides(area: &Area, others: &[Area]) -> Vec<Guide> {
    let mut guides = Vec::new();
    for upright in [true, false] {
        let edges = |area: &Area| match upright {
            true => ([area.left, area.right], (area.top, area.bottom)),
            false => ([area.top, area.bottom], (area.left, area.right)),
        };
        let (own, along) = edges(area);
        for at in own {
            let level = others
                .iter()
                .map(edges)
                .filter(|(other, _)| other.iter().any(|edge| (edge - at).abs() < 0.5));
            let ends = level.map(|(_, ends)| ends).reduce(join);
            if let Some((from, to)) = ends.map(|ends| join(ends, along)) {
                guides.push(Guide {
                    upright,
                    at,
                    from,
                    to,
                });
            }
        }
    }
    guides
}

fn join(one: (f32, f32), other: (f32, f32)) -> (f32, f32) {
    (one.0.min(other.0), one.1.max(other.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (f32, f32) = (1920., 1080.);

    fn size(columns: u8, rows: u8) -> Size {
        Size { columns, rows }
    }

    fn area(spot: Spot, size: Size) -> Area {
        Area::new(spot, size, SCREEN)
    }

    #[test]
    fn widgets_snap_to_the_closest_free_cell() {
        let small = size(2, 2);
        assert_eq!(snap((20., 10.), small, &[], SCREEN), Some((0, 0)));
        assert_eq!(snap((1900., 1070.), small, &[], SCREEN), Some((-1, -1)));
        let first = area((0, 0), small);
        let spot = snap((90., 16.), small, &[first], SCREEN).unwrap();
        assert_eq!(spot, (2, 0));
        assert_eq!(area(spot, small).left - first.right, gap());
        let right = area((-11, 0), small);
        let below = snap((right.left - 8., 210.), small, &[right], SCREEN).unwrap();
        assert_eq!(area(below, small).left, right.left);
    }

    #[test]
    fn a_full_desktop_has_no_room() {
        let full = Area {
            left: 0.,
            top: 0.,
            right: SCREEN.0,
            bottom: SCREEN.1,
        };
        assert_eq!(snap((500., 500.), size(2, 2), &[full], SCREEN), None);
        assert_eq!(snap((0., 0.), size(4, 4), &[], (100., 100.)), None);
    }

    #[test]
    fn the_corner_across_stays() {
        let (small, large) = (size(2, 2), size(4, 4));
        for spot in [(4, 4), (-5, -5), (4, -5), (-5, 4)] {
            for (right, bottom) in [(true, true), (false, false), (true, false), (false, true)] {
                let before = area(spot, small);
                let after = area(stretch(spot, small, large, right, bottom).unwrap(), large);
                let across = |area: &Area| {
                    (
                        if right { area.left } else { area.right },
                        if bottom { area.top } else { area.bottom },
                    )
                };
                assert_eq!(across(&before), across(&after), "{spot:?} {right} {bottom}");
            }
        }
        assert_eq!(stretch((0, 0), small, large, false, true), None);
        assert_eq!(stretch((-1, 0), small, large, true, true), None);
    }
}
