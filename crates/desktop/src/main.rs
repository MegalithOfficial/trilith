//! Puts widgets on the desktop.

mod assets;
mod build;
mod config;
mod desk;
mod dev;
mod draw;
mod input;
mod install;
mod scene;
mod style;
mod tile;
mod wallpaper;

use anyhow::{Result, bail};
use assets::Assets;
use gpui::QuitMode;
use std::path::Path;

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {}
        ["install", ref folders @ ..] if !folders.is_empty() => {
            return folders
                .iter()
                .try_for_each(|folder| install::install(Path::new(folder)));
        }
        ["dev", ref rest @ ..] if !rest.is_empty() => return dev::run(rest),
        _ => bail!(
            "usage:\n  trilith\n  trilith install <folder>…\n  trilith dev <folder> [--style <id>] \
             [--size 4x2]… [--set name=value]…"
        ),
    }
    gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(|cx| {
            if let Err(error) = desk::start(cx) {
                eprintln!("trilith: {error:#}");
                cx.quit();
            }
        });
    Ok(())
}
