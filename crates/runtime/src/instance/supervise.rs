use super::{Event, Host, LONGEST_TURN, Look, Order, Plan, State, serve::serve};
use crate::{
    bindings::{Setting, WidgetPre, trilith::widget::host::Level},
    meter::Limits,
};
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
use wasmtime::{Store, UpdateDeadline, component::ResourceTable};
use wasmtime_wasi::{WasiCtxBuilder, p2::pipe::MemoryOutputPipe};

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
                /* The trap only says "unreachable". The panic message is in
                stderr. */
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

/// The epoch callback can't tell a widget that computes from one that waits.
/// This notes when each poll starts, so only computing counts towards the
/// limit.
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
    let (redraw, wake) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let mut store = Store::new(
        &plan.engine,
        Host {
            wasi: WasiCtxBuilder::new().stderr(output).build(),
            table: ResourceTable::new(),
            limits: Limits::new(plan.memory.clone()),
            instance: plan.instance.clone(),
            manifest: plan.package.manifest.clone(),
            sources: plan.sources.clone(),
            secrets: plan.secrets.clone(),
            events: plan.events.clone(),
            feeds: Vec::new(),
            redraw: redraw.clone(),
            wake: wake.clone(),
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
                serve(
                    plan,
                    &widget,
                    accessor,
                    inbox,
                    look,
                    settings,
                    (&redraw, &wake),
                )
                .await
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
