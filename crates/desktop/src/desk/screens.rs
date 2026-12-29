use crate::desk::{layout::Area, x11};
use anyhow::Result;
use gpui::{App, DisplayId};
use std::{collections::HashMap, time::Duration};
use uuid::Uuid;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_output::{self, WlOutput},
        wl_registry::{self, WlRegistry},
    },
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};
use wayland_protocols_plasma::output_order::v1::client::kde_output_order_v1::{
    self, KdeOutputOrderV1,
};
use zbus::{blocking::connection::Builder as Bus, proxy};

/// Both areas are in the coordinates that all screens share.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// What the system calls it, such as `DP-1`.
    pub name: String,
    pub whole: Area,
    /// Without the panels.
    pub free: Area,
}

impl Screen {
    pub fn new(name: String, whole: Area) -> Self {
        Self {
            name,
            whole,
            free: whole,
        }
    }

    pub fn size(&self) -> (f32, f32) {
        self.free.size()
    }

    pub fn origin(&self) -> (f32, f32) {
        (self.free.left, self.free.top)
    }

    /// Without Plasma nobody says where the panels are, only how much they
    /// leave. Most bars are at the top.
    pub fn fit(&mut self, (width, height): (f32, f32)) -> bool {
        let (now, whole) = (self.free.size(), self.whole.size());
        let same = (now.0 - width).abs() < 1.5 && (now.1 - height).abs() < 1.5;
        let sound = (whole.0 / 2.0..whole.0 + 1.).contains(&width)
            && (whole.1 / 2.0..whole.1 + 1.).contains(&height);
        if same || !sound {
            return false;
        }
        self.free = Area {
            left: self.whole.right - width,
            top: self.whole.bottom - height,
            ..self.whole
        };
        true
    }
}

/// GPUI knows the display by a hash of its name.
pub fn display(name: &str, cx: &App) -> Option<DisplayId> {
    let wanted = Uuid::new_v5(&Uuid::NAMESPACE_DNS, name.as_bytes());
    let displays = cx.displays().into_iter();
    displays
        .filter(|display| display.uuid().is_ok_and(|uuid| uuid == wanted))
        .map(|display| display.id())
        .next()
}

/// GPUI gives windows that aren't active 30 frames a second, which stutters on
/// most screens. This is the slowest rate from 60 up that the screen can show
/// evenly: 82 with 165 Hz.
pub fn pace(name: &str, cx: &App) -> Duration {
    let display = display(name, cx).and_then(|id| cx.find_display(id));
    let refresh = display.and_then(|display| display.refresh_interval());
    evenly(refresh.unwrap_or(SLOWEST))
}

const SLOWEST: Duration = Duration::from_micros(16_667);

fn evenly(refresh: Duration) -> Duration {
    let times = SLOWEST.as_secs_f32() / refresh.as_secs_f32().max(0.001);
    // A 59.94 Hz screen is still a 60 Hz one.
    refresh * ((times + 0.01) as u32).max(1)
}

/// The one at a point, or the closest one.
pub fn at(screens: &[Screen], (x, y): (f32, f32)) -> Option<&Screen> {
    let away = |screen: &Screen| {
        let area = &screen.whole;
        let across = (area.left - x).max(x - area.right).max(0.);
        let down = (area.top - y).max(y - area.bottom).max(0.);
        across.hypot(down)
    };
    screens
        .iter()
        .min_by(|one, other| away(one).total_cmp(&away(other)))
}

#[proxy(
    interface = "org.kde.PlasmaShell.StrutManager",
    default_service = "org.kde.plasmashell",
    default_path = "/StrutManager",
    gen_async = false,
    gen_blocking = true
)]
trait StrutManager {
    #[zbus(name = "availableScreenRect", no_autostart)]
    fn available_screen_rect(&self, screen: &str) -> zbus::Result<(i32, i32, i32, i32)>;
}

/// Asks Plasma where its panels are. Blocks.
pub fn without_panels(mut screens: Vec<Screen>) -> Vec<Screen> {
    if x11::get().is_some() {
        return screens;
    }
    let bus = Bus::session().and_then(|bus| bus.method_timeout(Duration::from_secs(1)).build());
    let Ok(plasma) = bus.and_then(|bus| StrutManagerProxy::new(&bus)) else {
        return screens;
    };
    for screen in &mut screens {
        let Ok((x, y, width, height)) = plasma.available_screen_rect(&screen.name) else {
            break;
        };
        let whole = screen.whole;
        let free = Area {
            left: whole.left.max(x as f32),
            top: whole.top.max(y as f32),
            right: whole.right.min((x + width) as f32),
            bottom: whole.bottom.min((y + height) as f32),
        };
        let (width, height) = free.size();
        if width > 0. && height > 0. {
            screen.free = free;
        }
    }
    screens
}

#[derive(Default)]
struct Output {
    name: String,
    at: (i32, i32),
    size: (i32, i32),
}

#[derive(Default)]
struct Outputs {
    manager: Option<ZxdgOutputManagerV1>,
    known: Vec<(u32, WlOutput, Option<ZxdgOutputV1>)>,
    about: HashMap<u32, Output>,
    order: Vec<String>,
    next: Vec<String>,
}

impl Outputs {
    fn add(&mut self, global: u32, version: u32, registry: &WlRegistry, queue: &QueueHandle<Self>) {
        let output: WlOutput = registry.bind(global, version.min(4), queue, global);
        let more = self
            .manager
            .as_ref()
            .map(|manager| manager.get_xdg_output(&output, queue, global));
        self.known.push((global, output, more));
        self.about.insert(global, Output::default());
    }

    /// The main one first.
    fn screens(&self) -> Vec<Screen> {
        let known = self.known.iter();
        let mut screens: Vec<_> = known
            .filter_map(|(global, ..)| self.about.get(global))
            .filter(|output| output.size.0 > 0 && output.size.1 > 0)
            .map(|output| {
                let (left, top) = (output.at.0 as f32, output.at.1 as f32);
                let whole = Area {
                    left,
                    top,
                    right: left + output.size.0 as f32,
                    bottom: top + output.size.1 as f32,
                };
                Screen::new(output.name.clone(), whole)
            })
            .collect();
        let place = |screen: &Screen| self.order.iter().position(|name| *name == screen.name);
        screens.sort_by_key(|screen| place(screen).unwrap_or(usize::MAX));
        screens
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Outputs {
    fn event(
        this: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } if interface == WlOutput::interface().name => {
                this.add(name, version, registry, queue);
            }
            wl_registry::Event::GlobalRemove { name } => {
                this.about.remove(&name);
                this.known.retain(|(global, output, more)| {
                    if *global != name {
                        return true;
                    }
                    if let Some(more) = more {
                        more.destroy();
                    }
                    if output.version() >= 3 {
                        output.release();
                    }
                    false
                });
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, u32> for Outputs {
    fn event(
        this: &mut Self,
        _: &WlOutput,
        event: wl_output::Event,
        global: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let (wl_output::Event::Name { name }, Some(output)) = (event, this.about.get_mut(global))
        {
            output.name = name;
        }
    }
}

impl Dispatch<ZxdgOutputV1, u32> for Outputs {
    fn event(
        this: &mut Self,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        global: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(output) = this.about.get_mut(global) else {
            return;
        };
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => output.at = (x, y),
            zxdg_output_v1::Event::LogicalSize { width, height } => output.size = (width, height),
            _ => {}
        }
    }
}

impl Dispatch<KdeOutputOrderV1, ()> for Outputs {
    fn event(
        this: &mut Self,
        _: &KdeOutputOrderV1,
        event: kde_output_order_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            kde_output_order_v1::Event::Output { output_name } => this.next.push(output_name),
            kde_output_order_v1::Event::Done => this.order = std::mem::take(&mut this.next),
            _ => {}
        }
    }
}

delegate_noop!(Outputs: ignore ZxdgOutputManagerV1);

/// The screens now, and again whenever they change.
pub fn follow() -> Result<async_channel::Receiver<Vec<Screen>>> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Outputs>(&connection)?;
    let handle = queue.handle();
    let mut outputs = Outputs {
        manager: globals.bind(&handle, 1..=3, ()).ok(),
        ..Default::default()
    };
    let order: Option<KdeOutputOrderV1> = globals.bind(&handle, 1..=1, ()).ok();
    for global in globals.contents().clone_list() {
        if global.interface == WlOutput::interface().name {
            outputs.add(global.name, global.version, globals.registry(), &handle);
        }
    }
    queue.roundtrip(&mut outputs)?;
    queue.roundtrip(&mut outputs)?;
    let (send, changes) = async_channel::unbounded();
    std::thread::spawn(move || {
        let _order = order;
        let mut last = Vec::new();
        loop {
            let now = outputs.screens();
            if now != last && !now.is_empty() {
                last.clone_from(&now);
                if send.send_blocking(now).is_err() {
                    return;
                }
            }
            if let Err(error) = queue.blocking_dispatch(&mut outputs) {
                eprintln!("trilith: new screens won't be noticed: {error:#}");
                return;
            }
        }
    });
    Ok(changes)
}

/// For when nobody can tell.
pub fn unknown() -> Vec<Screen> {
    let whole = Area {
        left: 0.,
        top: 0.,
        right: 1920.,
        bottom: 1080.,
    };
    vec![Screen::new(String::new(), whole)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(name: &str, left: f32, width: f32) -> Screen {
        let whole = Area {
            left,
            top: 0.,
            right: left + width,
            bottom: 1080.,
        };
        Screen::new(name.into(), whole)
    }

    #[test]
    fn the_closest_screen_is_found() {
        let screens = [screen("one", 0., 1920.), screen("two", 1920., 1280.)];
        for (point, name) in [
            ((10., 10.), "one"),
            ((2000., 10.), "two"),
            ((9000., 5000.), "two"),
            ((-50., 20.), "one"),
        ] {
            assert_eq!(at(&screens, point).unwrap().name, name);
        }
    }

    #[test]
    fn frames_fit_the_screen() {
        let rate = |hertz: f64| {
            let interval = evenly(Duration::from_secs_f64(1. / hertz));
            (1. / interval.as_secs_f64()).round()
        };
        let rates = [30., 59.94, 60., 75., 120., 144., 165., 240.].map(rate);
        assert_eq!(rates, [30., 60., 60., 75., 60., 72., 83., 60.]);
    }

    #[test]
    fn panels_make_a_screen_smaller() {
        let mut one = screen("one", 100., 1920.);
        assert!(one.fit((1920., 1040.)));
        assert_eq!((one.free.left, one.free.top), (100., 40.));
        assert!(!one.fit((1920., 1040.)) && !one.fit((1., 1.)));
    }
}
