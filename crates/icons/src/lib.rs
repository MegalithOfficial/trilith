//! The icons widgets and designs can use, which Trilith has built in.
//!
//! They are the ones from [Phosphor](https://phosphoricons.com), without the
//! logos of companies, and those of [GitHub](https://primer.style/octicons),
//! which start with `GITHUB_`. A widget only carries the names it uses.

#[cfg(feature = "drawings")]
mod drawings;
mod names;

#[cfg(feature = "drawings")]
pub use drawings::*;
pub use names::NAMES;

use serde::{Deserialize, Deserializer, Serialize, de::Error};

/// The name of an icon, such as `Icon::CLOUD_RAIN`.
///
/// To see them all, open the window of Trilith and choose Develop, Icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Icon(&'static str);

impl Icon {
    /// Finds an icon by its name, such as `cloud-rain`. This puts all names
    /// into the widget, so prefer the constants where you can.
    pub fn named(name: &str) -> Option<Self> {
        let index = NAMES.binary_search(&name).ok()?;
        Some(Self(NAMES[index]))
    }

    /// An SVG file of the widget itself, in its folder `icons`:
    ///
    /// `const LEAF: Icon = Icon::file("icons/leaf.svg");`
    ///
    /// Only its shape counts, as the style decides the colour. A design shows
    /// its own files with `image` instead.
    pub const fn file(path: &'static str) -> Self {
        assert!(is_file(path), "it has to be like icons/name.svg");
        Self(path)
    }

    pub const fn name(self) -> &'static str {
        self.0
    }
}

/// Whether it is the path of an icon that a widget brings along.
pub const fn is_file(path: &str) -> bool {
    let (path, start, end) = (path.as_bytes(), b"icons/", b".svg");
    if path.len() <= start.len() + end.len() {
        return false;
    }
    let mut at = 0;
    while at < path.len() {
        let left = path.len() - at;
        let right = if at < start.len() {
            path[at] == start[at]
        } else if left <= end.len() {
            path[at] == end[end.len() - left]
        } else {
            path[at].is_ascii_alphanumeric() || path[at] == b'-' || path[at] == b'_'
        };
        if !right {
            return false;
        }
        at += 1;
    }
    true
}

impl<'de> Deserialize<'de> for Icon {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let name = String::deserialize(from)?;
        Self::named(&name).ok_or_else(|| D::Error::custom(format!("there is no icon {name}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_can_be_found() {
        assert!(NAMES.is_sorted());
        assert_eq!(Icon::named("cloud-rain"), Some(Icon::CLOUD_RAIN));
        assert_eq!(Icon::named("cloud-ran"), None);
    }

    #[test]
    fn files_stay_in_their_folder() {
        assert_eq!(Icon::file("icons/leaf.svg").name(), "icons/leaf.svg");
        for path in [
            "leaf",
            "icons/.svg",
            "icons/leaf.png",
            "icons/../leaf.svg",
            "icons/a/leaf.svg",
            "/icons/leaf.svg",
        ] {
            assert!(!is_file(path), "{path}");
        }
    }
}
