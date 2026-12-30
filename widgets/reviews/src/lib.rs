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
    Close,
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

/// Splits `fix(world): stop chunks` into what it is about and what it does.
fn split(title: &str) -> (Option<&str>, String) {
    let read = || {
        let (kind, rest) = title.split_once(": ")?;
        let kind = kind.trim_end_matches('!');
        let (kind, scope) = match kind.strip_suffix(')') {
            Some(kind) => kind
                .split_once('(')
                .map(|(kind, scope)| (kind, Some(scope)))?,
            None => (kind, None),
        };
        let is_kind = !kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_lowercase());
        let first = rest.chars().next().filter(|_| is_kind)?;
        let rest = first.to_uppercase().chain(rest.chars().skip(1)).collect();
        Some((scope, rest))
    };
    read().unwrap_or((None, title.to_owned()))
}

fn line(pull: &Pull, size: Size, one_repository: bool, now: i64) -> Item<Msg> {
    let (scope, title) = split(&pull.title);
    let line = item(title)
        .mark(match pull.checks {
            Checks::None => Mark::None,
            Checks::Running => Mark::Busy,
            Checks::Passed => Mark::Good,
            Checks::Failed => Mark::Bad,
        })
        .dim_if(pull.draft)
        .value(ago(now - pull.updated))
        .press(Msg::Open(pull.url.clone()));
    let about = match scope {
        _ if !one_repository => format!("{} #{}", pull.repository, pull.number),
        Some(scope) => format!("{scope} #{}", pull.number),
        None => format!("#{}", pull.number),
    };
    if !size.is_wide() {
        return if size.is_tall() {
            line.note(about)
        } else {
            line
        };
    }
    let line = match pull.why {
        _ if pull.draft => line.fact("Draft"),
        Why::Asked => line.fact(""),
        Why::AskedAgain => line.news("Again"),
        Why::Updated if pull.new_commits > 0 => line.news(format!("{} new", pull.new_commits)),
        Why::Updated => line.news("Updated"),
    };
    if size.columns < 8 {
        return line.fact(format!("#{}", pull.number));
    }
    let (more, less) = (thousands(pull.additions), thousands(pull.deletions));
    line.fact(format!("+{more} −{less}")).fact(about)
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
            let (asked, updated, drafts) =
                (count(Tab::Asked), count(Tab::Updated), count(Tab::Draft));
            let parts = [
                (asked, Tone::Active),
                (updated, Tone::Plain),
                (drafts, Tone::Plain),
            ];
            let whole = pulls.len().max(1) as f32;
            let parts = parts.into_iter().filter(|(count, _)| *count > 0);
            return View::from(col![
                row![
                    text("To review").label(),
                    spacer(),
                    icon(Icon::GIT_PULL_REQUEST).label()
                ],
                spacer(),
                col![
                    text(asked).hero(),
                    text(format!("{updated} updated, {drafts} drafts")).quiet(),
                ]
                .tight(),
                shares(parts.map(|(count, tone)| (count as f32 / whole, tone))),
            ])
            .press(Msg::OpenAll);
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
            shown.map(|pull| line(pull, size, one_repository, now.unix)),
            if searching {
                "Nothing found"
            } else {
                "Nothing to review"
            },
        )
        .grow();
        if searching {
            let wanted = live_field("Title, area or number", Msg::Search).grow();
            let close = button(Icon::X, "Stop searching", Msg::Close);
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
            Msg::Search(text) => self.search = text,
            Msg::Close => {
                self.searching = false;
                self.search.clear();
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

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn conventional_titles_are_split() {
        assert_eq!(
            split("fix(world): stop chunks"),
            (Some("world"), "Stop chunks".into())
        );
        assert_eq!(split("feat!: add bees"), (None, "Add bees".into()));
        assert_eq!(split("Note: a title"), (None, "Note: a title".into()));
        assert_eq!(split("Bump serde"), (None, "Bump serde".into()));
    }
}
