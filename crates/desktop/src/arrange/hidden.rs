//! Puts the windows of other programs away while the desktop is arranged.

use anyhow::{Result, ensure};
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
use zbus::{blocking::Connection, proxy, zvariant::OwnedObjectPath};

/// Every script has a name of its own, so cleaning up after one can't unload
/// the next when people come right back.
static COUNT: AtomicU32 = AtomicU32::new(0);

#[proxy(
    interface = "org.kde.kwin.Scripting",
    default_service = "org.kde.KWin",
    default_path = "/Scripting",
    gen_async = false,
    gen_blocking = true
)]
trait Scripting {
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

/// The windows come back once the window that opens next is closed.
pub struct Hidden {
    scripting: ScriptingProxy<'static>,
    name: String,
}

impl Hidden {
    /// Fails where there is no KWin. Nothing is hidden then.
    pub fn new() -> Result<Self> {
        let connection = Connection::session()?;
        let scripting = ScriptingProxy::new(&connection)?;
        let name = format!(
            "trilith-arrange-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let text = include_str!("hidden.js").replace(
            "const PROGRAM = 0;",
            &format!("const PROGRAM = {};", std::process::id()),
        );
        let folder = crate::config::state();
        std::fs::create_dir_all(&folder)?;
        let path = folder.join("arrange.js");
        std::fs::write(&path, text)?;
        let number = scripting.load_script(&path.to_string_lossy(), &name)?;
        ensure!(number >= 0, "KWin didn't load the script");
        let script = OwnedObjectPath::try_from(format!("/Scripting/Script{number}"))?;
        ScriptProxy::builder(&connection)
            .path(script)?
            .build()?
            .run()?;
        Ok(Self { scripting, name })
    }

    /// Cleans up after our window has closed.
    pub fn end(self) {
        std::thread::sleep(Duration::from_millis(800));
        let _ = self.scripting.unload_script(&self.name);
    }
}
