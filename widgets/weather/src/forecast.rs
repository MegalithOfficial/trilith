use trilith::prelude::*;

#[derive(Default, Deserialize)]
pub struct Found {
    /// Absent when there is no such place.
    #[serde(default)]
    pub results: Vec<City>,
}

#[derive(Serialize, Deserialize)]
pub struct City {
    pub name: String,
    latitude: f64,
    longitude: f64,
    pub country: Option<String>,
    pub admin1: Option<String>,
}

impl City {
    /// What the setting is once it is chosen.
    pub fn place(&self) -> String {
        format!("{} @ {}, {}", self.name, self.latitude, self.longitude)
    }
}

#[derive(Deserialize)]
pub struct Answer {
    current: Current,
    hourly: Hourly,
    daily: Daily,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f32,
    weather_code: u8,
    is_day: u8,
}

#[derive(Deserialize)]
struct Hourly {
    time: Vec<String>,
    temperature_2m: Vec<f32>,
    weather_code: Vec<u8>,
    is_day: Vec<u8>,
}

#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<u8>,
    temperature_2m_max: Vec<f32>,
    temperature_2m_min: Vec<f32>,
}

#[derive(Serialize)]
pub struct Forecast {
    pub temperature: f32,
    pub high: f32,
    pub low: f32,
    pub kind: Kind,
    pub night: bool,
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
}

#[derive(Serialize)]
pub struct Hour {
    pub hour: u8,
    pub temperature: f32,
    pub kind: Kind,
    pub night: bool,
}

#[derive(Serialize)]
pub struct Day {
    pub name: &'static str,
    pub kind: Kind,
    pub high: f32,
    pub low: f32,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
pub enum Kind {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

impl Kind {
    /// From the codes of the World Meteorological Organization.
    fn of(code: u8) -> Self {
        match code {
            0 => Self::Clear,
            1 | 2 => Self::Partly,
            45 | 48 => Self::Fog,
            51..=67 | 80..=82 => Self::Rain,
            71..=77 | 85 | 86 => Self::Snow,
            95.. => Self::Storm,
            _ => Self::Cloudy,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Partly => "Partly cloudy",
            Self::Cloudy => "Cloudy",
            Self::Fog => "Fog",
            Self::Rain => "Rain",
            Self::Snow => "Snow",
            Self::Storm => "Thunderstorm",
        }
    }
}

/// The weekday of `2026-12-29`, by Sakamoto's method.
fn weekday(date: &str) -> Option<&'static str> {
    let mut parts = date.split('-').map(|part| part.parse::<usize>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let year = if month < 3 { year - 1 } else { year };
    let shift = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4].get(month.checked_sub(1)?)?;
    let names = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    Some(names[(year + year / 4 - year / 100 + year / 400 + shift + day) % 7])
}

impl Answer {
    pub fn forecast(self) -> Result<Forecast> {
        let Self {
            current,
            hourly,
            daily,
        } = self;
        let skies = hourly.weather_code.into_iter().zip(hourly.is_day);
        let hours = hourly.time.iter().zip(hourly.temperature_2m).zip(skies);
        let days: Vec<Day> = daily
            .time
            .iter()
            .zip(daily.weather_code)
            .zip(
                daily
                    .temperature_2m_max
                    .into_iter()
                    .zip(daily.temperature_2m_min),
            )
            .filter_map(|((date, code), (high, low))| {
                Some(Day {
                    name: weekday(date)?,
                    kind: Kind::of(code),
                    high,
                    low,
                })
            })
            .collect();
        let today = days.first().context("the forecast has no days")?;
        Ok(Forecast {
            temperature: current.temperature_2m,
            high: today.high,
            low: today.low,
            kind: Kind::of(current.weather_code),
            night: current.is_day == 0,
            hours: hours
                .filter_map(|((time, temperature), (code, day))| {
                    Some(Hour {
                        hour: time.get(11..13)?.parse().ok()?,
                        temperature,
                        kind: Kind::of(code),
                        night: day == 0,
                    })
                })
                .collect(),
            days: days.into_iter().skip(1).collect(),
        })
    }
}
