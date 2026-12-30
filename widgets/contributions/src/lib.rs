use trilith::prelude::*;

const QUERY: &str = "{ viewer { url contributionsCollection { contributionCalendar {
    totalContributions
    weeks { contributionDays { date contributionCount contributionLevel } }
} } } }";

#[derive(Serialize)]
struct Query {
    query: &'static str,
}

#[derive(Deserialize)]
struct Answer {
    data: Option<Viewers>,
}

#[derive(Deserialize)]
struct Viewers {
    viewer: Viewer,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Viewer {
    url: String,
    contributions_collection: Collection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    contribution_calendar: Calendar,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Calendar {
    total_contributions: u32,
    weeks: Vec<Week>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Week {
    contribution_days: Vec<Day>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Day {
    date: String,
    contribution_count: u32,
    contribution_level: Strength,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Strength {
    None,
    FirstQuartile,
    SecondQuartile,
    ThirdQuartile,
    FourthQuartile,
}

#[derive(Serialize)]
struct Year {
    url: String,
    today: u32,
    total: u32,
    /// Days in a row up to now.
    streak: usize,
    /// Each day from 0 to 4, the oldest week first.
    weeks: Vec<Vec<u8>>,
    /// The date of each day and how much was done on it.
    days: Vec<(String, u32)>,
}

#[derive(Clone, Deserialize)]
enum Msg {
    Open,
}

struct Contributions;

fn year(answer: Answer) -> Result<Year> {
    let viewer = answer.data.context("GitHub sent no data")?.viewer;
    let calendar = viewer.contributions_collection.contribution_calendar;
    let days = calendar.weeks.iter();
    let days: Vec<_> = days
        .flat_map(|week| &week.contribution_days)
        .map(|day| (day.date.clone(), day.contribution_count))
        .collect();
    let counts: Vec<u32> = days.iter().map(|(_, count)| *count).collect();
    let today = counts.last().copied().unwrap_or(0);
    // The day isn't over, so nothing yet today doesn't end it.
    let streak = counts.iter().rev().skip(usize::from(today == 0));
    Ok(Year {
        url: viewer.url,
        today,
        total: calendar.total_contributions,
        streak: streak.take_while(|count| **count > 0).count(),
        weeks: calendar
            .weeks
            .iter()
            .map(|week| {
                let days = week.contribution_days.iter();
                days.map(|day| day.contribution_level as u8).collect()
            })
            .collect(),
        days,
    })
}

/// Such as `Dec 30: 12`, from `2026-12-30`.
fn told(date: &str, count: u32) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = date.split('-').skip(1).map(str::parse::<usize>);
    let month = parts.next().and_then(Result::ok);
    let name = month.and_then(|month| MONTHS.get(month.checked_sub(1)?));
    match (name, parts.next()) {
        (Some(name), Some(Ok(day))) => format!("{name} {day}: {count}"),
        _ => format!("{date}: {count}"),
    }
}

fn thousands(number: u32) -> String {
    match number / 1000 {
        0 => number.to_string(),
        more => format!("{more},{:03}", number % 1000),
    }
}

impl Widget for Contributions {
    type Data = Year;
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self
    }

    fn data(&self) -> Source<Year> {
        http::post("https://api.github.com/graphql", &Query { query: QUERY })
            .secret("github")
            .every(15)
            .try_map(year)
    }

    fn view(&self, year: &Year, size: Size) -> View<Msg> {
        let row_of = if year.streak == 1 { "day" } else { "days" };
        if size.is_small() {
            let week = &year.days[year.days.len().saturating_sub(7)..];
            let last = week.len().saturating_sub(1);
            return View::from(col![
                row![
                    text("Today").label(),
                    spacer(),
                    icon(Icon::GIT_COMMIT).label()
                ],
                text(year.today).hero(),
                text(format!("{} {row_of} in a row", year.streak)).quiet(),
                bar_chart(week.iter().map(|(_, count)| *count as f32))
                    .mark(last)
                    .grow(),
            ])
            .press(Msg::Open);
        }
        let fits = if size.is_wide() { 27 } else { 24 };
        let weeks = &year.weeks[year.weeks.len().saturating_sub(fits)..];
        let shown: usize = weeks.iter().map(Vec::len).sum();
        let notes = year.days[year.days.len().saturating_sub(shown)..].iter();
        let graph = col![
            row![
                text("Contributions").label(),
                spacer(),
                text(format!("{} today", year.today)).quiet(),
            ],
            spacer(),
            heat(weeks.to_vec()).notes(notes.map(|(date, count)| told(date, *count))),
        ];
        if !size.is_wide() {
            return View::from(graph).press(Msg::Open);
        }
        View::from(
            row![
                graph.grow(),
                col![
                    text(thousands(year.total)).label(),
                    text("this year").quiet(),
                    spacer(),
                    text(year.streak).hero(),
                    text(format!("{row_of} in a row")).quiet(),
                ]
                .tight(),
            ]
            .loose(),
        )
        .press(Msg::Open)
    }

    fn act(&mut self, _: Msg, year: &Year, cx: &mut Cx<Msg>) {
        cx.open(&year.url);
    }
}

trilith::widget!(Contributions);
