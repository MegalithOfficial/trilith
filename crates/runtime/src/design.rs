//! Runs designs and checks what they draw.

use crate::{
    Design, Place,
    design_bindings::{
        self,
        trilith::widget::scene::{
            Block, Content, Corners, Gradient, Image, Paint, Point, Pose, Scene, Step, Stroke,
        },
    },
    instance::LONGEST_TURN,
    meter::{Limits, Meter},
};
use anyhow::{Result, anyhow, ensure};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};
use wasmtime::{
    Engine, Store, UpdateDeadline,
    component::{Linker, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView, p2::pipe::MemoryOutputPipe};

const MOST_LAYERS: usize = 4000;
const MOST_STEPS: usize = 50_000;
const LONGEST_TEXT: usize = 20_000;
const MOST_STOPS: usize = 16;
const DEEPEST: usize = 24;

/// All a design has: an empty WASI, because languages expect one.
pub struct Bare {
    wasi: WasiCtx,
    table: ResourceTable,
    limits: Limits,
}

impl WasiView for Bare {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

/// A running design.
pub struct Designer {
    store: Store<Bare>,
    design: design_bindings::Design,
    called: Arc<Mutex<Instant>>,
    output: MemoryOutputPipe,
}

impl Designer {
    pub async fn new(
        engine: &Engine,
        linker: &Linker<Bare>,
        design: &Design,
        meter: Meter,
    ) -> Result<Self> {
        let output = MemoryOutputPipe::new(16 << 10);
        let mut store = Store::new(
            engine,
            Bare {
                wasi: WasiCtxBuilder::new().stderr(output.clone()).build(),
                table: ResourceTable::new(),
                limits: Limits::new(meter),
            },
        );
        store.limiter(|bare| &mut bare.limits);
        let called = Arc::new(Mutex::new(Instant::now()));
        store.set_epoch_deadline(1);
        store.epoch_deadline_callback({
            let called = called.clone();
            move |_| {
                let called = *called.lock().expect("nothing panics while holding this");
                if called.elapsed() > LONGEST_TURN {
                    return Err(wasmtime::format_err!("it took too long to draw"));
                }
                Ok(UpdateDeadline::Continue(1))
            }
        });
        let design =
            design_bindings::Design::instantiate_async(&mut store, &design.component, linker)
                .await?;
        Ok(Self {
            store,
            design,
            called,
            output,
        })
    }

    pub async fn draw(&mut self, facts: &[u8], place: &Place) -> Result<Scene, String> {
        *self
            .called
            .lock()
            .expect("nothing panics while holding this") = Instant::now();
        let drawn = self.design.call_draw(&mut self.store, facts, place).await;
        let mut scene = drawn.map_err(|error| {
            // A panic message says more than the trap it ends in.
            let said = self.output.contents();
            match String::from_utf8_lossy(&said).trim() {
                "" => error.root_cause().to_string(),
                said => said.to_owned(),
            }
        })??;
        check(&mut scene).map_err(|error| error.to_string())?;
        Ok(scene)
    }
}

/// Puts what was typed where the design left room for it.
pub fn fill_in(message: &[u8], text: Option<&str>) -> Vec<u8> {
    let Some(text) = text else {
        return message.to_vec();
    };
    let quoted = serde_json::to_string(text).expect("text is always valid JSON");
    String::from_utf8_lossy(message)
        .replace("\\u0001", &quoted[1..quoted.len() - 1])
        .into_bytes()
}

fn number(value: &mut f32) {
    *value = if value.is_finite() {
        value.clamp(-1e5, 1e5)
    } else {
        0.
    };
}

fn positive(value: &mut f32) {
    number(value);
    *value = value.max(0.);
}

fn part(value: &mut f32) {
    number(value);
    *value = value.clamp(0., 1.);
}

fn point(point: &mut Point) {
    number(&mut point.x);
    number(&mut point.y);
}

fn block(block: &mut Block) {
    number(&mut block.left);
    number(&mut block.top);
    positive(&mut block.width);
    positive(&mut block.height);
    let Corners {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    } = &mut block.radius;
    let most = block.width.min(block.height) / 2.;
    for radius in [top_left, top_right, bottom_right, bottom_left] {
        positive(radius);
        *radius = radius.min(most);
    }
}

fn pose(pose: &mut Pose) {
    point(&mut pose.at);
    number(&mut pose.turn);
    number(&mut pose.scale);
    pose.scale = pose.scale.clamp(-100., 100.);
    part(&mut pose.opacity);
}

fn paint(paint: &mut Paint) -> Result<()> {
    if let Paint::Gradient(Gradient { turn, stops, .. }) = paint {
        ensure!(
            (1..=MOST_STOPS).contains(&stops.len()),
            "a gradient has between 1 and {MOST_STOPS} colours"
        );
        number(turn);
        stops.iter_mut().for_each(|stop| part(&mut stop.at));
        stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    }
    Ok(())
}

/// A design can send anything, so nothing in here is taken on trust.
fn check(scene: &mut Scene) -> Result<()> {
    ensure!(
        scene.layers.len() <= MOST_LAYERS,
        "a scene has at most {MOST_LAYERS} layers"
    );
    if let Some(blur) = &mut scene.blur {
        positive(blur);
    }
    let mut steps = 0;
    let mut depths: Vec<Option<usize>> = Vec::with_capacity(scene.layers.len());
    for layer in &mut scene.layers {
        let depth = match layer.parent {
            None => 0,
            // Only earlier groups count, so there can't be a loop.
            Some(parent) => {
                let above = depths.get(parent as usize).copied().flatten();
                above.ok_or_else(|| anyhow!("a layer is in a group that doesn't come before it"))?
                    + 1
            }
        };
        ensure!(depth < DEEPEST, "groups are nested too deeply");
        depths.push(matches!(layer.content, Content::Group).then_some(depth));

        match &mut layer.content {
            Content::Group => {}
            Content::Block(shape) => block(shape),
            Content::Image(Image { block: shape, .. }) => block(shape),
            Content::Icon(icon) => {
                ensure!(
                    !icon.name.contains('/'),
                    "a design shows files of its own with `image`, not `icon`"
                );
                number(&mut icon.size);
                icon.size = icon.size.clamp(1., 4000.);
            }
            Content::Field(field) => {
                block(&mut field.block);
                number(&mut field.size);
                field.size = field.size.clamp(1., 400.);
            }
            Content::Path(path) => {
                steps += path.len();
                ensure!(
                    steps <= MOST_STEPS,
                    "a scene has at most {MOST_STEPS} steps in its paths"
                );
                for step in path {
                    match step {
                        Step::MoveTo(to) | Step::LineTo(to) => point(to),
                        Step::CurveTo((a, b, to)) => [a, b, to].into_iter().for_each(point),
                        Step::Close => {}
                    }
                }
            }
            Content::Text(text) => {
                ensure!(text.content.len() <= LONGEST_TEXT, "a text is too long");
                number(&mut text.size);
                text.size = text.size.clamp(1., 4000.);
                number(&mut text.weight);
                text.weight = text.weight.clamp(100., 900.);
                number(&mut text.tracking);
                number(&mut text.leading);
                text.width.as_mut().map(positive);
            }
        }
        layer.fill.as_mut().map_or(Ok(()), paint)?;
        if let Some(Stroke {
            paint: color,
            width,
            dashes,
            drawn,
            ..
        }) = &mut layer.outline
        {
            paint(color)?;
            positive(width);
            part(drawn);
            dashes.truncate(16);
            dashes.iter_mut().for_each(positive);
            // Dashes without any length would never get to the end.
            if dashes.iter().sum::<f32>() < 0.5 {
                dashes.clear();
            }
        }
        layer.shadows.truncate(8);
        for shadow in &mut layer.shadows {
            positive(&mut shadow.blur);
            number(&mut shadow.spread);
            number(&mut shadow.across);
            number(&mut shadow.down);
        }
        layer.clip.as_mut().map(block);
        pose(&mut layer.pose);
        for other in [&mut layer.enter, &mut layer.hover, &mut layer.held]
            .into_iter()
            .flatten()
        {
            pose(other);
        }
        if let Some(motion) = &mut layer.motion {
            number(&mut motion.stiffness);
            number(&mut motion.damping);
            motion.stiffness = motion.stiffness.clamp(1., 5000.);
            // Without any damping it would never come to rest.
            motion.damping = motion.damping.clamp(1., 500.);
            motion.delay = motion.delay.min(60_000);
        }
        if let Some(cycle) = &mut layer.cycle {
            pose(&mut cycle.to);
            number(&mut cycle.seconds);
            cycle.seconds = cycle.seconds.max(0.1);
            part(&mut cycle.phase);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_cannot_change_the_message() {
        let message = br#"{"Add":"\u0001"}"#;
        assert_eq!(
            fill_in(message, Some(r#"a", "b": "c\"#)),
            br#"{"Add":"a\", \"b\": \"c\\"}"#
        );
    }
}
