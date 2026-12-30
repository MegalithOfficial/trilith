use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;
use trilith_icons::Weight;

pub struct Assets;

pub fn icon(name: &str, weight: Weight) -> String {
    format!("icons/{}/{name}.svg", weight.name())
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(find(path).map(|svg| Cow::Owned(svg.into_bytes())))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub const LOGO: &str = "logo.svg";

fn find(path: &str) -> Option<String> {
    if path == LOGO {
        return Some(include_str!("../../../../docs/trilith-puzzle.svg").into());
    }
    let (weight, name) = path.strip_prefix("icons/")?.split_once('/')?;
    let weight = Weight::ALL.into_iter().find(|one| one.name() == weight)?;
    Some(trilith_icons::svg(name.strip_suffix(".svg")?, weight))
}
