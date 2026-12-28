//! Finds what people have published on GitHub.
//!
//! A repository with the topic `trilith-widget` is looked at. Its latest release
//! has a `trilith.toml` that lists packages, next to the packages themselves and
//! their pictures. What is said there is only used to show it: what a widget may
//! do is read from the package.

use crate::packages::bundle::{Bundle, Kind, Origin, is_plain};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{sync::LazyLock, time::Duration};
use trilith_runtime::manifest::check_id;

pub const TOPIC: &str = "trilith-widget";
const MOST_REPOSITORIES: usize = 60;
const MOST_PACKAGES: usize = 40;

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .https_only(test_server().is_none())
        .user_agent("trilith")
        .build()
        .into()
});

/// Something else to ask in place of GitHub, to try things out.
fn test_server() -> Option<String> {
    cfg!(debug_assertions)
        .then(|| std::env::var("TRILITH_STORE").ok())
        .flatten()
}

/// `trilith.toml` in a release.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Index {
    #[serde(default, rename = "package")]
    pub packages: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// The widget a design is for.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub widget: Option<String>,
    /// The package, a file in the same release.
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    /// Such as `someone/their-widgets`.
    pub repository: String,
    pub stars: u64,
    pub entry: Entry,
}

#[derive(Deserialize)]
struct Found {
    items: Vec<Repository>,
}

#[derive(Deserialize)]
struct Repository {
    full_name: String,
    #[serde(default)]
    stargazers_count: u64,
}

fn get(url: &str, most: u64) -> Result<Vec<u8>> {
    let mut response = AGENT.get(url).call().map_err(|error| match error {
        ureq::Error::StatusCode(403 | 429) => {
            anyhow::anyhow!("GitHub wants us to wait a minute")
        }
        ureq::Error::StatusCode(404) => anyhow::anyhow!("it isn't there any more"),
        ureq::Error::StatusCode(code) => anyhow::anyhow!("GitHub answered with error {code}"),
        _ => anyhow::anyhow!("GitHub can't be reached"),
    })?;
    response
        .body_mut()
        .with_config()
        .limit(most)
        .read_to_vec()
        .context("the download was cut off or is too large")
}

pub(super) fn ask(path: &str, most: u64) -> Result<Vec<u8>> {
    let server = test_server().unwrap_or_else(|| "https://api.github.com".into());
    get(&format!("{server}{path}"), most)
}

/// The address of a file in the latest release. Both parts have to be checked.
fn asset(repository: &str, file: &str) -> String {
    let server = test_server().unwrap_or_else(|| "https://github.com".into());
    let file = file.replace(' ', ".");
    format!("{server}/{repository}/releases/latest/download/{file}")
}

fn is_repository(name: &str) -> bool {
    name.split_once('/').is_some_and(|(owner, name)| {
        [owner, name].iter().all(|part| {
            !part.is_empty()
                && !part.bytes().all(|byte| byte == b'.')
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        })
    })
}

/// Fits what a stranger wrote into the space it gets.
fn shorten(text: &mut String, most: usize) {
    if let Some((end, _)) = text.char_indices().nth(most) {
        text.truncate(end);
        text.push('…');
    }
}

fn read_index(text: &str) -> Result<Vec<Entry>> {
    let index: Index = toml::from_str(text)?;
    let good = |entry: &Entry| {
        check_id(&entry.id).is_ok()
            && is_plain(&entry.file)
            && entry.picture.as_deref().is_none_or(is_plain)
            && !entry.name.trim().is_empty()
            && match (&entry.widget, entry.kind) {
                (Some(widget), Kind::Design) => check_id(widget).is_ok(),
                (None, Kind::Widget | Kind::Style) => true,
                _ => false,
            }
    };
    let mut entries: Vec<_> = index.packages.into_iter().filter(good).collect();
    entries.truncate(MOST_PACKAGES);
    for entry in &mut entries {
        shorten(&mut entry.name, 60);
        shorten(&mut entry.about, 200);
        shorten(&mut entry.description, 4000);
        shorten(&mut entry.version, 20);
    }
    Ok(entries)
}

/// Everything there is, the most liked first. Blocks for a while.
pub fn search() -> Result<Vec<Listing>> {
    let path =
        format!("/search/repositories?q=topic:{TOPIC}&sort=stars&per_page={MOST_REPOSITORIES}");
    let found: Found = serde_json::from_slice(&ask(&path, 8 << 20)?)
        .context("GitHub's answer doesn't make sense")?;
    let repositories: Vec<_> = found
        .items
        .into_iter()
        .filter(|repository| is_repository(&repository.full_name))
        .take(MOST_REPOSITORIES)
        .collect();
    let read = |repository: &Repository| {
        // Many will have the topic before their first release.
        let index = get(&asset(&repository.full_name, "trilith.toml"), 1 << 20).ok()?;
        let entries = read_index(std::str::from_utf8(&index).ok()?)
            .inspect_err(|error| eprintln!("trilith: {}: {error:#}", repository.full_name));
        Some(
            entries
                .ok()?
                .into_iter()
                .map(|entry| Listing {
                    repository: repository.full_name.clone(),
                    stars: repository.stargazers_count,
                    entry,
                })
                .collect::<Vec<_>>(),
        )
    };
    let mut listings = Vec::new();
    for some in repositories.chunks(12) {
        std::thread::scope(|scope| {
            let reading: Vec<_> = some.iter().map(|one| scope.spawn(|| read(one))).collect();
            for one in reading {
                listings.extend(one.join().ok().flatten().unwrap_or_default());
            }
        });
    }
    Ok(listings)
}

impl Listing {
    pub fn owner(&self) -> &str {
        self.repository.split('/').next().unwrap_or_default()
    }

    pub fn page(&self) -> String {
        format!("https://github.com/{}", self.repository)
    }

    pub fn origin(&self) -> Origin {
        Origin {
            repository: self.repository.clone(),
            version: self.entry.version.clone(),
        }
    }

    pub fn picture(&self) -> Result<Vec<u8>> {
        let file = self.entry.picture.as_ref().context("it has no picture")?;
        get(&asset(&self.repository, file), 6 << 20)
    }

    /// Fetches the package. It has to be what the listing said it is.
    pub fn download(&self) -> Result<Bundle> {
        let bytes = get(&asset(&self.repository, &self.entry.file), 32 << 20)?;
        let bundle = Bundle::read(&bytes, &self.entry.id)?;
        if (bundle.kind(), bundle.id()) != (self.entry.kind, self.entry.id.as_str()) {
            bail!("the package is something else than what was announced");
        }
        ensure!(
            bundle.widget() == self.entry.widget.as_deref(),
            "the design is for another widget"
        );
        Ok(bundle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listings_cannot_point_elsewhere() {
        let entry = |more: &str| {
            let text = format!("[[package]]\nname = 'A'\n{more}");
            read_index(&text).map_or(0, |entries| entries.len())
        };
        assert_eq!(entry("kind='widget'\nid='a'\nfile='a.trilith'"), 1);
        assert_eq!(entry("kind='design'\nid='a'\nfile='a.trilith'\nfor='b'"), 1);
        for bad in [
            "kind='widget'\nid='../a'\nfile='a.trilith'",
            "kind='widget'\nid='a'\nfile='../../a.trilith'",
            "kind='widget'\nid='a'\nfile='a.trilith'\npicture='a/b.png'",
            "kind='design'\nid='a'\nfile='a.trilith'",
            "kind='program'\nid='a'\nfile='a.trilith'",
        ] {
            assert_eq!(entry(bad), 0, "{bad}");
        }
        assert!(is_repository("some-one/their.widgets"));
        for bad in ["one", "a/b/c", "../b", "a/", "a/b?c"] {
            assert!(!is_repository(bad), "{bad}");
        }
    }

    #[test]
    fn long_texts_are_cut_between_letters() {
        let mut text = "ğüşiöç".to_owned();
        shorten(&mut text, 3);
        assert_eq!(text, "ğüş…");
    }
}
