mod design;
mod instance;
pub mod manifest;
mod meter;
mod sources;
mod storage;
mod tree;
pub mod web;

pub mod bindings {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "widget",
        imports: { default: trappable },
        exports: { default: async | store },
        additional_derives: [PartialEq],
    });
}

pub mod design_bindings {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "design",
        exports: { default: async },
        additional_derives: [PartialEq],
    });
}

pub use bindings::{
    Setting,
    trilith::widget::{host::Level, view},
};
pub use design_bindings::{Place, trilith::widget::scene};
pub use instance::{Event, State, Widget};
pub use manifest::{DesignManifest, Manifest};
pub use sources::Pictures;
pub use storage::Storage;
pub use tree::{Node, Tree};

use anyhow::{Context, Result, anyhow};
use bindings::WidgetPre;
use design_bindings::DesignPre;
use instance::Host;
use sources::Sources;
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};
use tokio::sync::mpsc;
use wasmtime::{
    Config, Engine,
    component::{Component, HasSelf, Linker},
};

const EPOCH: Duration = Duration::from_millis(10);

#[derive(Clone)]
pub struct Package {
    pub manifest: Arc<Manifest>,
    component: Component,
}

#[derive(Clone)]
pub struct Design {
    pub manifest: Arc<DesignManifest>,
    component: Component,
}

pub type Events = mpsc::UnboundedReceiver<(Arc<str>, Event)>;

pub struct Runtime {
    engine: Engine,
    design_linker: Arc<Linker<design::Bare>>,
    linker: Arc<Linker<Host>>,
    sources: Arc<Sources>,
    events: mpsc::UnboundedSender<(Arc<str>, Event)>,
    tokio: tokio::runtime::Runtime,
    loaded: Mutex<HashMap<PathBuf, (SystemTime, u64, Component)>>,
}

impl Runtime {
    pub fn new(state: &Path, secrets: web::Secrets) -> Result<(Self, Events)> {
        let mut config = Config::new();
        config
            .epoch_interruption(true)
            .wasm_component_model_async(true)
            .cache(wasmtime::Cache::from_file(None).ok());
        let engine = Engine::new(&config)?;

        let weak = engine.weak();
        std::thread::Builder::new()
            .name("epochs".into())
            .spawn(move || {
                while let Some(engine) = weak.upgrade() {
                    engine.increment_epoch();
                    drop(engine);
                    std::thread::sleep(EPOCH);
                }
            })?;

        let mut linker = Linker::new(&engine);
        /* Components built with std import WASI even if they never use it. The
        context gives them nothing. */
        wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;
        wasmtime_wasi::p3::add_to_linker(&mut linker)?;
        bindings::trilith::widget::host::add_to_linker::<_, HasSelf<_>>(&mut linker, |host| host)?;

        let mut design_linker = Linker::new(&engine);
        wasmtime_wasi::p2::add_to_linker_async(&mut design_linker)?;
        wasmtime_wasi::p3::add_to_linker(&mut design_linker)?;

        let (events, receiver) = mpsc::unbounded_channel();
        let tokio = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("widgets")
            .enable_time()
            .enable_io()
            .build()?;
        Ok((
            Self {
                engine,
                linker: Arc::new(linker),
                design_linker: Arc::new(design_linker),
                sources: Arc::new(Sources::new(Arc::new(secrets), Storage::new(state))),
                events,
                tokio,
                loaded: Mutex::default(),
            },
            receiver,
        ))
    }

    pub fn load(&self, wasm: &Path, manifest: Manifest) -> Result<Package> {
        Ok(Package {
            manifest: Arc::new(manifest),
            component: self.compile(wasm, |component| {
                WidgetPre::new(self.linker.instantiate_pre(component)?).map(drop)
            })?,
        })
    }

    pub fn load_design(&self, wasm: &Path, manifest: DesignManifest) -> Result<Design> {
        Ok(Design {
            manifest: Arc::new(manifest),
            component: self.compile(wasm, |component| {
                DesignPre::new(self.design_linker.instantiate_pre(component)?).map(drop)
            })?,
        })
    }

    fn compile(
        &self,
        wasm: &Path,
        check: impl FnOnce(&Component) -> wasmtime::Result<()>,
    ) -> Result<Component> {
        let context = || format!("couldn't load {}", wasm.display());
        let file = std::fs::metadata(wasm).with_context(context)?;
        let (written, length) = (file.modified()?, file.len());
        let loaded = || {
            self.loaded
                .lock()
                .unwrap_or_else(|loaded| loaded.into_inner())
        };
        if let Some((when, size, component)) = loaded().get(wasm)
            && (*when, *size) == (written, length)
        {
            return Ok(component.clone());
        }
        let component = Component::from_file(&self.engine, wasm)
            .map_err(anyhow::Error::from)
            .with_context(context)?;
        check(&component).map_err(|_| {
            anyhow!("it was made for another version of Trilith and has to be built again")
        })?;
        loaded().insert(wasm.to_owned(), (written, length, component.clone()));
        Ok(component)
    }

    /// Without a design it shows its own view, for a style to draw. `instance`
    /// also names its storage, so it has to stay the same.
    pub fn run(
        &self,
        instance: &str,
        package: &Package,
        design: Option<Design>,
        place: Place,
        settings: &BTreeMap<String, Setting>,
    ) -> Widget {
        let _guard = self.tokio.enter();
        instance::start(
            self,
            instance.into(),
            package.clone(),
            design,
            place,
            settings,
        )
    }

    pub fn broken(&self, reason: String) -> Widget {
        let _guard = self.tokio.enter();
        Widget::broken(reason)
    }

    pub fn pictures(&self) -> &Pictures {
        &self.sources.pictures
    }
}
