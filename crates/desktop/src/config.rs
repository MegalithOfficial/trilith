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
    /// Whether to look for a newer Trilith when the window opens.
    #[serde(skip_serializing_if = "Clone::clone")]
    pub updates: bool,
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

impl Slot {
    pub fn new(id: &str, (x, y): (i32, i32)) -> Self {
        Self {
            id: id.into(),
            instance: String::new(),
            x,
            y,
            size: None,
            style: None,
            design: None,
            settings: BTreeMap::new(),
        }
    }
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
            instance: id.into(),
            size: Some(size.into()),
            ..Slot::new(id, (x, y))
        };
        Self {
            style: "glass".into(),
            updates: true,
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

/// Where the widgets are that came with the program: `/usr/share/trilith` for
/// `/usr/bin/trilith`, and the same next to it anywhere else.
pub fn shared() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    let folder = program.parent()?.parent()?.join("share/trilith");
    (folder.is_dir() && folder != data()).then_some(folder)
}

impl Config {
    pub fn path() -> PathBuf {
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

    /// Only touches what changed, so comments and the order of things stay.
    pub fn save(&self) -> Result<()> {
        let text = std::fs::read_to_string(Self::path()).unwrap_or_default();
        write(&self.write_into(&text)?)
    }

    fn write_into(&self, text: &str) -> Result<String> {
        let plain = toml::to_string_pretty(self)?;
        let Ok(mut document) = text.parse::<toml_edit::DocumentMut>() else {
            return Ok(plain);
        };
        let wanted: toml_edit::DocumentMut = plain.parse()?;
        if document.get("style").and_then(|style| style.as_str()) != Some(&self.style) {
            document["style"] = toml_edit::value(&self.style);
        }
        let old = match document.remove("widget") {
            Some(toml_edit::Item::ArrayOfTables(old)) => old,
            None => toml_edit::ArrayOfTables::new(),
            Some(old) if old.as_array().is_some_and(|old| old.is_empty()) => {
                toml_edit::ArrayOfTables::new()
            }
            // Written some other way, such as `widget = [{ … }]`.
            Some(_) => return Ok(plain),
        };
        let mut tables = toml_edit::ArrayOfTables::new();
        let new = wanted
            .get("widget")
            .and_then(|widgets| widgets.as_array_of_tables());
        for new in new.into_iter().flatten() {
            let name = |table: &toml_edit::Table| {
                table
                    .get("instance")
                    .and_then(|name| name.as_str())
                    .map(str::to_owned)
            };
            let known = old.iter().find(|table| name(table) == name(new));
            let mut table = known.cloned().unwrap_or_else(|| {
                let mut table = toml_edit::Table::new();
                table.decor_mut().set_prefix("\n");
                table
            });
            merge(&mut table, new);
            tables.push(table);
        }
        document["widget"] = if tables.is_empty() {
            // Without it, the first widgets would come back.
            toml_edit::value(toml_edit::Array::new())
        } else {
            toml_edit::Item::ArrayOfTables(tables)
        };
        Ok(document.to_string())
    }

    /// Names the widgets that have no name yet, and says if there were any.
    pub fn name_instances(&mut self) -> Result<bool> {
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

/// Makes `table` say the same as `new`, leaving alone what already does.
fn merge(table: &mut dyn toml_edit::TableLike, new: &dyn toml_edit::TableLike) {
    let gone: Vec<String> = table
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| !new.contains_key(key))
        .collect();
    for key in gone {
        table.remove(&key);
    }
    for (key, value) in new.iter() {
        let plain = |item: &toml_edit::Item| {
            let value = item.as_value().cloned();
            value.map(|value| value.decorated("", "").to_string())
        };
        match table.get_mut(key) {
            Some(old) if old.is_table_like() && value.is_table_like() => merge(
                old.as_table_like_mut().expect("just checked"),
                value.as_table_like().expect("just checked"),
            ),
            Some(old) if plain(old).is_some() && plain(old) == plain(value) => {}
            Some(old) if old.is_value() && value.is_value() => {
                // Keep the space and the comment around it.
                let decor = old.as_value().expect("just checked").decor().clone();
                let mut value = value.as_value().expect("just checked").clone();
                *value.decor_mut() = decor;
                *old = toml_edit::Item::Value(value);
            }
            _ => {
                table.insert(key, value.clone());
            }
        }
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
    fn saving_keeps_comments() {
        let text = "# mine\nstyle = \"glass\" # best one\n\n[[widget]] # left\nid = \"clock\"\n\
                    instance = \"clock\"\nx = 0 # edge\ny = 0\n\
                    settings = { hours24 = true, seconds = false }\n\n\
                    [[widget]]\nid = \"disk\"\ninstance = \"disk\"\nx = 4\ny = 0\n";
        let mut config: Config = toml::from_str(text).unwrap();
        assert_eq!(config.write_into(text).unwrap(), text);

        config.widgets[0].x = 2;
        config.widgets[0].design = Some("dial".into());
        config.widgets[0]
            .settings
            .insert("seconds".into(), Value::Toggle(true));
        config.widgets.remove(1);
        config.widgets.push(Slot::new("system", (-1, 0)));
        let text = config.write_into(text).unwrap();
        for part in [
            "# mine",
            "# best one",
            "# left",
            "x = 2 # edge",
            "seconds = true",
        ] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config, "{text}");

        config.widgets.clear();
        let text = config.write_into(&text).unwrap();
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config, "{text}");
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
