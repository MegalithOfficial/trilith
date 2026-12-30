mod github;

use github::{Answer, Checks, Pull, QUERY, Query, Why};
use trilith::prelude::*;

#[derive(Clone, Deserialize)]
enum Msg {
    Show(Tab),
    Open(String),
    OpenAll,
    Find,
    Search(String),
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
enum Tab {
    All,
    Asked,
    Updated,
    Draft,
}

impl Tab {
    fn has(self, pull: &Pull) -> bool {
        match self {
            Self::All => true,
            Self::Asked => !pull.draft && pull.why != Why::Updated,
            Self::Updated => !pull.draft && pull.why == Why::Updated,
            Self::Draft => pull.draft,
        }
    }
}

struct Reviews {
    tab: Tab,
    searching: bool,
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

/// Such as `5m` or `3d`.
fn ago(seconds: i64) -> String {
    match seconds / 60 {
        ..1 => "now".into(),
        minutes @ ..60 => format!("{minutes}m"),
        minutes @ ..1440 => format!("{}h", minutes / 60),
        minutes @ ..20160 => format!("{}d", minutes / 1440),
        minutes => format!("{}w", minutes / 10080),
    }
}

fn line(pull: &Pull, size: Size, tab: Tab, one_repository: bool, now: i64) -> Item<Msg> {
    let line = item(&pull.title)
        .mark(match pull.checks {
            Checks::None => Mark::None,
            Checks::Running => Mark::Busy,
            Checks::Passed => Mark::Good,
            Checks::Failed => Mark::Bad,
        })
        .dim_if(pull.draft)
        .press(Msg::Open(pull.url.clone()));
    if !size.is_wide() {
        return line.value(format!("#{}", pull.number));
    }
    let note = match pull.why {
        _ if pull.draft && tab == Tab::Draft => String::new(),
        _ if pull.draft => "Draft".to_owned(),
        Why::Asked => String::new(),
        Why::AskedAgain => "Again".to_owned(),
        Why::Updated if pull.new_commits == 1 => "1 commit".to_owned(),
        Why::Updated if pull.new_commits > 1 => format!("{} commits", pull.new_commits),
        Why::Updated => "Updated".to_owned(),
    };
    let mut line = line.fact(note);
    if size.columns >= 8 {
        let (more, less) = (thousands(pull.additions), thousands(pull.deletions));
        line = line.fact(format!("+{more} −{less}"));
    }
    line.fact(if one_repository {
        format!("#{}", pull.number)
    } else {
        format!("{} #{}", pull.repository, pull.number)
    })
    .value(ago(now - pull.updated))
}

impl Widget for Reviews {
    type Data = (Vec<Pull>, Moment);
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self {
            tab: Tab::All,
            searching: false,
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

    fn view(&self, (pulls, now): &Self::Data, size: Size) -> View<Msg> {
        let count = |tab: Tab| pulls.iter().filter(|pull| tab.has(pull)).count();
        if size.is_small() {
            let note = format!("{} updated", count(Tab::Updated));
            return figure("Reviews", pulls.len(), "", note).press(Msg::OpenAll);
        }
        let searching = self.searching && size.is_tall();
        let tab = if searching { Tab::All } else { self.tab };
        let shown = pulls.iter().filter(|pull| {
            if searching {
                self.finds(pull)
            } else {
                !size.is_wide() || tab.has(pull)
            }
        });
        let one_repository = pulls
            .windows(2)
            .all(|pair| pair[0].repository == pair[1].repository);
        let lines = list(
            shown.map(|pull| line(pull, size, tab, one_repository, now.unix)),
            if searching {
                "Nothing found"
            } else {
                "Nothing to review"
            },
        )
        .grow();
        if searching {
            let wanted = if self.search.is_empty() {
                field("Title, repository or number", Msg::Search).grow()
            } else {
                text(&self.search).label().grow()
            };
            let close = button(Icon::X, "Stop searching", Msg::Search(String::new()));
            return col![row![wanted, close].align(Align::Center), lines].into();
        }

        let title = text("Reviews").label().into_part();
        let find = button(Icon::MAGNIFYING_GLASS, "Search", Msg::Find);
        let top = if size.is_wide() {
            let named = [
                ("All", Tab::All),
                ("Review", Tab::Asked),
                ("Updated", Tab::Updated),
                ("Draft", Tab::Draft),
            ];
            let tabs = tabs(named.map(|(name, tab)| {
                trilith::tab(name, self.tab == tab, Msg::Show(tab)).count(count(tab))
            }));
            row![title, find, spacer(), tabs]
        } else if size.is_tall() {
            row![title, find, spacer(), text(pulls.len()).quiet()]
        } else {
            row![title, spacer(), text(pulls.len()).quiet()]
        };
        col![top.align(Align::Center), lines].into()
    }

    fn act(&mut self, message: Msg, _: &Self::Data, cx: &mut Cx<Msg>) {
        match message {
            Msg::Show(tab) => self.tab = tab,
            Msg::Open(url) => cx.open(&url),
            Msg::OpenAll => cx.open("https://github.com/pulls/review-requested"),
            Msg::Find => self.searching = true,
            Msg::Search(text) => {
                self.searching = !text.is_empty();
                self.search = text;
            }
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
