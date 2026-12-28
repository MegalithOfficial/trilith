//! The widgets that can be added, and the buttons above them.

use super::*;

impl Arrange {
    /// How many widgets from `first` on fit next to each other.
    pub(super) fn fitting<'a>(&self, offers: impl Iterator<Item = &'a Offer>) -> usize {
        let mut left = self.screen.0 - 2. * (PADDING + ARROW) - 32. + BETWEEN;
        let fitting = offers
            .take_while(|offer| {
                left -= offer.width() + BETWEEN;
                left >= 0.
            })
            .count();
        fitting.max(1)
    }

    pub(super) fn page(&self) -> std::ops::Range<usize> {
        let count = self.fitting(self.offers[self.first..].iter());
        self.first..(self.first + count).min(self.offers.len())
    }

    fn offer(slot: Slot, sizes: &[Size], name: String, about: String) -> Option<Offer> {
        // The smallest: people drag it larger.
        let size = *sizes
            .iter()
            .min_by_key(|size| u16::from(size.columns) * u16::from(size.rows))?;
        let scale = (PREVIEW.0 / config::width(size))
            .min(PREVIEW.1 / config::height(size))
            .min(1.);
        Some(Offer {
            slot,
            name,
            about,
            size,
            scale,
            tile: None,
            broken: false,
            seen: 0.,
        })
    }

    pub(super) fn widgets_on_offer() -> Vec<Offer> {
        let styles = packages::styles().len();
        let widgets = packages::widgets().into_iter();
        widgets
            .filter_map(|widget| {
                let looks = styles + packages::designs(&widget).len();
                Self::offer(
                    Slot::new(&widget.id, (0, 0)),
                    &widget.sizes,
                    widget.name,
                    format!("{looks} looks"),
                )
            })
            .collect()
    }

    /// The designs made for a widget, then the styles.
    fn looks_on_offer(id: &str, cx: &App) -> Vec<Offer> {
        let Some(widget) = packages::widget(id) else {
            return Vec::new();
        };
        let designs = packages::designs(&widget).into_iter().map(|design| {
            let slot = Slot {
                design: Some(design.id),
                ..Slot::new(id, (0, 0))
            };
            (slot, design.sizes, design.name, "Design")
        });
        let usual = &cx.global::<Desk>().config.style;
        let styles = packages::styles().into_iter().map(|style| {
            let slot = Slot {
                style: (style.id != *usual).then_some(style.id),
                ..Slot::new(id, (0, 0))
            };
            (slot, widget.sizes.clone(), style.name, "Style")
        });
        designs
            .chain(styles)
            .filter_map(|(slot, sizes, name, kind)| {
                Self::offer(slot, &sizes, name, kind.to_owned())
            })
            .collect()
    }

    /// Puts something else in the row.
    pub(super) fn show(&mut self, shelf: Shelf, cx: &mut Context<Self>) {
        if self.shelf == shelf {
            return;
        }
        let of = |shelf: &Shelf| match shelf {
            Shelf::Widgets => None,
            Shelf::Looks { id, .. } => Some(id.clone()),
        };
        // Two clocks have the same looks.
        if of(&self.shelf) != of(&shelf) {
            self.offers = match &shelf {
                Shelf::Widgets => Self::widgets_on_offer(),
                Shelf::Looks { id, .. } => Self::looks_on_offer(id, cx),
            };
            self.first = 0;
        } else {
            // The colours may be others.
            for offer in &mut self.offers {
                offer.tile = None;
            }
        }
        self.shelf = shelf;
        cx.notify();
    }

    /// The widget on the desktop that the row is about.
    pub(super) fn selected(&self) -> Option<String> {
        match &self.shelf {
            Shelf::Looks { instance, .. } => instance.clone(),
            Shelf::Widgets => None,
        }
    }

    /// Goes back to all widgets if the selected one is gone.
    pub(super) fn check_selection(&mut self, cx: &mut Context<Self>) {
        let gone = self
            .selected()
            .is_some_and(|instance| cx.global::<Desk>().slot(&instance).is_none());
        if gone {
            self.show(Shelf::Widgets, cx);
        }
    }

    /// What a click does, as opposed to dragging.
    pub(super) fn click(&mut self, target: Target, cx: &mut Context<Self>) {
        match target {
            Target::Widget(instance) => {
                let id = cx
                    .global::<Desk>()
                    .slot(&instance)
                    .map(|slot| slot.id.clone());
                if let Some(id) = id {
                    self.folded = false;
                    let instance = Some(instance);
                    self.show(Shelf::Looks { id, instance }, cx);
                }
            }
            Target::Offer(index) => match self.selected() {
                Some(instance) => self.wear(&instance, index, cx),
                None if self.shelf == Shelf::Widgets => {
                    let id = self.offers[index].slot.id.clone();
                    self.show(Shelf::Looks { id, instance: None }, cx);
                }
                None => {}
            },
        }
    }

    /// Gives a widget on the desktop another look. It moves only if it has to
    /// have another size that doesn't fit where it is.
    fn wear(&mut self, instance: &str, index: usize, cx: &mut Context<Self>) {
        let look = &self.offers[index].slot;
        let desk = cx.global::<Desk>();
        let (Some(slot), Some(widget)) = (desk.slot(instance), desk.manifest(instance)) else {
            return;
        };
        let sizes = match &look.design {
            Some(id) => {
                let mut designs = packages::designs(&widget).into_iter();
                designs
                    .find(|design| design.id == *id)
                    .map_or(Vec::new(), |design| design.sizes)
            }
            None => widget.sizes.clone(),
        };
        let now = desk::size_of(slot, Some(&widget));
        let (others, area) = (
            desk.others(instance, self.screen),
            desk.area(slot, self.screen),
        );
        let here = (slot.x, slot.y);
        let fits = |size: &&Size| Area::new(here, **size, self.screen).fits(&others, self.screen);
        let place = if sizes.contains(&now) {
            Some((now, here))
        } else if let Some(size) = sizes.iter().find(fits) {
            Some((*size, here))
        } else {
            sizes.iter().find_map(|size| {
                let spot = layout::snap((area.left, area.top), *size, &others, self.screen)?;
                Some((*size, spot))
            })
        };
        let Some((size, spot)) = place else {
            return;
        };
        let (design, style) = (look.design.clone(), look.style.clone());
        let before = desk.config.clone();
        self.edit(instance, cx, |slot| {
            (slot.design, slot.style) = (design, style);
            slot.size = Some(size.to_string());
            (slot.x, slot.y) = spot;
        });
        self.remember(before, cx);
        cx.notify();
    }

    /// Runs a widget in the row, on its own terms.
    fn preview(offer: &Offer, index: usize, cx: &mut App) -> anyhow::Result<Entity<Tile>> {
        let style = desk::load_style(&offer.slot, cx)?;
        let (design, files) = desk::wanted_design(&offer.slot, cx);
        let desk = cx.global::<Desk>();
        let package = desk::load_widget(&desk.runtime, &offer.slot.id)?;
        let around = Surroundings {
            swatch: desk.palette.tiles[index % desk.palette.tiles.len()],
            dark: true,
        };
        let widget = desk.runtime.run(
            &format!("preview-{}", offer.slot.id),
            &package,
            design,
            desk::place(offer.size, true, &desk.palette),
            &Default::default(),
        );
        let (size, scale) = (offer.size, offer.scale);
        Ok(cx.new(|cx| {
            let mut tile = Tile::new(widget, size, style, around, files, cx);
            tile.scale = scale;
            tile
        }))
    }

    /// Stops the widgets that are out of view, and starts one that came into
    /// it. One at a time, so that nothing stutters.
    pub(super) fn load_next(&mut self, cx: &mut App) {
        let page = self.page();
        let mut started = false;
        // Looks have the colours they would have on the desktop.
        let slots = &cx.global::<Desk>().config.widgets;
        let selected = self.selected();
        let place = match &self.shelf {
            Shelf::Widgets => None,
            Shelf::Looks { .. } => Some(
                slots
                    .iter()
                    .position(|slot| Some(&slot.instance) == selected.as_ref())
                    .unwrap_or(slots.len()),
            ),
        };
        for (index, offer) in self.offers.iter_mut().enumerate() {
            if !page.contains(&index) {
                (offer.tile, offer.seen) = (None, 0.);
            } else if offer.tile.is_none() && !offer.broken && !started {
                started = true;
                match Self::preview(offer, place.unwrap_or(index), cx) {
                    Ok(tile) => offer.tile = Some(tile),
                    Err(error) => {
                        offer.broken = true;
                        eprintln!("trilith: couldn't show {}: {error:#}", offer.name);
                    }
                }
            }
        }
    }

    /// Moves on what appears. Returns whether there is more to come.
    pub(super) fn appear(&mut self, seconds: f32) -> bool {
        let page = self.page();
        let mut moving = false;
        for offer in &mut self.offers[page] {
            if offer.tile.is_some() {
                offer.seen = (offer.seen + seconds * 6.).min(1.);
            }
            moving |= offer.seen < 1. && !offer.broken;
        }
        moving
    }

    pub(super) fn turn_page(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.first = if forward {
            self.page().end.min(self.offers.len().saturating_sub(1))
        } else {
            self.first
                - self
                    .fitting(self.offers[..self.first].iter().rev())
                    .min(self.first)
        };
        cx.notify();
    }

    pub(super) fn row(&mut self, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let page = self.page();
        let (more_before, more_after) = (page.start > 0, page.end < self.offers.len());
        let arrow = |forward: bool, on: bool, cx: &mut Context<Self>| {
            let shape = if forward {
                "chevron-right"
            } else {
                "chevron-left"
            };
            div()
                .id(shape)
                .w(px(ARROW - 12.))
                .h(px(PREVIEW.1))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .when(on, |arrow| {
                    arrow
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.hover))
                        .child(icon(shape, 18., colors.ink))
                        .on_click(cx.listener(move |this, _, _, cx| this.turn_page(forward, cx)))
                })
        };
        let worn = self.selected().and_then(|instance| {
            let slot = cx.global::<Desk>().slot(&instance)?;
            Some((slot.design.clone(), slot.style.clone()))
        });
        let offers: Vec<_> = page
            .map(|index| {
                let offer = &self.offers[index];
                let (width, height) = (offer.width(), config::height(offer.size) * offer.scale);
                let on = worn.as_ref().is_some_and(|(design, style)| {
                    // A design covers up the style.
                    *design == offer.slot.design && (design.is_some() || *style == offer.slot.style)
                });
                let picture = div()
                    .id(index)
                    .relative()
                    .w(px(width))
                    .h(px(height))
                    .child(
                        div()
                            .size_full()
                            .overflow_hidden()
                            .opacity(offer.seen)
                            .children(offer.tile.clone()),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .occlude()
                            .cursor(CursorStyle::OpenHand)
                            .child(self.grip(index, cx)),
                    )
                    .when(on, |picture| {
                        picture.child(
                            div()
                                .absolute()
                                .inset(px(-6.))
                                .rounded(px(16.))
                                .border_2()
                                .border_color(colors.accent),
                        )
                    });
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().h(px(PREVIEW.1)).flex().items_center().child(picture))
                    .child(
                        div()
                            .mt(px(10.))
                            .max_w(px(width.max(96.)))
                            .truncate()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .when(on, |name| name.text_color(colors.accent))
                            .child(offer.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(colors.quiet)
                            .child(offer.about.clone()),
                    )
            })
            .collect();
        let empty = offers.is_empty();
        let arrows = more_before || more_after;
        let row = div()
            .flex()
            .items_start()
            .when(arrows, |row| row.child(arrow(false, more_before, cx)))
            .child(div().flex().gap(px(BETWEEN)).px(px(6.)).children(offers))
            .when(arrows, |row| row.child(arrow(true, more_after, cx)))
            .when(empty, |row| row.child("No widgets are installed yet"));
        div()
            .flex()
            .flex_col()
            .items_center()
            .p(px(PADDING))
            .rounded(px(24.))
            .bg(colors.back)
            .border_1()
            .border_color(colors.border)
            .occlude()
            .children(self.header(colors, cx))
            .child(row)
            .into_any_element()
    }

    /// Which widget the looks are of, and the way back to all widgets.
    fn header(&self, colors: Colors, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Shelf::Looks { id, instance } = &self.shelf else {
            return None;
        };
        let name = packages::widget(id).map_or(id.clone(), |widget| widget.name);
        let hint = match instance {
            Some(_) => "Click a look to use it",
            None => "Drag the look you want to the desktop",
        };
        Some(
            div()
                .w_full()
                .h(px(HEADER))
                .mt(px(-8.))
                .flex_none()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(24.))
                .child(
                    div()
                        .id("back")
                        .h(px(32.))
                        .pl(px(6.))
                        .pr(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(9.))
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.hover))
                        .child(icon("chevron-left", 16., colors.ink))
                        .child(name)
                        .on_click(cx.listener(|this, _, _, cx| this.show(Shelf::Widgets, cx))),
                )
                .child(
                    div()
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .text_size(px(14.))
                        .text_color(colors.quiet)
                        .child(hint),
                )
                .into_any_element(),
        )
    }

    /// Notices a press on a widget in the row, and where on it.
    pub(super) fn grip(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.weak_entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| {
                window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || event.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    let _ = this.update(cx, |this, _| {
                        this.pressed = Some(Pressed {
                            target: Target::Offer(index),
                            at: at(event.position),
                            grip: at(event.position - bounds.origin),
                        });
                    });
                });
            },
        )
        .size_full()
    }

    pub(super) fn buttons(&self, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let can_undo = cx
            .global::<Desk>()
            .arranging
            .as_ref()
            .is_some_and(|now| !now.history.is_empty());
        let button = |name: &'static str| {
            div()
                .id(name)
                .h(px(36.))
                .px(px(18.))
                .flex()
                .items_center()
                .rounded(px(10.))
                .text_size(px(15.))
                .cursor_pointer()
        };
        let plain = |name| {
            button(name)
                .hover(|style| style.bg(colors.hover))
                .child(name)
        };
        div()
            .flex()
            .gap(px(4.))
            .p(px(5.))
            .rounded(px(15.))
            .bg(colors.back)
            .border_1()
            .border_color(colors.border)
            .occlude()
            .child(
                button("Apply")
                    .bg(colors.accent)
                    .text_color(colors.on_accent)
                    .hover(|style| style.opacity(0.9))
                    .child("Apply")
                    .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))),
            )
            .child(if can_undo {
                plain("Undo").on_click(cx.listener(|this, _, _, cx| this.undo(cx)))
            } else {
                button("Undo").cursor_default().opacity(0.4).child("Undo")
            })
            .child(
                plain("Cancel")
                    .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
            )
            .child(
                div()
                    .id("fold")
                    .size(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.hover))
                    .child(icon(
                        if self.folded {
                            "chevron-up"
                        } else {
                            "chevron-down"
                        },
                        16.,
                        colors.ink,
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.folded = !this.folded;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
