use super::Shell;
use crate::{
    config::Slot,
    desk::{
        self, Desk,
        looks::{self, Preview},
    },
    tile::Tile,
};
use gpui::{Context, Entity};
use std::collections::{HashMap, HashSet};

/// A widget and its design.
type Program = (String, Option<String>);
type Wanted = (Slot, Option<String>, Preview);

#[derive(Default)]
struct Place {
    shown: Option<Entity<Tile>>,
    next: Option<Entity<Tile>>,
    made: Option<Wanted>,
    wanted: Option<Wanted>,
    problem: Option<String>,
}

#[derive(Default)]
pub struct Previews {
    places: HashMap<String, Place>,
    order: Vec<String>,
    compiling: HashSet<Program>,
    compiled: HashSet<Program>,
}

impl Previews {
    pub fn begin(&mut self) {
        self.order.clear();
    }

    pub fn get(
        &mut self,
        place: String,
        slot: &Slot,
        usual: &str,
        how: Preview,
        cx: &mut Context<Shell>,
    ) -> Option<Entity<Tile>> {
        let mut slot = Slot {
            instance: String::new(),
            ..slot.clone()
        };
        (slot.x, slot.y, slot.size) = (0, 0, None);
        let entry = self.places.entry(place.clone()).or_default();
        entry.wanted = Some((slot, Some(usual.to_owned()), how));
        if let (Some((made, _, before)), Some((wanted, ..))) = (&mut entry.made, &entry.wanted)
            && made == wanted
            && before.scale != how.scale
        {
            before.scale = how.scale;
            for tile in [&entry.shown, &entry.next].into_iter().flatten() {
                tile.update(cx, |tile, cx| tile.set_scale(how.scale, cx));
            }
        }
        if let Some(next) = entry.next.take_if(|next| next.read(cx).is_ready()) {
            entry.shown = Some(next);
        }
        self.order.push(place);
        entry.shown.clone()
    }

    pub fn problem(&self, place: &str) -> Option<&str> {
        self.places.get(place)?.problem.as_deref()
    }

    /// Compiling takes long enough to see the window stop.
    fn compile(&mut self, cx: &mut Context<Shell>) {
        for place in self.places.values() {
            let Some((slot, ..)) = &place.wanted else {
                continue;
            };
            let program = (slot.id.clone(), slot.design.clone());
            if self.compiled.contains(&program) || !self.compiling.insert(program.clone()) {
                continue;
            }
            let runtime = cx.global::<Desk>().runtime.clone();
            let compiling = cx.background_executor().spawn(async move {
                desk::compile(&runtime, &program.0, program.1.as_deref());
                program
            });
            cx.spawn(async move |this, cx| {
                let program = compiling.await;
                let _ = this.update(cx, |shell, cx| {
                    shell.previews.compiled.insert(program);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// Returns whether there are others to start.
    pub fn end(&mut self, cx: &mut Context<Shell>) -> bool {
        self.places.retain(|place, _| self.order.contains(place));
        self.compile(cx);
        let mut started = false;
        for place in &self.order {
            let entry = self.places.get_mut(place).expect("it was just asked for");
            if entry.made == entry.wanted {
                continue;
            }
            let Some((slot, _, how)) = &entry.wanted else {
                continue;
            };
            let program = (slot.id.clone(), slot.design.clone());
            if !self.compiled.contains(&program) {
                continue;
            }
            if started {
                return true;
            }
            started = true;
            entry.made = entry.wanted.clone();
            match looks::preview(slot, *how, cx) {
                Ok(tile) => {
                    entry.problem = None;
                    cx.observe(&tile, |_, _, cx| cx.notify()).detach();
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
