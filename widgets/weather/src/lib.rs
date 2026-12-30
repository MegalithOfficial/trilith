mod forecast;

use forecast::{Answer, City, Forecast, Found, Kind};
use trilith::prelude::*;

/// Data has to be named before a place is known, so finding it is one of the
/// things that data can be.
#[derive(Serialize)]
enum Weather {
    NoPlace,
    Found(Vec<City>),
    Forecast(Forecast),
}

#[derive(Clone, Deserialize)]
enum Msg {
    Search(String),
    Choose(String),
}

struct Place {
    name: String,
    at: Option<(f64, f64)>,
    fahrenheit: bool,
}

/// Only what may be in a web address as it is.
fn encoded(text: &str) -> String {
    let encode = |byte: u8| match byte {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' => char::from(byte).to_string(),
        _ => format!("%{byte:02X}"),
    };
    text.bytes().map(encode).collect()
}

/// Splits `Rome @ 41.89, 12.48`, which the widget writes when a city is picked.
fn split(place: &str) -> (&str, Option<(f64, f64)>) {
    let read = || {
        let (name, at) = place.rsplit_once('@')?;
        let (latitude, longitude) = at.split_once(',')?;
        let at = (
            latitude.trim().parse().ok()?,
            longitude.trim().parse().ok()?,
        );
        Some((name.trim(), Some(at)))
    };
    read().unwrap_or((place.trim(), None))
}

fn degrees(temperature: f32) -> String {
    let rounded = temperature.round() as i32;
    let sign = if rounded < 0 { "−" } else { "" };
    format!("{sign}{}°", rounded.abs())
}

impl Place {
    fn now(&self, forecast: &Forecast, size: Size) -> View<Msg> {
        let kind = forecast.kind;
        let now = text(degrees(forecast.temperature)).hero();
        let about = text(kind.name()).quiet();
        let extremes = format!(
            "High {}, low {}",
            degrees(forecast.high),
            degrees(forecast.low)
        );
        let extremes = text(extremes).quiet();
        let name = text(&self.name).label();
        if size.is_small() {
            return col![
                row![
                    name,
                    spacer(),
                    icon(kind.icon(forecast.night)).title().into_part()
                ],
                spacer(),
                now,
                col![about, extremes].tight(),
            ]
            .into();
        }
        let hours = forecast.hours.iter().take(6).enumerate().map(hour);
        let hours = row(hours.collect());
        if !size.is_tall() {
            let top = row![col![name, about].tight(), spacer(), now];
            return col![top, spacer(), hours].into();
        }
        col![
            row![col![name, about, extremes].tight(), spacer(), now],
            hours,
            days(forecast).grow(),
        ]
        .into()
    }
}

fn hour((index, hour): (usize, &forecast::Hour)) -> Part<Msg> {
    let name = match index {
        0 => "Now".to_owned(),
        _ => hour.hour.to_string(),
    };
    col![
        text(name).quiet(),
        icon(hour.kind.icon(hour.night)).title(),
        text(degrees(hour.temperature)).label(),
    ]
    .tight()
    .align(Align::Center)
    .grow()
}

/// Columns, so that the scale of every day starts at the same place.
fn days(forecast: &Forecast) -> Part<Msg> {
    let today = forecast::Day {
        name: "Today",
        kind: forecast.kind,
        high: forecast.high,
        low: forecast.low,
    };
    let days: Vec<_> = [&today].into_iter().chain(&forecast.days).collect();
    let coldest = days.iter().map(|day| day.low).fold(f32::MAX, f32::min);
    let warmest = days.iter().map(|day| day.high).fold(f32::MIN, f32::max);
    let place = |temperature| (temperature - coldest) / (warmest - coldest).max(1.);
    let each = |part: &dyn Fn(&forecast::Day) -> Part<Msg>| {
        column(days.iter().map(|day| part(day)).collect()).spread()
    };
    let ranges = days.iter().enumerate().map(|(index, day)| {
        let range = range(place(day.low), place(day.high));
        match index {
            0 => range.point(place(forecast.temperature)).into_part(),
            _ => range.into_part(),
        }
    });
    row![
        each(&|day| text(day.name).label().into_part()),
        each(&|day| icon(day.kind.icon(false)).label().into_part()),
        each(&|day| text(degrees(day.low)).align(Align::End).into_part()),
        column(ranges.collect()).spread().grow(),
        each(&|day| text(degrees(day.high))
            .label()
            .align(Align::End)
            .into_part()),
    ]
}

impl Widget for Place {
    type Data = Weather;
    type Msg = Msg;

    fn new(settings: &Settings) -> Self {
        let (name, at) = split(settings.text("place"));
        Self {
            name: name.into(),
            at,
            fahrenheit: settings.toggle("fahrenheit"),
        }
    }

    fn data(&self) -> Source<Weather> {
        if let Some((latitude, longitude)) = self.at {
            let unit = if self.fahrenheit {
                "fahrenheit"
            } else {
                "celsius"
            };
            return http::get(format!(
                "https://api.open-meteo.com/v1/forecast?latitude={latitude}&longitude={longitude}\
                 &current=temperature_2m,weather_code,is_day\
                 &hourly=temperature_2m,weather_code,is_day&forecast_hours=12\
                 &daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5\
                 &timezone=auto&temperature_unit={unit}"
            ))
            .every::<Answer>(15)
            .try_map(|answer| Ok(Weather::Forecast(answer.forecast()?)));
        }
        if self.name.is_empty() {
            return clock::minutes().map(|_| Weather::NoPlace);
        }
        http::get(format!(
            "https://geocoding-api.open-meteo.com/v1/search?count=5&name={}",
            encoded(&self.name)
        ))
        .every::<Found>(24 * 60)
        .map(|found| Weather::Found(found.results))
    }

    fn view(&self, weather: &Weather, size: Size) -> View<Msg> {
        match weather {
            Weather::Forecast(forecast) => self.now(forecast, size),
            Weather::NoPlace => col![
                row![text("Weather").label(), spacer(), icon(Icon::CLOUD_SUN)],
                spacer(),
                text("Which city?").quiet(),
                field("City", Msg::Search),
            ]
            .into(),
            Weather::Found(cities) if cities.is_empty() => col![
                text(format!("No place called {}", self.name)).label(),
                spacer(),
                field("Another city", Msg::Search),
            ]
            .into(),
            Weather::Found(cities) => {
                let lines = cities.iter().map(|city| {
                    let line = item(&city.name).press(Msg::Choose(city.place()));
                    match (size.is_small(), &city.admin1, &city.country) {
                        (false, Some(region), Some(country)) => {
                            line.value(format!("{region}, {country}"))
                        }
                        (_, _, Some(country)) => line.value(country),
                        _ => line,
                    }
                });
                list(lines, "").into()
            }
        }
    }

    fn act(&mut self, message: Msg, _: &Weather, cx: &mut Cx<Msg>) {
        let (Msg::Search(place) | Msg::Choose(place)) = message;
        cx.set("place", place);
    }
}

impl Kind {
    fn icon(self, night: bool) -> Icon {
        match self {
            Self::Clear if night => Icon::MOON,
            Self::Clear => Icon::SUN,
            Self::Partly if night => Icon::CLOUD_MOON,
            Self::Partly => Icon::CLOUD_SUN,
            Self::Cloudy => Icon::CLOUD,
            Self::Fog => Icon::CLOUD_FOG,
            Self::Rain => Icon::CLOUD_RAIN,
            Self::Snow => Icon::CLOUD_SNOW,
            Self::Storm => Icon::CLOUD_LIGHTNING,
        }
    }
}

trilith::widget!(Place);
