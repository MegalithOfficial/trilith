# <img src="docs/trilith-puzzle.svg" width="36" alt=""> Trilith

Widgets for your Linux desktop, in the look you like.

![The same widgets in three styles: Glass, Blocks and Ink](docs/widgets.gif)

## Features

- **Ready to use.** A clock, a calendar, a system monitor and disk space, all there on first launch.
- **Three styles.** Glass, Blocks and Ink change the look of every widget at once. Colors follow your wallpaper.
- **Designs for single widgets.** Turn the clock into a station dial, a poster or a landscape where the sun moves with the time.
- **Arrange by hand.** Drag widgets into place, resize them, and let guide lines keep them aligned.
- **Try before you apply.** See every look and size, animations included, before your desktop changes.
- **More from the community.** Find widgets, designs and styles in **Discover**. You see what a widget can access before you install it.
- **Make your own.** Write widgets in Rust, watch them update as you save, and pick from over 1,800 icons.

![Choosing a design for the clock](docs/app.gif)

## Install

On Arch Linux, install [`trilith-bin`](https://aur.archlinux.org/packages/trilith-bin) from the AUR.

On other distributions, download the archive from the
[latest release](https://github.com/MegalithOfficial/trilith/releases/latest),
extract it and run `./install.sh`.

Trilith needs a Wayland desktop such as KDE Plasma, Sway or Hyprland.

### From source

You'll need Rust 1.95 or later. Run these commands from the repository root.

```sh
rustup target add wasm32-wasip3
cargo install --locked --path crates/desktop
trilith install widgets/* widgets/clock/designs/*
trilith
```

Right-click a widget and choose **Edit desktop** to add, move or resize widgets.

## License

[GPL-3.0-only](LICENSE) © 2026 MegalithOfficial.

[Phosphor](crates/icons/assets/LICENSE) and [Octicons](crates/icons/assets/LICENSE-octicons)
use the MIT License. IBM Plex Sans, Bricolage Grotesque and Arimo use the SIL Open Font License.

The recordings show [Mountain](https://invent.kde.org/plasma/plasma-workspace-wallpapers/-/tree/master/Mountain)
by Andy Betts and are under the same license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
