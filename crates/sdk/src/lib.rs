//! Write desktop widgets for Trilith.
//!
//! ```ignore
//! use trilith::prelude::*;
//!
//! struct HomeDisk;
//!
//! impl Widget for HomeDisk {
//!     type Data = Disk;
//!     type Msg = ();
//!
//!     fn new(_: &Settings) -> Self {
//!         Self
//!     }
//!
//!     fn data(&self) -> Source<Disk> {
//!         system::disk("/home")
//!     }
//!
//!     fn view(&self, disk: &Disk, _: Size) -> View<()> {
//!         figure("Home disk", disk.free / GB, "GB", "free").level(disk.used())
//!     }
//! }
//!
//! trilith::widget!(HomeDisk);
//! ```
//!
//! A widget has no colours and no layout. It says what to show and the user's
//! style draws it. It has no file system and no sockets either: it asks for
//! [sources](Source), and its `widget.toml` lists the ones it may use.

mod runner;
mod source;
mod view;

#[doc(hidden)]
pub mod bindings {
    #![allow(clippy::too_many_arguments)]
    wit_bindgen::generate!({
        path: "wit",
        world: "widget",
        pub_export_macro: true,
        export_macro_name: "export_widget",
        default_bindings_module: "trilith::bindings",
        additional_derives: [PartialEq, serde::Serialize, serde::Deserialize],
        generate_all,
    });
}

#[doc(hidden)]
pub use runner::Runner;
pub use source::*;
pub use view::*;

use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

/// Bytes in a gigabyte.
pub const GB: u64 = 1_000_000_000;

/// Everything a widget needs.
pub mod prelude {
    pub use crate::{
        Align, Cx, GB, Icon, IntoPart, Item, Mark, Paint, Part, Settings, Size, Sky, Source, Tone,
        View, Widget, bar_chart, blocks, button, clock, col, column, days, dial, dots, drawing,
        field, figure, grid, heat, http, icon, image, item, level, line_chart, list, live_field,
        main_button, media, middle, month, notice, range, ring, row, ruler, shares, sky,
        source::types::*, spacer, stack, storage, system, tab, tabs, text, toggle, verses,
    };
    pub use anyhow::{self, Context as _, Result, bail};
    pub use serde::{Deserialize, Serialize};
}

/// A widget keeps what people did with it in its own fields and only reads its
/// data, which is replaced whenever something new arrives.
pub trait Widget: Sized + 'static {
    /// What [`Widget::data`] delivers.
    type Data: Serialize + 'static;
    /// What clicks and text fields send to [`Widget::act`]. Designs send it as
    /// JSON.
    type Msg: Clone + DeserializeOwned + 'static;

    /// Starts from the settings `widget.toml` declares.
    fn new(settings: &Settings) -> Self;

    /// The data this widget lives on. `view` is first called once all of it
    /// has arrived, and again whenever any of it changes.
    fn data(&self) -> Source<Self::Data>;

    fn view(&self, data: &Self::Data, size: Size) -> View<Self::Msg>;

    /// What designs get, as JSON: the data, unless this says otherwise. Other
    /// people's designs depend on these names and on those in `Msg`, so raise
    /// `facts` in `widget.toml` when one changes or goes away.
    fn facts(&self, data: &Self::Data) -> impl Serialize {
        data
    }

    /// New data arrived. For state that depends on it, such as a selection
    /// that may be gone now.
    fn updated(&mut self, _data: &Self::Data) {}

    /// Like [`updated`](Self::updated), for data that something slow follows
    /// from, such as a request about the song that is playing.
    fn follow(&mut self, _data: &Self::Data, _cx: &mut Cx<Self::Msg>) {}

    fn act(&mut self, _message: Self::Msg, _data: &Self::Data, _cx: &mut Cx<Self::Msg>) {}
}

/// A size in grid cells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Size {
    pub columns: u8,
    pub rows: u8,
}

impl Size {
    pub fn is_small(self) -> bool {
        self.columns <= 2
    }

    pub fn is_wide(self) -> bool {
        self.columns >= 6
    }

    pub fn is_tall(self) -> bool {
        self.rows >= 4
    }
}

/// The widget's settings, with the manifest's defaults filled in.
#[derive(Default)]
pub struct Settings(Vec<(String, bindings::Setting)>);

impl Settings {
    fn get(&self, name: &str) -> Option<&bindings::Setting> {
        self.0
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    pub fn text(&self, name: &str) -> &str {
        match self.get(name) {
            Some(bindings::Setting::Text(text)) => text,
            _ => "",
        }
    }

    pub fn number(&self, name: &str) -> f64 {
        match self.get(name) {
            Some(bindings::Setting::Number(number)) => *number,
            _ => 0.,
        }
    }

    pub fn toggle(&self, name: &str) -> bool {
        matches!(self.get(name), Some(bindings::Setting::Toggle(true)))
    }
}

type Task<M> = std::pin::Pin<Box<dyn Future<Output = Option<M>>>>;

/// What a widget can do while handling a message.
pub struct Cx<M> {
    tasks: Vec<Task<M>>,
}

use bindings::trilith::widget::host;

fn said<T>(result: Result<T, String>) {
    if let Err(problem) = result {
        host::log(host::Level::Warn, &problem);
    }
}

impl<M: 'static> Cx<M> {
    /// Opens a link in the browser.
    pub fn open(&self, url: &str) {
        said(host::open(url));
    }

    pub fn copy(&self, text: &str) {
        host::copy(text);
    }

    pub fn notify(&self, title: &str, body: &str) {
        said(host::notify(title, body));
    }

    pub fn media(&self, control: MediaControl) {
        said(host::media(control));
    }

    /// Fetches everything in [`Widget::data`] again now.
    pub fn refresh(&self) {
        host::refresh(u32::MAX);
    }

    /// Saves a value for [`storage::kept`].
    pub fn keep<T: serde::Serialize>(&self, name: &str, value: &T) {
        said(
            serde_json::to_vec(value)
                .map_err(|error| error.to_string())
                .and_then(|bytes| host::keep(name, &bytes)),
        );
    }

    /// Changes one of the widget's settings, which starts it again.
    pub fn set(&self, name: &str, value: impl Into<bindings::Setting>) {
        said(host::set(name, &value.into()));
    }

    /// Does something slow without holding up clicks. Its message comes back
    /// to [`Widget::act`].
    pub fn spawn(&mut self, task: impl Future<Output = M> + 'static) {
        self.tasks.push(Box::pin(async move { Some(task.await) }));
    }
}

pub use host::Control as MediaControl;

impl From<String> for bindings::Setting {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for bindings::Setting {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<f64> for bindings::Setting {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for bindings::Setting {
    fn from(value: bool) -> Self {
        Self::Toggle(value)
    }
}

/// Waits without holding anything up. For use in [`Cx::spawn`].
pub async fn sleep(milliseconds: u32) {
    host::sleep(milliseconds).await;
}

/// Writes to `trilith dev` and the log.
pub fn log(text: impl AsRef<str>) {
    host::log(host::Level::Info, text.as_ref());
}

/// Turns a [`Widget`] into the component Trilith loads.
#[macro_export]
macro_rules! widget {
    ($widget:ty) => {
        const _: () = {
            static RUNNER: $crate::Runner<$widget> = $crate::Runner::new();

            struct Component;

            impl $crate::bindings::Guest for Component {
                fn start(settings: Vec<(String, $crate::bindings::Setting)>) {
                    RUNNER.start(settings);
                }
                fn sources() -> Vec<$crate::bindings::Source> {
                    RUNNER.sources()
                }
                fn update(source: u32, value: Result<$crate::bindings::Value, String>) {
                    RUNNER.update(source, value);
                }
                fn show(size: $crate::bindings::Size) -> Option<$crate::bindings::View> {
                    RUNNER.view(size)
                }
                async fn act(message: u32, text: Option<String>) {
                    RUNNER.finish(RUNNER.press(message, text)).await;
                }
                fn facts() -> Option<Vec<u8>> {
                    RUNNER.facts()
                }
                async fn tell(message: Vec<u8>) -> Result<(), String> {
                    RUNNER.finish(RUNNER.tell(&message)?).await;
                    Ok(())
                }
            }

    $crate::bindings::export_widget!(Component with_types_in $crate::bindings);
        };
    };
}
