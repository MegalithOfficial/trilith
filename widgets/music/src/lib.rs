use trilith::{MediaControl, prelude::*};

#[derive(Clone, Deserialize)]
enum Msg {
    Toggle,
    Next,
    Previous,
}

struct Music;

fn time(seconds: f32) -> String {
    let seconds = seconds as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl Widget for Music {
    type Data = Option<Track>;
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self
    }

    fn data(&self) -> Source<Option<Track>> {
        media::now_playing()
    }

    fn view(&self, track: &Option<Track>, size: Size) -> View<Msg> {
        let Some(track) = track else {
            return notice("Nothing is playing", "Start a song in any player.");
        };
        let names = || col![text(&track.title).label(), text(&track.artist).quiet()].tight();
        let part = track.position / track.length.max(1.);
        let (shape, label) = if track.playing {
            (Icon::PAUSE, "Pause")
        } else {
            (Icon::PLAY, "Play")
        };
        let buttons = || {
            row![
                button(Icon::SKIP_BACK, "Previous", Msg::Previous),
                button(shape, label, Msg::Toggle),
                button(Icon::SKIP_FORWARD, "Next", Msg::Next),
            ]
        };
        if size.is_small() {
            return View::from(col![names(), spacer(), buttons()]).level(part);
        }
        let cover = image(track.cover, format!("Cover of {}", track.title));
        if size.is_tall() {
            return col![
                cover.grow(),
                row![names().grow(), buttons()].align(Align::Center),
                level(part),
            ]
            .into();
        }
        let progress = row![level(part).grow(), text(time(track.position)).quiet()];
        row![
            cover,
            col![
                names(),
                spacer(),
                progress.align(Align::Center),
                row![spacer(), buttons(), spacer()]
            ]
            .grow(),
        ]
        .into()
    }

    fn act(&mut self, message: Msg, _: &Option<Track>, cx: &mut Cx<Msg>) {
        cx.media(match message {
            Msg::Toggle => MediaControl::Toggle,
            Msg::Next => MediaControl::Next,
            Msg::Previous => MediaControl::Previous,
        });
        cx.refresh();
    }
}

trilith::widget!(Music);
