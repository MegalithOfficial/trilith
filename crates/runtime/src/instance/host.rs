//! What a widget can ask for, and when it is refused.

use super::Event;
use crate::{
    bindings::{
        Setting,
        trilith::widget::{
            data::{Request, Response},
            host::{self, Control, Level},
        },
    },
    manifest::Manifest,
    sources::{Feed, Sources, media},
    storage::Owner,
    web,
};
use anyhow::{Result, bail, ensure};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{Notify, mpsc};
use wasmtime::{
    StoreLimits,
    component::{Accessor, HasSelf, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

/// How long after a click a widget may open links and the like.
const CLICK: Duration = Duration::from_secs(10);

/// What the functions in `interface host` work with.
pub struct Host {
    pub(super) wasi: WasiCtx,
    pub(super) table: ResourceTable,
    pub(super) limits: StoreLimits,
    pub(super) instance: Arc<str>,
    pub(super) manifest: Arc<Manifest>,
    pub(super) sources: Arc<Sources>,
    pub(super) secrets: Arc<web::Secrets>,
    pub(super) events: mpsc::UnboundedSender<(Arc<str>, Event)>,
    pub(super) feeds: Vec<Option<Arc<Feed>>>,
    pub(super) redraw: Arc<Notify>,
    pub(super) clicked: Option<Instant>,
    pub(super) changed: Vec<(String, Setting)>,
}

impl WasiView for Host {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl Host {
    fn send(&self, event: Event) {
        let _ = self.events.send((self.instance.clone(), event));
    }

    /// Links, the clipboard and media only follow a click, so a widget can't
    /// pull anything on its own.
    fn after_click(&self) -> Result<()> {
        ensure!(
            self.clicked.is_some_and(|time| time.elapsed() < CLICK),
            "a widget can only do this right after a click"
        );
        Ok(())
    }
}

fn answer<T>(result: Result<T>) -> wasmtime::Result<Result<T, String>> {
    Ok(result.map_err(|error| format!("{error:#}")))
}

impl host::Host for Host {
    fn log(&mut self, level: Level, mut text: String) -> wasmtime::Result<()> {
        if text.len() > 4096 {
            text.truncate(text.floor_char_boundary(4096));
        }
        self.send(Event::Log(level, text));
        Ok(())
    }

    fn redraw(&mut self) -> wasmtime::Result<()> {
        self.redraw.notify_one();
        Ok(())
    }

    fn refresh(&mut self, source: u32) -> wasmtime::Result<()> {
        let all = source == u32::MAX;
        for (index, feed) in self.feeds.iter().enumerate() {
            if let Some(feed) = feed.as_ref().filter(|_| all || index == source as usize) {
                feed.refresh();
            }
        }
        Ok(())
    }

    fn open(&mut self, url: String) -> wasmtime::Result<Result<(), String>> {
        answer((|| {
            self.after_click()?;
            let url = url::Url::parse(&url)?;
            ensure!(
                matches!(url.scheme(), "https" | "http"),
                "a widget can only open web pages"
            );
            self.send(Event::Open(url.into()));
            Ok(())
        })())
    }

    fn copy(&mut self, text: String) -> wasmtime::Result<()> {
        match self.after_click() {
            Ok(()) => self.send(Event::Copy(text)),
            Err(problem) => self.send(Event::Log(Level::Warn, problem.to_string())),
        }
        Ok(())
    }

    fn notify(&mut self, title: String, body: String) -> wasmtime::Result<Result<(), String>> {
        answer((|| {
            ensure!(
                self.manifest.permissions.notify,
                "widget.toml doesn't allow notifications"
            );
            self.send(Event::Notify { title, body });
            Ok(())
        })())
    }

    fn media(&mut self, control: Control) -> wasmtime::Result<Result<(), String>> {
        answer((|| {
            ensure!(
                self.manifest.permissions.media,
                "widget.toml doesn't allow media"
            );
            self.after_click()?;
            let feeds: Vec<_> = self.feeds.iter().flatten().cloned().collect();
            tokio::task::spawn_blocking(move || {
                if media::control(control).is_ok() {
                    // Players need a moment before they report the change.
                    std::thread::sleep(Duration::from_millis(120));
                    feeds.iter().for_each(|feed| feed.refresh());
                }
            });
            Ok(())
        })())
    }

    fn keep(&mut self, name: String, value: Vec<u8>) -> wasmtime::Result<Result<(), String>> {
        let owner = Owner {
            widget: &self.manifest.id,
            instance: &self.instance,
        };
        let kept = self.sources.storage.keep(owner, &name, &value);
        answer(kept.map(|()| self.sources.kept(owner, &name)))
    }

    fn set(&mut self, name: String, value: Setting) -> wasmtime::Result<Result<(), String>> {
        answer((|| {
            let Some(declared) = self.manifest.settings.get(&name) else {
                bail!("widget.toml doesn't declare a setting called {name}");
            };
            let default = Setting::from(&declared.default);
            ensure!(
                std::mem::discriminant(&default) == std::mem::discriminant(&value),
                "{name} is another kind of setting"
            );
            self.changed.push((name, value));
            Ok(())
        })())
    }
}

impl<T: Send> host::HostWithStore<T> for HasSelf<Host> {
    async fn send(
        accessor: &Accessor<T, Self>,
        request: Request,
    ) -> wasmtime::Result<Result<Response, String>> {
        let (permissions, secrets) = accessor.with(|mut access| {
            let host = access.get();
            (host.manifest.permissions.clone(), host.secrets.clone())
        });
        let sent = tokio::task::spawn_blocking(move || web::send(&request, &permissions, &secrets));
        answer(sent.await?)
    }

    async fn sleep(_: &Accessor<T, Self>, milliseconds: u32) -> wasmtime::Result<()> {
        tokio::time::sleep(Duration::from_millis(milliseconds.into())).await;
        Ok(())
    }
}
