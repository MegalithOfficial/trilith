use super::*;

impl Arrange {
    pub(super) fn advance(&mut self, window: &Window, cx: &App) -> Vec<(String, [f32; 4], Area)> {
        let now = Instant::now();
        let seconds = self
            .last
            .map_or(0., |last| (now - last).as_secs_f32().min(1. / 30.));
        let desk = cx.global::<Desk>();
        let held = self.drag.as_ref();
        let mut moving = false;
        let mut frames = Vec::new();
        for slot in &desk.config.widgets {
            let Some(area) = desk.placed(slot) else {
                continue;
            };
            let mut target = frame(&area);
            let shown = self.shown.entry(slot.instance.clone()).or_insert(target);
            if let Some(Drag {
                instance,
                hold: Hold::Move { grip, .. },
                ..
            }) = held
                && *instance == slot.instance
            {
                let (x, y) = self.pointer;
                for (index, grip) in [grip.0, grip.1].into_iter().enumerate() {
                    moving |= ease(&mut shown[index + 2], target[index + 2], seconds);
                    target[index] = [x, y][index] - grip * shown[index + 2] / target[index + 2];
                    shown[index] = target[index];
                }
            } else {
                moving |= ease_all(shown, target, seconds);
            }
            frames.push((slot.instance.clone(), *shown, area));
        }
        self.shown
            .retain(|name, _| frames.iter().any(|(other, ..)| other == name));
        frames.sort_by_key(|(name, ..)| held.is_some_and(|drag| drag.instance == *name));

        let away = self.folded || self.drag.is_some() || self.done;
        moving |= ease(&mut self.away, f32::from(u8::from(away)) * 300., seconds);

        if let Some(Drag {
            instance,
            hold: Hold::Move { spot, .. },
            ..
        }) = &self.drag
        {
            let size = desk
                .slot(instance)
                .map(|slot| desk::size_of(slot, desk.manifest(instance).as_deref()));
            let target = spot.as_ref().zip(size).and_then(|((name, spot), size)| {
                let screen = desk.screens.iter().find(|screen| screen.name == *name)?;
                let area = Area::new(*spot, size, screen.size());
                Some(frame(&area.shifted(screen.origin())))
            });
            match (&mut self.landing, target) {
                (Some(landing), Some(target)) => moving |= ease_all(landing, target, seconds),
                (landing, target) => *landing = target,
            }
        }
        moving |= self.appear(seconds);
        self.last = moving.then_some(now);
        if moving {
            window.request_animation_frame();
        }
        frames
    }

    pub(super) fn guides(&self, color: gpui::Hsla, cx: &App) -> Vec<AnyElement> {
        let Some(drag) = &self.drag else {
            return Vec::new();
        };
        let desk = cx.global::<Desk>();
        let Some(slot) = desk.slot(&drag.instance) else {
            return Vec::new();
        };
        let (name, spot) = match &drag.hold {
            Hold::Move { spot: None, .. } => return Vec::new(),
            Hold::Move {
                spot: Some((name, spot)),
                ..
            } => (Some(name), *spot),
            Hold::Resize { .. } => (None, (slot.x, slot.y)),
        };
        let screen = match name {
            Some(name) => desk.screens.iter().find(|screen| screen.name == *name),
            None => desk.screen_of(slot),
        };
        let Some(screen) = screen else {
            return Vec::new();
        };
        let size = desk::size_of(slot, desk.manifest(&slot.instance).as_deref());
        let area = Area::new(spot, size, screen.size());
        let (left, top) = screen.origin();
        const PAST: f32 = 24.;
        let guides = layout::guides(&area, &desk.others(&drag.instance, screen));
        let line = |guide: layout::Guide| {
            let (from, length) = (guide.from - PAST, guide.to - guide.from + 2. * PAST);
            let line = div().absolute().bg(color);
            if guide.upright {
                line.left(px(left + guide.at - 0.5))
                    .top(px(top + from))
                    .w(px(1.))
                    .h(px(length))
            } else {
                line.left(px(left + from))
                    .top(px(top + guide.at - 0.5))
                    .w(px(length))
                    .h(px(1.))
            }
            .into_any_element()
        };
        guides.into_iter().map(line).collect()
    }

    pub(super) fn widget(
        &self,
        (instance, [left, top, width, height], area): (String, [f32; 4], Area),
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let desk = cx.global::<Desk>();
        let open = desk.open.get(&instance)?;
        let size = desk::size_of(desk.slot(&instance)?, open.manifest.as_deref());
        let held = self
            .drag
            .as_ref()
            .filter(|drag| drag.instance == instance)
            .map(|drag| &drag.hold);
        let chosen = self.selected().as_ref() == Some(&instance);
        let resizing = matches!(held, Some(Hold::Resize { .. }));
        let active = !self.done
            && (resizing || (self.drag.is_none() && self.hovered.as_ref() == Some(&instance)));
        let corners = if active && open.sizes.len() > 1 {
            &CORNERS[..]
        } else {
            &[]
        };
        let [_, _, full_width, full_height] = frame(&area);
        let radius = open.tile.read(cx).radius();
        // Its shadow has to reach past it otherwise.
        let is_resizing = width != full_width || height != full_height;
        let tile = open.tile.clone();
        let press = instance.clone();
        let origin = self.origin;
        Some(
            div()
                .id(SharedString::from(format!("widget {instance}")))
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .occlude()
                .child(
                    div()
                        .size_full()
                        .when(is_resizing, |clip| clip.overflow_hidden())
                        .child(
                            div()
                                .w(px(full_width))
                                .h(px(full_height))
                                .child(tile.clone()),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .cursor(if held.is_some() {
                            CursorStyle::ClosedHand
                        } else {
                            CursorStyle::OpenHand
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &gpui::MouseDownEvent, _, _| {
                                let (x, y) = shared(event.position, origin);
                                this.pressed = Some(Pressed {
                                    target: Target::Widget(press.clone()),
                                    at: (x, y),
                                    grip: (x - left, y - top),
                                });
                            }),
                        ),
                )
                .when(!self.done, |widget| {
                    let frame = |inset: f32| div().absolute().inset(px(inset)).border_1();
                    widget.child(if active || chosen {
                        frame(-5.)
                            .rounded(px(round::around(radius, 5.)))
                            .border_2()
                            .border_color(colors.accent)
                    } else {
                        frame(-6.)
                            .rounded(px(round::around(radius, 6.)))
                            .border_color(gpui::black().opacity(0.35))
                            .child(
                                frame(0.)
                                    .rounded(px(round::around(radius, 5.)))
                                    .border_color(gpui::white().opacity(0.6)),
                            )
                    })
                })
                .children(corners.iter().map(|corner| {
                    let (corner, instance) = (*corner, instance.clone());
                    let place = |far: bool, length: f32| px(if far { length - 9. } else { -13. });
                    div()
                        .absolute()
                        .left(place(corner.right, width))
                        .top(place(corner.bottom, height))
                        .size(px(22.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .occlude()
                        .cursor(if corner.right == corner.bottom {
                            CursorStyle::ResizeUpLeftDownRight
                        } else {
                            CursorStyle::ResizeUpRightDownLeft
                        })
                        .child(
                            div()
                                .size(px(12.))
                                .rounded_full()
                                .bg(rgb(0xffffff))
                                .border_2()
                                .border_color(colors.accent),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                                let position = shared(event.position, origin);
                                this.take_corner(&instance, corner, position, cx);
                                cx.stop_propagation();
                            }),
                        )
                }))
                .when(active, |widget| {
                    let label = div()
                        .absolute()
                        .bottom(px(10.))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .px(px(10.))
                                .py(px(3.))
                                .rounded_full()
                                .bg(colors.back)
                                .text_color(colors.ink)
                                .text_size(px(13.))
                                .child(size.to_string()),
                        );
                    widget
                        .when(resizing, |widget| widget.child(label))
                        .when(!resizing, |widget| {
                            widget.child(
                                div()
                                    .id("remove")
                                    .absolute()
                                    .right(px(8.))
                                    .top(px(8.))
                                    .size(px(26.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .occlude()
                                    .cursor_pointer()
                                    .bg(colors.back)
                                    .border_1()
                                    .border_color(colors.border)
                                    .child(icon("x", 14., colors.ink))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove(&instance, cx);
                                    })),
                            )
                        })
                })
                .into_any_element(),
        )
    }
}
