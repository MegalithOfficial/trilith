mod details;
mod develop;
mod discover;
mod editor;
mod frame;
mod icons;
mod list;
mod previews;
mod remote;
mod settings;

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
        bundle::{self, Kind, Origin},
    },
    startup,
    tile::Mark,
    ui::{self, Colors, input::TextInput},
};
use anyhow::Context as _;
use develop::Develop;
pub use develop::{BENCH, answer_bench};
use discover::Discover;
use editor::Editor;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, RenderImage, ScrollHandle,
    SharedString, Subscription, Task, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, size,
};
use icons::Icons;
use previews::Previews;
use remote::Remote;
use settings::{Field, Typing};
use std::{collections::HashMap, path::Path, rc::Rc, sync::Arc, time::Duration};
use trilith_runtime::{Manifest, Setting};

const PICTURE: u32 = 1600;

struct Item {
    manifest: Arc<Manifest>,
    /// Where it was downloaded from, if it was.
    origin: Option<Origin>,
    looks: Vec<Look>,
}

#[derive(Clone, Debug, PartialEq)]
enum Page {
    Placed(String),
    Stored(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Desktop,
    Installed,
    Discover,
    Develop,
}

impl Tab {
    fn has_widgets(self) -> bool {
        matches!(self, Self::Desktop | Self::Installed)
    }
}

/// A part of the page of a widget.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Look,
    Settings,
    About,
}

pub struct Shell {
    items: Vec<Item>,
    page: Option<Page>,
    tab: Tab,
    /// Which of the two tabs with widgets was open last.
    shelf: Tab,
    /// The page of the other one, with its draft and what that is based on.
    aside: (Option<Page>, Option<Slot>, Option<Slot>),
    discover: Discover,
    develop: Develop,
    editor: Option<Entity<Editor>>,
    icons: Option<Icons>,
    draft: Option<Slot>,
    base: Option<Slot>,
    slow: bool,
    filter: Entity<TextInput>,
    previews: Previews,
    picture: Option<Arc<RenderImage>>,
    part: Part,
    fields: Vec<Field>,
    typing: Option<Typing>,
    flipped: Option<String>,
    /// The one under the pointer in the list.
    pointed: Option<String>,
    remotes: HashMap<String, Remote>,
    uninstalling: bool,
    problem: Option<SharedString>,
    newer: Option<Version>,
    at_login: bool,
    focus: FocusHandle,
    scroll: ScrollHandle,
    _tasks: [Task<()>; 3],
    _following: [Subscription; 3],
}

/// Opens the settings of a widget if one is given.
pub fn open(instance: Option<&str>, cx: &mut App) {
    let page = instance.map(|instance| Page::Placed(instance.into()));
    if let Some(window) = cx.global::<Desk>().app {
        let shown = window.update(cx, |shell, window, cx| {
            if let Some(page) = page.clone() {
                shell.go(Tab::Desktop, cx);
                shell.turn_to(page, cx);
                shell.show(Part::Settings, cx);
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
            size(px(1320.), px(840.)),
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

pub fn picture(path: &Path) -> anyhow::Result<RenderImage> {
    let picture = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .with_context(|| format!("couldn't read {}", path.display()))?;
    Ok(for_screen(picture))
}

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

/// Shows on the desktop which widgets are meant.
fn mark(chosen: Option<&str>, pointed: Option<&str>, cx: &mut App) {
    let open = cx.global::<Desk>().open.iter();
    let marks: Vec<_> = open
        .map(|(name, open)| {
            let name = Some(name.as_str());
            let mark = if name == pointed {
                Some(Mark::Pointed)
            } else {
                (name == chosen).then_some(Mark::Chosen)
            };
            (open.tile.clone(), mark)
        })
        .collect();
    for (tile, mark) in marks {
        tile.update(cx, |tile, cx| tile.mark(mark, cx));
    }
}

impl Shell {
    fn new(page: Option<Page>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reading = cx.background_executor().spawn(async {
            let (path, _) = desk::background::current()?;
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
        let ticking = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let update = this.update(cx, |shell, cx| {
                    if shell.tab.has_widgets() {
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
                cx.notify();
            }),
        ];
        cx.on_release(|_, cx| mark(None, None, cx)).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let shelf = if cx.global::<Desk>().config.widgets.is_empty() {
            Tab::Installed
        } else {
            Tab::Desktop
        };
        let mut shell = Self {
            items: Vec::new(),
            page: None,
            tab: shelf,
            shelf,
            aside: (None, None, None),
            discover: Discover::default(),
            develop: Develop::default(),
            editor: None,
            icons: None,
            draft: None,
            base: None,
            slow: false,
            filter,
            previews: Previews::default(),
            picture: None,
            part: Part::Look,
            fields: Vec::new(),
            typing: None,
            flipped: None,
            pointed: None,
            remotes: HashMap::new(),
            uninstalling: false,
            problem: None,
            newer: None,
            at_login: false,
            focus,
            scroll: ScrollHandle::new(),
            _tasks: [painting, ticking, looking],
            _following: following,
        };
        shell.reload(cx);
        if let Some(page) = page {
            shell.turn_to(page, cx);
            shell.show(Part::Settings, cx);
        }
        shell
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.at_login = startup::at_login();
        self.items = packages::widgets()
            .into_iter()
            .map(|manifest| Item {
                looks: looks::looks(&manifest, cx),
                origin: bundle::origin(&bundle::find(Kind::Widget, &manifest.id, None))
                    .filter(|origin| !origin.repository.is_empty()),
                manifest: Arc::new(manifest),
            })
            .collect();
        self.check_page(cx);
    }

    fn pages(&self, cx: &App) -> Vec<Page> {
        if self.shelf == Tab::Installed {
            let ids = self.items.iter().map(|item| item.manifest.id.clone());
            return ids.map(Page::Stored).collect();
        }
        let placed = cx.global::<Desk>().config.widgets.iter();
        placed
            .map(|slot| Page::Placed(slot.instance.clone()))
            .collect()
    }

    fn matches(&self, texts: &[&str], cx: &App) -> bool {
        let wanted = self.filter.read(cx).text().to_lowercase();
        let texts = texts.join("\n").to_lowercase();
        wanted.split_whitespace().all(|word| texts.contains(word))
    }

    fn check_page(&mut self, cx: &mut Context<Self>) {
        let pages = self.pages(cx);
        cx.notify();
        if self.page.as_ref().is_some_and(|page| pages.contains(page)) {
            self.follow(cx);
            return;
        }
        let slot = self.draft.as_ref().or(self.aside.1.as_ref());
        let id = slot.map(|slot| slot.id.clone());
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

    fn show(&mut self, part: Part, cx: &mut Context<Self>) {
        self.part = part;
        self.uninstalling = false;
        self.scroll.set_offset(Default::default());
        cx.notify();
    }

    fn turn_to(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page.as_ref() == Some(&page) {
            return;
        }
        self.draft = match &page {
            Page::Placed(name) => cx.global::<Desk>().slot(name).cloned(),
            Page::Stored(id) => Some(Slot::new(id, (0, 0))),
        };
        self.base = match &page {
            Page::Placed(_) => self.draft.clone(),
            Page::Stored(_) => None,
        };
        self.page = Some(page);
        self.start_page(cx);
    }

    fn go(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        if tab.has_widgets() && self.shelf != tab {
            self.shelf = tab;
            let now = (self.page.take(), self.draft.take(), self.base.take());
            (self.page, self.draft, self.base) = std::mem::replace(&mut self.aside, now);
            self.start_page(cx);
            self.check_page(cx);
        }
        cx.notify();
    }

    fn start_page(&mut self, cx: &mut Context<Self>) {
        self.flipped = None;
        self.typing = None;
        self.uninstalling = false;
        self.problem = None;
        self.scroll.set_offset(Default::default());
        self.fields = self.make_fields(cx);
        cx.notify();
    }

    fn slot(&self) -> Option<&Slot> {
        self.page.as_ref().and(self.draft.as_ref())
    }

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

    fn apply(&mut self, cx: &mut Context<Self>) {
        let (Some(Page::Placed(name)), Some(draft)) = (&self.page, self.draft.clone()) else {
            return;
        };
        let item = self.item(&draft.id);
        let wanted = desk::size_of(&draft, item.map(|item| &*item.manifest));
        if cx.global::<Desk>().arranging.is_some() || desk::room(name, &[wanted], cx).is_none() {
            return;
        }
        desk::edit_slot(name, cx, |slot| {
            slot.design = draft.design;
            slot.style = draft.style;
            slot.settings = draft.settings;
            slot.size = Some(wanted.to_string());
        });
        self.follow(cx);
        cx.notify();
    }

    fn wear_everywhere(&mut self, style: String, cx: &mut Context<Self>) {
        if cx.global::<Desk>().arranging.is_some() {
            return;
        }
        // Other changes here stay unapplied.
        for slot in [&mut self.draft, &mut self.base].into_iter().flatten() {
            slot.style = None;
        }
        desk::edit(cx, |config| {
            for slot in &mut config.widgets {
                slot.style = None;
            }
            config.style = style;
        });
        self.reload(cx);
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.draft = self.base.clone();
        self.flipped = None;
        self.typing = None;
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

    fn add(&mut self, cx: &mut Context<Self>) {
        if let Some(slot) = self.draft.clone() {
            cx.defer(move |cx| arrange::open_with(Some(slot), cx));
        }
    }

    fn move_to(&mut self, screen: &str, cx: &mut Context<Self>) {
        let Some(Page::Placed(name)) = &self.page else {
            return;
        };
        if cx.global::<Desk>().arranging.is_some() {
            return;
        }
        match desk::moved_to(name, screen, cx) {
            Some(moved) => {
                self.problem = None;
                desk::edit(cx, |config| {
                    let mut slots = config.widgets.iter_mut();
                    if let Some(slot) = slots.find(|slot| slot.instance == moved.instance) {
                        *slot = moved;
                    }
                });
            }
            None => self.problem = Some(format!("{screen} has no room for it").into()),
        }
        cx.notify();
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
        if key.modifiers.control && key.key == "z" && self.tab == Tab::Develop {
            if let Some(editor) = &self.editor {
                editor.update(cx, |editor, cx| match key.modifiers.shift {
                    true => editor.redo(cx),
                    false => editor.undo(cx),
                });
            }
            return;
        }
        let step = match key.key.as_str() {
            "down" => 1,
            "up" => -1,
            "escape" => {
                if self.tab == Tab::Discover || self.discover.is_asking() {
                    self.leave_listing();
                }
                self.uninstalling = false;
                cx.notify();
                return;
            }
            _ => return,
        };
        if !self.tab.has_widgets() {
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
        self.fill_fields(window, cx);
        let (chosen, pointed) = match &self.page {
            Some(Page::Placed(name)) if self.tab == Tab::Desktop && window.is_window_active() => {
                (Some(name.as_str()), self.pointed.as_deref())
            }
            _ => (None, None),
        };
        mark(chosen, pointed, cx);
        self.check_quietly(cx);
        if self.tab.has_widgets() {
            self.previews.begin();
        }
        let main = div().flex_1().min_h_0().flex();
        let main = match self.tab {
            Tab::Desktop | Tab::Installed => main
                .child(self.list(colors, cx))
                .child(self.details(colors, window, cx)),
            Tab::Discover => main.child(self.storefront(colors, window, cx)),
            Tab::Develop => main.child(match self.icons.take() {
                Some(icons) => {
                    let gallery = self.gallery(&icons, colors, window, cx);
                    self.icons = Some(icons);
                    gallery
                }
                None => match &self.editor {
                    Some(editor) => editor.clone().into_any_element(),
                    None => self.workbench(colors, cx),
                },
            }),
        };
        if self.tab.has_widgets() && self.previews.end(cx) {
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
