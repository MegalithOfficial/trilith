mod app;
mod arrange;
mod config;
mod desk;
mod dev;
mod packages;
mod startup;
mod tile;
mod ui;

use anyhow::{Result, bail};
use desk::remote;
use gpui::QuitMode;
use packages::{install, publish};
use std::path::Path;
use ui::assets::Assets;

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if matches!(
        arguments.first().map(String::as_str),
        None | Some("run" | "arrange" | "quit" | "dev")
    ) {
        desk::x11::choose()?;
    }
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] | ["run"] if remote::send("open").is_ok() => return Ok(()),
        [] if startup::detach()? => return Ok(()),
        [] | ["run"] => {}
        ["--version"] => {
            println!("trilith {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ["install", ref folders @ ..] if !folders.is_empty() => {
            return folders
                .iter()
                .try_for_each(|folder| install::install(Path::new(folder)));
        }
        ["pack", ..] if arguments.len() > 1 => {
            return publish::pack(&arguments[1..], Path::new("dist"));
        }
        ["arrange"] => return remote::send("arrange"),
        ["quit"] => return remote::send("quit"),
        ["dev", ref rest @ ..] if !rest.is_empty() => return dev::run(rest),
        _ => bail!(
            "usage:\n  trilith\n  trilith run\n  trilith arrange\n  trilith quit\n  trilith install <folder>…\n  trilith pack <folder>…\n  trilith dev <folder> [--style <id>] \
             [--size 4x2]… [--set name=value]…\n  trilith --version"
        ),
    }
    jxl_oxide::integration::register_image_decoding_hook();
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
