use super::{Shell, motion::FADE};
use crate::{config, desk::Desk, tile::Tile};
use gpui::{Context, Div, Entity, EntityId, Subscription, div, prelude::*, px};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

/// The widgets of the desktop, shown in the window without running them again.
#[derive(Default)]
pub struct Mirrors {
    places: HashMap<String, Mirror>,
    used: HashSet<String>,
}

struct Mirror {
    of: EntityId,
    tile: Entity<Tile>,
    /// How it looked before its style or design changed.
    before: Option<(Entity<Tile>, Instant)>,
    _following: Subscription,
}

impl Mirrors {
    pub fn begin(&mut self) {
        self.used.clear();
    }

    pub fn end(&mut self, keep: bool) {
        if !keep {
            self.places.retain(|place, _| self.used.contains(place));
        }
    }

    pub fn get(
        &mut self,
        place: &str,
        instance: &str,
        scale: f32,
        fades: bool,
        cx: &mut Context<Shell>,
    ) -> Option<Div> {
        let real = cx.global::<Desk>().open.get(instance)?.tile.clone();
        self.used.insert(place.into());
        if self
            .places
            .get(place)
            .is_none_or(|now| now.of != real.entity_id())
        {
            let tile = twin(&real, false, cx);
            let _following = cx.observe(&real, |_, _, cx| cx.notify());
            let mirror = Mirror {
                of: real.entity_id(),
                tile,
                before: None,
                _following,
            };
            self.places.insert(place.into(), mirror);
        }
        let mirror = self.places.get_mut(place)?;
        let dressed = real.read(cx).dressed != mirror.tile.read(cx).dressed;
        if dressed {
            let still = twin(&mirror.tile, true, cx);
            mirror.before = fades.then(|| (still, Instant::now()));
        }
        if dressed || real.read(cx).size != mirror.tile.read(cx).size {
            mirror.tile.update(cx, |tile, cx| tile.follow(&real, cx));
        }
        let share = mirror
            .before
            .as_ref()
            .map(|(_, since)| since.elapsed().as_secs_f32() / FADE);
        if share.is_some_and(|share| share >= 1.) {
            mirror.before = None;
        }
        let size = mirror.tile.read(cx).size;
        let piece = |tile: &Entity<Tile>, opacity: f32, cx: &mut Context<Shell>| {
            tile.update(cx, |tile, cx| tile.set_scale(scale, cx));
            let size = tile.read(cx).size;
            div()
                .absolute()
                .left_0()
                .top_0()
                .w(px(config::width(size) * scale))
                .h(px(config::height(size) * scale))
                .opacity(opacity)
                .child(tile.clone())
        };
        let before = mirror.before.clone();
        let before = before.map(|(tile, _)| piece(&tile, 1., cx));
        let now = piece(&mirror.tile, share.map_or(1., |share| share.min(1.)), cx);
        Some(
            div()
                .relative()
                .w(px(config::width(size) * scale))
                .h(px(config::height(size) * scale))
                .children(before)
                .child(now),
        )
    }

    pub fn moves(&self) -> bool {
        self.places.values().any(|mirror| mirror.before.is_some())
    }
}

fn twin(tile: &Entity<Tile>, stays: bool, cx: &mut Context<Shell>) -> Entity<Tile> {
    let tile = tile.clone();
    cx.new(|cx| Tile::twin(&tile, stays, cx))
}
