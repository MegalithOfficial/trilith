mod details;
mod develop;
mod discover;
mod frame;
mod icons;
mod list;
mod previews;

use crate::packages::update::{self, Version};
use crate::{
    arrange,
    config::{Slot, Value},
    desk::{
        self, Desk,
        looks::{self, Look},
    },
    packages::{
        self,
        bundle::{self, Kind},
    },
    ui::{self, Colors, input::TextInput},
};
use anyhow::Context as _;
use develop::Develop;
pub use develop::{BENCH, answer_bench};
use discover::Discover;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, RenderImage, ScrollHandle,
    SharedString, Subscription, Task, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, size,
};
use icons::Icons;
use previews::Previews;
use std::{collections::BTreeSet, path::Path, rc::Rc, sync::Arc, time::Duration};
use trilith_runtime::{Manifest, Setting};

/// The wallpaper behind the widget. It covers this much at most.
const PICTURE: u32 = 1600;

struct Item {
    manifest: Arc<Manifest>,
    /// The repository it was published in, if it was.
    repository: Option<String>,
    looks: Vec<Look>,
}

#[derive(Clone, Debug, PartialEq)]
enum Page {
    /// A widget on the desktop, by its instance.
    Placed(String),
    /// One that is only installed, by its id.
    Stored(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Installed,
    Discover,
    Develop,
}

pub struct Shell {
    items: Vec<Item>,
    page: Option<Page>,
    tab: Tab,
    discover: Discover,
    develop: Develop,
    icons: Option<Icons>,
    /// What the page shows. The desktop stays as it is until people say so.
    draft: Option<Slot>,
    /// The same widget on the desktop, when the draft was last like it.
    base: Option<Slot>,
    slow: bool,
    filter: Entity<TextInput>,
    previews: Previews,
    picture: Option<Arc<RenderImage>>,
    /// The settings one types into: name, label, note.
    fields: Vec<(String, SharedString, SharedString, Entity<TextInput>)>,
    flipped: Option<String>,
    applying: Option<BTreeSet<String>>,
    uninstalling: bool,
    problem: Option<SharedString>,
    newer: Option<Version>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    _tasks: [Task<()>; 3],
    _following: [Subscription; 3],
}

/// Shows the window, on the page of a widget on the desktop if one is given.
pub fn open(instance: Option<&str>, cx: &mut App) {
    let page = instance.map(|instance| Page::Placed(instance.into()));
    if let Some(window) = cx.global::<Desk>().app {
        let shown = window.update(cx, |shell, window, cx| {
            if let Some(page) = page.clone() {
                shell.tab = Tab::Installed;
                shell.turn_to(page, cx);
            }
            window.activate_window();
        });
        if shown.is_ok() {
            return;
        }
    }
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Trilith".into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1180.), px(780.)),
            cx,
        ))),
        window_min_size: Some(size(px(860.), px(600.))),
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("dev.megalith.Trilith".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        cx.new(|cx| Shell::new(page, window, cx))
    });
    cx.spawn(async move |cx| match opened.await {
        Ok(window) => cx.update(|cx| cx.global_mut::<Desk>().app = Some(window)),
        Err(error) => eprintln!("trilith: couldn't open the window: {error:#}"),
    })
    .detach();
}

fn picture(path: &Path) -> anyhow::Result<RenderImage> {
    let picture = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .with_context(|| format!("couldn't read {}", path.display()))?;
    Ok(for_screen(picture))
}

/// Makes a picture ready to be drawn, and no larger than it is worth.
fn for_screen(picture: image::DynamicImage) -> RenderImage {
    let mut picture = if picture.width() > PICTURE {
        picture.thumbnail(PICTURE, u32::MAX).to_rgba8()
    } else {
        picture.to_rgba8()
    };
    // GPUI expects BGRA.
    for pixel in picture.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    RenderImage::new(vec![image::Frame::new(picture)])
}

impl Shell {
    fn new(page: Option<Page>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reading = cx.background_executor().spawn(async {
            let (path, _) = desk::wallpaper::current()?;
            picture(&path)
                .inspect_err(|error| eprintln!("trilith: {error:#}"))
                .ok()
        });
        let painting = cx.spawn(async move |this, cx| {
            if let Some(picture) = reading.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.picture = Some(Arc::new(picture));
                    cx.notify();
                });
            }
        });
        // How much memory widgets use, and whether they run, changes quietly.
        let ticking = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let update = this.update(cx, |shell, cx| {
                    if shell.tab == Tab::Installed {
                        cx.notify();
                    }
                });
                if update.is_err() {
                    return;
                }
            }
        });
        let looking = if cx.global::<Desk>().config.updates {
            let asking = cx.background_executor().spawn(async { update::newer() });
            cx.spawn(async move |this, cx| match asking.await {
                Ok(newer) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.newer = newer;
                        cx.notify();
                    });
                }
                Err(error) => eprintln!("trilith: couldn't look for a new version: {error:#}"),
            })
        } else {
            Task::ready(())
        };
        let filter = cx.new(|cx| {
            let mut input = TextInput::new(cx);
            input.placeholder = "Search".into();
            input.stays = true;
            input
        });
        let following = [
            cx.observe(&filter, |_, _, cx| cx.notify()),
            cx.observe_global::<Desk>(|shell, cx| shell.check_page(cx)),
            cx.observe_window_activation(window, |shell, window, cx| {
                if window.is_window_active() {
                    shell.reload(cx);
                }
            }),
        ];
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut shell = Self {
            items: Vec::new(),
            page: None,
            tab: Tab::Installed,
            discover: Discover::default(),
            develop: Develop::default(),
            icons: None,
            draft: None,
            base: None,
            slow: false,
            filter,
            previews: Previews::default(),
            picture: None,
            fields: Vec::new(),
            flipped: None,
            applying: None,
            uninstalling: false,
            problem: None,
            newer: None,
            focus,
            scroll: ScrollHandle::new(),
            _tasks: [painting, ticking, looking],
            _following: following,
        };
        shell.reload(cx);
        if let Some(page) = page {
            shell.turn_to(page, cx);
        }
        shell
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.items = packages::widgets()
            .into_iter()
            .map(|manifest| Item {
                looks: looks::looks(&manifest, cx),
                repository: bundle::origin(&bundle::find(Kind::Widget, &manifest.id, None))
                    .map(|origin| origin.repository)
                    .filter(|repository| !repository.is_empty()),
                manifest: Arc::new(manifest),
            })
            .collect();
        self.check_page(cx);
    }

    /// The widgets on the desktop, then the others.
    fn pages(&self, cx: &App) -> Vec<Page> {
        let placed = &cx.global::<Desk>().config.widgets;
        let others = self.items.iter().map(|item| &item.manifest.id);
        placed
            .iter()
            .map(|slot| Page::Placed(slot.instance.clone()))
            .chain(
                others
                    .filter(|id| !placed.iter().any(|slot| slot.id == **id))
                    .map(|id| Page::Stored(id.clone())),
            )
            .collect()
    }

    fn matches(&self, texts: &[&str], cx: &App) -> bool {
        let wanted = self.filter.read(cx).text().to_lowercase();
        let texts = texts.join("\n").to_lowercase();
        wanted.split_whitespace().all(|word| texts.contains(word))
    }

    /// Goes elsewhere when the page is about something that is gone.
    fn check_page(&mut self, cx: &mut Context<Self>) {
        let pages = self.pages(cx);
        cx.notify();
        if self.page.as_ref().is_some_and(|page| pages.contains(page)) {
            self.follow(cx);
            return;
        }
        // Whatever was just added or taken away is still what it is about.
        let id = self.draft.as_ref().map(|slot| slot.id.clone());
        let same = pages.iter().find(|page| match page {
            Page::Placed(name) => {
                let slot = cx.global::<Desk>().slot(name);
                slot.map(|slot| &slot.id) == id.as_ref()
            }
            Page::Stored(other) => Some(other) == id.as_ref(),
        });
        match same.or(pages.first()).cloned() {
            Some(page) => self.turn_to(page, cx),
            None => self.page = None,
        }
    }

    /// Takes over what changed on the desktop meanwhile.
    fn follow(&mut self, cx: &App) {
        let Some(Page::Placed(name)) = &self.page else {
            return;
        };
        let now = cx.global::<Desk>().slot(name).cloned();
        if now == self.base {
            return;
        }
        let looks = |slot: &Slot| {
            (
                slot.design.clone(),
                slot.style.clone(),
                slot.size.clone(),
                slot.settings.clone(),
            )
        };
        match (&now, &mut self.draft) {
            (Some(now), Some(draft)) if self.base.as_ref().map(looks) == Some(looks(now)) => {
                (draft.x, draft.y) = (now.x, now.y);
            }
            _ => self.draft = now.clone(),
        }
        self.base = now;
    }

    fn turn_to(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page.as_ref() == Some(&page) {
            return;
        }
        // What is taken off the desktop comes back as it was.
        self.draft = match &page {
            Page::Placed(name) => cx.global::<Desk>().slot(name).cloned(),
            Page::Stored(id) => {
                let before = self.draft.take().filter(|draft| draft.id == *id);
                Some(before.unwrap_or_else(|| Slot::new(id, (0, 0))))
            }
        };
        self.base = match &page {
            Page::Placed(_) => self.draft.clone(),
            Page::Stored(_) => None,
        };
        self.page = Some(page);
        self.flipped = None;
        self.applying = None;
        self.uninstalling = false;
        self.problem = None;
        self.scroll.set_offset(Default::default());
        self.fields = self.make_fields(cx);
        cx.notify();
    }

    /// The widget the page is about, as people have it there.
    fn slot(&self) -> Option<&Slot> {
        self.page.as_ref().and(self.draft.as_ref())
    }

    /// Whether the page shows it differently than the desktop.
    fn is_changed(&self, manifest: &Manifest) -> bool {
        let (Some(draft), Some(base)) = (&self.draft, &self.base) else {
            return false;
        };
        let size = |slot| desk::size_of(slot, Some(manifest));
        let mut settings = manifest.settings.keys();
        (&draft.design, &draft.style) != (&base.design, &base.style)
            || size(draft) != size(base)
            || settings.any(|name| {
                looks::setting(manifest, draft, name) != looks::setting(manifest, base, name)
            })
    }

    /// The widgets on the desktop of the same kind as the one on the page.
    fn alike(&self, cx: &App) -> Vec<Slot> {
        let id = self.slot().map(|slot| slot.id.as_str());
        let slots = cx.global::<Desk>().config.widgets.iter();
        slots
            .filter(|slot| Some(slot.id.as_str()) == id)
            .cloned()
            .collect()
    }

    /// Makes widgets on the desktop look like the one on the page. Those
    /// without room for its size keep theirs, if the look can fill it.
    fn apply(&mut self, names: &BTreeSet<String>, cx: &mut Context<Self>) {
        let Some(draft) = self.draft.clone() else {
            return;
        };
        // It isn't the settings file that counts at the moment.
        if cx.global::<Desk>().arranging.is_some() {
            return;
        }
        let Some(item) = self.item(&draft.id) else {
            return;
        };
        let wanted = desk::size_of(&draft, Some(&item.manifest));
        let look = item.looks.iter().find(|look| look.is_on(&draft));
        let sizes = look.map_or(item.manifest.sizes.clone(), |look| look.sizes.clone());
        // One after the other, as each may take room from the next.
        for name in names {
            let size = desk::room(name, &[wanted], cx).or_else(|| desk::room(name, &sizes, cx));
            let Some(size) = size else {
                continue;
            };
            desk::edit_slot(name, cx, |slot| {
                slot.design.clone_from(&draft.design);
                slot.style.clone_from(&draft.style);
                slot.settings.clone_from(&draft.settings);
                slot.size = Some(size.to_string());
            });
        }
        self.applying = None;
        self.follow(cx);
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.draft = self.base.clone();
        self.applying = None;
        cx.notify();
    }

    fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.manifest.id == id)
    }

    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Slot)) {
        if let Some(draft) = &mut self.draft {
            change(draft);
        }
        cx.notify();
    }

    fn make_fields(
        &self,
        cx: &mut Context<Self>,
    ) -> Vec<(String, SharedString, SharedString, Entity<TextInput>)> {
        let item = self.slot().and_then(|slot| self.item(&slot.id));
        let Some(manifest) = item.map(|item| item.manifest.clone()) else {
            return Vec::new();
        };
        let settings = manifest.settings.iter();
        let typed = settings.filter(|(_, setting)| {
            setting.choices.is_empty()
                && !matches!(Setting::from(&setting.default), Setting::Toggle(_))
        });
        typed
            .map(|(name, setting)| {
                let input = cx.new(TextInput::new);
                let (this, name_) = (cx.weak_entity(), name.clone());
                input.update(cx, |input, _| {
                    input.on_submit = Some(Rc::new(move |text, cx| {
                        let _ = this.update(cx, |shell, cx| shell.submit(&name_, text, cx));
                    }));
                });
                (
                    name.clone(),
                    setting.label.clone().into(),
                    setting.note.clone().into(),
                    input,
                )
            })
            .collect()
    }

    fn submit(&mut self, name: &str, text: String, cx: &mut Context<Self>) {
        let now = self.slot().and_then(|slot| {
            let item = self.item(&slot.id)?;
            looks::setting(&item.manifest, slot, name)
        });
        if let Some(value) = now.and_then(|now| looks::typed(&now, text)) {
            self.set(name, value, cx);
        }
    }

    fn set(&mut self, name: &str, value: Value, cx: &mut Context<Self>) {
        self.change(cx, |slot| {
            slot.settings.insert(name.into(), value);
        });
    }

    /// Puts the widget on the desktop, where people can then drag it.
    fn add(&mut self, cx: &mut Context<Self>) {
        if let Some(slot) = self.draft.clone() {
            cx.defer(move |cx| arrange::open_with(Some(slot), cx));
        }
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        let Some(Page::Placed(name)) = self.page.clone() else {
            return;
        };
        if cx.global::<Desk>().arranging.is_none() {
            desk::edit(cx, |config| {
                config.widgets.retain(|slot| slot.instance != name);
            });
        }
        self.check_page(cx);
    }

    /// Deletes the widget with its designs, and all of its kind on the desktop.
    fn uninstall(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.slot().map(|slot| slot.id.clone()) else {
            return;
        };
        if cx.global::<Desk>().arranging.is_some() {
            return;
        }
        self.uninstalling = false;
        if let Err(error) = packages::uninstall(&id) {
            self.problem = Some(format!("It couldn't be uninstalled: {error:#}").into());
            cx.notify();
            return;
        }
        if cx
            .global::<Desk>()
            .config
            .widgets
            .iter()
            .any(|slot| slot.id == id)
        {
            desk::edit(cx, |config| config.widgets.retain(|slot| slot.id != id));
        }
        self.draft = None;
        self.reload(cx);
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.control && key.key == "f" {
            self.filter.read(cx).focus_handle(cx).focus(window, cx);
            return;
        }
        if key.modifiers.control && key.key == "w" {
            window.remove_window();
            return;
        }
        if !self.focus.is_focused(window) {
            return;
        }
        let step = match key.key.as_str() {
            "down" => 1,
            "up" => -1,
            "escape" => {
                if self.tab == Tab::Discover {
                    self.leave_listing();
                }
                self.uninstalling = false;
                self.applying = None;
                cx.notify();
                return;
            }
            _ => return,
        };
        if self.tab != Tab::Installed {
            return;
        }
        let pages = self.pages(cx);
        let at = pages
            .iter()
            .position(|page| Some(page) == self.page.as_ref());
        let next = at.unwrap_or(0) as isize + step;
        if let Some(page) = usize::try_from(next).ok().and_then(|next| pages.get(next)) {
            self.turn_to(page.clone(), cx);
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::of(window);
        for (name, _, _, input) in &self.fields {
            let now = self.slot().and_then(|slot| {
                let item = self.item(&slot.id)?;
                looks::setting(&item.manifest, slot, name)
            });
            let now = match now {
                Some(Setting::Text(text)) => text,
                Some(Setting::Number(number)) => number.to_string(),
                _ => String::new(),
            };
            input.update(cx, |input, _| input.placeholder = now.into());
        }
        if self.tab == Tab::Installed {
            self.previews.begin();
        }
        let main = div().flex_1().min_h_0().flex();
        let main = match self.tab {
            Tab::Installed => main
                .child(self.list(colors, cx))
                .child(self.details(colors, window, cx)),
            Tab::Discover => main.child(self.storefront(colors, window, cx)),
            Tab::Develop => main.child(match self.icons.take() {
                Some(icons) => {
                    let gallery = self.gallery(&icons, colors, window, cx);
                    self.icons = Some(icons);
                    gallery
                }
                None => self.workbench(colors, cx),
            }),
        };
        // They are kept meanwhile, or coming back would take a while.
        if self.tab == Tab::Installed && self.previews.end(cx) {
            // One at a time, so that nothing stutters.
            window.request_animation_frame();
        }
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .font_family(ui::FONT)
            .text_size(px(15.))
            .line_height(px(21.))
            .text_color(colors.ink)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.header(colors, cx))
            .child(main);
        frame::frame(content, colors, window)
    }
}
