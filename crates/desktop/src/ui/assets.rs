//! The icons, built into the program.

use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

macro_rules! assets {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_bytes!(concat!("../../assets/", $name)).as_slice())),*]
    };
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(assets![
            "icons/check.svg",
            "icons/chevron-down.svg",
            "icons/chevron-left.svg",
            "icons/chevron-right.svg",
            "icons/chevron-up.svg",
            "icons/dot-fill.svg",
            "icons/gear.svg",
            "icons/link-external.svg",
            "icons/next.svg",
            "icons/pause.svg",
            "icons/pin.svg",
            "icons/play.svg",
            "icons/plus.svg",
            "icons/previous.svg",
            "icons/search.svg",
            "icons/sync.svg",
            "icons/x.svg",
        ]
        .into_iter()
        .find(|(name, _)| *name == path)
        .map(|(_, bytes)| Cow::Borrowed(bytes)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
