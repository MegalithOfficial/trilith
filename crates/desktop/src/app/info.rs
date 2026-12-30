use super::*;
use crate::{
    packages::store::{self, Listing},
    ui::icon,
};
use discover::Presence;
use gpui::{AnyElement, Div, FontWeight, Hsla, Stateful};
use installed::EDGE;
use trilith_runtime::manifest::{self, Size};

const STAGE: f32 = 360.;
const SIDE: f32 = 316.;
/// Seconds. The words come once the picture is almost there, and are gone
/// before it leaves.
const WORDS: (f32, f32) = (0.2, 0.26);
const WORDS_LEAVE: f32 = 0.09;
const MOST_TRIED: usize = 4;

#[derive(Clone, PartialEq)]
enum Subject {
    Widget(String),
    Listing(Box<Listing>),
}

#[derive(Clone)]
pub(super) struct Info {
    subject: Subject,
    size: Option<Size>,
    look: Option<Look>,
    model: Option<String>,
    /// The card it was opened with, and where that is on the page below.
    pub from: Option<String>,
    pub home: Option<[f32; 4]>,
}

/// What the page says, wherever it is from.
struct Facts {
    name: String,
    by: String,
    text: String,
    version: String,
    repository: Option<String>,
}

impl Info {
    fn new(subject: Subject, from: Option<String>) -> Self {
        Self {
            subject,
            size: None,
            look: None,
            model: None,
            from,
            home: None,
        }
    }

    pub fn widget(id: &str, from: Option<String>) -> Self {
        Self::new(Subject::Widget(id.into()), from)
    }

    pub fn listing(listing: &Listing, from: Option<String>) -> Self {
        Self::new(Subject::Listing(Box::new(listing.clone())), from)
    }

    pub fn is_widget(&self, id: &str) -> bool {
        matches!(&self.subject, Subject::Widget(other) if other == id)
    }

    /// The installed widget it is about.
    fn installed(&self) -> Option<&str> {
        match &self.subject {
            Subject::Widget(id) => Some(id),
            Subject::Listing(listing) => {
                let is_there =
                    matches!(discover::presence(listing), Presence::Yes | Presence::Older);
                (listing.entry.kind == Kind::Widget && is_there).then_some(&listing.entry.id)
            }
        }
    }
}

fn paragraphs(text: &str) -> impl Iterator<Item = String> {
    text.split("\n\n")
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|part| !part.is_empty())
}

pub(super) fn grants(manifest: &Manifest, colors: Colors) -> Div {
    let can = manifest.permissions.describe();
    let grant = |name: &str, text: String| {
        div()
            .flex()
            .gap(px(10.))
            .child(
                div()
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .child(icon(name, 15., colors.accent)),
            )
            .child(div().flex_1().min_w_0().child(text))
    };
    let can: Vec<_> = if can.is_empty() {
        let text = "Only show things. It can't reach your files, the web or anything \
                    about your computer.";
        vec![grant("lock", text.into())]
    } else {
        can.into_iter()
            .map(|access| {
                let name = match access.kind {
                    manifest::Kind::Web => "globe",
                    manifest::Kind::Account => "key",
                    manifest::Kind::Computer => "cpu",
                    manifest::Kind::Media => "play",
                    manifest::Kind::Notify => "bell",
                };
                grant(name, access.text)
            })
            .collect()
    };
    div().flex().flex_col().gap(px(7.)).children(can)
}

fn fact(name: &'static str, value: String, colors: Colors) -> Div {
    div()
        .flex()
        .justify_between()
        .gap(px(12.))
        .py(px(8.))
        .child(div().flex_none().text_color(colors.quiet).child(name))
        .child(div().min_w_0().truncate().child(value))
}

impl Shell {
    pub(super) fn open_info(&mut self, mut info: Info, cx: &mut Context<Self>) {
        let bounds = info
            .from
            .as_ref()
            .and_then(|from| self.covers.borrow().get(from).copied());
        let grows = self.motion.travels && self.info.is_empty();
        info.home = bounds.filter(|_| grows).map(|bounds| {
            [
                f32::from(bounds.origin.x - self.corner.x),
                f32::from(bounds.origin.y - self.corner.y),
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
            ]
        });
        match info.home {
            Some(home) => {
                self.motion.set("hero", home);
                self.motion.set("under", [1.; 4]);
            }
            None => {
                self.motion.set("under", [0.; 4]);
                self.turn_page();
            }
        }
        if let Subject::Widget(id) = &info.subject {
            self.check(id.clone(), false, cx);
        }
        self.leaving = None;
        self.info_scroll.set_offset(Default::default());
        self.info.push(info);
        cx.notify();
    }

    pub(super) fn close_info(&mut self, cx: &mut Context<Self>) {
        let info = self.info.pop();
        self.unwanted = None;
        if self.info.is_empty() && info.as_ref().is_some_and(|info| info.home.is_some()) {
            self.leaving = info;
        } else {
            self.motion.set("under", [1.; 4]);
            self.info_scroll.set_offset(Default::default());
            self.turn_page();
        }
        cx.notify();
    }

    pub(super) fn info_title(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let below = self.info.iter().rev().nth(1);
        let name = match (below, self.tab) {
            (Some(info), _) => self.facts(info).name,
            (_, Tab::Desktop) => "Desktop".into(),
            (_, Tab::Discover) => "Discover".into(),
            _ => "Installed".into(),
        };
        back_button(name, colors)
            .on_click(cx.listener(|shell, _, _, cx| shell.close_info(cx)))
            .into_any_element()
    }

    /// Goes back to its card. The page below is there again already.
    pub(super) fn farewell(
        &mut self,
        room: (f32, f32),
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let info = self.leaving.clone()?;
        let page = self.info_page(&info, room, true, cx);
        if self.motion.arrived("hero") {
            self.leaving = None;
        }
        Some(page)
    }

    pub(super) fn info_page(
        &mut self,
        info: &Info,
        (wide, tall): (f32, f32),
        leaves: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = wide - 2. * EDGE;
        let stage = [EDGE, 4., width, STAGE.min(tall * 0.55)];
        let (hero, words) = match info.home {
            None => (stage, 1.),
            Some(_) if !leaves => {
                let hero = self.motion.travel("hero", stage);
                let since = self.motion.since("hero") - WORDS.0;
                (hero, (since / WORDS.1).clamp(0., 1.))
            }
            Some([x, y, w, h]) => {
                let scrolled = f32::from(self.info_scroll.offset().y);
                let hero = self.motion.travel("hero", [x, y - scrolled, w, h]);
                (hero, 1. - (self.motion.since("hero") / WORDS_LEAVE).min(1.))
            }
        };
        let picture = self.info_picture(info, (hero[2], hero[3]), round::PANEL, cx);
        let picture = div()
            .absolute()
            .left(px(hero[0]))
            .top(px(hero[1]))
            .child(picture);
        let words = (words > 0.).then(|| {
            div()
                .absolute()
                .left(px(EDGE))
                .top(px(stage[1] + stage[3]))
                .w(px(width))
                .opacity(words)
                .child(self.info_words(info, width, cx))
        });
        let height = self.info_height.clone();
        let measured = words.map(|words| {
            words.on_children_prepainted(move |children, _, _| {
                if let Some(child) = children.first() {
                    height.set(child.size.height.into());
                }
            })
        });
        div()
            .id("info")
            .absolute()
            .inset_0()
            .overflow_y_scroll()
            .track_scroll(&self.info_scroll)
            .child(div().h(px(stage[1] + stage[3] + self.info_height.get() + 32.)))
            .children(measured)
            .child(picture)
            .into_any_element()
    }

    /// What the page shows on the stage. None if it isn't installed.
    fn info_slot(&self, info: &Info, cx: &App) -> Option<Slot> {
        if let Some(id) = info.installed() {
            let mut slot = self.usual_slot(id, cx);
            if let Some(look) = &info.look {
                look.put_on(&mut slot);
            }
            return Some(slot);
        }
        let Subject::Listing(listing) = &info.subject else {
            return None;
        };
        let entry = &listing.entry;
        if !matches!(discover::presence(listing), Presence::Yes | Presence::Older) {
            return None;
        }
        match entry.kind {
            Kind::Widget => None,
            Kind::Design => {
                let mut slot = self.usual_slot(entry.widget.as_ref()?, cx);
                slot.design = Some(entry.id.clone());
                Some(slot)
            }
            Kind::Style => {
                let model = info.model.clone();
                let model = model.or_else(|| self.models(cx).into_iter().next())?;
                let mut slot = self.usual_slot(&model, cx);
                slot.style = Some(entry.id.clone());
                Some(slot)
            }
        }
    }

    /// Widgets to try a style on, those of the desktop first.
    fn models(&self, cx: &App) -> Vec<String> {
        let placed = cx.global::<Desk>().config.widgets.iter();
        let placed = placed.map(|slot| slot.id.clone());
        let others = self.items.iter().map(|item| item.manifest.id.clone());
        let mut models: Vec<String> = Vec::new();
        for id in placed.chain(others) {
            if self.item(&id).is_some() && !models.contains(&id) {
                models.push(id);
            }
        }
        models.truncate(MOST_TRIED);
        models
    }

    fn info_picture(
        &mut self,
        info: &Info,
        room: (f32, f32),
        radius: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        // The card has started the widget already.
        let place = info.from.clone().unwrap_or_else(|| "info".into());
        match (self.info_slot(info, cx), &info.subject) {
            (Some(slot), _) => self.cover(&place, &slot, info.size, room, radius, cx),
            (None, Subject::Listing(listing)) => self.poster(&place, listing, room, radius, cx),
            (None, Subject::Widget(_)) => self.framed(&place, room, radius),
        }
    }

    fn facts(&self, info: &Info) -> Facts {
        match &info.subject {
            Subject::Widget(id) => {
                let item = self.item(id);
                let manifest = item.map(|item| &*item.manifest);
                let of = |part: fn(&Manifest) -> &String| manifest.map(part).cloned();
                let text = of(|manifest| &manifest.description).unwrap_or_default();
                let about = of(|manifest| &manifest.about).unwrap_or_default();
                let author = of(|manifest| &manifest.author).unwrap_or_default();
                let origin = item.and_then(|item| item.origin.as_ref());
                Facts {
                    name: of(|manifest| &manifest.name).unwrap_or_else(|| id.clone()),
                    by: match author.is_empty() {
                        true => "Widget".into(),
                        false => format!("Widget by {author}"),
                    },
                    text: if text.is_empty() { about } else { text },
                    version: of(|manifest| &manifest.version).unwrap_or_default(),
                    repository: origin.map(|origin| origin.repository.clone()),
                }
            }
            Subject::Listing(listing) => {
                let entry = &listing.entry;
                let owner = listing.owner();
                Facts {
                    name: entry.name.clone(),
                    by: match (entry.kind, &entry.widget) {
                        (Kind::Design, Some(widget)) => {
                            format!("Design for {}, by {owner}", self.name_of(widget))
                        }
                        (Kind::Style, _) => format!("Style by {owner}"),
                        _ => format!("Widget by {owner}"),
                    },
                    text: match entry.description.is_empty() {
                        true => entry.about.clone(),
                        false => entry.description.clone(),
                    },
                    version: entry.version.clone(),
                    repository: Some(listing.repository.clone()),
                }
            }
        }
    }

    /// Of a widget that may not be installed.
    pub(super) fn name_of(&self, id: &str) -> String {
        let installed = self.item(id).map(|item| item.manifest.name.clone());
        let listed = || {
            let listing = self.discover.find(Kind::Widget, id)?;
            Some(listing.entry.name.clone())
        };
        installed.or_else(listed).unwrap_or_else(|| id.into())
    }

    fn info_words(&mut self, info: &Info, width: f32, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let facts = self.facts(info);
        let buttons = self.info_buttons(info, cx);
        let others = self.related(info, width - SIDE - 40., cx);
        let text = paragraphs(&facts.text).map(|text| div().mt(px(10.)).child(text));
        let text: Vec<_> = text.collect();
        let note = self.info_note(info);
        div()
            .pt(px(22.))
            .flex()
            .items_start()
            .gap(px(40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(28.))
                            .line_height(px(34.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(facts.name.clone()),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_color(colors.quiet)
                            .child(facts.by.clone()),
                    )
                    .child(
                        div()
                            .mt(px(16.))
                            .flex()
                            .flex_wrap()
                            .gap(px(8.))
                            .children(buttons),
                    )
                    .children(note)
                    .child(
                        div()
                            .mt(px(10.))
                            .max_w(px(620.))
                            .text_size(px(15.))
                            .line_height(px(23.))
                            .children(text),
                    )
                    .children(others),
            )
            .child(self.info_side(info, &facts, cx))
    }

    fn info_buttons(&self, info: &Info, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = self.colors;
        let mut buttons = Vec::new();
        if let Subject::Listing(listing) = &info.subject {
            let missing = match discover::presence(listing) {
                Presence::Needs(widget) => self.discover.find(Kind::Widget, &widget).cloned(),
                _ => None,
            };
            if let Some(widget) = missing {
                let text = format!("Get {} first", widget.entry.name);
                return vec![
                    self.main_button("first", text)
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.open_info(Info::listing(&widget, None), cx);
                        }))
                        .into_any_element(),
                ];
            }
            if discover::presence(listing) != Presence::Yes {
                buttons.push(self.get_button(listing, true, cx));
            }
        }
        if let Some(id) = info.installed() {
            let update = matches!(info.subject, Subject::Widget(_))
                .then(|| self.update_for(id))
                .flatten();
            let has_update = update.is_some();
            buttons.extend(update.map(|release| self.get_button(&release.listing, true, cx)));
            let placed = self.placed(id, cx);
            let slot = self.info_slot(info, cx).map(|slot| Slot {
                size: info.size.map(|size| size.to_string()),
                settings: Default::default(),
                ..slot
            });
            let is_placed = placed.is_some();
            if let Some(instance) = placed {
                let button = match has_update {
                    true => self.button("show", "Show on desktop"),
                    false => self.main_button("show", "Show on desktop"),
                };
                let button = button.on_click(cx.listener(move |shell, _, _, cx| {
                    shell.show(instance.clone(), cx);
                }));
                buttons.push(button.into_any_element());
            }
            if let Some(slot) = slot {
                let button = match is_placed || has_update {
                    true => {
                        let text = if is_placed {
                            "Add another"
                        } else {
                            "Add to desktop"
                        };
                        self.button("add", text)
                    }
                    false => self.main_button("add", "Add to desktop"),
                };
                let button = button
                    .on_click(cx.listener(move |shell, _, _, cx| shell.add(slot.clone(), cx)));
                buttons.push(button.into_any_element());
            }
            if packages::is_own(id) {
                let id = id.to_owned();
                buttons.push(
                    ui::button(
                        "uninstall",
                        "Uninstall",
                        gpui::transparent_black(),
                        colors.danger,
                    )
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.ask_to_delete(Unwanted::Widget(id.clone()), cx);
                    }))
                    .into_any_element(),
                );
            }
        } else if let Subject::Listing(listing) = &info.subject {
            let presence = discover::presence(listing);
            if matches!(presence, Presence::Yes | Presence::Older) {
                buttons.extend(self.wear_button(listing, cx));
            }
            let is_there = matches!(presence, Presence::Yes | Presence::Older | Presence::Taken);
            if is_there && listing.entry.kind != Kind::Widget {
                let text = match presence {
                    Presence::Taken => "Uninstall the other one",
                    _ => "Uninstall",
                };
                let unwanted = listing.clone();
                buttons.push(
                    ui::button("uninstall", text, gpui::transparent_black(), colors.danger)
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.ask_to_delete(Unwanted::Look(unwanted.clone()), cx);
                        }))
                        .into_any_element(),
                );
            }
        }
        buttons
    }

    /// Puts an installed design or style on the widgets of the desktop.
    fn wear_button(&self, listing: &Listing, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = self.colors;
        let entry = &listing.entry;
        let id = entry.id.clone();
        let config = &cx.global::<Desk>().config;
        let quiet = |text: &'static str| {
            ui::button("worn", text, colors.hover, colors.quiet).into_any_element()
        };
        let main = |text: &'static str| self.main_button("wear", text);
        match (entry.kind, entry.widget.clone()) {
            (Kind::Style, _) if config.style == id => Some(quiet("Worn by your widgets")),
            (Kind::Style, _) => Some(
                main("Wear it")
                    .on_click(cx.listener(move |shell, _, _, cx| shell.wear(&id, cx)))
                    .into_any_element(),
            ),
            (Kind::Design, Some(widget)) => {
                let mut placed = config.widgets.iter().filter(|slot| slot.id == widget);
                let Some(slot) = placed.next().cloned() else {
                    let mut slot = Slot::new(&widget, (0, 0));
                    slot.design = Some(id);
                    return Some(
                        main("Add to desktop")
                            .on_click(
                                cx.listener(move |shell, _, _, cx| shell.add(slot.clone(), cx)),
                            )
                            .into_any_element(),
                    );
                };
                if slot.design.as_ref() == Some(&id) {
                    return Some(quiet("On your desktop"));
                }
                Some(
                    main("Use it")
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.use_design(&slot, &id, cx);
                        }))
                        .into_any_element(),
                )
            }
            _ => None,
        }
    }

    fn use_design(&mut self, slot: &Slot, design: &str, cx: &mut Context<Self>) {
        let look = self.item(&slot.id).and_then(|item| {
            let mut looks = item.looks.iter();
            looks.find(|look| look.design.as_deref() == Some(design))
        });
        let Some(look) = look.cloned() else {
            return;
        };
        let Some(size) = desk::room(&slot.instance, &look.sizes, cx) else {
            let text = format!("There is no room for {} on the desktop", look.name);
            return self.say(text, cx);
        };
        let toast = format!("{} wears {} now", self.name_of(&slot.id), look.name);
        self.edit_slot(&slot.instance, Some(toast), cx, |slot| {
            look.put_on(slot);
            slot.size = Some(size.to_string());
        });
    }

    fn info_note(&self, info: &Info) -> Option<Div> {
        let colors = self.colors;
        let Subject::Listing(listing) = &info.subject else {
            return None;
        };
        let text = match discover::presence(listing) {
            Presence::Taken => {
                "You have something else with the same id. Uninstall that first to get this one."
            }
            Presence::No if listing.entry.kind == Kind::Widget => {
                "You see what it wants to do before it is installed. It can never do more."
            }
            _ => return None,
        };
        Some(div().mt(px(10.)).text_color(colors.quiet).child(text))
    }

    /// Other things for the same widget.
    fn related(&mut self, info: &Info, width: f32, cx: &mut Context<Self>) -> Option<Div> {
        let colors = self.colors;
        let (widget, this) = match &info.subject {
            Subject::Widget(id) => (id.clone(), None),
            Subject::Listing(listing) => {
                let entry = &listing.entry;
                let widget = match entry.kind {
                    Kind::Widget => entry.id.clone(),
                    Kind::Design => entry.widget.clone()?,
                    Kind::Style => return None,
                };
                (widget, Some(&**listing))
            }
        };
        let is_design = this.is_some_and(|listing| listing.entry.kind == Kind::Design);
        let title = match is_design {
            true => format!("More for {}", self.name_of(&widget)),
            false => "Designs made for it".into(),
        };
        let others = self.discover.found().iter().filter(|other| {
            let entry = &other.entry;
            let is_widget = is_design && entry.kind == Kind::Widget && entry.id == widget;
            let is_other = entry.widget.as_ref() == Some(&widget) && Some(*other) != this;
            is_widget || is_other
        });
        let others: Vec<_> = others.take(6).cloned().collect();
        if others.is_empty() {
            return None;
        }
        let each = ((width - 2. * 12.) / 3.).floor();
        let cards: Vec<_> = others
            .iter()
            .map(|other| {
                let place = format!("related {}", discover::key(other));
                let picture = self.poster(&place, other, (each, each * 0.56), round::CONTROL, cx);
                let open = Info::listing(other, None);
                div()
                    .id(SharedString::from(place))
                    .w(px(each))
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.85))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.open_info(open.clone(), cx);
                    }))
                    .child(picture)
                    .child(
                        div()
                            .mt(px(7.))
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(other.entry.name.clone()),
                    )
            })
            .collect();
        Some(
            div()
                .mt(px(28.))
                .child(
                    div()
                        .mb(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.ink)
                        .child(title),
                )
                .child(div().flex().flex_wrap().gap(px(12.)).children(cards)),
        )
    }

    fn change_info(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Info)) {
        if let Some(info) = self.info.last_mut() {
            change(info);
        }
        cx.notify();
    }

    fn info_side(&mut self, info: &Info, facts: &Facts, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let inner = SIDE - 34.;
        let installed = info.installed().map(str::to_owned);
        let item = installed.as_ref().and_then(|id| self.item(id));
        let known = item.map(|item| (item.manifest.clone(), item.looks.clone()));
        let mut parts: Vec<Div> = Vec::new();
        if let Some((manifest, looks)) = &known {
            let slot = self.info_slot(info, cx);
            let look = looks
                .iter()
                .find(|look| slot.as_ref().is_some_and(|slot| look.is_on(slot)));
            let sizes = look.map_or(&manifest.sizes, |look| &look.sizes);
            if sizes.len() > 1 {
                let now = info.size.unwrap_or(sizes[0]);
                parts.push(titled("Size", self.info_sizes(sizes, now, cx)));
            }
            if looks.len() > 1 {
                let look = look.cloned();
                let pick = |shell: &mut Self, look: &Look, cx: &mut Context<Self>| {
                    shell.change_info(cx, |info| {
                        info.size.take_if(|size| !look.sizes.contains(size));
                        if info.size.is_none() {
                            info.size = look.sizes.first().copied();
                        }
                        info.look = Some(look.clone());
                    });
                };
                let id = &manifest.id;
                let grid = self.look_grid(id, look.as_ref(), looks, inner, cx, pick);
                parts.push(titled("Look", grid));
            }
            parts.push(titled("What it can do", grants(manifest, colors)));
        } else if let Subject::Listing(listing) = &info.subject
            && listing.entry.kind != Kind::Widget
        {
            if listing.entry.kind == Kind::Style && self.info_slot(info, cx).is_some() {
                parts.extend(self.try_on(info, cx));
            }
            let text = "It only changes how widgets look. It has no access to anything.";
            parts.push(titled("What it can do", div().child(text)));
        }
        parts.push(self.info_facts(info, facts, cx));
        div()
            .w(px(SIDE))
            .flex_none()
            .p(px(16.))
            .rounded(px(round::PANEL))
            .border_1()
            .border_color(colors.border)
            .bg(colors.panel)
            .flex()
            .flex_col()
            .gap(px(20.))
            .children(parts)
    }

    fn info_sizes(&self, sizes: &[Size], now: Size, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let buttons = sizes.iter().map(|&size| {
            let on = size == now;
            let ink = if on { colors.ink } else { colors.quiet };
            inspector::size_button(size, on, ink, colors).when(!on, |button| {
                button
                    .hover(|style| style.bg(colors.hover))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.change_info(cx, |info| info.size = Some(size));
                    }))
            })
        });
        let buttons: Vec<_> = buttons.collect();
        div().flex().flex_wrap().gap(px(6.)).children(buttons)
    }

    fn try_on(&self, info: &Info, cx: &mut Context<Self>) -> Option<Div> {
        let colors = self.colors;
        let models = self.models(cx);
        let now = info.model.as_ref().or(models.first())?.clone();
        let buttons = models.into_iter().map(|id| {
            let on = id == now;
            let back = if on { colors.raised } else { colors.hover };
            let key = SharedString::from(format!("try {id}"));
            ui::button(key, self.name_of(&id), back, colors.ink)
                .h(px(32.))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.change_info(cx, |info| info.model = Some(id.clone()));
                }))
        });
        let buttons: Vec<_> = buttons.collect();
        let buttons = div().flex().flex_wrap().gap(px(6.)).children(buttons);
        Some(titled("Try it on", buttons))
    }

    fn info_facts(&self, info: &Info, facts: &Facts, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let mut rows = vec![("Version", facts.version.clone())];
        let remote = match &info.subject {
            Subject::Widget(id) => self.remotes.get(id),
            Subject::Listing(_) => None,
        };
        let stars = match (&info.subject, remote) {
            (Subject::Listing(listing), _) => listing.stars,
            (_, Some(Remote::Known(release))) => {
                rows.push(("License", release.license.clone()));
                rows.push(("Latest release", release.date.clone()));
                release.listing.stars
            }
            _ => 0,
        };
        if stars > 0 {
            rows.push(("Stars on GitHub", stars.to_string()));
        }
        rows.extend(
            facts
                .repository
                .clone()
                .map(|repository| ("Published in", repository)),
        );
        let rows = rows.into_iter().filter(|(_, value)| !value.is_empty());
        let rows: Vec<_> = rows
            .enumerate()
            .map(|(index, (name, value))| {
                fact(name, value, colors).when(index > 0, |row| {
                    row.border_t_1().border_color(colors.border)
                })
            })
            .collect();
        let state = match &info.subject {
            Subject::Widget(id) => self.remote_state(id),
            Subject::Listing(_) => None,
        };
        let state = state.map(|(text, ink): (SharedString, Hsla)| {
            div()
                .mt(px(6.))
                .text_size(px(13.))
                .text_color(ink)
                .child(text)
        });
        let code = facts.repository.as_deref().map(store::page).map(|page| {
            self.button("code", "Look at the code on GitHub")
                .flex_1()
                .justify_center()
                .on_click(move |_, _, cx| cx.open_url(&page))
        });
        let again = match (&info.subject, &facts.repository) {
            (Subject::Widget(id), Some(_)) => {
                let id = id.clone();
                Some(
                    self.button("check", "Check for updates")
                        .flex_1()
                        .justify_center()
                        .on_click(
                            cx.listener(move |shell, _, _, cx| shell.check(id.clone(), true, cx)),
                        ),
                )
            }
            _ => None,
        };
        let line = |button: Stateful<Div>| div().mt(px(8.)).flex().child(button);
        div()
            .children(rows)
            .children(state)
            .children(code.map(line))
            .children(again.map(line))
    }
}

fn titled(name: &'static str, content: Div) -> Div {
    div()
        .child(inspector::heading(name).mb(px(9.)))
        .child(content)
}

fn back_button(name: impl Into<SharedString>, colors: Colors) -> Stateful<Div> {
    div()
        .id("back")
        .h(px(34.))
        .ml(px(-8.))
        .pl(px(8.))
        .pr(px(14.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(round::CONTROL))
        .font_weight(FontWeight::MEDIUM)
        .hover(|style| style.bg(colors.hover))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(icon("caret-left", 14., colors.quiet))
        .child(name.into())
}
