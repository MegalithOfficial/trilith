# How Trilith works

```
widget ── view ──────────────── style ──┐
   │                                    ├── desktop
   └───── facts ── design ── scene ─────┘
```

A widget knows nothing about colours or sizes in pixels. It says what to show as
a **view**, which any style can draw. It also hands out **facts**, from which a
design made for this widget draws a **scene** of its own.

## Where things are

| Folder | |
|---|---|
| `wit/` | The contract between the runtime, widgets and designs |
| `crates/sdk` | For writing widgets |
| `crates/design` | For writing designs |
| `crates/runtime` | Runs both in a sandbox and fetches data |
| `crates/desktop` | The `trilith` program |
| `…/src/desk` | The desktop: windows, places, the menu |
| `…/src/arrange` | Moving, resizing, adding and choosing looks |
| `…/src/tile` | Draws one widget, with a style (`draw`) or a design (`scene`) |
| `…/src/packages` | What is installed, building and installing |
| `…/src/dev` | `trilith dev` |
| `…/src/ui` | What our own windows share |
| `widgets/` | Our widgets, each with its designs in `designs/` |
| `styles/` | Our styles |
| `examples/` | Things to learn from |

## Rules

**Data is not state.** Data is replaced whenever a source has something new, so
`act` can only read it. What people did, such as a selection or a draft, belongs
in the widget's own fields. They last until the widget starts again; use
`cx.keep` for what should outlive that.

**Facts are a promise.** Other people's designs depend on the names in a
widget's facts and messages. Adding one is fine. When one is renamed or removed,
raise `facts` in `widget.toml`: designs for another version aren't used, and the
widget shows its own view until they catch up.

**Instances have names.** Every widget on the desktop has an `instance` in
`config.toml`, written there the first time it is seen. What a widget keeps
goes by it, so two notes widgets have two sets of notes.

**Something is always shown.**

| When | What is on screen |
|---|---|
| The first data is on its way | Nothing yet |
| The data can't be fetched | The widget's view, with the reason |
| There is data and a design | The design |
| The design is missing, doesn't fit or fails | The widget's view |
| The style is missing | The glass style |
| The widget is missing or crashed four times | The reason |

**Widgets only move while the desktop is arranged.** Then one window covers the
screen and holds all of them, because a layer-shell window can't follow the
pointer. They keep running, nothing is saved before Apply, and widgets that were
taken away stay around until then, so Undo brings back their state too.

**Sources are shared.** Ten widgets that show the processor's load cause one
measurement, and it stops with the last of them.

**The desktop animates.** A design says where things are and how they move. It
is only called when its facts change, not for every frame.

## Checks

```sh
cargo build --release --target wasm32-wasip3 -p disk -p rogue -p rogue-design
cargo test
cargo clippy --workspace --all-targets
```

The runtime's tests run real components, among them a rogue that tries what it
must not be able to do. `cargo test --release -p trilith-runtime -- --ignored
--nocapture` measures what widgets cost.
