//! Puts widgets on the desktop.

mod arrange;
mod config;
mod desk;
mod dev;
mod packages;
mod tile;
mod ui;

use anyhow::{Result, bail};
use desk::remote;
use gpui::QuitMode;
use packages::install;
use std::path::Path;
use ui::assets::Assets;

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {}
        ["install", ref folders @ ..] if !folders.is_empty() => {
            return folders
                .iter()
                .try_for_each(|folder| install::install(Path::new(folder)));
        }
        ["arrange"] => return remote::send("arrange"),
        ["dev", ref rest @ ..] if !rest.is_empty() => return dev::run(rest),
        _ => bail!(
            "usage:\n  trilith\n  trilith arrange\n  trilith install <folder>…\n  trilith dev <folder> [--style <id>] \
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
