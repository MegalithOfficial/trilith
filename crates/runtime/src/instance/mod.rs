mod host;
mod serve;
mod supervise;

pub use host::Host;

use crate::{
    Design, Package, Place, Runtime,
    bindings::{Setting, trilith::widget::host::Level},
    design::{self, Bare},
    meter::Meter,
    scene,
    sources::Sources,
    tree::Tree,
    web,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};
use supervise::supervise;
use tokio::sync::{mpsc, watch};
use wasmtime::{Engine, component::Linker};

pub const LONGEST_TURN: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Log(Level, String),
    Open(String),
    Copy(String),
    Notify {
        title: String,
        body: String,
    },
    /// The widget has already been restarted with it.
    Set(String, Setting),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum State {
    #[default]
    Loading,
    Showing(Arc<Tree>),
    Drawn(Arc<scene::Scene>),
    Stopped(String),
}

enum Order {
    Place(Place),
    Design(Option<Design>),
    Act(u32, Option<String>),
    Tell(Vec<u8>),
    Configure(BTreeMap<String, Setting>),
}

/// A running widget. Dropping it stops the widget.
pub struct Widget {
    orders: mpsc::UnboundedSender<Order>,
    state: watch::Receiver<State>,
    task: tokio::task::AbortHandle,
    memory: Meter,
    since: Instant,
}

impl Widget {
    pub fn state(&self) -> watch::Receiver<State> {
        self.state.clone()
    }

    pub fn memory(&self) -> usize {
        self.memory.load(Ordering::Relaxed)
    }

    pub fn age(&self) -> Duration {
        self.since.elapsed()
    }

    pub fn place(&self, place: Place) {
        let _ = self.orders.send(Order::Place(place));
    }

    pub fn design(&self, design: Option<Design>) {
        let _ = self.orders.send(Order::Design(design));
    }

    pub fn tell(&self, message: &[u8], text: Option<&str>) {
        let _ = self
            .orders
            .send(Order::Tell(design::fill_in(message, text)));
    }

    pub fn act(&self, message: u32, text: Option<String>) {
        let _ = self.orders.send(Order::Act(message, text));
    }

    pub fn configure(&self, settings: BTreeMap<String, Setting>) {
        let _ = self.orders.send(Order::Configure(settings));
    }
}

impl Widget {
    pub(crate) fn broken(reason: String) -> Self {
        Self {
            orders: mpsc::unbounded_channel().0,
            state: watch::channel(State::Stopped(reason)).1,
            task: tokio::spawn(async {}).abort_handle(),
            memory: Meter::default(),
            since: Instant::now(),
        }
    }
}

impl Drop for Widget {
    fn drop(&mut self) {
        self.task.abort();
    }
}

struct Look {
    place: Place,
    design: Option<Design>,
}

struct Plan {
    engine: Engine,
    linker: Arc<Linker<Host>>,
    design_linker: Arc<Linker<Bare>>,
    sources: Arc<Sources>,
    secrets: Arc<web::Secrets>,
    events: mpsc::UnboundedSender<(Arc<str>, Event)>,
    package: Package,
    instance: Arc<str>,
    states: watch::Sender<State>,
    memory: Meter,
}

impl Plan {
    fn log(&self, level: Level, text: String) {
        let _ = self
            .events
            .send((self.instance.clone(), Event::Log(level, text)));
    }
}

pub fn start(
    runtime: &Runtime,
    instance: Arc<str>,
    package: Package,
    design: Option<Design>,
    place: Place,
    settings: &BTreeMap<String, Setting>,
) -> Widget {
    let (orders, inbox) = mpsc::unbounded_channel();
    let (states, state) = watch::channel(State::default());
    let memory = Meter::default();
    let plan = Plan {
        engine: runtime.engine.clone(),
        linker: runtime.linker.clone(),
        design_linker: runtime.design_linker.clone(),
        sources: runtime.sources.clone(),
        secrets: runtime.sources.secrets(),
        events: runtime.events.clone(),
        package,
        instance,
        states,
        memory: memory.clone(),
    };
    let task = tokio::spawn(supervise(
        plan,
        inbox,
        Look { place, design },
        settings.clone(),
    ))
    .abort_handle();
    Widget {
        orders,
        state,
        task,
        memory,
        since: Instant::now(),
    }
}
