//! Fetches what widgets subscribe to. Widgets that want the same thing share
//! one fetch, and a source nobody listens to stops.

pub mod media;
mod system;

use crate::{
    bindings::{
        Source, Value,
        trilith::widget::data::{Moment, Request, Tick},
    },
    manifest::{Manifest, Permissions, System},
    storage::{Owner, Storage},
    web::{self, Secrets},
};
use anyhow::{Result, ensure};
use chrono::{Datelike, Local, NaiveDate, Timelike};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use tokio::sync::{Notify, watch};

pub type Latest = Option<Result<Value, String>>;

/// A running source. It stops when the last one of these is dropped.
pub struct Feed {
    latest: watch::Sender<Latest>,
    again: Arc<Notify>,
    task: Mutex<Option<tokio::task::AbortHandle>>,
}

impl Feed {
    pub fn watch(&self) -> watch::Receiver<Latest> {
        self.latest.subscribe()
    }

    /// Fetch again now.
    pub fn refresh(&self) {
        self.again.notify_one();
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        if let Some(task) = self.task.lock().ok().and_then(|mut task| task.take()) {
            task.abort();
        }
    }
}

pub struct Sources {
    feeds: Mutex<HashMap<String, Weak<Feed>>>,
    secrets: Arc<Secrets>,
    pub storage: Storage,
    pub pictures: Arc<Pictures>,
}

type Read = Box<dyn FnMut() -> Result<Value> + Send>;

impl Sources {
    pub fn new(secrets: Arc<Secrets>, storage: Storage) -> Self {
        Self {
            feeds: Mutex::default(),
            secrets,
            storage,
            pictures: Arc::default(),
        }
    }

    pub fn secrets(&self) -> Arc<Secrets> {
        self.secrets.clone()
    }

    /// Subscribes `widget` to a source, if its manifest allows that.
    pub fn subscribe(
        &self,
        source: &Source,
        widget: &Manifest,
        instance: &str,
    ) -> Result<Arc<Feed>> {
        permit(source, &widget.permissions, &self.secrets)?;
        let key = match source {
            Source::Kept(name) => kept(owner(widget, instance), name),
            // Everyone has their own idea of a request.
            Source::Http(_) => format!("{} {source:?}", widget.id),
            _ => format!("{source:?}"),
        };
        let mut feeds = self
            .feeds
            .lock()
            .expect("nothing panics while holding this");
        feeds.retain(|_, feed| feed.strong_count() > 0);
        if let Some(feed) = feeds.get(&key).and_then(Weak::upgrade) {
            return Ok(feed);
        }
        let again = Arc::new(Notify::new());
        let feed = Arc::new(Feed {
            latest: watch::Sender::new(self.remembered(source, &key)),
            again: again.clone(),
            task: Mutex::default(),
        });
        let (read, wait) = self.reader(source, widget, instance);
        let task = tokio::spawn(run(Arc::downgrade(&feed), again, read, wait, {
            let remember = matches!(source, Source::Http(_));
            let (storage, key) = (self.storage.clone(), key.clone());
            move |value| {
                if remember
                    && let Value::Http(response) = value
                    && response.status == 200
                {
                    storage.remember(&key, &response.body);
                }
            }
        }));
        *feed.task.lock().expect("nobody else has it yet") = Some(task.abort_handle());
        feeds.insert(key, Arc::downgrade(&feed));
        Ok(feed)
    }

    /// The last response, so a widget has something to show right after login.
    fn remembered(&self, source: &Source, key: &str) -> Latest {
        let Source::Http(_) = source else {
            return None;
        };
        let body = self.storage.remembered(key)?;
        Some(Ok(Value::Http(
            crate::bindings::trilith::widget::data::Response { status: 200, body },
        )))
    }

    fn reader(&self, source: &Source, widget: &Manifest, instance: &str) -> (Read, Wait) {
        let seconds = |seconds| Wait::Every(Duration::from_secs(seconds));
        match source.clone() {
            Source::Clock(tick) => (
                Box::new(|| Ok(Value::Clock(moment()))),
                Wait::Clock(match tick {
                    Tick::Second => 1,
                    Tick::Minute => 60,
                }),
            ),
            Source::Processor => {
                let mut meter = system::ProcessorMeter::default();
                (
                    Box::new(move || meter.read().map(Value::Processor)),
                    seconds(2),
                )
            }
            Source::Graphics => {
                let mut meter = system::GraphicsMeter::default();
                (
                    Box::new(move || meter.read().map(Value::Graphics)),
                    seconds(2),
                )
            }
            Source::Network => {
                let mut meter = system::NetworkMeter::default();
                (
                    Box::new(move || meter.read().map(Value::Network)),
                    seconds(2),
                )
            }
            Source::Memory => (Box::new(|| system::memory().map(Value::Memory)), seconds(2)),
            Source::Disk(path) => (
                Box::new(move || system::disk(&path).map(Value::Disk)),
                seconds(30),
            ),
            Source::Battery => (
                Box::new(|| system::battery().map(Value::Battery)),
                seconds(30),
            ),
            Source::Servers => (
                Box::new(|| system::servers().map(Value::Servers)),
                seconds(5),
            ),
            Source::Media => {
                let pictures = self.pictures.clone();
                (
                    Box::new(move || media::now_playing(&pictures).map(Value::Media)),
                    seconds(1),
                )
            }
            Source::Http((request, every)) => (
                self.request(request, widget.permissions.clone()),
                seconds(u64::from(every.max(30))),
            ),
            Source::Kept(name) => {
                let storage = self.storage.clone();
                let (widget, instance) = (widget.id.clone(), instance.to_owned());
                (
                    Box::new(move || {
                        Ok(Value::Kept(storage.load(
                            Owner {
                                widget: &widget,
                                instance: &instance,
                            },
                            &name,
                        )))
                    }),
                    Wait::Asked,
                )
            }
        }
    }

    fn request(&self, request: Request, permissions: Permissions) -> Read {
        let secrets = self.secrets.clone();
        Box::new(move || web::send(&request, &permissions, &secrets).map(Value::Http))
    }

    /// Tells everyone who subscribed to a kept value that it changed.
    pub fn kept(&self, owner: Owner, name: &str) {
        let key = kept(owner, name);
        let feeds = self
            .feeds
            .lock()
            .expect("nothing panics while holding this");
        if let Some(feed) = feeds.get(&key).and_then(Weak::upgrade) {
            feed.refresh();
        }
    }
}

fn owner<'a>(widget: &'a Manifest, instance: &'a str) -> Owner<'a> {
    Owner {
        widget: &widget.id,
        instance,
    }
}

/// What a kept value goes by.
fn kept(owner: Owner, name: &str) -> String {
    format!("{} {} kept {name:?}", owner.widget, owner.instance)
}

fn permit(source: &Source, permissions: &Permissions, secrets: &Secrets) -> Result<()> {
    let system = match source {
        Source::Clock(_) | Source::Kept(_) => return Ok(()),
        Source::Http((request, _)) => {
            return web::check(request, permissions, secrets).map(drop);
        }
        Source::Media => {
            ensure!(permissions.media, "widget.toml doesn't allow media");
            return Ok(());
        }
        Source::Processor => System::Processor,
        Source::Graphics => System::Graphics,
        Source::Memory => System::Memory,
        Source::Network => System::Network,
        Source::Disk(_) => System::Disk,
        Source::Battery => System::Battery,
        Source::Servers => System::Servers,
    };
    ensure!(
        permissions.system.contains(&system),
        "widget.toml doesn't list {} under system",
        format!("{system:?}").to_lowercase()
    );
    Ok(())
}

enum Wait {
    Every(Duration),
    /// Until the clock passes the next multiple of this many seconds.
    Clock(i64),
    Asked,
}

async fn run(feed: Weak<Feed>, again: Arc<Notify>, read: Read, wait: Wait, done: impl Fn(&Value)) {
    let mut read = Some(read);
    let mut failures = 0u32;
    loop {
        let mut reader = read.take().expect("it is put back below");
        let Ok((reader, result)) = tokio::task::spawn_blocking(move || {
            let result = reader();
            (reader, result)
        })
        .await
        else {
            return;
        };
        read = Some(reader);

        failures = if result.is_ok() { 0 } else { failures + 1 };
        let Some(feed) = feed.upgrade() else {
            return;
        };
        if let Ok(value) = &result {
            done(value);
        }
        let result = result.map_err(|error| format!("{error:#}"));
        feed.latest.send_if_modified(|latest| {
            // Unchanged values don't wake anyone, so nothing gets redrawn.
            let changed = latest.as_ref() != Some(&result);
            if changed {
                *latest = Some(result);
            }
            changed
        });

        // Held any longer, it would keep a source going that nobody wants.
        drop(feed);

        let mut time = match wait {
            Wait::Every(time) => time,
            Wait::Clock(step) => {
                let now = Local::now();
                let left = step * 1000 - now.timestamp_millis().rem_euclid(step * 1000);
                // A little late rather than early.
                Duration::from_millis(left as u64 + 5)
            }
            Wait::Asked => Duration::MAX,
        };
        if failures > 0 {
            // Sooner than usual, for when the network comes back.
            time = time.min(Duration::from_secs(5 << failures.min(6)));
        }
        let asked = again.notified();
        tokio::select! {
            _ = asked => {}
            _ = tokio::time::sleep(time.min(Duration::from_secs(86_400 * 365))) => {}
        }
    }
}

fn moment() -> Moment {
    let now = Local::now();
    let next = if now.month() == 12 {
        NaiveDate::from_ymd_opt(now.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(now.year(), now.month() + 1, 1)
    };
    Moment {
        unix: now.timestamp(),
        year: now.year(),
        month: now.month() as u8,
        day: now.day() as u8,
        weekday: now.weekday().num_days_from_monday() as u8,
        hour: now.hour() as u8,
        minute: now.minute() as u8,
        second: now.second() as u8,
        days_in_month: next
            .and_then(|next| next.pred_opt())
            .map_or(31, |last| last.day() as u8),
    }
}

/// Pictures that faces refer to by number, so their bytes never pass through a
/// widget.
#[derive(Default)]
pub struct Pictures(Mutex<Vec<Picture>>);

/// Its address, its number and its bytes.
type Picture = (String, u64, Arc<Vec<u8>>);

impl Pictures {
    const MOST: usize = 32;

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Picture>> {
        self.0.lock().expect("nothing panics while holding this")
    }

    pub fn get(&self, id: u64) -> Option<Arc<Vec<u8>>> {
        let pictures = self.lock();
        let (.., bytes) = pictures.iter().find(|(_, number, _)| *number == id)?;
        Some(bytes.clone())
    }

    pub(crate) fn cover(&self, url: &str) -> Option<u64> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        if url.is_empty() {
            return None;
        }
        if let Some((_, id, bytes)) = self.lock().iter().find(|(known, ..)| known == url) {
            return (!bytes.is_empty()).then_some(*id);
        }
        // A cover that can't be loaded is remembered too, as empty.
        let bytes = web::picture(url).unwrap_or_default();
        let mut hasher = DefaultHasher::new();
        url.hash(&mut hasher);
        let id = hasher.finish();
        let found = !bytes.is_empty();
        let mut pictures = self.lock();
        if pictures.len() >= Self::MOST {
            pictures.remove(0);
        }
        pictures.push((url.to_owned(), id, Arc::new(bytes)));
        found.then_some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sources_are_shared_and_stop_with_their_last_listener() {
        let folder = tempfile::tempdir().unwrap();
        let sources = Sources::new(Arc::default(), Storage::new(folder.path()));
        let widget = Manifest::parse("id='notes'\nname='Notes'\nabout=''\nsizes=['2x2']").unwrap();
        let subscribe = |source, instance| sources.subscribe(&source, &widget, instance).unwrap();

        let clock = subscribe(Source::Clock(Tick::Minute), "work");
        assert!(Arc::ptr_eq(
            &clock,
            &subscribe(Source::Clock(Tick::Minute), "home")
        ));

        let list = || Source::Kept("list".into());
        let kept = subscribe(list(), "work");
        assert!(!Arc::ptr_eq(&kept, &subscribe(list(), "home")));

        // Once it has its value it waits, a kept one for as long as it takes.
        for feed in [clock, kept] {
            feed.watch().wait_for(Option::is_some).await.unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
            let task = feed.task.lock().unwrap().clone().unwrap();
            let gone = Arc::downgrade(&feed);
            drop(feed);
            assert!(gone.upgrade().is_none());
            tokio::time::sleep(Duration::from_millis(20)).await;
            assert!(task.is_finished());
        }
    }
}
