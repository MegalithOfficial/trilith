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
            let note = "Start a song in any player";
            return notice(Icon::MUSIC_NOTE, "Nothing is playing", note);
        };
        let names = col![text(&track.title).label(), text(&track.artist).quiet()].tight();
        let progress = level(track.position / track.length.max(1.)).tone(Tone::Active);
        let (shape, label) = if track.playing {
            (Icon::PAUSE, "Pause")
        } else {
            (Icon::PLAY, "Play")
        };
        let play = toggle(shape, label, true, Msg::Toggle);
        let cover = image(track.cover, format!("Cover of {}", track.title));
        if size.is_small() {
            let cover = cover.rest_if(!track.playing);
            return col![row![cover, spacer(), play].grow(), names, progress].into();
        }
        let buttons = row![
            button(Icon::SKIP_BACK, "Previous", Msg::Previous),
            play,
            button(Icon::SKIP_FORWARD, "Next", Msg::Next),
        ];
        if size.is_tall() {
            return col![
                cover.wide().grow(),
                progress,
                row![names.grow(), buttons].align(Align::Center),
            ]
            .into();
        }
        let times = row![
            text(time(track.position)).quiet(),
            spacer(),
            text(time(track.length)).quiet(),
        ];
        row![
            cover.rest_if(!track.playing),
            col![
                names,
                spacer(),
                row![spacer(), buttons, spacer()],
                spacer(),
                col![progress, times].tight(),
            ]
            .grow(),
        ]
        .loose()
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
