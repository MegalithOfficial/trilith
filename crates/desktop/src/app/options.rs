use super::*;
use crate::{
    config::{Motion, SCALES, Theme},
    packages::update,
};
use gpui::{AnyElement, Div, FontWeight, PathPromptOptions};
use std::process::{Command, Stdio};

const WIDTH: f32 = 720.;

#[derive(Default)]
enum Newest {
    #[default]
    Unknown,
    Looking,
    Known,
    Failed(SharedString),
}

/// What the settings page and folded parts of the others remember.
#[derive(Default)]
pub(super) struct Options {
    pub at_login: bool,
    /// Whether the panel lists what a widget can do.
    pub grants: bool,
    newest: Newest,
    /// Whether `gh` gives out a token, once that is known.
    github: Option<bool>,
}

fn group(name: &'static str, rows: Vec<Div>, colors: Colors) -> Div {
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        row.when(index > 0, |row| {
            row.border_t_1().border_color(colors.border)
        })
    });
    div()
        .mb(px(28.))
        .child(inspector::heading(name).mb(px(10.)).px(px(4.)))
        .child(
            div()
                .rounded(px(round::PANEL))
                .border_1()
                .border_color(colors.border)
                .bg(colors.panel)
                .children(rows),
        )
}

fn row(
    name: &'static str,
    note: impl Into<SharedString>,
    control: impl IntoElement,
    colors: Colors,
) -> Div {
    div()
        .min_h(px(62.))
        .px(px(16.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(20.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(colors.quiet)
                        .child(note.into()),
                ),
        )
        .child(control)
}

impl Shell {
    pub(super) fn look_for_version(&mut self, fresh: bool, cx: &mut Context<Self>) {
        self.options.newest = Newest::Looking;
        cx.notify();
        let ask = move || update::newer(fresh);
        Self::in_background(cx, ask, |shell, answer, _| {
            shell.options.newest = match answer {
                Ok(newer) => {
                    shell.newer = newer;
                    Newest::Known
                }
                Err(error) => {
                    eprintln!("trilith: couldn't look for a new version: {error:#}");
                    Newest::Failed(reason(&error))
                }
            };
        })
        .detach();
    }

    pub(super) fn look_at_github(&mut self, cx: &mut Context<Self>) {
        let ask = || {
            let asked = Command::new("gh")
                .args(["auth", "token"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            asked.is_ok_and(|status| status.success())
        };
        Self::in_background(cx, ask, |shell, connected, _| {
            shell.options.github = Some(connected);
        })
        .detach();
    }

    fn choose_wallpaper(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose".into()),
        });
        cx.spawn(async move |this, cx| {
            let chosen = chosen.await;
            let _ = this.update(cx, |shell, cx| match chosen {
                Ok(Ok(Some(paths))) => {
                    let path = paths.first().and_then(|path| path.to_str());
                    shell.set_wallpaper(path.map(str::to_owned), cx);
                }
                Ok(Err(error)) => {
                    shell.say(format!("The file dialog didn't open: {error:#}"), cx);
                }
                _ => {}
            });
        })
        .detach();
    }

    fn set_wallpaper(&mut self, path: Option<String>, cx: &mut Context<Self>) {
        self.edit(None, cx, |config| config.wallpaper = path);
        self.paint(cx);
    }

    fn option_switch(
        &self,
        name: &'static str,
        on: bool,
        cx: &mut Context<Self>,
        set: fn(&mut Self, bool, &mut Context<Self>),
    ) -> AnyElement {
        let colors = self.colors;
        let slides = self.flipped.as_deref() == Some(name) && self.motion.travels;
        div()
            .id(name)
            .cursor_pointer()
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.flipped = Some(name.into());
                set(shell, !on, cx);
                cx.notify();
            }))
            .child(ui::switch(name, on, slides, colors))
            .into_any_element()
    }

    pub(super) fn options(&mut self, cx: &mut Context<Self>) -> nav::View {
        let config = cx.global::<Desk>().config.clone();
        let groups = [
            self.widget_options(&config, cx),
            self.window_options(&config, cx),
            self.file_options(&config, cx),
        ];
        let body = div()
            .id("options")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(installed::EDGE))
            .pt(px(4.))
            .pb(px(16.))
            .child(div().max_w(px(WIDTH)).mx_auto().children(groups))
            .into_any_element();
        nav::View {
            title: nav::title("Settings").into_any_element(),
            tools: Vec::new(),
            body,
        }
    }

    fn widget_options(&mut self, config: &Config, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let sizes = SCALES.map(|scale| (format!("{scale} %").into(), scale));
        let size = self.segments("scale", &sizes, &config.scale, 64., cx, |shell, to, cx| {
            shell.edit(None, cx, |config| config.scale = to);
        });
        let motions = [
            ("Full".into(), Motion::Full),
            ("Calm".into(), Motion::Calm),
            ("Off".into(), Motion::Off),
        ];
        let motion = self.segments(
            "motion",
            &motions,
            &config.motion,
            64.,
            cx,
            |shell, to, cx| {
                shell.edit(None, cx, |config| config.motion = to);
            },
        );
        let notify = self.option_switch(
            "notifications",
            config.notifications,
            cx,
            |shell, on, cx| shell.edit(None, cx, |config| config.notifications = on),
        );
        let rows = vec![
            row(
                "Size",
                "How large widgets are on the desktop.",
                size,
                colors,
            ),
            row(
                "Movement",
                "Calm leaves out what flies around, Off everything.",
                motion,
                colors,
            ),
            row(
                "Notifications",
                "Widgets may tell you something when they are allowed to.",
                notify,
                colors,
            ),
        ];
        group("Widgets", rows, colors)
    }

    fn window_options(&mut self, config: &Config, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let themes = [
            ("System".into(), Theme::System),
            ("Dark".into(), Theme::Dark),
            ("Light".into(), Theme::Light),
        ];
        let theme = self.segments("theme", &themes, &config.theme, 74., cx, |shell, to, cx| {
            shell.edit(None, cx, |config| config.theme = to);
            cx.refresh_windows();
        });
        let login = self.option_switch("at-login", self.options.at_login, cx, |shell, on, cx| {
            match startup::set_at_login(on) {
                Ok(()) => shell.options.at_login = on,
                Err(error) => shell.say(format!("That didn't work: {error:#}"), cx),
            }
        });
        let updates = self.option_switch("updates", config.updates, cx, |shell, on, cx| {
            shell.edit(None, cx, |config| config.updates = on);
        });
        let (state, button) = self.version(cx);
        let rows = vec![
            row(
                "This window",
                "Widgets follow the wallpaper instead.",
                theme,
                colors,
            ),
            row(
                "Start at login",
                "Your widgets are there when you log in.",
                login,
                colors,
            ),
            row(
                "Look for new versions",
                "Of Trilith and of the widgets from Discover, on GitHub.",
                updates,
                colors,
            ),
            row(
                concat!("Trilith ", env!("CARGO_PKG_VERSION")),
                state,
                button,
                colors,
            ),
        ];
        group("Trilith", rows, colors)
    }

    fn version(&self, cx: &mut Context<Self>) -> (SharedString, AnyElement) {
        if let Some(version) = self.newer {
            let button = self
                .main_button("release", "See what's new")
                .on_click(move |_, _, cx| cx.open_url(&version.page()));
            return (
                format!("Version {version} is out.").into(),
                button.into_any_element(),
            );
        }
        let state = match &self.options.newest {
            Newest::Unknown => "Nobody has looked for a newer one yet.".into(),
            Newest::Looking => "Looking for a newer one".into(),
            Newest::Known => "This is the newest version.".into(),
            Newest::Failed(reason) => reason.clone(),
        };
        let button = self
            .button("check-now", "Check now")
            .on_click(cx.listener(|shell, _, _, cx| shell.look_for_version(true, cx)));
        (state, button.into_any_element())
    }

    fn file_options(&self, config: &Config, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let (state, help) = match self.options.github {
            None => ("Looking for it", false),
            Some(true) => (
                "Connected with the gh program. Widgets that need it can ask.",
                false,
            ),
            Some(false) => (
                "Log in with “gh auth login” so widgets can show your pull requests.",
                true,
            ),
        };
        let github = match help {
            true => self
                .button("gh", "Get gh")
                .on_click(|_, _, cx| cx.open_url("https://cli.github.com")),
            false => div().id("gh"),
        };
        let own = config.wallpaper.is_some();
        let follow = own.then(|| {
            self.button("follow", "Follow the desktop")
                .on_click(cx.listener(|shell, _, _, cx| shell.set_wallpaper(None, cx)))
        });
        let choose = self
            .button("wallpaper", "Choose a picture")
            .on_click(cx.listener(|shell, _, _, cx| shell.choose_wallpaper(cx)));
        let wallpaper = match &config.wallpaper {
            Some(path) => path.clone(),
            None => "Widgets take their colors from the picture on your desktop.".into(),
        };
        let path = Config::path();
        let written = short(&path);
        let open = self
            .button("file", "Open")
            .on_click(move |_, _, cx| cx.open_with_system(&path));
        let rows = vec![
            row("GitHub", state, github, colors),
            row(
                "Wallpaper",
                wallpaper,
                div().flex().gap(px(8.)).children(follow).child(choose),
                colors,
            ),
            row("Settings file", written, open, colors),
        ];
        group("Connections and files", rows, colors)
    }
}
