use std::{collections::HashMap, sync::LazyLock};

/// How much of its colour the back of a drawing has.
pub const BACK: f32 = 0.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weight {
    Thin,
    Light,
    #[default]
    Regular,
    Bold,
    Fill,
    Duotone,
}

/// Shapes in the notation of SVG, filled by the nonzero rule.
#[derive(Clone, Copy, Debug)]
pub struct Drawing {
    pub front: &'static str,
    /// A fainter one behind it, or nothing.
    pub back: &'static str,
    /// How wide and high the space is that they are drawn in.
    pub side: f32,
}

type Set = LazyLock<HashMap<&'static str, Drawing>>;

fn read(text: &'static str) -> HashMap<&'static str, Drawing> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let name = parts.next()?;
            let front = parts.next().unwrap_or_default();
            let back = parts.next().unwrap_or_default();
            let side = 256.;
            Some((name, Drawing { front, back, side }))
        })
        .collect()
}

static THIN: Set = LazyLock::new(|| read(include_str!("../assets/thin.txt")));
static LIGHT: Set = LazyLock::new(|| read(include_str!("../assets/light.txt")));
static REGULAR: Set = LazyLock::new(|| read(include_str!("../assets/regular.txt")));
static BOLD: Set = LazyLock::new(|| read(include_str!("../assets/bold.txt")));
static FILL: Set = LazyLock::new(|| read(include_str!("../assets/fill.txt")));
static DUOTONE: Set = LazyLock::new(|| read(include_str!("../assets/duotone.txt")));

/// The ones of GitHub: fine, bold and filled.
static GITHUB: LazyLock<HashMap<&'static str, [Drawing; 3]>> = LazyLock::new(|| {
    include_str!("../assets/github.txt")
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let name = parts.next()?;
            let mut drawing = || {
                Some(Drawing {
                    side: parts.next()?.parse().ok()?,
                    front: parts.next()?,
                    back: "",
                })
            };
            Some((name, [drawing()?, drawing()?, drawing()?]))
        })
        .collect()
});

impl Weight {
    pub const ALL: [Self; 6] = [
        Self::Thin,
        Self::Light,
        Self::Regular,
        Self::Bold,
        Self::Fill,
        Self::Duotone,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Thin => "thin",
            Self::Light => "light",
            Self::Regular => "regular",
            Self::Bold => "bold",
            Self::Fill => "fill",
            Self::Duotone => "duotone",
        }
    }
}

/// What an icon looks like. A question mark stands in for unknown ones, which a
/// widget made for a later version may ask for.
pub fn drawing(name: &str, weight: Weight) -> Drawing {
    if let Some([fine, bold, fill]) = GITHUB.get(name) {
        return match weight {
            Weight::Thin | Weight::Light | Weight::Regular | Weight::Duotone => *fine,
            Weight::Bold => *bold,
            Weight::Fill => *fill,
        };
    }
    let set = match weight {
        Weight::Thin => &THIN,
        Weight::Light => &LIGHT,
        Weight::Regular => &REGULAR,
        Weight::Bold => &BOLD,
        Weight::Fill => &FILL,
        Weight::Duotone => &DUOTONE,
    };
    *set.get(name).unwrap_or_else(|| &set["question"])
}

pub fn svg(name: &str, weight: Weight) -> String {
    let Drawing { front, back, side } = drawing(name, weight);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}"><path d="{back}" opacity="{BACK}"/><path d="{front}"/></svg>"#
    )
}

/// Every icon with other words for what it shows, separated by spaces.
pub fn tags() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../assets/tags.txt")
        .lines()
        .map(|line| line.split_once('\t').unwrap_or((line, "")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NAMES;

    #[test]
    fn every_icon_has_every_weight() {
        for set in [&THIN, &LIGHT, &REGULAR, &BOLD, &FILL, &DUOTONE] {
            assert_eq!(set.len() + GITHUB.len(), NAMES.len());
            let known = |name: &&str| set.contains_key(name) || GITHUB.contains_key(name);
            assert!(NAMES.iter().all(known));
        }
        assert!(tags().map(|(name, _)| name).eq(NAMES));
    }

    #[test]
    fn unknown_ones_have_a_stand_in() {
        let unknown = drawing("no-such-icon", Weight::Bold).front;
        assert_eq!(unknown, drawing("question", Weight::Bold).front);
    }
}
