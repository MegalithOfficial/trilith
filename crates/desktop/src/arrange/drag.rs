use super::*;

impl Arrange {
    pub(super) fn pick_up(&mut self, instance: &str, grip: (f32, f32), cx: &mut Context<Self>) {
        let Some(area) = self.area(instance, cx) else {
            return;
        };
        let desk = cx.global::<Desk>();
        self.drag = Some(Drag {
            instance: instance.into(),
            hold: Hold::Move {
                grip,
                spot: desk
                    .slot(instance)
                    .and_then(|slot| Some((desk.screen_of(slot)?.name.clone(), (slot.x, slot.y)))),
            },
            before: cx.global::<Desk>().config.clone(),
        });
        self.landing = Some(frame(&area));
        cx.notify();
    }

    pub(super) fn take_corner(
        &mut self,
        instance: &str,
        corner: Corner,
        position: (f32, f32),
        cx: &mut Context<Self>,
    ) {
        let Some(area) = self.area(instance, cx) else {
            return;
        };
        let (x, y) = position;
        let ends = |far: bool, from: f32, to: f32| if far { (from, to) } else { (to, from) };
        let (fixed_x, moving_x) = ends(corner.right, area.left, area.right);
        let (fixed_y, moving_y) = ends(corner.bottom, area.top, area.bottom);
        self.drag = Some(Drag {
            instance: instance.into(),
            hold: Hold::Resize {
                corner,
                fixed: (fixed_x, fixed_y),
                grip: (x - moving_x, y - moving_y),
            },
            before: cx.global::<Desk>().config.clone(),
        });
        cx.notify();
    }

    pub(super) fn take_out(
        &mut self,
        index: usize,
        grip: (f32, f32),
        position: (f32, f32),
        cx: &mut Context<Self>,
    ) {
        let offer = &self.offers[index];
        let desk = cx.global::<Desk>();
        let before = desk.config.clone();
        let mut config = before.clone();
        let name = new_name(&offer.slot.id, desk);
        config.widgets.push(Slot {
            instance: name.clone(),
            size: Some(offer.size.to_string()),
            ..offer.slot.clone()
        });
        let held = offer.scale / config::scale();
        let held = (grip.0 / held, grip.1 / held);
        let (width, height) = (config::width(offer.size), config::height(offer.size));
        self.shown.insert(
            name.clone(),
            [
                position.0 - grip.0,
                position.1 - grip.1,
                width * offer.scale,
                height * offer.scale,
            ],
        );
        desk::apply(config, cx);
        self.landing = None;
        self.drag = Some(Drag {
            instance: name,
            hold: Hold::Move {
                grip: held,
                spot: None,
            },
            before,
        });
        self.moved(position, cx);
    }

    pub(super) fn moved(&mut self, (x, y): (f32, f32), cx: &mut Context<Self>) {
        self.pointer = (x, y);
        if let Some(pressed) = self.pressed.take() {
            if (x - pressed.at.0).hypot(y - pressed.at.1) < 5. {
                self.pressed = Some(pressed);
            } else {
                match pressed.target {
                    Target::Offer(index) => self.take_out(index, pressed.grip, (x, y), cx),
                    Target::Widget(instance) => {
                        self.pick_up(&instance, pressed.grip, cx);
                        self.moved((x, y), cx);
                    }
                }
            }
            return;
        }
        let Some(drag) = &mut self.drag else {
            const EDGE: f32 = 13.;
            let desk = cx.global::<Desk>();
            let screen = screens::at(&desk.screens, (x, y));
            let enters = screen.is_some_and(|screen| screen.name != self.dock);
            if let Some(screen) = screen.filter(|_| enters) {
                self.dock.clone_from(&screen.name);
                self.away = 300.;
            }
            let under = desk.config.widgets.iter().rev().find(|slot| {
                let shown = self.shown.get(&slot.instance);
                shown.is_some_and(|[left, top, width, height]| {
                    (left - EDGE..left + width + EDGE).contains(&x)
                        && (top - EDGE..top + height + EDGE).contains(&y)
                })
            });
            let under = under.map(|slot| slot.instance.clone());
            if under != self.hovered || enters {
                self.hovered = under;
                cx.notify();
            }
            return;
        };
        let desk = cx.global::<Desk>();
        let Some(slot) = desk.slot(&drag.instance).cloned() else {
            return;
        };
        let size = desk::size_of(&slot, desk.manifest(&slot.instance).as_deref());
        match &mut drag.hold {
            Hold::Move { grip, spot } => {
                *spot = screens::at(&desk.screens, (x, y)).and_then(|screen| {
                    let others = desk.others(&drag.instance, screen);
                    let (left, top) = screen.origin();
                    let corner = (x - grip.0 - left, y - grip.1 - top);
                    let spot = layout::snap(corner, size, &others, screen.size())?;
                    Some((screen.name.clone(), spot))
                });
            }
            Hold::Resize {
                corner,
                fixed,
                grip,
            } => {
                let Some(screen) = desk.screen_of(&slot) else {
                    return;
                };
                let others = desk.others(&drag.instance, screen);
                let wanted = (
                    (x - grip.0 - fixed.0) * if corner.right { 1. } else { -1. },
                    (y - grip.1 - fixed.1) * if corner.bottom { 1. } else { -1. },
                );
                let sizes = desk
                    .open
                    .get(&drag.instance)
                    .map_or(&[][..], |open| &open.sizes);
                let away = |size: Size| {
                    (layout::width(size) - wanted.0).hypot(layout::height(size) - wanted.1)
                };
                let best = sizes
                    .iter()
                    .filter_map(|to| {
                        let spot = layout::stretch(
                            (slot.x, slot.y),
                            size,
                            *to,
                            corner.right,
                            corner.bottom,
                        )?;
                        let fits = Area::new(spot, *to, screen.size()).fits(&others, screen.size());
                        (fits || *to == size).then_some((*to, spot))
                    })
                    .min_by(|one, other| away(one.0).total_cmp(&away(other.0)));
                if let Some((to, spot)) = best
                    && to != size
                {
                    let instance = drag.instance.clone();
                    self.edit(&instance, cx, |slot| {
                        slot.size = Some(to.to_string());
                        (slot.x, slot.y) = spot;
                    });
                }
            }
        }
        cx.notify();
    }

    pub(super) fn edit(&self, instance: &str, cx: &mut App, change: impl FnOnce(&mut Slot)) {
        let mut config = cx.global::<Desk>().config.clone();
        let mut slots = config.widgets.iter_mut();
        if let Some(slot) = slots.find(|slot| slot.instance == instance) {
            change(slot);
        }
        desk::apply(config, cx);
    }

    pub(super) fn let_go(&mut self, cx: &mut Context<Self>) {
        if let Some(pressed) = self.pressed.take() {
            self.click(pressed.target, cx);
        }
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag.hold {
            Hold::Move {
                spot: Some((name, spot)),
                ..
            } => {
                let desk = cx.global::<Desk>();
                let screen = desk.screens.iter().find(|screen| screen.name == name);
                let mut slot = desk.slot(&drag.instance).cloned();
                if let (Some(slot), Some(screen)) = (&mut slot, screen) {
                    desk.put(slot, screen, spot);
                }
                if let Some(moved) = slot {
                    self.edit(&drag.instance, cx, |slot| *slot = moved);
                }
            }
            Hold::Move { spot: None, .. } => desk::apply(drag.before.clone(), cx),
            Hold::Resize { .. } => {}
        }
        self.landing = None;
        self.remember(drag.before, cx);
        cx.notify();
    }
}
