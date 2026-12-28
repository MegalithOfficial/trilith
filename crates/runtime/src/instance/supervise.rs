//! Starts a widget, stops it when it hangs and starts it again when it crashes.

use super::{Event, Host, LONGEST_TURN, Look, MOST_MEMORY, Order, Plan, State, serve::serve};
use crate::bindings::{Setting, WidgetPre, trilith::widget::host::Level};
use anyhow::Result;
use std::{
    collections::BTreeMap,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    task::Poll,
    time::{Duration, Instant},
};
use tokio::sync::{Notify, mpsc};
use wasmtime::{Store, StoreLimitsBuilder, UpdateDeadline, component::ResourceTable};
use wasmtime_wasi::{WasiCtxBuilder, p2::pipe::MemoryOutputPipe};

/// Runs the widget, and starts it again when it crashes.
pub async fn supervise(
    plan: Plan,
    mut inbox: mpsc::UnboundedReceiver<Order>,
    mut look: Look,
    mut settings: BTreeMap<String, Setting>,
) {
    let mut crashes = 0u32;
    loop {
        let started = Instant::now();
        let output = MemoryOutputPipe::new(16 << 10);
        let end = run(&plan, &mut inbox, &mut look, &settings, output.clone()).await;
        match end {
            Ok(End::Closed) => return,
            Ok(End::Restart(change)) => {
                settings.extend(change);
                crashes = 0;
                continue;
            }
            Err(error) => {
                // A panic message says more than the trap it ends in.
                let said = output.contents();
                let said = String::from_utf8_lossy(&said);
                let reason = match said.trim() {
                    "" => format!("{:#}", error.root_cause()),
                    said => said.to_owned(),
                };
                let _ = plan.events.send((
                    plan.instance.clone(),
                    Event::Log(Level::Error, reason.clone()),
                ));
                if started.elapsed() > Duration::from_secs(60) {
                    crashes = 0;
                }
                crashes += 1;
                if crashes < 4 {
                    tokio::time::sleep(Duration::from_millis(250 << crashes)).await;
                    continue;
                }
                plan.states.send_replace(State::Stopped(reason));
            }
        }
        // Stopped: only new settings are worth another try.
        loop {
            match inbox.recv().await {
                None => return,
                Some(Order::Configure(change)) => {
                    settings = change;
                    crashes = 0;
                    plan.states.send_replace(State::Loading);
                    break;
                }
                Some(Order::Place(place)) => look.place = place,
                Some(Order::Design(design)) => look.design = design,
                Some(Order::Act(..) | Order::Tell(_)) => {}
            }
        }
    }
}

pub enum End {
    Closed,
    Restart(BTreeMap<String, Setting>),
}

/// Notes when each turn of the widget starts, so that the epoch callback can
/// tell a widget that computes for too long from one that was waiting.
struct Turns<F> {
    future: Pin<Box<F>>,
    began: Instant,
    turn: Arc<AtomicU64>,
}

impl<F: Future> Future for Turns<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<F::Output> {
        let now = self.began.elapsed().as_millis() as u64;
        self.turn.store(now, Ordering::Relaxed);
        self.future.as_mut().poll(cx)
    }
}

async fn run(
    plan: &Plan,
    inbox: &mut mpsc::UnboundedReceiver<Order>,
    look: &mut Look,
    settings: &BTreeMap<String, Setting>,
    output: MemoryOutputPipe,
) -> Result<End> {
    let redraw = Arc::new(Notify::new());
    let mut store = Store::new(
        &plan.engine,
        Host {
            // No files, no arguments, no environment and no addresses.
            wasi: WasiCtxBuilder::new().stderr(output).build(),
            table: ResourceTable::new(),
            limits: StoreLimitsBuilder::new()
                .memory_size(MOST_MEMORY)
                .instances(16)
                .build(),
            instance: plan.instance.clone(),
            manifest: plan.package.manifest.clone(),
            sources: plan.sources.clone(),
            secrets: plan.secrets.clone(),
            events: plan.events.clone(),
            feeds: Vec::new(),
            redraw: redraw.clone(),
            clicked: None,
            changed: Vec::new(),
        },
    );
    store.limiter(|host| &mut host.limits);

    let began = Instant::now();
    let turn = Arc::new(AtomicU64::new(0));
    store.set_epoch_deadline(1);
    store.epoch_deadline_callback({
        let turn = turn.clone();
        move |_| {
            let turn = Duration::from_millis(turn.load(Ordering::Relaxed));
            if began.elapsed().saturating_sub(turn) > LONGEST_TURN {
                return Err(wasmtime::format_err!("it took too long to answer"));
            }
            Ok(UpdateDeadline::Continue(1))
        }
    });

    let settings = plan.package.manifest.settings(settings);
    let future = async {
        let widget = WidgetPre::new(plan.linker.instantiate_pre(&plan.package.component)?)?
            .instantiate_async(&mut store)
            .await?;
        store
            .run_concurrent(async |accessor| {
                serve(plan, &widget, accessor, inbox, look, settings, &redraw).await
            })
            .await?
    };
    Turns {
        future: Box::pin(future),
        began,
        turn,
    }
    .await
}
