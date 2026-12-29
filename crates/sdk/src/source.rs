use crate::bindings::{
    self, Value,
    trilith::widget::data::{Method, Request, Response},
};
use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;

/// The types that sources deliver.
pub mod types {
    pub use crate::MediaControl;
    pub use crate::bindings::trilith::widget::data::{
        Battery, Disk, Graphics, Memory, Moment, Network, Processor, Server, Track,
    };
}

type Read<T> = Box<dyn Fn(&mut dyn Iterator<Item = Value>) -> Result<T>>;

/// Something to be told about, as a `T`. The runtime does the fetching, keeps
/// the last value through a restart, and shares sources between widgets.
///
/// Combine sources with [`and`](Source::and), and shape them with
/// [`map`](Source::map).
pub struct Source<T> {
    pub(crate) wants: Vec<bindings::Source>,
    pub(crate) read: Read<T>,
}

impl<T: 'static> Source<T> {
    fn one(want: bindings::Source, read: impl Fn(Value) -> Result<T> + 'static) -> Self {
        Self {
            wants: vec![want],
            read: Box::new(move |values| read(values.next().context("a value is missing")?)),
        }
    }

    pub fn and<U: 'static>(self, other: Source<U>) -> Source<(T, U)> {
        let mut wants = self.wants;
        wants.extend(other.wants);
        Source {
            wants,
            read: Box::new(move |values| Ok(((self.read)(values)?, (other.read)(values)?))),
        }
    }

    pub fn map<U: 'static>(self, shape: impl Fn(T) -> U + 'static) -> Source<U> {
        self.try_map(move |value| Ok(shape(value)))
    }

    pub fn try_map<U: 'static>(self, shape: impl Fn(T) -> Result<U> + 'static) -> Source<U> {
        Source {
            wants: self.wants,
            read: Box::new(move |values| shape((self.read)(values)?)),
        }
    }
}

macro_rules! source {
    ($want:expr, $value:ident) => {
        Source::one($want, |value| match value {
            Value::$value(value) => Ok(value),
            _ => bail!("the runtime sent the wrong kind of value"),
        })
    };
}

pub mod clock {
    use super::{types::Moment, *};
    use bindings::trilith::widget::data::Tick;

    /// Local time, when the minute changes.
    pub fn minutes() -> Source<Moment> {
        source!(bindings::Source::Clock(Tick::Minute), Clock)
    }

    /// Local time, every second.
    pub fn seconds() -> Source<Moment> {
        source!(bindings::Source::Clock(Tick::Second), Clock)
    }
}

impl types::Moment {
    pub fn weekday_name(&self) -> &'static str {
        const NAMES: [&str; 7] = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ];
        NAMES[usize::from(self.weekday) % 7]
    }

    pub fn month_name(&self) -> &'static str {
        const NAMES: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        NAMES[(usize::from(self.month) + 11) % 12]
    }
}

pub mod system {
    use super::{types::*, *};

    pub fn processor() -> Source<Processor> {
        source!(bindings::Source::Processor, Processor)
    }

    pub fn graphics() -> Source<Graphics> {
        source!(bindings::Source::Graphics, Graphics)
    }

    pub fn memory() -> Source<Memory> {
        source!(bindings::Source::Memory, Memory)
    }

    /// Bytes per second.
    pub fn network() -> Source<Network> {
        source!(bindings::Source::Network, Network)
    }

    /// The disk that holds `path`.
    pub fn disk(path: &str) -> Source<Disk> {
        source!(bindings::Source::Disk(path.to_owned()), Disk)
    }

    /// `None` on a computer without one.
    pub fn battery() -> Source<Option<Battery>> {
        source!(bindings::Source::Battery, Battery)
    }

    /// Programs listening on local ports.
    pub fn servers() -> Source<Vec<Server>> {
        source!(bindings::Source::Servers, Servers)
    }
}

impl types::Disk {
    /// How full it is, from 0 to 1.
    pub fn used(&self) -> f32 {
        1. - self.free as f32 / self.total.max(1) as f32
    }
}

pub mod media {
    use super::{types::Track, *};

    /// What is playing, if anything is.
    pub fn now_playing() -> Source<Option<Track>> {
        source!(bindings::Source::Media, Media)
    }

    /// The main colours of a cover, such as `"#1b4a34"`, the most striking
    /// first. For the facts a design gets, as widgets have no colours.
    pub fn colors(cover: u64) -> Vec<String> {
        bindings::trilith::widget::host::colors(cover)
            .into_iter()
            .map(|color| format!("#{color:06x}"))
            .collect()
    }
}

pub mod storage {
    use super::*;

    /// A value saved with [`Cx::keep`](crate::Cx::keep), or the default.
    pub fn kept<T: DeserializeOwned + Default + 'static>(name: &str) -> Source<T> {
        Source::one(
            bindings::Source::Kept(name.to_owned()),
            |value| match value {
                Value::Kept(Some(bytes)) => Ok(serde_json::from_slice(&bytes)?),
                Value::Kept(None) => Ok(T::default()),
                _ => bail!("the runtime sent the wrong kind of value"),
            },
        )
    }
}

pub mod http {
    use super::*;

    /// A request, either [fetched again and again](Call::every) or
    /// [sent once](Call::send).
    pub struct Call(Request);

    pub fn get(url: impl Into<String>) -> Call {
        Call(Request {
            method: Method::Get,
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
            secret: None,
        })
    }

    /// A POST with a JSON body.
    pub fn post(url: impl Into<String>, body: &impl serde::Serialize) -> Call {
        let mut call = get(url);
        call.0.method = Method::Post;
        call.0.body = serde_json::to_vec(body).expect("a body that can be JSON");
        call.header("content-type", "application/json")
    }

    impl Call {
        pub fn header(mut self, name: &str, value: &str) -> Self {
            self.0.headers.push((name.to_owned(), value.to_owned()));
            self
        }

        /// Has the runtime sign the request, for example with `"github"`. The
        /// widget never gets to see the secret.
        pub fn secret(mut self, name: &str) -> Self {
            self.0.secret = Some(name.to_owned());
            self
        }

        /// A JSON response, fetched again after this many minutes.
        pub fn every<T: DeserializeOwned + 'static>(self, minutes: u32) -> Source<T> {
            Source::one(
                bindings::Source::Http((self.0, minutes.max(1) * 60)),
                |value| match value {
                    Value::Http(response) => parse(response),
                    _ => bail!("the runtime sent the wrong kind of value"),
                },
            )
        }

        /// Sends the request once, in [`Cx::spawn`](crate::Cx::spawn).
        pub async fn send<T: DeserializeOwned>(self) -> Result<T> {
            let response = bindings::trilith::widget::host::send(self.0)
                .await
                .map_err(anyhow::Error::msg)?;
            parse(response)
        }
    }

    fn parse<T: DeserializeOwned>(response: Response) -> Result<T> {
        if !(200..300).contains(&response.status) {
            bail!("the server answered with HTTP {}", response.status);
        }
        serde_json::from_slice(&response.body).context("the server sent something unexpected")
    }
}
