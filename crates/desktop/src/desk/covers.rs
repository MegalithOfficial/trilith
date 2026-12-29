use crate::{
    arrange::hidden,
    desk::{self, Desk, layout::Area, x11},
};
use anyhow::{Context as _, Result};
use async_channel::Sender;
use gpui::App;
use std::{collections::HashMap, path::PathBuf};
use zbus::{blocking::Connection, interface, proxy};

const SCRIPT: &str = "trilith-covers";

enum News {
    Windows(String),
    ShowsDesktop(bool),
}

struct Listener(Sender<News>);

#[interface(name = "dev.megalith.Trilith.Windows")]
impl Listener {
    fn covers(&self, windows: String) {
        let _ = self.0.try_send(News::Windows(windows));
    }
}

#[proxy(
    interface = "org.kde.KWin",
    default_service = "org.kde.KWin",
    default_path = "/KWin",
    gen_async = false,
    gen_blocking = true
)]
trait KWin {
    #[zbus(signal, name = "showingDesktopChanged")]
    fn showing_desktop_changed(&self, showing: bool) -> zbus::Result<()>;
}

/// KWin lets widgets draw even when nobody can see them. Most others don't.
pub fn follow(cx: &mut App) {
    if x11::get().is_some() || !hidden::is_kwin() {
        return;
    }
    let (send, changes) = async_channel::unbounded();
    let listening = cx.background_executor().spawn(async move { listen(send) });
    cx.spawn(async move |cx| {
        let _connection = match listening.await {
            Ok(connection) => connection,
            Err(error) => {
                eprintln!("trilith: hidden widgets won't rest: {error:#}");
                return;
            }
        };
        let mut terminals = HashMap::new();
        let (mut windows, mut shows_desktop) = (Vec::new(), false);
        while let Ok(news) = changes.recv().await {
            match news {
                News::Windows(text) => {
                    let areas = text.lines().filter_map(|line| read(line, &mut terminals));
                    windows = areas.collect();
                }
                News::ShowsDesktop(shows) => shows_desktop = shows,
            }
            let covers = if shows_desktop {
                Vec::new()
            } else {
                windows.clone()
            };
            cx.update(|cx| {
                cx.global_mut::<Desk>().covers = covers;
                desk::rest(cx);
            });
        }
    })
    .detach();
    cx.on_app_quit(|_| {
        let _ = hidden::scripting().and_then(|kwin| Ok(kwin.unload_script(SCRIPT)?));
        async {}
    })
    .detach();
}

fn listen(send: Sender<News>) -> Result<Connection> {
    let connection = Connection::session()?;
    connection.object_server().at("/", Listener(send.clone()))?;
    let shown = KWinProxy::new(&connection)?.receive_showing_desktop_changed()?;
    std::thread::spawn(move || {
        for signal in shown {
            let Ok(told) = signal.args() else {
                continue;
            };
            let news = News::ShowsDesktop(told.showing);
            if send.send_blocking(news).is_err() {
                return;
            }
        }
    });
    let name = connection.unique_name().context("the bus gave no name")?;
    // One is left when Trilith crashes.
    let _ = hidden::scripting()?.unload_script(SCRIPT);
    let text = include_str!("covers.js").replace(
        "const LISTENER = \"\";",
        &format!("const LISTENER = \"{name}\";"),
    );
    hidden::run(SCRIPT, &text)?;
    Ok(connection)
}

/// `x y width height app`. KWin doesn't say which windows are see-through, but
/// it is mostly terminals.
fn read(line: &str, terminals: &mut HashMap<String, bool>) -> Option<Area> {
    let mut parts = line.splitn(5, ' ');
    let mut number = || parts.next()?.parse::<f32>().ok();
    let (left, top, width, height) = (number()?, number()?, number()?, number()?);
    let app = parts.next().unwrap_or_default();
    let is_terminal = terminals
        .entry(app.to_owned())
        .or_insert_with(|| is_terminal(app));
    (!*is_terminal).then_some(Area {
        left,
        top,
        right: left + width,
        bottom: top + height,
    })
}

fn is_terminal(app: &str) -> bool {
    let home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let home = home.or_else(|| Some(std::env::home_dir()?.join(".local/share")));
    let shared = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    let shared = if shared.is_empty() {
        "/usr/local/share:/usr/share".to_owned()
    } else {
        shared
    };
    let folders = home.into_iter().chain(shared.split(':').map(PathBuf::from));
    let mut entries = folders.filter_map(|folder| {
        std::fs::read_to_string(folder.join(format!("applications/{app}.desktop"))).ok()
    });
    entries.next().is_some_and(|entry| {
        let mut lines = entry.lines();
        lines.any(|line| line.starts_with("Categories=") && line.contains("TerminalEmulator"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminals_cover_nothing() {
        let mut known = HashMap::from([("term".to_owned(), true), ("web".to_owned(), false)]);
        let area = read("10 20.5 100 50 web", &mut known).unwrap();
        assert_eq!((area.right, area.bottom), (110., 70.5));
        assert!(read("10 20 100 50 term", &mut known).is_none());
        assert!(read("nonsense", &mut known).is_none());
    }
}
