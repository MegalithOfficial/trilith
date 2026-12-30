use crate::{
    Cx, Handlers, Icon, Settings, Size, Source, Task, Widget,
    bindings::{self, Setting, Value, trilith::widget::host},
    notice,
};
use std::{cell::RefCell, collections::VecDeque, future::poll_fn, task::Poll};

const REMEMBERED_VIEWS: usize = 8;
/// What the runtime sends after `wake`.
const AWAKE: u32 = u32::MAX;

struct Running<W: Widget> {
    widget: W,
    source: Source<W::Data>,
    values: Vec<Option<Value>>,
    data: Option<W::Data>,
    problem: Option<String>,
    /// Messages in the last few views, the newest last. Clicks can arrive after
    /// the view they were made on has been replaced.
    handlers: VecDeque<Handlers<W::Msg>>,
    shown: Option<bindings::View>,
    /// Work for when the runtime calls back after `wake`.
    waiting: Vec<Task<W::Msg>>,
}

#[doc(hidden)]
pub struct Runner<W: Widget>(RefCell<Option<Running<W>>>);

/* SAFETY: a component without the threads feature runs one call at a time and
only switches between them at an `await`; no borrow here is held across one.
`thread_local` doesn't work, as every WASI 0.3 call counts as a thread. */
#[cfg(not(target_feature = "atomics"))]
unsafe impl<W: Widget> Sync for Runner<W> {}

impl<W: Widget> Runner<W> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(RefCell::new(None))
    }

    fn with<T: Default>(&self, run: impl FnOnce(&mut Running<W>) -> T) -> T {
        self.0.borrow_mut().as_mut().map(run).unwrap_or_default()
    }

    pub fn start(&self, settings: Vec<(String, Setting)>) {
        let widget = W::new(&Settings(settings));
        let source = widget.data();
        *self.0.borrow_mut() = Some(Running {
            values: vec![None; source.wants.len()],
            widget,
            source,
            data: None,
            problem: None,
            handlers: VecDeque::new(),
            shown: None,
            waiting: Vec::new(),
        });
    }

    pub fn sources(&self) -> Vec<bindings::Source> {
        self.with(|running| running.source.wants.clone())
    }

    pub fn update(&self, index: u32, value: Result<Value, String>) {
        self.with(|running| {
            let Some(slot) = running.values.get_mut(index as usize) else {
                return;
            };
            match value {
                Ok(value) => *slot = Some(value),
                Err(problem) => {
                    running.problem = Some(problem);
                    return;
                }
            }
            let Some(values) = running.values.iter().cloned().collect::<Option<Vec<_>>>() else {
                return;
            };
            match (running.source.read)(&mut values.into_iter()) {
                Ok(data) => {
                    running.widget.updated(&data);
                    let mut cx = Cx { tasks: Vec::new() };
                    running.widget.follow(&data, &mut cx);
                    if !cx.tasks.is_empty() {
                        running.waiting.append(&mut cx.tasks);
                        host::wake();
                    }
                    running.data = Some(data);
                    running.problem = None;
                }
                Err(problem) => {
                    let problem = format!("{problem:#}");
                    host::log(host::Level::Warn, &problem);
                    running.problem = Some(problem);
                }
            }
        });
    }

    pub fn view(&self, size: bindings::Size) -> Option<bindings::View> {
        self.with(|running| {
            let Some(data) = &running.data else {
                let problem = running.problem.clone()?;
                return Some(
                    notice::<W::Msg>(Icon::WARNING_CIRCLE, "Nothing to show yet", problem)
                        .lower(&mut Handlers::starting_at(0)),
                );
            };
            let size = Size {
                columns: size.columns,
                rows: size.rows,
            };
            let lower = |mut handlers| {
                let view = running.widget.view(data, size).lower(&mut handlers);
                (view, handlers)
            };
            /* Reuses the numbers of the last view, so the runtime can tell that
            nothing changed. */
            if let Some(last) = running.handlers.back_mut() {
                let (view, handlers) = lower(Handlers::starting_at(last.first()));
                if running.shown.as_ref() == Some(&view) {
                    *last = handlers;
                    return Some(view);
                }
            }
            let next = running.handlers.back().map_or(0, Handlers::end);
            let (view, handlers) = lower(Handlers::starting_at(next));
            if running.handlers.len() == REMEMBERED_VIEWS {
                running.handlers.pop_front();
            }
            running.handlers.push_back(handlers);
            running.shown = Some(view.clone());
            Some(view)
        })
    }

    pub fn press(&self, message: u32, text: Option<String>) -> Vec<Task<W::Msg>> {
        if message == AWAKE {
            return self.with(|running| std::mem::take(&mut running.waiting));
        }
        let message = self.with(|running| {
            running
                .handlers
                .iter()
                .find_map(|handlers| handlers.message(message, text.clone()))
        });
        message
            .map(|message| self.message(message))
            .unwrap_or_default()
    }

    pub fn facts(&self) -> Option<Vec<u8>> {
        self.with(|running| {
            let facts = running.widget.facts(running.data.as_ref()?);
            serde_json::to_vec(&facts)
                .inspect_err(|error| host::log(host::Level::Error, &format!("facts: {error}")))
                .ok()
        })
    }

    pub fn tell(&self, message: &[u8]) -> Result<Vec<Task<W::Msg>>, String> {
        let message = serde_json::from_slice(message).map_err(|error| {
            format!("the design sent a message this widget doesn't have: {error}")
        })?;
        Ok(self.message(message))
    }

    pub async fn finish(&self, mut waiting: Vec<Task<W::Msg>>) {
        poll_fn(|cx| {
            let mut index = 0;
            while let Some(task) = waiting.get_mut(index) {
                match task.as_mut().poll(cx) {
                    Poll::Pending => index += 1,
                    Poll::Ready(message) => {
                        drop(waiting.swap_remove(index));
                        if let Some(message) = message {
                            waiting.extend(self.message(message));
                        }
                    }
                }
            }
            if waiting.is_empty() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
    }

    pub fn message(&self, message: W::Msg) -> Vec<Task<W::Msg>> {
        self.with(|running| {
            let mut cx = Cx { tasks: Vec::new() };
            if let Some(data) = &running.data {
                running.widget.act(message, data, &mut cx);
                host::redraw();
            }
            cx.tasks
        })
    }
}
