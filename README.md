# Trilith

Widgets for the Linux desktop. They are WebAssembly, run in a sandbox and can
look any way you like. Trilith is young: what follows may still change.

## Try it

Requires Rust 1.95+ with its `wasm32-wasip3` target, and a Wayland compositor
with layer-shell, such as KWin, Sway or Hyprland.

```sh
rustup target add wasm32-wasip3
cargo install --path crates/desktop
trilith install widgets/* widgets/clock/designs/*
trilith
```

Right-click a widget and choose **Edit desktop**, or run `trilith arrange`, to
add, move and resize widgets and pick their looks. Nothing moves otherwise.
`trilith arrange` is a good one for a keyboard shortcut.

All of it is in `~/.config/trilith/config.toml`, which you can edit too:

```toml
style = "glass"        # or "blocks" or "ink"

[[widget]]
id = "clock"
design = "dial"        # leave it out to use the style
x = -1                 # cells from the left, or from the right if negative
y = 0
size = "4x4"
settings = { seconds = true }
```

## Make your own

| | What it does | Written in |
|---|---|---|
| Widget | Gets data, reacts to clicks and says what to show | Rust, `crates/sdk` |
| Design | Draws one widget exactly as it likes | Rust, `crates/design` |
| Style | Gives every widget without a design the same look | `style.toml` |

`trilith dev` shows one in every size and updates it whenever you save:

```sh
trilith dev widgets/clock
trilith dev widgets/clock/designs/dial --set seconds=true
trilith dev styles/ink widgets/clock
```

[How it works](docs/architecture.md) explains the parts and the rules between
them. [examples/sampler](examples/sampler) uses everything a design can draw.

## License

Copyright (c) 2026 MegalithOfficial. [GPL-3.0-only](LICENSE).

[Octicons](https://github.com/primer/octicons) use the MIT License.
[IBM Plex Sans](https://github.com/IBM/plex),
[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) and Arimo use
the SIL Open Font License.
