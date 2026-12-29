use crate::desk::{layout::Area, screens::Screen};
use anyhow::{Context, Result, bail};
use gpui::{App, Bounds, Pixels, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    collections::HashSet,
    os::unix::process::CommandExt,
    process::Command,
    sync::{LazyLock, Mutex},
};
use wayland_client::{
    Connection as Wayland, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry::{Event as RegistryEvent, WlRegistry},
};
use x11rb::{
    connection::Connection,
    properties::{WmSizeHints, WmSizeHintsSpecification},
    protocol::{
        Event,
        randr::ConnectionExt as _,
        xproto::{
            AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConfigureWindowAux,
            ConnectionExt as _, EventMask, InputFocus, PropMode,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        _MOTIF_WM_HINTS,
        _NET_CLIENT_LIST_STACKING,
        _NET_CURRENT_DESKTOP,
        _NET_SHOWING_DESKTOP,
        _NET_WM_DESKTOP,
        _NET_WM_STATE,
        _NET_WM_STATE_BELOW,
        _NET_WM_STATE_SKIP_PAGER,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_STATE_STICKY,
        _NET_WM_USER_TIME,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_UTILITY,
        _NET_WORKAREA,
    }
}

pub struct X11 {
    connection: RustConnection,
    screen: usize,
    root: u32,
    width: u16,
    atoms: Atoms,
    desktop: Mutex<HashSet<u32>>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Widget,
    Desktop,
    Menu,
}

pub fn get() -> Option<&'static X11> {
    static X11: LazyLock<Option<X11>> = LazyLock::new(|| {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return None;
        }
        X11::connect()
            .inspect_err(|error| eprintln!("trilith: couldn't talk to the X server: {error:#}"))
            .ok()
    });
    X11.as_ref()
}

struct Probe;

impl Dispatch<WlRegistry, GlobalListContents> for Probe {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: RegistryEvent,
        _: &GlobalListContents,
        _: &Wayland,
        _: &QueueHandle<Self>,
    ) {
    }
}

fn has_layer_shell() -> Result<bool> {
    let connection = Wayland::connect_to_env()?;
    let (globals, _) = registry_queue_init::<Probe>(&connection)?;
    Ok(globals.contents().with_list(|list| {
        list.iter()
            .any(|global| global.interface == "zwlr_layer_shell_v1")
    }))
}

/// Restarts through Xwayland on compositors without `zwlr_layer_shell_v1`, such
/// as GNOME. This has to be a new process because GPUI picks its backend once,
/// from `WAYLAND_DISPLAY`.
pub fn choose() -> Result<()> {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() || has_layer_shell()? {
        return Ok(());
    }
    if std::env::var_os("DISPLAY").is_none() {
        bail!("this desktop has neither the layer shell nor Xwayland");
    }
    let error = Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env_remove("WAYLAND_DISPLAY")
        .exec();
    Err(error).context("couldn't start again with Xwayland")
}

impl X11 {
    fn connect() -> Result<Self> {
        let (connection, screen) = x11rb::connect(None)?;
        let atoms = Atoms::new(&connection)?.reply()?;
        let (root, width) = {
            let screen = &connection.setup().roots[screen];
            (screen.root, screen.width_in_pixels)
        };
        Ok(Self {
            connection,
            screen,
            root,
            width,
            atoms,
            desktop: Mutex::default(),
        })
    }

    fn ours(&self) -> HashSet<u32> {
        self.desktop.lock().expect("nothing panics with it").clone()
    }

    fn numbers(&self, property: u32) -> Result<Vec<u32>> {
        let reply = self
            .connection
            .get_property(false, self.root, property, AtomEnum::ANY, 0, 1024)?
            .reply()?;
        Ok(reply.value32().into_iter().flatten().collect())
    }

    /// The primary one first.
    pub fn screens(&self, cx: &App) -> Option<Vec<Screen>> {
        let whole = cx.primary_display()?.bounds().size.width;
        let scale = f32::from(self.width) / f32::from(whole);
        self.monitors(scale)
            .inspect_err(|error| eprintln!("trilith: couldn't look at the screens: {error:#}"))
            .ok()
            .filter(|screens| !screens.is_empty())
    }

    fn monitors(&self, scale: f32) -> Result<Vec<Screen>> {
        let monitors = self
            .connection
            .randr_get_monitors(self.root, true)?
            .reply()?;
        let mut monitors = monitors.monitors;
        monitors.sort_by_key(|monitor| !monitor.primary);
        let current = self.numbers(self.atoms._NET_CURRENT_DESKTOP)?;
        let current = current.first().map_or(0, |&index| index as usize);
        let areas = self.numbers(self.atoms._NET_WORKAREA)?;
        let (areas, _) = areas.as_chunks::<4>();
        let work = areas.get(current).or(areas.first());
        let mut screens = Vec::new();
        for monitor in monitors {
            let name = self.connection.get_atom_name(monitor.name)?.reply()?.name;
            let area = |[left, top, right, bottom]: [i32; 4]| Area {
                left: left as f32 / scale,
                top: top as f32 / scale,
                right: right as f32 / scale,
                bottom: bottom as f32 / scale,
            };
            let (x, y) = (i32::from(monitor.x), i32::from(monitor.y));
            let whole = [
                x,
                y,
                x + i32::from(monitor.width),
                y + i32::from(monitor.height),
            ];
            let name = String::from_utf8_lossy(&name).into_owned();
            let mut screen = Screen::new(name, area(whole));
            if let Some(&[left, top, width, height]) = work {
                let free = [
                    whole[0].max(left as i32),
                    whole[1].max(top as i32),
                    whole[2].min((left + width) as i32),
                    whole[3].min((top + height) as i32),
                ];
                if free[0] < free[2] && free[1] < free[3] {
                    screen.free = area(free);
                }
            }
            screens.push(screen);
        }
        Ok(screens)
    }

    pub fn settle(&self, window: &Window, role: Role, bounds: Bounds<Pixels>) {
        if let Err(error) = self.try_settle(window, role, bounds) {
            eprintln!("trilith: couldn't place a window: {error:#}");
        }
    }

    fn try_settle(&self, window: &Window, role: Role, bounds: Bounds<Pixels>) -> Result<()> {
        let id = window_id(window)?;
        let pixels = |value: Pixels| (f32::from(value) * window.scale_factor()).round() as i32;
        let (x, y) = (pixels(bounds.origin.x), pixels(bounds.origin.y));
        let (width, height) = (pixels(bounds.size.width), pixels(bounds.size.height));

        /* GPUI opened it as an override-redirect window, which window managers
        ignore. Mapping it again without that flag makes them manage it, and
        they only read the window type at that moment. Took six desktops to
        get right, pls don't touch. */
        self.connection.unmap_window(id)?;
        self.connection
            .change_window_attributes(id, &ChangeWindowAttributesAux::new().override_redirect(0))?;
        /* File managers draw desktop icons in a DESKTOP window that is raised
        on every click and would cover ours. BELOW windows stay above that
        one. MATE, why. */
        let below = role == Role::Widget && {
            let windows = self.numbers(self.atoms._NET_CLIENT_LIST_STACKING);
            let ours = self.ours();
            windows.is_ok_and(|windows| self.icons(&windows, &ours).is_some())
        };
        let kind = match role {
            Role::Widget if below => self.atoms._NET_WM_WINDOW_TYPE_UTILITY,
            Role::Widget | Role::Desktop => self.atoms._NET_WM_WINDOW_TYPE_DESKTOP,
            Role::Menu => self.atoms._NET_WM_WINDOW_TYPE_UTILITY,
        };
        self.connection.change_property32(
            PropMode::REPLACE,
            id,
            self.atoms._NET_WM_WINDOW_TYPE,
            AtomEnum::ATOM,
            &[kind],
        )?;
        if below {
            self.connection.change_property32(
                PropMode::REPLACE,
                id,
                self.atoms._NET_WM_STATE,
                AtomEnum::ATOM,
                &[
                    self.atoms._NET_WM_STATE_BELOW,
                    self.atoms._NET_WM_STATE_SKIP_PAGER,
                    self.atoms._NET_WM_STATE_SKIP_TASKBAR,
                    self.atoms._NET_WM_STATE_STICKY,
                ],
            )?;
            self.connection.change_property32(
                PropMode::REPLACE,
                id,
                self.atoms._NET_WM_DESKTOP,
                AtomEnum::CARDINAL,
                &[u32::MAX],
            )?;
        }
        if role == Role::Widget {
            /* A user time of 0 keeps window managers from focusing it when it
            is mapped. */
            self.connection.change_property32(
                PropMode::REPLACE,
                id,
                self.atoms._NET_WM_USER_TIME,
                AtomEnum::CARDINAL,
                &[0],
            )?;
        }
        // Motif hints: only the decorations field is set, to none.
        self.connection.change_property32(
            PropMode::REPLACE,
            id,
            self.atoms._MOTIF_WM_HINTS,
            self.atoms._MOTIF_WM_HINTS,
            &[1 << 1, 0, 0, 0, 0],
        )?;
        WmSizeHints {
            position: Some((WmSizeHintsSpecification::UserSpecified, x, y)),
            size: Some((WmSizeHintsSpecification::UserSpecified, width, height)),
            ..Default::default()
        }
        .set_normal_hints(&self.connection, id)?;
        self.connection.configure_window(
            id,
            &ConfigureWindowAux::new()
                .x(x)
                .y(y)
                .width(width.max(1) as u32)
                .height(height.max(1) as u32),
        )?;
        if kind == self.atoms._NET_WM_WINDOW_TYPE_DESKTOP {
            let mut ours = self.desktop.lock().expect("nothing panics with it");
            ours.insert(id);
        }
        self.connection.map_window(id)?;
        self.connection.sync()?;
        Ok(())
    }

    /// The position of the topmost desktop icons window in `windows`, which go
    /// from the bottom up.
    fn icons(&self, windows: &[u32], ours: &HashSet<u32>) -> Option<usize> {
        let is_desktop = |id: u32| -> Result<bool> {
            let kind = self.atoms._NET_WM_WINDOW_TYPE;
            let reply = self
                .connection
                .get_property(false, id, kind, AtomEnum::ATOM, 0, 8)?
                .reply()?;
            let mut kinds = reply.value32().into_iter().flatten();
            Ok(kinds.any(|kind| kind == self.atoms._NET_WM_WINDOW_TYPE_DESKTOP))
        };
        windows
            .iter()
            .rposition(|id| !ours.contains(id) && is_desktop(*id).unwrap_or(false))
    }

    fn is_covered(&self, ours: &HashSet<u32>) -> bool {
        let windows = self.numbers(self.atoms._NET_CLIENT_LIST_STACKING);
        windows.is_ok_and(|windows| {
            let icons = self.icons(&windows, ours).unwrap_or(0);
            windows[..icons].iter().any(|id| ours.contains(id))
        })
    }

    /// Window managers don't always give the keyboard to DESKTOP windows.
    pub fn focus(&self, window: &Window) -> Result<()> {
        self.connection.set_input_focus(
            InputFocus::POINTER_ROOT,
            window_id(window)?,
            x11rb::CURRENT_TIME,
        )?;
        self.connection.sync()?;
        Ok(())
    }

    pub fn is_composited(&self) -> bool {
        let owner = || -> Result<u32> {
            let name = format!("_NET_WM_CM_S{}", self.screen);
            let atom = self.connection.intern_atom(false, name.as_bytes())?;
            let atom = atom.reply()?.atom;
            Ok(self.connection.get_selection_owner(atom)?.reply()?.owner)
        };
        owner().is_ok_and(|owner| owner != x11rb::NONE)
    }

    pub fn show_desktop(&self, show: bool) -> Result<()> {
        self.connection.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ClientMessageEvent::new(
                32,
                self.root,
                self.atoms._NET_SHOWING_DESKTOP,
                [u32::from(show), 0, 0, 0, 0],
            ),
        )?;
        self.connection.sync()?;
        Ok(())
    }

    pub fn shows_desktop(&self) -> bool {
        self.numbers(self.atoms._NET_SHOWING_DESKTOP)
            .is_ok_and(|now| now.first() == Some(&1))
    }
}

fn window_id(window: &Window) -> Result<u32> {
    match HasWindowHandle::window_handle(window)?.as_raw() {
        RawWindowHandle::Xcb(handle) => Ok(handle.window.get()),
        _ => bail!("it isn't an X11 window"),
    }
}

pub fn follow() -> Result<async_channel::Receiver<()>> {
    let x11 = X11::connect()?;
    let ours = get().context("there is no X server")?;
    x11.connection
        .change_window_attributes(
            x11.root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )?
        .check()?;
    let (send, changes) = async_channel::unbounded();
    std::thread::spawn(move || {
        while let Ok(event) = x11.connection.wait_for_event() {
            let Event::PropertyNotify(event) = event else {
                continue;
            };
            let moved = event.atom == x11.atoms._NET_WORKAREA;
            let restacked = event.atom == x11.atoms._NET_CLIENT_LIST_STACKING;
            if (moved || (restacked && x11.is_covered(&ours.ours())))
                && send.send_blocking(()).is_err()
            {
                return;
            }
        }
    });
    Ok(changes)
}
