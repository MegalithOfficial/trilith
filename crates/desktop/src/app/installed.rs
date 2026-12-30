use super::*;
use crate::ui::icon;
use gpui::{AnyElement, Div, FontWeight, canvas};
use trilith_runtime::manifest::Size;

pub(super) const EDGE: f32 = 24.;
pub(super) const COVER: f32 = 170.;
const CARD: f32 = 300.;
const APART: f32 = 16.;

pub(super) struct Item {
    pub manifest: Arc<Manifest>,
    /// Where it was downloaded from, if it was.
    pub origin: Option<Origin>,
    pub looks: Vec<Look>,
}

pub(super) fn items(cx: &App) -> Vec<Item> {
    let widgets = packages::widgets().into_iter();
    widgets
        .map(|manifest| Item {
            looks: looks::looks(&manifest, cx),
            origin: bundle::origin(&bundle::find(Kind::Widget, &manifest.id, None))
                .filter(|origin| !origin.repository.is_empty()),
            manifest: Arc::new(manifest),
        })
        .collect()
}

/// A picture with a name and a button. Clicking it opens a page.
pub(super) struct Card {
    pub key: String,
    pub cover: Div,
    pub name: String,
    pub about: String,
    pub ink: gpui::Hsla,
    pub button: AnyElement,
    pub open: Info,
}

/// How many cards fit next to each other, and how wide they are.
pub(super) fn cards(room: f32) -> (u16, f32) {
    let room = room - 2. * EDGE;
    let count = (((room + APART) / (CARD + APART)) as u16).max(2);
    let width = (room - APART * f32::from(count - 1)) / f32::from(count);
    (count, width)
}

pub(super) fn grid(room: f32, cards_: Vec<AnyElement>) -> Div {
    div()
        .px(px(EDGE))
        .grid()
        .grid_cols(cards(room).0)
        .gap_x(px(APART))
        .gap_y(px(22.))
        .children(cards_)
}

pub(super) fn notice(title: &'static str, text: impl Into<SharedString>, colors: Colors) -> Div {
    div()
        .size_full()
        .pb(px(64.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(nav::title(title))
        .child(
            div()
                .max_w(px(460.))
                .text_center()
                .text_color(colors.quiet)
                .child(text.into()),
        )
}

impl Shell {
    pub(super) fn count_updates(&self) -> usize {
        let ids = self.items.iter().map(|item| &item.manifest.id);
        ids.filter(|id| self.update_for(id).is_some()).count()
    }

    pub(super) fn installed(&mut self, room: (f32, f32), cx: &mut Context<Self>) -> nav::View {
        let colors = self.colors;
        self.check_quietly(cx);
        let shown = self.items.iter().filter(|item| {
            let manifest = &item.manifest;
            self.matches(&[&manifest.name, &manifest.about, &manifest.author], cx)
        });
        let shown: Vec<_> = shown.map(|item| item.manifest.id.clone()).collect();
        let body = if self.items.is_empty() {
            notice(
                "Nothing is installed yet",
                "Find something for your desktop in Discover.",
                colors,
            )
            .child(
                div().mt(px(8.)).child(
                    self.main_button("discover", "Discover")
                        .on_click(cx.listener(|shell, _, _, cx| shell.go(Tab::Discover, cx))),
                ),
            )
            .into_any_element()
        } else if shown.is_empty() {
            notice("Nothing found", "Try another word.", colors).into_any_element()
        } else {
            let cards = shown.iter().map(|id| self.shelf_card(id, room.0, cx));
            let cards = cards.collect();
            div()
                .id("installed")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .pt(px(4.))
                .pb(px(28.))
                .child(grid(room.0, cards))
                .into_any_element()
        };
        let search = self.search_box(&self.filter);
        nav::View {
            title: nav::title("Installed").into_any_element(),
            tools: vec![search],
            body,
        }
    }

    fn shelf_card(&mut self, id: &str, room: f32, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let Some(manifest) = self.item(id).map(|item| item.manifest.clone()) else {
            return div().into_any_element();
        };
        let key = format!("installed {id}");
        let width = cards(room).1;
        let slot = self.usual_slot(id, cx);
        let cover = match self.is_away(&key) {
            true => self.framed(&key, (width, COVER), round::PANEL),
            false => self.cover(&key, &slot, None, (width, COVER), round::PANEL, cx),
        };
        let placed = self.placed(id, cx);
        let update = self.update_for(id).and_then(|_| self.remote_state(id));
        let (about, ink) = match (update, &placed) {
            (Some((text, ink)), _) => (text.into(), ink),
            (_, Some(_)) => ("On your desktop".into(), colors.quiet),
            _ => (manifest.about.clone(), colors.quiet),
        };
        let button = match placed {
            Some(instance) => {
                self.button("show", "Show")
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.show(instance.clone(), cx);
                    }))
            }
            None => self
                .button("add", "Add")
                .on_click(cx.listener(move |shell, _, _, cx| shell.add(slot.clone(), cx))),
        };
        let open = Info::widget(id, Some(key.clone()));
        let card = Card {
            key,
            cover,
            name: manifest.name.clone(),
            about,
            ink,
            button: button.into_any_element(),
            open,
        };
        self.card(card, cx)
    }

    /// As it is on the desktop, or as it comes.
    pub(super) fn usual_slot(&self, id: &str, cx: &App) -> Slot {
        let widgets = &cx.global::<Desk>().config.widgets;
        let mut slot = Slot::new(id, (0, 0));
        if let Some(placed) = widgets.iter().find(|slot| slot.id == id) {
            slot.settings = placed.settings.clone();
        }
        slot
    }

    /// Whether the picture of a card is a part of the page on top now.
    pub(super) fn is_away(&self, key: &str) -> bool {
        let open = self.info.first().or(self.leaving.as_ref());
        open.is_some_and(|info| info.home.is_some() && info.from.as_deref() == Some(key))
    }

    pub(super) fn card(&self, card: Card, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let away = self.is_away(&card.key);
        let (open, open_too) = (card.open.clone(), card.open);
        // Its own id keeps the buttons of different cards apart.
        div()
            .id(SharedString::from(card.key))
            .min_w_0()
            .child(
                div()
                    .relative()
                    .rounded(px(round::PANEL))
                    .when(away, |cover| cover.opacity(0.))
                    .child(card.cover)
                    .child(
                        shield("open")
                            .rounded(px(round::PANEL))
                            .border_1()
                            .border_color(colors.border)
                            .hover(|style| style.border_color(colors.quiet))
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.open_info(open.clone(), cx);
                            })),
                    ),
            )
            .child(
                div()
                    .mt(px(10.))
                    .px(px(2.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .id("about")
                            .flex_1()
                            .min_w_0()
                            .cursor_pointer()
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.open_info(open_too.clone(), cx);
                            }))
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(card.name),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .text_color(card.ink)
                                    .child(card.about),
                            ),
                    )
                    .child(card.button),
            )
            .into_any_element()
    }

    /// A widget in front of the blurred wallpaper, as large as it fits.
    pub(super) fn cover(
        &mut self,
        key: &str,
        slot: &Slot,
        size: Option<Size>,
        (width, height): (f32, f32),
        radius: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let manifest = self.item(&slot.id).map(|item| item.manifest.clone());
        let size = size.unwrap_or_else(|| desk::size_of(slot, manifest.as_deref()));
        let (wide, tall) = (config::width(size), config::height(size));
        let index = self
            .items
            .iter()
            .position(|item| item.manifest.id == slot.id);
        let desk = cx.global::<Desk>();
        let how = Preview {
            size,
            scale: ((width - 36.) / wide).min((height - 32.) / tall).min(1.),
            dark: desk.is_mostly_dark(),
            index: index.unwrap_or(0),
        };
        let usual = desk.config.style.clone();
        let tile = self.previews.get(key.into(), slot, &usual, how, cx);
        let problem = self.previews.problem(key).map(|problem| {
            div()
                .max_w(px(width - 40.))
                .p(px(12.))
                .rounded(px(round::CONTROL))
                .bg(gpui::rgba(0x000000d9))
                .text_color(gpui::white())
                .line_clamp(4)
                .child(format!("It can't be shown: {problem}"))
        });
        let tile = tile.map(|tile| {
            let share = self.motion.appear(&format!("ready {key}"));
            let (size, scale) = (tile.read(cx).size, tile.read(cx).scale);
            div()
                .w(px(config::width(size) * scale))
                .h(px(config::height(size) * scale))
                .opacity(share)
                .child(tile)
        });
        if tile.is_none() {
            self.motion.forget(&format!("ready {key}"));
        }
        self.framed(key, (width, height), radius)
            .children(tile)
            .children(problem)
            .child(div().absolute().inset_0().block_mouse_except_scroll())
    }

    /// Remembers where it is, for the page that grows out of it.
    pub(super) fn framed(&self, key: &str, (width, height): (f32, f32), radius: f32) -> Div {
        let (covers, key) = (self.covers.clone(), key.to_owned());
        div()
            .relative()
            .w(px(width))
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(self.backdrop((width, height), radius))
            .child(
                canvas(
                    move |bounds, _, _| {
                        covers.borrow_mut().insert(key, bounds);
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .size_full(),
            )
    }
}

pub(super) fn spinner(name: &'static str, colors: Colors) -> impl IntoElement {
    use gpui::{Animation, AnimationExt, Transformation, percentage};
    icon("circle-notch", 15., colors.ink).with_animation(
        name,
        Animation::new(Duration::from_millis(900)).repeat(),
        |icon, part| icon.with_transformation(Transformation::rotate(percentage(part))),
    )
}
