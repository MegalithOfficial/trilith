use crate::desk::x11::{self, X11};
use anyhow::{Result, ensure};
use gpui::{App, Window};
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
use zbus::{blocking::Connection, proxy, zvariant::OwnedObjectPath};

/// KWin unloads scripts by name. With a fixed one, cleaning up could unload the
/// script of the next session.
static COUNT: AtomicU32 = AtomicU32::new(0);

#[proxy(
    interface = "org.kde.kwin.Scripting",
    default_service = "org.kde.KWin",
    default_path = "/Scripting",
    gen_async = false,
    gen_blocking = true
)]
pub trait Scripting {
    #[zbus(name = "loadScript")]
    fn load_script(&self, path: &str, name: &str) -> zbus::Result<i32>;
    #[zbus(name = "unloadScript")]
    fn unload_script(&self, name: &str) -> zbus::Result<bool>;
}

#[proxy(
    interface = "org.kde.kwin.Script",
    default_service = "org.kde.KWin",
    gen_async = false,
    gen_blocking = true
)]
trait Script {
    #[zbus(name = "run")]
    fn run(&self) -> zbus::Result<()>;
}

pub enum Hidden {
    KWin {
        scripting: ScriptingProxy<'static>,
        name: String,
    },
    X11(&'static X11),
}

impl Hidden {
    pub fn new() -> Option<Self> {
        let hidden = match x11::get() {
            Some(x11) if x11.shows_desktop() => return None,
            Some(x11) => Ok(Self::X11(x11)),
            None if is_kwin() => Self::with_kwin(),
            None => return None,
        };
        hidden
            .inspect_err(|error| eprintln!("trilith: other windows stay: {error:#}"))
            .ok()
    }

    fn with_kwin() -> Result<Self> {
        let name = format!(
            "trilith-arrange-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let text = include_str!("hidden.js").replace(
            "const PROGRAM = 0;",
            &format!("const PROGRAM = {};", std::process::id()),
        );
        let scripting = run(&name, &text)?;
        Ok(Self::KWin { scripting, name })
    }

    /// On X11 mapping a window ends "show desktop", so this has to run after
    /// ours is mapped.
    pub fn begin(&self, window: &Window, cx: &mut App) {
        let Self::X11(x11) = *self else {
            return;
        };
        window
            .spawn(cx, async move |cx| {
                let wait = |time| cx.background_executor().timer(Duration::from_millis(time));
                wait(150).await;
                let _ = x11.show_desktop(true);
                wait(150).await;
                let _ = cx.update(|window, _| x11.focus(window));
            })
            .detach();
    }

    /// Has to run before widgets get their windows back, for the same reason as
    /// in `begin`.
    pub fn before_end(&self) {
        if let Self::X11(x11) = self {
            let _ = x11.show_desktop(false);
        }
    }

    pub fn end(self) {
        if let Self::KWin { scripting, name } = self {
            std::thread::sleep(Duration::from_millis(800));
            let _ = scripting.unload_script(&name);
        }
    }
}

pub fn scripting() -> Result<ScriptingProxy<'static>> {
    Ok(ScriptingProxy::new(&Connection::session()?)?)
}

/// Runs a script in KWin.
pub fn run(name: &str, text: &str) -> Result<ScriptingProxy<'static>> {
    let connection = Connection::session()?;
    let scripting = ScriptingProxy::new(&connection)?;
    let folder = crate::config::state();
    std::fs::create_dir_all(&folder)?;
    // KWin may read it later, so it stays. Without the numbers it is one file.
    let file = name.trim_end_matches(|letter: char| letter.is_ascii_digit() || letter == '-');
    let path = folder.join(format!("{file}.js"));
    std::fs::write(&path, text)?;
    let number = scripting.load_script(&path.to_string_lossy(), name)?;
    ensure!(number >= 0, "KWin didn't load the script");
    let script = OwnedObjectPath::try_from(format!("/Scripting/Script{number}"))?;
    let script = ScriptProxy::builder(&connection).path(script)?.build()?;
    script.run()?;
    Ok(scripting)
}

pub fn is_kwin() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .is_ok_and(|desktops| desktops.split(':').any(|desktop| desktop == "KDE"))
}
