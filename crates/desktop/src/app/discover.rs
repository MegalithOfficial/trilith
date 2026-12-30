use super::*;
use crate::packages::{
    bundle::{About, Bundle},
    store::{self, Listing},
};
use gpui::{AnyElement, Div, FontWeight, rgba, white};
use installed::{COVER, Card, cards, grid, notice, spinner};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

/// GitHub allows 10 searches a minute without an account.
const FRESH: Duration = Duration::from_secs(600);
const PLACEHOLDERS: usize = 6;
/// Brings the buttons of a dialog so close to its corner that both are round
/// around the same point.
const DIALOG_PULL: f32 = 20. - round::inside(round::WINDOW, round::CONTROL);

#[derive(Default)]
pub(super) enum Search {
    #[default]
    Not,
    Running,
    Done(Vec<Listing>, Instant),
    Failed(SharedString),
}

pub(super) type Question = (String, Div, Vec<gpui::Stateful<Div>>);

enum Step {
    Fetching,
    Asking(Arc<Bundle>),
    Installing,
    Failed(SharedString),
}

pub(super) struct Discover {
    pub search: Search,
    kind: Kind,
    pictures: HashMap<String, Option<Arc<RenderImage>>>,
    fetching: HashSet<String>,
    step: Option<(Listing, Step)>,
}

impl Default for Discover {
    fn default() -> Self {
        Self {
            search: Search::Not,
            kind: Kind::Widget,
            pictures: HashMap::new(),
            fetching: HashSet::new(),
            step: None,
        }
    }
}

impl Discover {
    pub fn found(&self) -> &[Listing] {
        match &self.search {
            Search::Done(listings, _) => listings,
            _ => &[],
        }
    }

    pub fn find(&self, kind: Kind, id: &str) -> Option<&Listing> {
        let mut found = self.found().iter();
        found.find(|listing| (listing.entry.kind, &*listing.entry.id) == (kind, id))
    }
}

pub(super) fn key(listing: &Listing) -> String {
    let entry = &listing.entry;
    format!("{} {:?} {}", listing.repository, entry.kind, entry.file)
}

#[derive(PartialEq)]
pub(super) enum Presence {
    No,
    Yes,
    Older,
    Taken,
    Needs(String),
}

pub(super) fn presence(listing: &Listing) -> Presence {
    let entry = &listing.entry;
    if let Some(widget) = &entry.widget
        && packages::widget(widget).is_none()
    {
        return Presence::Needs(widget.clone());
    }
    let place = bundle::find(entry.kind, &entry.id, entry.widget.as_deref());
    if !place.exists() {
        return Presence::No;
    }
    match bundle::origin(&place) {
        Some(origin) if origin == listing.origin() => Presence::Yes,
        Some(origin) if origin.repository == listing.repository => Presence::Older,
        _ => Presence::Taken,
    }
}

impl Shell {
    pub(super) fn search(&mut self, again: bool, cx: &mut Context<Self>) {
        let is_fresh = match &self.discover.search {
            Search::Running => return,
            Search::Done(_, when) => when.elapsed() < FRESH,
            Search::Not | Search::Failed(_) => false,
        };
        if is_fresh && !again {
            return;
        }
        self.discover.search = Search::Running;
        cx.notify();
        Self::in_background(cx, store::search, |shell, found, _| {
            shell.discover.search = match found {
                Ok(listings) => Search::Done(listings, Instant::now()),
                Err(error) => Search::Failed(reason(&error)),
            };
        })
        .detach();
    }

    fn poster_picture(
        &mut self,
        listing: &Listing,
        cx: &mut Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        let key = key(listing);
        if let Some(picture) = self.discover.pictures.get(&key) {
            return picture.clone();
        }
        if listing.entry.picture.is_some()
            && self.discover.fetching.len() < 6
            && self.discover.fetching.insert(key.clone())
        {
            let listing = listing.clone();
            let fetch = move || listing.picture().and_then(|bytes| decode(&bytes));
            Self::in_background(cx, fetch, |shell, picture, _| {
                let picture = picture.inspect_err(|error| eprintln!("trilith: {key}: {error:#}"));
                shell.discover.fetching.remove(&key);
                let picture = picture.ok().map(Arc::new);
                shell.discover.pictures.insert(key, picture);
            })
            .detach();
        }
        None
    }

    fn fetch(&mut self, listing: Listing, cx: &mut Context<Self>) {
        if matches!(
            self.discover.step,
            Some((_, Step::Fetching | Step::Installing))
        ) {
            return;
        }
        self.discover.step = Some((listing.clone(), Step::Fetching));
        cx.notify();
        let from = listing.clone();
        let fetch = move || from.download();
        Self::in_background(cx, fetch, |shell, bundle, cx| match bundle {
            Ok(bundle) if needs_consent(&bundle) => {
                shell.discover.step = Some((listing, Step::Asking(bundle.into())));
            }
            Ok(bundle) => shell.install(listing, bundle.into(), cx),
            Err(error) => shell.failed(listing, &error, cx),
        })
        .detach();
    }

    fn failed(&mut self, listing: Listing, error: &anyhow::Error, cx: &mut Context<Self>) {
        self.discover.step = Some((listing, Step::Failed(reason(error))));
        cx.notify();
    }

    /// Installs the bundle whose permissions were shown. Downloading it again
    /// could give another one.
    fn install(&mut self, listing: Listing, bundle: Arc<Bundle>, cx: &mut Context<Self>) {
        self.discover.step = Some((listing.clone(), Step::Installing));
        cx.notify();
        let runtime = cx.global::<Desk>().runtime.clone();
        let origin = listing.origin();
        let install = move || bundle.install(&origin, Some(&runtime)).map(|()| bundle);
        Self::in_background(cx, install, |shell, done, cx| match done {
            Ok(bundle) => {
                shell.discover.step = None;
                shell.is_installed(&bundle, cx);
            }
            Err(error) => shell.failed(listing, &error, cx),
        })
        .detach();
    }

    pub(super) fn remove_look(&mut self, listing: &Listing, cx: &mut Context<Self>) {
        let entry = &listing.entry;
        self.discover.step = None;
        if let Err(error) = packages::remove(entry.kind, &entry.id, entry.widget.as_deref()) {
            return self.failed(listing.clone(), &error, cx);
        }
        desk::reload(entry.kind, &entry.id, entry.widget.as_deref(), cx);
        self.reload(cx);
    }

    fn is_installed(&mut self, bundle: &Bundle, cx: &mut Context<Self>) {
        desk::reload(bundle.kind(), bundle.id(), bundle.widget(), cx);
        self.previews = Previews::default();
        self.remotes.remove(bundle.id());
        self.reload(cx);
        self.say(format!("{} is installed", bundle.name()), cx);
    }

    /// Returns whether there was one to close.
    pub(super) fn close_question(&mut self) -> bool {
        if self.unwanted.take().is_some() {
            return true;
        }
        let asks = matches!(
            self.discover.step,
            Some((_, Step::Asking(_) | Step::Failed(_)))
        );
        if asks {
            self.discover.step = None;
        }
        asks
    }

    pub(super) fn storefront(
        &mut self,
        (wide, _): (f32, f32),
        cx: &mut Context<Self>,
    ) -> nav::View {
        let colors = self.colors;
        let again = |shell: &Self, text: &'static str, cx: &mut Context<Self>| {
            div().mt(px(8.)).child(
                shell
                    .button("again", text)
                    .on_click(cx.listener(|shell, _, _, cx| shell.search(true, cx))),
            )
        };
        let content = match &self.discover.search {
            Search::Not | Search::Running => placeholders(wide, colors).into_any_element(),
            Search::Failed(reason) => notice("The widgets didn't load", reason.clone(), colors)
                .child(again(self, "Try again", cx))
                .into_any_element(),
            Search::Done(listings, _) if listings.is_empty() => {
                let text = format!(
                    "To be the first, run “trilith pack” on yours, add the files to a release on \
                     GitHub and give the repository the topic {}.",
                    store::TOPIC
                );
                notice("Nobody has published a widget yet", text, colors)
                    .child(again(self, "Look again", cx))
                    .into_any_element()
            }
            Search::Done(listings, _) => {
                let listings = listings.clone();
                self.shelves(listings, wide, cx)
            }
        };
        let kinds = [
            ("Widgets".into(), Kind::Widget),
            ("Designs".into(), Kind::Design),
            ("Styles".into(), Kind::Style),
        ];
        let kind = self.discover.kind;
        let kinds = self.segments("kinds", &kinds, &kind, 84., cx, |shell, kind, _| {
            shell.discover.kind = kind;
            shell.scroll.set_offset(Default::default());
        });
        let refresh = map::small_icon("arrows-clockwise", colors)
            .size(px(34.))
            .on_click(cx.listener(|shell, _, _, cx| shell.search(true, cx)));
        nav::View {
            title: nav::title("Discover").into_any_element(),
            tools: vec![
                kinds.into_any_element(),
                self.search_box(&self.filter),
                refresh.into_any_element(),
            ],
            body: content,
        }
    }

    fn shelves(&mut self, listings: Vec<Listing>, wide: f32, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let kind = self.discover.kind;
        let shown = listings.iter().filter(|listing| {
            let entry = &listing.entry;
            let texts = [&*entry.name, &entry.about, &listing.repository];
            entry.kind == kind && self.matches(&texts, cx)
        });
        let shown: Vec<_> = shown.collect();
        if shown.is_empty() {
            let searching = !self.filter.read(cx).text().is_empty();
            return match searching {
                true => notice("Nothing found", "Try another word.", colors),
                false => notice(
                    "There are none of these yet",
                    "Nobody has published one.",
                    colors,
                ),
            }
            .into_any_element();
        }
        let cards = shown
            .into_iter()
            .map(|listing| self.listing_card(listing, wide, cx));
        let cards = cards.collect();
        div()
            .id("shelves")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pt(px(4.))
            .pb(px(28.))
            .child(grid(wide, cards))
            .into_any_element()
    }

    fn listing_card(&mut self, listing: &Listing, wide: f32, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let place = format!("listing {}", key(listing));
        let size = (cards(wide).1, COVER);
        let cover = match self.is_away(&place) {
            true => self.framed(&place, size, round::PANEL),
            false => self.poster(&place, listing, size, round::PANEL, cx),
        };
        let entry = &listing.entry;
        let about = match (&entry.widget, entry.about.is_empty()) {
            (Some(widget), _) => format!("For {}, by {}", self.name_of(widget), listing.owner()),
            (_, false) => entry.about.clone(),
            _ => format!("By {}", listing.owner()),
        };
        let get = self.get_button(listing, false, cx);
        let open = Info::listing(listing, Some(place.clone()));
        let card = Card {
            key: place,
            cover,
            name: entry.name.clone(),
            about,
            ink: colors.quiet,
            button: get,
            open,
        };
        self.card(card, cx)
    }

    /// The picture an author has published, or else the name.
    pub(super) fn poster(
        &mut self,
        place: &str,
        listing: &Listing,
        size: (f32, f32),
        radius: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let picture = self.poster_picture(listing, cx);
        let cover = self.framed(place, size, radius);
        match picture {
            Some(picture) => {
                let share = self.motion.appear(&format!("poster {}", key(listing)));
                cover.child(filling(picture, size, radius).absolute().opacity(share))
            }
            None => cover.child(
                div()
                    .relative()
                    .px(px(16.))
                    .truncate()
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(white())
                    .child(listing.entry.name.clone()),
            ),
        }
    }

    /// On its own page it is the main button.
    pub(super) fn get_button(
        &self,
        listing: &Listing,
        is_main: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.colors;
        let step = self.discover.step.as_ref();
        let step = step.filter(|(other, _)| other == listing);
        let busy = match step {
            Some((_, Step::Fetching)) => Some("Getting it"),
            Some((_, Step::Installing)) => Some("Installing"),
            _ => None,
        };
        let presence = presence(listing);
        let ready = busy.is_none() && matches!(presence, Presence::No | Presence::Older);
        let version = &listing.entry.version;
        let text: SharedString = match (busy, presence) {
            (Some(text), _) => text.into(),
            (_, Presence::No) => "Get".into(),
            (_, Presence::Older) if is_main && !version.is_empty() => {
                format!("Update to {version}").into()
            }
            (_, Presence::Older) => "Update".into(),
            (_, Presence::Yes) => "Installed".into(),
            (_, Presence::Taken) => "Name is taken".into(),
            (_, Presence::Needs(widget)) => format!("Needs {}", self.name_of(&widget)).into(),
        };
        let (back, ink) = match (ready, is_main) {
            (true, true) => (colors.main, colors.on_main),
            (true, false) => (colors.hover, colors.ink),
            _ => (gpui::transparent_black(), colors.quiet),
        };
        let listing = listing.clone();
        ui::button("get", text, back, ink)
            .gap(px(8.))
            .children(busy.map(|_| spinner("getting", colors)))
            .when(ready, |button| {
                button.on_click(cx.listener(move |shell, _, _, cx| {
                    shell.fetch(listing.clone(), cx);
                }))
            })
            .into_any_element()
    }

    pub(super) fn question(
        &mut self,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let colors = self.colors;
        let Some((title, content, buttons)) = self.asked(cx) else {
            self.motion.forget("question");
            return None;
        };
        let share = self.motion.appear("question");
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(rgba(0x00000080))
                .opacity(share)
                .child(
                    div()
                        .w(px(430.))
                        .p(px(20.))
                        .rounded(px(round::WINDOW))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.pop)
                        .shadow_xl()
                        .child(nav::title(title).mb(px(10.)))
                        .child(content)
                        .child(
                            div()
                                .mt(px(20.))
                                .mr(px(-DIALOG_PULL))
                                .mb(px(-DIALOG_PULL))
                                .flex()
                                .justify_end()
                                .gap(px(8.))
                                .children(buttons),
                        ),
                )
                .into_any_element(),
        )
    }

    fn asked(&self, cx: &mut Context<Self>) -> Option<Question> {
        let colors = self.colors;
        if let Some(unwanted) = &self.unwanted {
            return Some(self.are_you_sure(unwanted, cx));
        }
        let (listing, step) = self.discover.step.as_ref()?;
        Some(match step {
            Step::Fetching | Step::Installing => return None,
            Step::Failed(reason) => (
                format!("{} wasn't installed", listing.entry.name),
                div().child(reason.clone()),
                vec![self.close("OK", cx)],
            ),
            Step::Asking(bundle) => {
                let About::Widget(manifest) = &bundle.about else {
                    return None;
                };
                let accepted = (listing.clone(), bundle.clone());
                let verb = match presence(listing) {
                    Presence::Older => "Update",
                    _ => "Install",
                };
                let yes = self.main_button("install", verb).on_click(cx.listener(
                    move |shell, _, _, cx| {
                        let (listing, bundle) = accepted.clone();
                        shell.install(listing, bundle, cx);
                    },
                ));
                let content = div()
                    .child("It will be able to:")
                    .child(div().my(px(14.)).child(info::grants(manifest, colors)))
                    .child(div().text_color(colors.quiet).child(format!(
                        "It can't do anything else. Nobody has checked it, and it is from {}.",
                        listing.repository
                    )));
                (
                    format!("{verb} {}?", bundle.name()),
                    content,
                    vec![self.close("Cancel", cx), yes],
                )
            }
        })
    }

    pub(super) fn close(&self, text: &'static str, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        self.button("close-question", text)
            .on_click(cx.listener(|shell, _, _, cx| {
                shell.close_question();
                cx.notify();
            }))
    }
}

/// Gray cards for the time it takes to load.
fn placeholders(wide: f32, colors: Colors) -> Div {
    let (_, width) = cards(wide);
    let card = |_| {
        div()
            .child(
                div()
                    .w(px(width))
                    .h(px(COVER))
                    .rounded(px(round::PANEL))
                    .bg(colors.hover),
            )
            .child(
                div()
                    .mt(px(14.))
                    .w(px(width * 0.4))
                    .h(px(12.))
                    .rounded(px(6.))
                    .bg(colors.hover),
            )
            .into_any_element()
    };
    div()
        .pt(px(4.))
        .child(grid(wide, (0..PLACEHOLDERS).map(card).collect()))
}

/// Widgets that can't reach anything don't have to be asked about.
fn needs_consent(bundle: &Bundle) -> bool {
    match &bundle.about {
        About::Widget(manifest) => !manifest.permissions.describe().is_empty(),
        _ => false,
    }
}

fn decode(bytes: &[u8]) -> anyhow::Result<RenderImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8000);
    limits.max_image_height = Some(8000);
    limits.max_alloc = Some(256 << 20);
    reader.limits(limits);
    Ok(for_screen(reader.decode()?))
}
