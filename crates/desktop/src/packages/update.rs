//! Whether there is a newer Trilith. It only says so: whatever installed this
//! one also has to update it.

use crate::{config::state, packages::store};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::time::Duration;

const REPOSITORY: &str = "MegalithOfficial/trilith";
/// How long an answer is good for.
const FRESH: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    /// Reads `1.2.3`, with or without a `v`. Others aren't finished releases.
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || parts.next()?.parse().ok();
        let version = Self([next()?, next()?, next()?]);
        parts.next().is_none().then_some(version)
    }

    pub fn page(self) -> String {
        format!("https://github.com/{REPOSITORY}/releases/tag/v{self}")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [major, minor, patch] = self.0;
        write!(to, "{major}.{minor}.{patch}")
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The latest version, if it is newer than this one. Asks GitHub at most once
/// a day.
pub fn newer() -> Result<Option<Version>> {
    let note = state().join("latest-version");
    let known = std::fs::metadata(&note)
        .and_then(|about| about.modified())
        .is_ok_and(|when| when.elapsed().is_ok_and(|age| age < FRESH))
        .then(|| std::fs::read_to_string(&note).ok())
        .flatten()
        .and_then(|text| Version::parse(&text));
    let latest = match known {
        Some(latest) => latest,
        None => {
            let path = format!("/repos/{REPOSITORY}/releases/latest");
            let release: Release = serde_json::from_slice(&store::ask(&path, 1 << 20)?)?;
            let latest = Version::parse(&release.tag_name)
                .with_context(|| format!("{:?} isn't a version", release.tag_name))?;
            std::fs::create_dir_all(state())?;
            std::fs::write(&note, latest.to_string())?;
            latest
        }
    };
    let own = Version::parse(env!("CARGO_PKG_VERSION"));
    Ok(own.is_some_and(|own| latest > own).then_some(latest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_number() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("v0.10.0") > version("0.9.12"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert_eq!(version("v1.2.3\n").to_string(), "1.2.3");
        for text in ["", "1.2", "1.2.3.4", "v1.2.3-beta", "1.2.3/../x"] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }
}
