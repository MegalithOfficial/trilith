//! What is playing, over MPRIS.

use crate::{
    bindings::trilith::widget::{data::Track, host::Control},
    sources::Pictures,
};
use anyhow::{Context, Result};
use std::{collections::HashMap, sync::Mutex};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{Array, OwnedValue, Value},
};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

static CONNECTION: Mutex<Option<Connection>> = Mutex::new(None);

fn connection() -> Result<Connection> {
    let mut connection = CONNECTION
        .lock()
        .expect("nothing panics while holding this");
    if connection.is_none() {
        *connection = Some(Connection::session()?);
    }
    Ok(connection.clone().expect("it was just made"))
}

fn properties(connection: &Connection, name: &str) -> Result<HashMap<String, OwnedValue>> {
    let proxy = Proxy::new(connection, name, PATH, "org.freedesktop.DBus.Properties")?;
    Ok(proxy.call("GetAll", &PLAYER)?)
}

/// The player to show: one that is playing, or else any that has a track.
fn current(connection: &Connection) -> Result<Option<(String, HashMap<String, OwnedValue>)>> {
    let names: Vec<String> = Proxy::new(
        connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?
    .call("ListNames", &())?;
    let mut paused = None;
    for name in names {
        // Plasma repeats the browser's players under a name of its own.
        if !name.starts_with(PREFIX) || name.ends_with("playerctld") {
            continue;
        }
        let Ok(properties) = properties(connection, &name) else {
            continue;
        };
        match text(properties.get("PlaybackStatus")).as_str() {
            "Playing" => return Ok(Some((name, properties))),
            "Paused" if paused.is_none() => paused = Some((name, properties)),
            _ => {}
        }
    }
    Ok(paused)
}

fn text(value: Option<&OwnedValue>) -> String {
    match value.map(|value| &**value) {
        Some(Value::Str(text)) => text.to_string(),
        Some(Value::Array(array)) => first(array),
        _ => String::new(),
    }
}

fn first(array: &Array) -> String {
    match array.iter().next() {
        Some(Value::Str(text)) => text.to_string(),
        _ => String::new(),
    }
}

fn seconds(value: Option<&OwnedValue>) -> f32 {
    match value.map(|value| &**value) {
        Some(Value::I64(micros)) => *micros as f32 / 1e6,
        Some(Value::U64(micros)) => *micros as f32 / 1e6,
        _ => 0.,
    }
}

pub fn now_playing(pictures: &Pictures) -> Result<Option<Track>> {
    let connection = connection()?;
    let Some((name, properties)) = current(&connection)? else {
        return Ok(None);
    };
    let metadata: HashMap<String, OwnedValue> = properties
        .get("Metadata")
        .and_then(|value| value.try_clone().ok())
        .and_then(|value| value.try_into().ok())
        .unwrap_or_default();
    let title = text(metadata.get("xesam:title"));
    if title.is_empty() {
        return Ok(None);
    }
    Ok(Some(Track {
        player: name.trim_start_matches(PREFIX).to_owned(),
        title,
        artist: text(metadata.get("xesam:artist")),
        cover: pictures.cover(&text(metadata.get("mpris:artUrl"))),
        position: seconds(properties.get("Position")),
        length: seconds(metadata.get("mpris:length")),
        playing: text(properties.get("PlaybackStatus")) == "Playing",
    }))
}

pub fn control(control: Control) -> Result<()> {
    let connection = connection()?;
    let (name, _) = current(&connection)?.context("nothing is playing")?;
    let method = match control {
        Control::Toggle => "PlayPause",
        Control::Next => "Next",
        Control::Previous => "Previous",
    };
    Proxy::new(&connection, name, PATH, PLAYER)?.call_method(method, &())?;
    Ok(())
}
