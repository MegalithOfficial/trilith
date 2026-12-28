# trilith

Write desktop widgets for [Trilith](https://github.com/MegalithOfficial/trilith) in Rust.

```sh
rustup target add wasm32-wasip3
cargo new --lib home-disk && cd home-disk
cargo add trilith
```

Set `crate-type` in `Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]
```

Say what to show in `src/lib.rs`. The user's style draws it:

```rust,ignore
use trilith::prelude::*;

struct HomeDisk;

impl Widget for HomeDisk {
    type Data = Disk;
    type Msg = ();

    fn new(_: &Settings) -> Self {
        Self
    }

    fn data(&self) -> Source<Disk> {
        system::disk("/home")
    }

    fn view(&self, disk: &Disk, _: Size) -> View<()> {
        figure("Home disk", disk.free / GB, "GB", "free").level(disk.used())
    }
}

trilith::widget!(HomeDisk);
```

Describe the widget and what it may access in `widget.toml`:

```toml
id = "home-disk"
name = "Home disk"
about = "See how much space is left."
version = "0.1"
sizes = ["2x2"]

[permissions]
system = ["disk"]
```

Then see it in every size while you work on it:

```sh
trilith dev .
```

To give a widget a look of its own, use
[`trilith-design`](https://crates.io/crates/trilith-design).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.
