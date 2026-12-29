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
        let now = degrees(forecast.temperature);
        let range = format!("{} to {}", degrees(forecast.low), degrees(forecast.high));
        let kind = forecast.kind;
        if size.is_small() {
            return figure(&self.name, now, "", kind.name());
        }
        let hours: Vec<_> = forecast.hours.iter().take(9).collect();
        let warmth = |hour: &&forecast::Hour| hour.temperature;
        let coldest = hours.iter().map(warmth).fold(f32::MAX, f32::min);
        let warmest = hours.iter().map(warmth).fold(f32::MIN, f32::max);
        // The lowest bar still has to be seen, and calm days shouldn't look wild.
        let span = (warmest - coldest).max(4.);
        let bars = hours
            .iter()
            .map(|hour| 0.35 + 0.65 * (hour.temperature - coldest) / span);
        let labels = hours
            .iter()
            .step_by(2)
            .enumerate()
            .map(|(index, hour)| match index {
                0 => "Now".to_owned(),
                _ => hour.hour.to_string(),
            });
        let chart = bar_chart(bars).labels(labels).mark(0);
        let about = |part: Part<Msg>| {
            col![
                text(&self.name).label(),
                spacer(),
                part,
                text(kind.name()).quiet(),
                text(range.clone()).quiet(),
            ]
            .tight()
        };
        if !size.is_tall() {
            return row![about(text(now).hero().into_part()).grow(), chart.grow()].into();
        }
        let days = forecast.days.iter().map(|day| {
            let kind = day.kind.name().to_lowercase();
            item(format!("{}, {kind}", day.name)).value(format!(
                "{} / {}",
                degrees(day.high),
                degrees(day.low)
            ))
        });
        col![
            row![
                col![text(&self.name).label(), text(kind.name()).quiet()].tight(),
                spacer(),
                icon(kind.icon(forecast.night)).title(),
                text(now).title(),
            ],
            chart.grow(),
            list(days, ""),
        ]
        .into()
    }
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
                 &hourly=temperature_2m,weather_code&forecast_hours=12\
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
                text("Weather").label(),
                text("Which city?").quiet(),
                spacer(),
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
