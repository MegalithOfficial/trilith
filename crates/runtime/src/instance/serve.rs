//! Passes data and clicks to a widget and shows what it answers.

use super::{Event, Host, Look, Order, Plan, State, supervise::End};
use crate::{
    Design,
    bindings::{self, Setting, trilith::widget::host::Level},
    design::Designer,
    sources::Latest,
    tree::Tree,
};
use anyhow::{Result, ensure};
use futures::{StreamExt, stream::FuturesUnordered};
use std::{pin::Pin, sync::Arc, time::Instant};
use tokio::sync::{Notify, mpsc, watch};
use wasmtime::component::Accessor;

/// Clicks a widget may be working on at the same time.
const MOST_TASKS: usize = 16;

impl Designer {
    /// None without a design, or with one that doesn't fit or start.
    async fn start(plan: &Plan, design: Option<&Design>) -> Option<Self> {
        let design = design?;
        if let Err(problem) = design.manifest.check(&plan.package.manifest) {
            plan.log(Level::Error, problem.to_string());
            return None;
        }
        match Self::new(
            &plan.engine,
            &plan.design_linker,
            design,
            plan.memory.clone(),
        )
        .await
        {
            Ok(designer) => Some(designer),
            Err(problem) => {
                plan.log(
                    Level::Error,
                    format!("the design didn't start: {problem:#}"),
                );
                None
            }
        }
    }
}

pub async fn serve(
    plan: &Plan,
    widget: &bindings::Widget,
    accessor: &Accessor<Host>,
    inbox: &mut mpsc::UnboundedReceiver<Order>,
    look: &mut Look,
    settings: Vec<(String, Setting)>,
    redraw: &Notify,
) -> Result<End> {
    widget.call_start(accessor, settings).await?;
    let wanted = widget.call_sources(accessor).await?;
    ensure!(wanted.len() <= 32, "a widget can have at most 32 sources");

    let mut news = futures::stream::SelectAll::new();
    for (index, source) in wanted.iter().enumerate() {
        match plan
            .sources
            .subscribe(source, &plan.package.manifest, &plan.instance)
        {
            Ok(feed) => {
                news.push(values(index as u32, feed.watch()));
                accessor.with(|mut access| access.get().feeds.push(Some(feed)));
            }
            Err(problem) => {
                accessor.with(|mut access| access.get().feeds.push(None));
                widget
                    .call_update(accessor, index as u32, Err(format!("{problem:#}")))
                    .await?;
            }
        }
    }

    type Task<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;
    let mut tasks: FuturesUnordered<Task> = FuturesUnordered::new();
    let mut designer = Designer::start(plan, look.design.as_ref()).await;
    let mut drawn = None;
    let mut shown = None;
    let mut draw = true;
    loop {
        if std::mem::take(&mut draw) {
            // Without a design that works, or before there is anything for it
            // to draw, the widget shows itself: that includes what went wrong.
            let mut covered = false;
            if let Some(ready) = &mut designer
                && let Some(facts) = widget.call_facts(accessor).await?
            {
                match ready.draw(&facts, &look.place).await {
                    Ok(scene) if drawn.as_ref() == Some(&scene) => covered = true,
                    Ok(scene) => {
                        plan.states
                            .send_replace(State::Drawn(Arc::new(scene.clone())));
                        (drawn, shown) = (Some(scene), None);
                        covered = true;
                    }
                    Err(problem) => {
                        plan.log(Level::Error, format!("the design stopped: {problem}"));
                        designer = None;
                    }
                }
            }
            if !covered {
                let grid = bindings::Size {
                    columns: look.place.columns,
                    rows: look.place.rows,
                };
                if let Some(view) = widget.call_show(accessor, grid).await?
                    && shown.as_ref() != Some(&view)
                {
                    (drawn, shown) = (None, Some(view.clone()));
                    plan.states
                        .send_replace(State::Showing(Arc::new(Tree::new(view)?)));
                }
            }
        }
        tokio::select! {
            order = inbox.recv() => match order {
                None => return Ok(End::Closed),
                Some(Order::Configure(settings)) => return Ok(End::Restart(settings)),
                Some(Order::Place(place)) => {
                    look.place = place;
                    draw = true;
                }
                Some(Order::Design(design)) => {
                    look.design = design;
                    designer = Designer::start(plan, look.design.as_ref()).await;
                    (drawn, shown) = (None, None);
                    draw = true;
                }
                Some(Order::Act(message, text)) if tasks.len() < MOST_TASKS => {
                    accessor.with(|mut access| access.get().clicked = Some(Instant::now()));
                    tasks.push(Box::pin(async move {
                        Ok(widget.call_act(accessor, message, text).await?)
                    }));
                }
                Some(Order::Tell(message)) if tasks.len() < MOST_TASKS => {
                    accessor.with(|mut access| access.get().clicked = Some(Instant::now()));
                    tasks.push(Box::pin(async move {
                        if let Err(problem) = widget.call_tell(accessor, message).await? {
                            plan.log(Level::Warn, problem);
                        }
                        Ok(())
                    }));
                }
                Some(Order::Act(..) | Order::Tell(_)) => {}
            },
            Some((index, value)) = news.next(), if !news.is_empty() => {
                widget.call_update(accessor, index, value).await?;
                draw = true;
            }
            Some(done) = tasks.next(), if !tasks.is_empty() => {
                // It asked for a redraw itself if anything changed.
                done?;
            }
            _ = redraw.notified() => draw = true,
        }
        let changed = accessor.with(|mut access| std::mem::take(&mut access.get().changed));
        if !changed.is_empty() {
            for (name, value) in &changed {
                let _ = plan.events.send((
                    plan.instance.clone(),
                    Event::Set(name.clone(), value.clone()),
                ));
            }
            return Ok(End::Restart(changed.into_iter().collect()));
        }
    }
}

type News = Pin<Box<dyn futures::Stream<Item = (u32, Result<bindings::Value, String>)> + Send>>;

/// Every value of a source, starting with the one it already has.
fn values(index: u32, mut latest: watch::Receiver<Latest>) -> News {
    latest.mark_changed();
    Box::pin(futures::stream::unfold(
        latest,
        move |mut latest| async move {
            loop {
                latest.changed().await.ok()?;
                let value = latest.borrow_and_update().clone();
                if let Some(value) = value {
                    return Some(((index, value), latest));
                }
            }
        },
    ))
}
