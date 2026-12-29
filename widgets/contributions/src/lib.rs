use trilith::prelude::*;

const QUERY: &str = "{ viewer { url contributionsCollection { contributionCalendar {
    totalContributions
    weeks { contributionDays { contributionCount contributionLevel } }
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
}

#[derive(Clone, Deserialize)]
enum Msg {
    Open,
}

struct Contributions;

fn year(answer: Answer) -> Result<Year> {
    let viewer = answer.data.context("GitHub sent no data")?.viewer;
    let calendar = viewer.contributions_collection.contribution_calendar;
    let days = calendar
        .weeks
        .iter()
        .flat_map(|week| &week.contribution_days);
    let counts: Vec<u32> = days.map(|day| day.contribution_count).collect();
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
    })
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
        let streak = match year.streak {
            1 => "1 day in a row".to_owned(),
            days => format!("{days} days in a row"),
        };
        if size.is_small() {
            return figure("Today", year.today, "", streak).press(Msg::Open);
        }
        let fits = if size.is_wide() { 38 } else { 24 };
        let first = year.weeks.len().saturating_sub(fits);
        let weeks = year.weeks[first..].to_vec();
        View::from(col![
            row![
                text("Contributions").label(),
                spacer(),
                text(format!("{} today", year.today)).quiet(),
            ],
            heat(weeks),
        ])
        .press(Msg::Open)
    }

    fn act(&mut self, _: Msg, year: &Year, cx: &mut Cx<Msg>) {
        cx.open(&year.url);
    }
}

trilith::widget!(Contributions);
