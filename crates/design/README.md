# trilith-design

Draw a [Trilith](https://github.com/MegalithOfficial/trilith) widget your own way.

A design gets the data of one widget and returns a scene of shapes, text and
pictures, with any color, font and position. Layers with the same name move
to their new place by themselves.

```rust,ignore
use trilith_design::prelude::*;

/// Only the fields this design draws.
#[derive(Deserialize)]
struct Disk {
    free: u64,
}

fn draw(disk: Disk, place: &Place) -> Scene {
    Scene::new()
        .add(rect(place.width, place.height).radius(40.).fill("#e8442e"))
        .add(text(disk.free / 1_000_000_000).size(90.).fill("#fff").at(20., 80.))
}

trilith_design::design!(draw);
```

Widgets themselves are written with [`trilith`](https://crates.io/crates/trilith).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.
