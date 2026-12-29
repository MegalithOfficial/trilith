mod github;

use github::{Answer, Checks, Pull, QUERY, Query, Why};
use trilith::prelude::*;

#[derive(Clone, Deserialize)]
enum Msg {
    Show(Tab),
    Open(String),
    OpenAll,
    Search(String),
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
enum Tab {
    All,
    Asked,
    Updated,
}

impl Tab {
    fn has(self, pull: &Pull) -> bool {
        match self {
            Self::All => true,
            Self::Asked => pull.why != Why::Updated,
            Self::Updated => pull.why == Why::Updated,
        }
    }
}

struct Reviews {
    tab: Tab,
    search: String,
}

impl Reviews {
    fn finds(&self, pull: &Pull) -> bool {
        let about = format!("{} {} #{}", pull.title, pull.repository, pull.number).to_lowercase();
        let wanted = self.search.to_lowercase();
        wanted.split_whitespace().all(|word| about.contains(word))
    }
}

#[derive(Serialize)]
struct Facts<'a> {
    now: i64,
    asked: usize,
    updated: usize,
    search: String,
    pulls: Vec<&'a Pull>,
}

fn thousands(number: u64) -> String {
    if number < 1000 {
        number.to_string()
    } else {
        format!("{},{:03}", thousands(number / 1000), number % 1000)
    }
}

fn line(pull: &Pull, wide: bool) -> Item<Msg> {
    let state = match pull.why {
        _ if pull.draft => "Draft".to_owned(),
        Why::Asked => "Review".to_owned(),
        Why::AskedAgain => "Again".to_owned(),
        Why::Updated if pull.new_commits > 0 => format!("{} new", pull.new_commits),
        Why::Updated => "Updated".to_owned(),
    };
    let line = item(&pull.title)
        .mark(match pull.checks {
            Checks::None => Mark::None,
            Checks::Running => Mark::Busy,
            Checks::Passed => Mark::Good,
            Checks::Failed => Mark::Bad,
        })
        .dim_if(pull.draft)
        .press(Msg::Open(pull.url.clone()));
    if !wide {
        return line.value(format!("#{}", pull.number));
    }
    let (more, less) = (thousands(pull.additions), thousands(pull.deletions));
    line.fact(format!("{} #{}", pull.repository, pull.number))
        .fact(format!("+{more} −{less}"))
        .value(state)
}

impl Widget for Reviews {
    type Data = (Vec<Pull>, Moment);
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self {
            tab: Tab::All,
            search: String::new(),
        }
    }

    fn data(&self) -> Source<Self::Data> {
        http::post("https://api.github.com/graphql", &Query { query: QUERY })
            .secret("github")
            .every::<Answer>(5)
            .try_map(github::pulls)
            .and(clock::minutes())
    }

    fn view(&self, (pulls, _): &Self::Data, size: Size) -> View<Msg> {
        let count = |tab: Tab| pulls.iter().filter(|pull| tab.has(pull)).count();
        if size.is_small() {
            let note = format!("{} updated", count(Tab::Updated));
            return figure("Reviews", pulls.len(), "", note).press(Msg::OpenAll);
        }
        let wide = size.is_wide();
        let short = size.rows < 4;
        let shown = pulls
            .iter()
            .filter(|pull| (!wide || self.tab.has(pull)) && (short || self.finds(pull)));
        let nothing = if short || self.search.is_empty() {
            "Nothing to review"
        } else {
            "Nothing found"
        };
        let lines = list(shown.map(|pull| line(pull, wide)), nothing);
        let search = if self.search.is_empty() {
            field("Search", Msg::Search).grow()
        } else {
            row![
                text(&self.search).grow(),
                button(Icon::X, "", Msg::Search(String::new())),
            ]
            .align(Align::Center)
            .grow()
        };
        let corner = if wide {
            let named = [
                ("All", Tab::All),
                ("Review", Tab::Asked),
                ("Updated", Tab::Updated),
            ];
            tabs(named.map(|(name, tab)| {
                trilith::tab(name, self.tab == tab, Msg::Show(tab)).count(count(tab))
            }))
        } else {
            text(pulls.len()).quiet().into_part()
        };
        let title = text("Reviews").label();
        if wide {
            return col![
                row![title, search, corner].align(Align::Center),
                lines.grow(),
            ]
            .into();
        }
        let top = row![title, spacer(), corner].align(Align::Center);
        if short {
            col![top, lines.grow()].into()
        } else {
            col![top, row![search], lines.grow()].into()
        }
    }

    fn act(&mut self, message: Msg, _: &Self::Data, cx: &mut Cx<Msg>) {
        match message {
            Msg::Show(tab) => self.tab = tab,
            Msg::Open(url) => cx.open(&url),
            Msg::OpenAll => cx.open("https://github.com/pulls/review-requested"),
            Msg::Search(text) => self.search = text,
        }
    }

    fn facts(&self, (pulls, now): &Self::Data) -> impl Serialize {
        let pulls: Vec<_> = pulls.iter().filter(|pull| self.finds(pull)).collect();
        let updated = pulls.iter().filter(|pull| Tab::Updated.has(pull)).count();
        Facts {
            now: now.unix,
            asked: pulls.len() - updated,
            updated,
            search: self.search.clone(),
            pulls,
        }
    }
}

trilith::widget!(Reviews);
