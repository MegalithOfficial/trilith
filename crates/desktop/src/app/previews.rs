//! Widgets that run only to be looked at in the window.

use super::{Shell, Tab};
use crate::{
    config::Slot,
    desk::looks::{self, Preview},
    tile::Tile,
};
use gpui::{Context, Entity};
use std::collections::HashMap;

type Wanted = (Slot, Option<String>, Preview);

#[derive(Default)]
struct Place {
    shown: Option<Entity<Tile>>,
    /// Takes over once it has something to show, so that nothing blinks.
    next: Option<Entity<Tile>>,
    /// What the latest of them was made for.
    made: Option<Wanted>,
    wanted: Option<Wanted>,
    problem: Option<String>,
}

/// The widgets in view, by where they are.
#[derive(Default)]
pub struct Previews {
    places: HashMap<String, Place>,
    /// Where they are asked for, from first to last.
    order: Vec<String>,
}

impl Previews {
    pub fn begin(&mut self) {
        self.order.clear();
    }

    /// What there is to show at the moment. `usual` is the style of widgets
    /// that have none of their own.
    pub fn get(
        &mut self,
        place: String,
        slot: &Slot,
        usual: &str,
        how: Preview,
        cx: &mut Context<Shell>,
    ) -> Option<Entity<Tile>> {
        // Where it is and what it is called don't show.
        let mut slot = Slot {
            instance: String::new(),
            ..slot.clone()
        };
        (slot.x, slot.y, slot.size) = (0, 0, None);
        let entry = self.places.entry(place.clone()).or_default();
        entry.wanted = Some((slot, Some(usual.to_owned()), how));
        if let Some(next) = entry.next.take_if(|next| next.read(cx).is_ready()) {
            entry.shown = Some(next);
        }
        self.order.push(place);
        entry.shown.clone()
    }

    pub fn problem(&self, place: &str) -> Option<&str> {
        self.places.get(place)?.problem.as_deref()
    }

    /// Stops what isn't in view any more and starts one that is. Returns
    /// whether there are others to start.
    pub fn end(&mut self, cx: &mut Context<Shell>) -> bool {
        self.places.retain(|place, _| self.order.contains(place));
        let mut started = false;
        for place in &self.order {
            let entry = self.places.get_mut(place).expect("it was just asked for");
            if entry.made == entry.wanted {
                continue;
            }
            if started {
                return true;
            }
            started = true;
            entry.made = entry.wanted.clone();
            let Some((slot, _, how)) = &entry.wanted else {
                continue;
            };
            match looks::preview(slot, *how, cx) {
                Ok(tile) => {
                    entry.problem = None;
                    cx.observe(&tile, |shell, _, cx| {
                        if shell.tab == Tab::Installed {
                            cx.notify();
                        }
                    })
                    .detach();
                    entry.next = Some(tile);
                }
                Err(error) => {
                    eprintln!("trilith: couldn't show {}: {error:#}", slot.id);
                    entry.problem = Some(format!("{error:#}"));
                    cx.notify();
                    (entry.shown, entry.next) = (None, None);
                }
            }
        }
        false
    }
}
