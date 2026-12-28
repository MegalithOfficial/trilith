//! `~/.config/trilith/config.toml`.

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
};
use trilith_runtime::{
    Setting,
    manifest::{Size, check_id},
};

/// The desktop is a grid of square cells with a gap between them.
const CELL: f32 = 80.;
pub const GAP: f32 = 16.;
pub const PITCH: f32 = CELL + GAP;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// What widgets look like unless they say otherwise.
    pub style: String,
    #[serde(rename = "widget")]
    pub widgets: Vec<Slot>,
}

/// One widget on the desktop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub id: String,
    /// Tells it from others of its kind, and what it keeps from what they keep.
    /// Written here once and then left alone, wherever the widget goes.
    #[serde(default)]
    pub instance: String,
    /// Cells from the left edge, or from the right edge when negative.
    pub x: i32,
    /// Cells from the top edge, or from the bottom edge when negative.
    pub y: i32,
    /// Such as `"4x2"`; the widget's first size when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// A design made for this widget, in place of a style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Toggle(bool),
    Number(f64),
    Text(String),
}

impl From<&Value> for Setting {
    fn from(value: &Value) -> Self {
        match value {
            Value::Toggle(value) => Setting::Toggle(*value),
            Value::Number(value) => Setting::Number(*value),
            Value::Text(value) => Setting::Text(value.clone()),
        }
    }
}

impl From<Setting> for Value {
    fn from(value: Setting) -> Self {
        match value {
            Setting::Toggle(value) => Value::Toggle(value),
            Setting::Number(value) => Value::Number(value),
            Setting::Text(value) => Value::Text(value),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let slot = |id: &str, x, y, size: &str| Slot {
            id: id.into(),
            instance: id.into(),
            x,
            y,
            size: Some(size.into()),
            style: None,
            design: None,
            settings: BTreeMap::new(),
        };
        Self {
            style: "glass".into(),
            widgets: vec![
                slot("clock", -1, 0, "2x2"),
                slot("disk", -3, 0, "2x2"),
                slot("system", -1, 2, "4x2"),
                slot("calendar", -1, 4, "4x4"),
            ],
        }
    }
}

pub fn width(size: Size) -> f32 {
    f32::from(size.columns) * PITCH - GAP
}

pub fn height(size: Size) -> f32 {
    f32::from(size.rows) * PITCH - GAP
}

fn dir(variable: &str, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(fallback)
        })
        .join("trilith")
}

pub fn state() -> PathBuf {
    dir("XDG_STATE_HOME", ".local/state")
}

/// Where installed widgets and people's own styles are.
pub fn data() -> PathBuf {
    dir("XDG_DATA_HOME", ".local/share")
}

impl Config {
    fn path() -> PathBuf {
        dir("XDG_CONFIG_HOME", ".config").join("config.toml")
    }

    /// The defaults on the first run. A file that doesn't parse is an error, so
    /// that a typo never makes us overwrite someone's desktop.
    pub fn load() -> Result<Self> {
        match std::fs::read_to_string(Self::path()) {
            Ok(text) => {
                let mut config: Self = toml::from_str(&text)?;
                if config.name_instances()? {
                    write(&config.add_names(&text)?)?;
                }
                Ok(config)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self) -> Result<()> {
        write(&toml::to_string_pretty(self)?)
    }

    /// Names the widgets that have no name yet, and says if there were any.
    fn name_instances(&mut self) -> Result<bool> {
        let mut taken = HashSet::new();
        for slot in self.widgets.iter().filter(|slot| !slot.instance.is_empty()) {
            check_id(&slot.instance).with_context(|| format!("instance = {:?}", slot.instance))?;
            ensure!(
                taken.insert(slot.instance.clone()),
                "two widgets are both the instance {:?}",
                slot.instance
            );
        }
        let mut named = false;
        for slot in self
            .widgets
            .iter_mut()
            .filter(|slot| slot.instance.is_empty())
        {
            let mut name = slot.id.clone();
            let mut number = 1;
            while !taken.insert(name.clone()) {
                number += 1;
                name = format!("{}-{number}", slot.id);
            }
            slot.instance = name;
            named = true;
        }
        Ok(named)
    }

    /// Puts the names into `text`, which keeps its comments.
    fn add_names(&self, text: &str) -> Result<String> {
        let mut document: toml_edit::DocumentMut = text.parse()?;
        let Some(tables) = document
            .get_mut("widget")
            .and_then(|widgets| widgets.as_array_of_tables_mut())
        else {
            // Written some other way, such as `widget = [{ … }]`.
            return Ok(toml::to_string_pretty(self)?);
        };
        for (table, slot) in tables.iter_mut().zip(&self.widgets) {
            table["instance"] = toml_edit::value(&slot.instance);
        }
        Ok(document.to_string())
    }
}

fn write(text: &str) -> Result<()> {
    let path = Config::path();
    std::fs::create_dir_all(path.parent().expect("the file is in a folder"))?;
    // Write, then rename, so a crash never leaves half a file behind.
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, text)?;
    Ok(std::fs::rename(&temporary, path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_config_survives_a_round_trip() {
        let mut config = Config::default();
        config.widgets[1]
            .settings
            .insert("path".into(), Value::Text("/".into()));
        let text = toml::to_string_pretty(&config).unwrap();
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
    }

    #[test]
    fn instances_get_names_that_stay() {
        let text = "# mine\n[[widget]]\nid = \"notes\"\nx = 0\ny = 0\n\n\
                    [[widget]] # the old one\nid = \"notes\"\ninstance = \"notes\"\nx = 4\ny = 0\n";
        let mut config: Config = toml::from_str(text).unwrap();
        assert!(config.name_instances().unwrap());
        let text = config.add_names(text).unwrap();
        assert!(
            text.contains("# mine") && text.contains("# the old one"),
            "{text}"
        );

        let mut again: Config = toml::from_str(&text).unwrap();
        assert!(!again.name_instances().unwrap());
        assert_eq!(again, config);
        assert_eq!(again.widgets[0].instance, "notes-2");
        assert_eq!(again.widgets[1].instance, "notes");

        again.widgets[0].instance = "notes".into();
        assert!(again.name_instances().is_err());
        again.widgets[0].instance = "../notes".into();
        assert!(again.name_instances().is_err());
    }
}
