<div align="center">

<img src="docs/trilith-puzzle.svg" width="112" alt="">

# Trilith

**Beautiful widgets for your Linux desktop.**<br>
Pick a style, drag them into place, or make your own.

[Install](#install) &nbsp;•&nbsp; [Features](#features) &nbsp;•&nbsp; [Releases](https://github.com/MegalithOfficial/trilith/releases) &nbsp;•&nbsp; [Sponsor](https://github.com/sponsors/MegalithOfficial)

</div>

![The same widgets in three styles: Glass, Blocks and Ink](docs/widgets.gif)

## Features

- **Ready to use.** Clock, calendar, weather, music, lyrics, tasks, a focus timer, GitHub reviews and contributions, system load, disk space and local servers.
- **Seven styles.** Glass, Blocks, Ink, Paper, Terminal, Soft and Windows 95 change the look of every widget at once.
- **Your own style.** Start from any style, change its colors and shapes, and add your own fonts.
- **Designs for single widgets.** Turn the clock into a station dial, your contributions into a garden, or the music player into a dog that runs while a song plays.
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

Trilith runs on KDE Plasma, GNOME, XFCE, MATE, Sway, Hyprland and other Linux desktops, on Wayland and X11.

### From source

You'll need Rust 1.95 or later. Run these commands from the repository root.

```sh
rustup target add wasm32-wasip3
cargo install --locked --path crates/desktop
trilith install widgets/* widgets/*/designs/*
trilith
```

Right-click a widget and choose **Edit desktop** to add, move or resize widgets.

## License

[GPL-3.0-only](LICENSE) © 2026 MegalithOfficial.

The crates for making widgets, [`trilith`](crates/sdk), [`trilith-design`](crates/design)
and [`trilith-icons`](crates/icons), use the MIT License or Apache License 2.0, whichever
you prefer. Your widgets can have any license.

[Phosphor](crates/icons/assets/LICENSE) and [Octicons](crates/icons/assets/LICENSE-octicons)
use the MIT License. IBM Plex Sans, Bricolage Grotesque, Arimo,
Newsreader, JetBrains Mono and Nunito use the SIL Open Font License.

The recordings show [Mountain](https://invent.kde.org/plasma/plasma-workspace-wallpapers/-/tree/master/Mountain)
by Andy Betts and are under the same license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
