use crate::bindings::Setting;
use anyhow::{Context, Result, ensure};
use indexmap::IndexMap;
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};
use url::Url;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub about: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    /// The sizes it looks right in, such as `"4x2"`. The first is the default.
    pub sizes: Vec<Size>,
    /// Goes up when a fact or message is renamed or removed, so designs for
    /// older versions aren't used.
    #[serde(default = "first")]
    pub facts: u32,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub settings: IndexMap<String, Declared>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignManifest {
    pub id: String,
    #[serde(rename = "for")]
    pub widget: String,
    #[serde(default = "first")]
    pub facts: u32,
    pub name: String,
    pub about: String,
    pub sizes: Vec<Size>,
}

fn first() -> u32 {
    1
}

/// Ids end up in paths.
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
    pub secrets: Vec<String>,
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

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub label: String,
    #[serde(default)]
    pub note: String,
    pub default: Default_,
    #[serde(default)]
    pub choices: Vec<String>,
    /// These four are for numbers.
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    #[serde(default)]
    pub unit: String,
}

impl Declared {
    /// What somebody chose, or the default if it can't be used.
    pub fn value(&self, chosen: Option<Setting>) -> Setting {
        match (chosen, Setting::from(&self.default)) {
            (Some(Setting::Toggle(on)), Setting::Toggle(_)) => Setting::Toggle(on),
            (Some(Setting::Number(number)), Setting::Number(_)) if number.is_finite() => {
                Setting::Number(self.fit(number))
            }
            (Some(Setting::Text(text)), Setting::Text(_))
                if self.choices.is_empty() || self.choices.contains(&text) =>
            {
                Setting::Text(text)
            }
            (_, default) => default,
        }
    }

    pub fn fit(&self, number: f64) -> f64 {
        let least = self.min.map_or(number, |min| number.max(min));
        self.max.map_or(least, |max| least.min(max))
    }

    fn check(&self) -> Result<()> {
        ensure!(
            self.step.is_none_or(|step| step > 0.),
            "its step has to be above 0"
        );
        let (min, max) = (
            self.min.unwrap_or(f64::NEG_INFINITY),
            self.max.unwrap_or(f64::INFINITY),
        );
        ensure!(min <= max, "its min is above its max");
        Ok(())
    }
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
        for (name, declared) in &manifest.settings {
            declared
                .check()
                .with_context(|| format!("in the setting {name}"))?;
        }
        Ok(manifest)
    }

    /// The defaults, with what the user chose on top. Values that don't fit
    /// and settings the manifest doesn't declare are left out.
    pub fn settings(&self, chosen: &BTreeMap<String, Setting>) -> Vec<(String, Setting)> {
        self.settings
            .iter()
            .map(|(name, declared)| (name.clone(), declared.value(chosen.get(name).cloned())))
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
