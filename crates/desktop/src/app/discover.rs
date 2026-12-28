//! What people have published, to look at and to install.

use super::*;
use crate::{
    packages::{
        bundle::{About, Bundle},
        store::{self, Listing},
    },
    ui::icon,
};
use gpui::{AnyElement, Div, FontWeight, ObjectFit, img, rgba, white};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

/// How long the last search is good for. GitHub doesn't like many of them.
const FRESH: Duration = Duration::from_secs(600);
const CARD: f32 = 250.;

#[derive(Default)]
pub(super) enum Search {
    #[default]
    Not,
    Running,
    Done(Vec<Listing>, Instant),
    Failed(SharedString),
}

/// A package on its way to being installed.
enum Step {
    Fetching,
    /// It is here, and what it may do needs a yes.
    Asking(Arc<Bundle>),
    Installing,
    Removing,
    Failed(SharedString),
}

pub(super) struct Discover {
    pub search: Search,
    kind: Kind,
    open: Option<Listing>,
    pictures: HashMap<String, Option<Arc<RenderImage>>>,
    fetching: HashSet<String>,
    step: Option<(Listing, Step)>,
    scroll: ScrollHandle,
}

impl Default for Discover {
    fn default() -> Self {
        Self {
            search: Search::Not,
            kind: Kind::Widget,
            open: None,
            pictures: HashMap::new(),
            fetching: HashSet::new(),
            step: None,
            scroll: ScrollHandle::new(),
        }
    }
}

impl Discover {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

fn key(listing: &Listing) -> String {
    let entry = &listing.entry;
    format!("{} {:?} {}", listing.repository, entry.kind, entry.file)
}

/// Errors start small, because they often follow something else.
fn sentence(text: String) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

#[derive(PartialEq)]
enum Presence {
    No,
    /// The same version from the same place.
    Yes,
    Older,
    /// Something else that has the same id.
    Taken,
    /// A design for a widget that isn't there.
    Needs(String),
}

fn presence(listing: &Listing) -> Presence {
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
        let fresh = match &self.discover.search {
            Search::Running => true,
            Search::Done(_, when) => when.elapsed() < FRESH,
            Search::Not | Search::Failed(_) => false,
        };
        if fresh && !(again && !matches!(self.discover.search, Search::Running)) {
            return;
        }
        self.discover.search = Search::Running;
        cx.notify();
        let searching = cx.background_executor().spawn(async { store::search() });
        cx.spawn(async move |this, cx| {
            let found = searching.await;
            let _ = this.update(cx, |shell, cx| {
                shell.discover.search = match found {
                    Ok(listings) => Search::Done(listings, Instant::now()),
                    Err(error) => Search::Failed(sentence(format!("{error:#}")).into()),
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// The picture of a package. It is fetched the first time it is asked for.
    fn poster(&mut self, listing: &Listing, cx: &mut Context<Self>) -> Option<Arc<RenderImage>> {
        let key = key(listing);
        if let Some(picture) = self.discover.pictures.get(&key) {
            return picture.clone();
        }
        if listing.entry.picture.is_some()
            && self.discover.fetching.len() < 6
            && self.discover.fetching.insert(key.clone())
        {
            let listing = listing.clone();
            let fetching = cx
                .background_executor()
                .spawn(async move { listing.picture().and_then(|bytes| decode(&bytes)) });
            cx.spawn(async move |this, cx| {
                let picture = fetching
                    .await
                    .inspect_err(|error| eprintln!("trilith: {key}: {error:#}"));
                let _ = this.update(cx, |shell, cx| {
                    shell.discover.fetching.remove(&key);
                    let picture = picture.ok().map(Arc::new);
                    shell.discover.pictures.insert(key, picture);
                    cx.notify();
                });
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
        let fetching = cx
            .background_executor()
            .spawn(async move { from.download() });
        cx.spawn(async move |this, cx| {
            let bundle = fetching.await;
            let _ = this.update(cx, |shell, cx| match bundle {
                // Only widgets can do anything besides being drawn.
                Ok(bundle) if bundle.kind() == Kind::Widget => {
                    shell.discover.step = Some((listing, Step::Asking(bundle.into())));
                    cx.notify();
                }
                Ok(bundle) => shell.install(listing, bundle.into(), cx),
                Err(error) => shell.failed(listing, error, cx),
            });
        })
        .detach();
    }

    fn failed(&mut self, listing: Listing, error: anyhow::Error, cx: &mut Context<Self>) {
        self.discover.step = Some((listing, Step::Failed(sentence(format!("{error:#}")).into())));
        cx.notify();
    }

    /// Installs exactly what people were shown, not whatever is online by now.
    fn install(&mut self, listing: Listing, bundle: Arc<Bundle>, cx: &mut Context<Self>) {
        self.discover.step = Some((listing.clone(), Step::Installing));
        cx.notify();
        let runtime = cx.global::<Desk>().runtime.clone();
        let origin = listing.origin();
        let installing = cx
            .background_executor()
            .spawn(async move { bundle.install(&origin, Some(&runtime)).map(|()| bundle) });
        cx.spawn(async move |this, cx| {
            let done = installing.await;
            let _ = this.update(cx, |shell, cx| match done {
                Ok(bundle) => {
                    shell.discover.step = None;
                    shell.installed(&bundle, cx);
                }
                Err(error) => shell.failed(listing, error, cx),
            });
        })
        .detach();
    }

    fn remove_look(&mut self, listing: &Listing, cx: &mut Context<Self>) {
        let entry = &listing.entry;
        self.discover.step = None;
        if let Err(error) = packages::remove(entry.kind, &entry.id, entry.widget.as_deref()) {
            return self.failed(listing.clone(), error, cx);
        }
        // Widgets that used the style go back to an installed one.
        desk::reload(entry.kind, &entry.id, entry.widget.as_deref(), cx);
        self.reload(cx);
    }

    /// Shows what was just installed where it can be used.
    fn installed(&mut self, bundle: &Bundle, cx: &mut Context<Self>) {
        desk::reload(bundle.kind(), bundle.id(), bundle.widget(), cx);
        self.previews = Previews::default();
        self.reload(cx);
        let id = bundle.widget().unwrap_or(bundle.id());
        if bundle.kind() == Kind::Style {
            cx.notify();
            return;
        }
        let page = self.pages(cx).into_iter().find(|page| match page {
            Page::Placed(name) => {
                let slot = cx.global::<Desk>().slot(name);
                slot.is_some_and(|slot| slot.id == id)
            }
            Page::Stored(other) => other == id,
        });
        if let Some(page) = page {
            self.tab = Tab::Installed;
            self.turn_to(page, cx);
        }
        cx.notify();
    }

    pub(super) fn leave_listing(&mut self) -> bool {
        match &self.discover.step {
            Some((_, Step::Installing)) => false,
            Some(_) => {
                self.discover.step = None;
                true
            }
            None => self.discover.open.take().is_some(),
        }
    }

    pub(super) fn storefront(
        &mut self,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let middle = || {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .pb(px(60.))
        };
        let title = |text: &'static str| {
            div()
                .text_size(px(20.))
                .line_height(px(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        let content = match &self.discover.search {
            Search::Not | Search::Running => middle()
                .child(
                    div()
                        .text_color(colors.quiet)
                        .child("Looking for widgets on GitHub"),
                )
                .into_any_element(),
            Search::Failed(reason) => middle()
                .child(title("The widgets didn't load"))
                .child(div().text_color(colors.quiet).child(reason.clone()))
                .child(
                    div().mt(px(8.)).child(
                        self.button("again", "Try again", colors.hover, colors.ink)
                            .on_click(cx.listener(|shell, _, _, cx| shell.search(true, cx))),
                    ),
                )
                .into_any_element(),
            Search::Done(listings, _) if listings.is_empty() => middle()
                .child(title("Nobody has published a widget yet"))
                .child(
                    div()
                        .max_w(px(460.))
                        .text_center()
                        .text_color(colors.quiet)
                        .child(format!(
                            "To be the first, run “trilith pack” on yours, add the files to a \
                             release on GitHub and give the repository the topic {}.",
                            store::TOPIC
                        )),
                )
                .child(
                    div().mt(px(8.)).child(
                        self.button("again", "Look again", colors.hover, colors.ink)
                            .on_click(cx.listener(|shell, _, _, cx| shell.search(true, cx))),
                    ),
                )
                .into_any_element(),
            Search::Done(listings, _) => {
                let listings = listings.clone();
                match self.discover.open.clone() {
                    Some(listing) => self.listing(&listing, colors, cx),
                    None => self.shelves(listings, colors, window, cx),
                }
            }
        };
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .child(content)
            .children(self.question(colors, cx))
            .into_any_element()
    }

    fn shelves(
        &mut self,
        listings: Vec<Listing>,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kind = self.discover.kind;
        let searching = !self.filter.read(cx).text().is_empty();
        let mut shown = listings
            .into_iter()
            .filter(|listing| {
                let entry = &listing.entry;
                let texts = [&*entry.name, &entry.about, &listing.repository];
                entry.kind == kind && self.matches(&texts, cx)
            })
            .collect::<Vec<_>>();
        // The most liked one gets the large picture, if it has one.
        let first = shown
            .iter()
            .position(|listing| {
                listing.entry.picture.is_some() && kind == Kind::Widget && !searching
            })
            .map(|index| shown.remove(index));
        let first = first.map(|listing| self.banner(listing, colors, cx));
        let room = f32::from(window.viewport_size().width) - 2. * 28. - 32.;
        let columns = (((room + 22.) / (CARD + 22.)) as u16).max(2);
        let empty = first.is_none() && shown.is_empty();
        let cards: Vec<_> = shown
            .into_iter()
            .map(|listing| self.card(listing, colors, cx))
            .collect();
        let kinds = [
            (Kind::Widget, "Widgets"),
            (Kind::Design, "Designs"),
            (Kind::Style, "Styles"),
        ];
        let kinds = kinds.map(|(other, name)| {
            let on = other == kind;
            self.button(
                name,
                name,
                if on {
                    colors.hover
                } else {
                    gpui::transparent_black()
                },
                if on { colors.ink } else { colors.quiet },
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.discover.kind = other;
                shell.discover.scroll.set_offset(Default::default());
                cx.notify();
            }))
        });
        div()
            .id("shelves")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.discover.scroll)
            .px(px(28.))
            .pt(px(4.))
            .pb(px(28.))
            .children(first)
            .child(
                div()
                    .mb(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(21.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("For your desktop"),
                    )
                    .children(kinds)
                    .child(
                        div()
                            .id("refresh")
                            .size(px(34.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(9.))
                            .hover(|style| style.bg(colors.hover))
                            .on_click(cx.listener(|shell, _, _, cx| shell.search(true, cx)))
                            .child(icon("arrows-clockwise", 15., colors.quiet)),
                    ),
            )
            .when(empty, |shelves| {
                shelves.child(
                    div()
                        .py(px(40.))
                        .text_color(colors.quiet)
                        .child(if searching {
                            "Nothing found."
                        } else {
                            "Nobody has published one of these yet."
                        }),
                )
            })
            .child(div().grid().grid_cols(columns).gap(px(22.)).children(cards))
            .into_any_element()
    }

    /// A picture that fills its place, or the name where there is none.
    fn cover(
        &mut self,
        listing: &Listing,
        height: f32,
        radius: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let picture = self.poster(listing, cx);
        let tiles = &cx.global::<Desk>().palette.tiles;
        let sum: usize = listing.entry.id.bytes().map(usize::from).sum();
        let swatch = tiles[sum % tiles.len()];
        div()
            .relative()
            .w_full()
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius))
            .overflow_hidden()
            .bg(swatch.back)
            .map(|cover| match picture {
                Some(picture) => cover.child(
                    img(picture)
                        .size_full()
                        .rounded(px(radius))
                        .object_fit(ObjectFit::Cover),
                ),
                None => cover.child(
                    div()
                        .px(px(16.))
                        .truncate()
                        .text_size(px(26.))
                        .line_height(px(34.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(swatch.ink)
                        .child(listing.entry.name.clone()),
                ),
            })
    }

    fn banner(&mut self, listing: Listing, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let entry = listing.entry.clone();
        let get = self.get_button("banner", &listing, colors, cx);
        let open = listing.clone();
        self.cover(&listing, 330., 20., cx)
            .mb(px(24.))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(px(20.))
                    .bg(gpui::linear_gradient(
                        90.,
                        gpui::linear_color_stop(rgba(0x000000c8), 0.),
                        gpui::linear_color_stop(rgba(0x00000000), 0.75),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .left(px(36.))
                    .bottom(px(32.))
                    .w(px(430.))
                    .text_color(white())
                    .child(
                        div()
                            .text_size(px(44.))
                            .line_height(px(50.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(entry.name),
                    )
                    .child(div().mt(px(6.)).text_size(px(17.)).child(entry.about))
                    .child(
                        div()
                            .mt(px(4.))
                            .opacity(0.8)
                            .child(format!("By {}", listing.owner())),
                    )
                    .child(
                        div().mt(px(18.)).flex().gap(px(10.)).child(get).child(
                            self.button("more", "Learn more", rgba(0xffffff2e).into(), white())
                                .on_click(cx.listener(move |shell, _, _, cx| {
                                    shell.discover.open = Some(open.clone());
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn card(&mut self, listing: Listing, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let get = self.get_button("card", &listing, colors, cx);
        let cover = self.cover(&listing, 160., 16., cx);
        let open = listing.clone();
        let about = match &listing.entry {
            entry if !entry.about.is_empty() => entry.about.clone(),
            _ => format!("By {}", listing.owner()),
        };
        div()
            .min_w_0()
            .child(
                div()
                    .id(SharedString::from(format!("cover {}", key(&listing))))
                    .hover(|style| style.opacity(0.9))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.discover.open = Some(open.clone());
                        cx.notify();
                    }))
                    .child(cover),
            )
            .child(
                div()
                    .mt(px(11.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(listing.entry.name.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .text_color(colors.quiet)
                                    .child(about),
                            ),
                    )
                    .child(get),
            )
            .into_any_element()
    }

    fn listing(&mut self, listing: &Listing, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let entry = listing.entry.clone();
        let get = self.get_button("listing", listing, colors, cx);
        let cover = self.cover(listing, 380., 20., cx);
        let page = listing.page();
        let presence = presence(listing);
        let taken = presence == Presence::Taken;
        let there = matches!(presence, Presence::Yes | Presence::Older | Presence::Taken);
        // Widgets have a page of their own for this.
        let removable = there && entry.kind != Kind::Widget;
        let unwanted = listing.clone();
        let stars = match listing.stars {
            0 => String::new(),
            1 => "1 star".into(),
            stars => format!("{stars} stars"),
        };
        let facts = [
            ("Made by", listing.owner().to_owned()),
            ("Version", entry.version),
            ("On GitHub", stars),
        ];
        let facts = facts
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| {
                div()
                    .flex()
                    .justify_between()
                    .gap(px(12.))
                    .py(px(9.))
                    .border_t_1()
                    .border_color(colors.border)
                    .child(div().text_color(colors.quiet).child(name))
                    .child(div().min_w_0().truncate().child(value))
            });
        let access = match entry.kind {
            Kind::Widget => {
                "You see what it wants to do before it is installed. It can never do more."
            }
            Kind::Design | Kind::Style => {
                "It only changes how widgets look. It has no access to anything."
            }
        };
        let text = if entry.description.is_empty() {
            &entry.about
        } else {
            &entry.description
        };
        div()
            .id("listing")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .px(px(28.))
            .pt(px(4.))
            .pb(px(28.))
            .child(cover)
            .child(
                div()
                    .mt(px(24.))
                    .flex()
                    .items_start()
                    .gap(px(48.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(32.))
                                    .line_height(px(38.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(entry.name.clone()),
                            )
                            .children(
                                details::paragraphs(text)
                                    .map(|text| div().mt(px(10.)).max_w(px(640.)).child(text)),
                            )
                            .child(
                                div()
                                    .mt(px(20.))
                                    .flex()
                                    .gap(px(8.))
                                    .child(get)
                                    .child(
                                        self.button(
                                            "repository",
                                            "Look at the code",
                                            colors.hover,
                                            colors.ink,
                                        )
                                        .on_click(move |_, _, cx| cx.open_url(&page)),
                                    )
                                    .when(removable, |buttons| {
                                        let text = if taken {
                                            "Uninstall the other one"
                                        } else {
                                            "Uninstall"
                                        };
                                        let clear = gpui::transparent_black();
                                        buttons.child(
                                            self.button("remove-look", text, clear, colors.danger)
                                                .on_click(cx.listener(move |shell, _, _, cx| {
                                                    shell.discover.step =
                                                        Some((unwanted.clone(), Step::Removing));
                                                    cx.notify();
                                                })),
                                        )
                                    }),
                            )
                            .when(taken, |text| {
                                text.child(
                                    div()
                                        .mt(px(12.))
                                        .max_w(px(560.))
                                        .text_color(colors.quiet)
                                        .child(
                                            "You have something else with the same id. \
                                             Uninstall that first to install this one.",
                                        ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w(px(340.))
                            .flex_none()
                            .child(
                                div()
                                    .mb(px(18.))
                                    .flex()
                                    .gap(px(11.))
                                    .child(div().h(px(21.)).flex().items_center().child(icon(
                                        "lock",
                                        16.,
                                        colors.accent,
                                    )))
                                    .child(div().flex_1().min_w_0().child(access)),
                            )
                            .children(facts),
                    ),
            )
            .into_any_element()
    }

    /// The button that installs it, or what is in the way.
    fn get_button(
        &self,
        place: &str,
        listing: &Listing,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let busy = self
            .discover
            .step
            .as_ref()
            .filter(|(other, _)| other == listing);
        let text: SharedString = match (busy, presence(listing)) {
            (Some((_, Step::Fetching)), _) => "Getting it".into(),
            (Some((_, Step::Installing)), _) => "Installing".into(),
            (_, Presence::No) => "Get".into(),
            (_, Presence::Older) => "Update".into(),
            (_, Presence::Yes) => "Installed".into(),
            (_, Presence::Taken) => "Name is taken".into(),
            (_, Presence::Needs(widget)) => format!("Needs {widget}").into(),
        };
        let ready = matches!(&*text, "Get" | "Update");
        let listing = listing.clone();
        let button = self.button("get", text, colors.accent, colors.on_accent);
        div()
            .id(SharedString::from(format!("{place} {}", key(&listing))))
            .flex_none()
            .child(match ready {
                true => button.on_click(cx.listener(move |shell, _, _, cx| {
                    shell.fetch(listing.clone(), cx);
                })),
                false => button.bg(colors.hover).text_color(colors.quiet),
            })
            .into_any_element()
    }

    /// Asks before a widget is installed, and says what went wrong.
    fn question(&self, colors: Colors, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (listing, step) = self.discover.step.as_ref()?;
        let (title, content, buttons) = match step {
            Step::Fetching | Step::Installing => return None,
            Step::Failed(reason) => (
                format!("{} wasn't installed", listing.entry.name),
                div().child(reason.clone()),
                vec![self.close("OK", colors, cx)],
            ),
            Step::Removing => {
                let unwanted = listing.clone();
                let yes = self
                    .button("remove-yes", "Uninstall", colors.danger, colors.panel)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.remove_look(&unwanted, cx);
                    }));
                (
                    format!("Uninstall {}?", listing.entry.name),
                    div().child("Widgets that use it go back to a style you have."),
                    vec![yes, self.close("Keep it", colors, cx)],
                )
            }
            Step::Asking(bundle) => {
                let About::Widget(manifest) = &bundle.about else {
                    return None;
                };
                let (listing_, bundle_) = (listing.clone(), bundle.clone());
                let yes = self
                    .button("install", "Install", colors.accent, colors.on_accent)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.install(listing_.clone(), bundle_.clone(), cx);
                    }));
                let content = div()
                    .child("It will be able to:")
                    .child(div().my(px(14.)).child(details::grants(manifest, colors)))
                    .child(div().text_color(colors.quiet).child(format!(
                        "Nobody has checked it, but it can't do anything else. It is from {}.",
                        listing.repository
                    )));
                (
                    format!("Install {}?", bundle.name()),
                    content,
                    vec![yes, self.close("Cancel", colors, cx)],
                )
            }
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .size_full()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(0x00000070))
                .child(
                    div()
                        .w(px(430.))
                        .p(px(24.))
                        .rounded(px(18.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.panel)
                        .shadow_xl()
                        .child(
                            div()
                                .mb(px(12.))
                                .text_size(px(21.))
                                .line_height(px(27.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(content)
                        .child(div().mt(px(22.)).flex().gap(px(8.)).children(buttons)),
                )
                .into_any_element(),
        )
    }

    fn close(
        &self,
        text: &'static str,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        self.button("close-question", text, colors.hover, colors.ink)
            .on_click(cx.listener(|shell, _, _, cx| {
                shell.discover.step = None;
                cx.notify();
            }))
    }
}

/// Decodes an untrusted picture, within limits on its size and memory.
fn decode(bytes: &[u8]) -> anyhow::Result<RenderImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8000);
    limits.max_image_height = Some(8000);
    limits.max_alloc = Some(256 << 20);
    reader.limits(limits);
    Ok(for_screen(reader.decode()?))
}
