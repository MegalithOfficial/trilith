//! `widget.toml`: what a widget is called, what it may do and what people can
//! set. Everything a widget can reach is in here, so it can be shown to
//! someone before they add the widget.

use crate::bindings::Setting;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};
use url::Url;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    /// One line for the catalogue, starting with a verb.
    pub about: String,
    /// More about it, for its own page. An empty line starts a paragraph.
    #[serde(default)]
    pub description: String,
    /// Such as `"1.2"`, for people to see.
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    /// The sizes it looks right in, such as `"4x2"`. The first is the default.
    pub sizes: Vec<Size>,
    /// Which version of its facts and messages this is. It goes up when one is
    /// renamed or removed, so designs for the old ones aren't used. New ones
    /// don't get in the way of old designs.
    #[serde(default = "first")]
    pub facts: u32,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub settings: BTreeMap<String, Declared>,
}

/// `design.toml`: which widget a design draws. There are no permissions in it,
/// as a design can't ask for anything.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignManifest {
    pub id: String,
    /// The id of the widget.
    #[serde(rename = "for")]
    pub widget: String,
    /// The version of the widget's facts it was made for.
    #[serde(default = "first")]
    pub facts: u32,
    pub name: String,
    pub about: String,
    pub sizes: Vec<Size>,
}

fn first() -> u32 {
    1
}

/// Ids name files, so they have to be harmless.
pub fn check_id(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
        "an id has only lowercase letters, digits and dashes"
    );
    Ok(())
}

impl DesignManifest {
    /// Whether it can draw this widget.
    pub fn check(&self, widget: &Manifest) -> Result<()> {
        ensure!(
            self.widget == widget.id,
            "the design {} is for {}, not for {}",
            self.name,
            self.widget,
            widget.id
        );
        ensure!(
            self.facts == widget.facts,
            "the design {} was made for version {} of what {} tells designs, which is now \
             version {}",
            self.name,
            self.facts,
            widget.name,
            widget.facts
        );
        Ok(())
    }

    pub fn read(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("couldn't read {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("in {}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let manifest: Self = toml::from_str(text)?;
        check_id(&manifest.id)?;
        check_id(&manifest.widget)?;
        ensure!(
            !manifest.sizes.is_empty(),
            "a design needs at least one size"
        );
        Ok(manifest)
    }
}

/// A size in grid cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Size {
    pub columns: u8,
    pub rows: u8,
}

impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}x{}", self.columns, self.rows)
    }
}

impl TryFrom<String> for Size {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.split_once('x')
            .and_then(|(columns, rows)| Some((columns.parse().ok()?, rows.parse().ok()?)))
            .filter(|(columns, rows)| (1..=16).contains(columns) && (1..=16).contains(rows))
            .map(|(columns, rows)| Size { columns, rows })
            .ok_or_else(|| format!("\"{text}\" isn't a size like \"4x2\""))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum System {
    Processor,
    Graphics,
    Memory,
    Network,
    Disk,
    Battery,
    Servers,
}

/// Nothing is allowed unless it is listed. Clocks and the widget's own storage
/// need no permission.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Permissions {
    pub system: Vec<System>,
    /// Hosts it may talk to, over HTTPS. `"*.example.com"` covers subdomains.
    pub hosts: Vec<String>,
    /// Secrets the runtime may sign its requests with.
    pub secrets: Vec<String>,
    /// See and control what is playing.
    pub media: bool,
    pub notify: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Web,
    Account,
    Computer,
    Media,
    Notify,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Access {
    pub kind: Kind,
    pub text: String,
}

impl Access {
    fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}

/// A setting, from which the settings window makes a control.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub label: String,
    #[serde(default)]
    pub note: String,
    pub default: Default_,
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Default_ {
    Toggle(bool),
    Number(f64),
    Text(String),
}

impl From<&Default_> for Setting {
    fn from(value: &Default_) -> Self {
        match value {
            Default_::Toggle(value) => Setting::Toggle(*value),
            Default_::Number(value) => Setting::Number(*value),
            Default_::Text(value) => Setting::Text(value.clone()),
        }
    }
}

impl Manifest {
    pub fn read(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("couldn't read {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("in {}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let manifest: Self = toml::from_str(text)?;
        check_id(&manifest.id)?;
        ensure!(
            !manifest.sizes.is_empty(),
            "a widget needs at least one size"
        );
        Ok(manifest)
    }

    /// The defaults, with what the user chose on top. Values of the wrong type
    /// and settings the manifest doesn't declare are left out.
    pub fn settings(&self, chosen: &BTreeMap<String, Setting>) -> Vec<(String, Setting)> {
        self.settings
            .iter()
            .map(|(name, declared)| {
                let default = Setting::from(&declared.default);
                let value = chosen
                    .get(name)
                    .filter(|value| {
                        std::mem::discriminant(*value) == std::mem::discriminant(&default)
                    })
                    .cloned();
                (name.clone(), value.unwrap_or(default))
            })
            .collect()
    }
}

impl Permissions {
    pub fn allows_url(&self, url: &Url) -> bool {
        if url.scheme() != "https" || url.port().is_some() || !url.username().is_empty() {
            return false;
        }
        url.domain().is_some_and(|domain| {
            self.hosts
                .iter()
                .any(|allowed| match allowed.strip_prefix("*.") {
                    Some(parent) => domain
                        .strip_suffix(parent)
                        .is_some_and(|rest| rest.ends_with('.')),
                    None => domain == allowed,
                })
        })
    }

    /// What to tell people before they add the widget.
    pub fn describe(&self) -> Vec<Access> {
        let mut lines = Vec::new();
        for host in &self.hosts {
            lines.push(Access::new(Kind::Web, format!("Connect to {host}")));
        }
        for secret in &self.secrets {
            lines.push(Access::new(
                Kind::Account,
                format!("Use your {secret} account, without seeing its password"),
            ));
        }
        if !self.system.is_empty() {
            let parts: Vec<_> = self
                .system
                .iter()
                .map(|system| format!("{system:?}").to_lowercase())
                .collect();
            lines.push(Access::new(
                Kind::Computer,
                format!("Read the state of your {}", parts.join(", ")),
            ));
        }
        if self.media {
            lines.push(Access::new(Kind::Media, "See and control what is playing"));
        }
        if self.notify {
            lines.push(Access::new(Kind::Notify, "Send notifications"));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_hosts_over_https() {
        let permissions = Permissions {
            hosts: vec!["api.github.com".into(), "*.example.com".into()],
            ..Default::default()
        };
        let allows = |url: &str| permissions.allows_url(&Url::parse(url).unwrap());
        assert!(allows("https://api.github.com/graphql"));
        assert!(allows("https://a.b.example.com/"));
        for url in [
            "http://api.github.com/",
            "https://api.github.com:8443/",
            "https://api.github.com.evil.com/",
            "https://evilexample.com/",
            "https://example.com/",
            "https://api.github.com@evil.com/",
            "https://user@api.github.com/",
            "https://127.0.0.1/",
            "file:///etc/passwd",
        ] {
            assert!(!allows(url), "{url}");
        }
    }

    #[test]
    fn a_wrong_setting_falls_back_to_the_default() {
        let manifest = Manifest::parse(
            "id='a'\nname='A'\nabout=''\nsizes=['2x2']\n[settings.city]\nlabel='City'\ndefault='Genoa'\n",
        )
        .unwrap();
        let chosen = BTreeMap::from([
            ("city".to_owned(), Setting::Toggle(true)),
            ("other".to_owned(), Setting::Toggle(true)),
        ]);
        assert_eq!(
            manifest.settings(&chosen),
            [("city".to_owned(), Setting::Text("Genoa".into()))]
        );
    }

    #[test]
    fn ids_cannot_be_paths() {
        assert!(Manifest::parse("id='../a'\nname=''\nabout=''\nsizes=['2x2']").is_err());
    }
}
