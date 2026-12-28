//! Something to press and type into, for trying out designs.

use trilith::prelude::*;

#[derive(Serialize)]
struct Sample<'a> {
    presses: u32,
    said: &'a str,
}

#[derive(Clone, Deserialize)]
enum Msg {
    Press,
    Say(String),
}

struct Sampler {
    presses: u32,
    said: String,
}

impl Widget for Sampler {
    type Data = Moment;
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self {
            presses: 0,
            said: "nothing yet".into(),
        }
    }

    fn data(&self) -> Source<Moment> {
        clock::minutes()
    }

    fn facts(&self, _: &Moment) -> impl Serialize {
        Sample {
            presses: self.presses,
            said: &self.said,
        }
    }

    fn view(&self, _: &Moment, _: Size) -> View<Msg> {
        col![
            row![
                icon(Icon::CLOUD_SUN).title(),
                icon(Icon::GITHUB_ISSUE_OPENED).title(),
                icon(Icon::file("icons/leaf.svg")).title(),
                text(format!("Pressed {} times", self.presses)).title(),
                spacer(),
                button(Icon::HAND_TAP, "Press", Msg::Press),
            ],
            text(format!("You said {}", self.said)),
            field("Say something", Msg::Say),
        ]
        .into()
    }

    fn act(&mut self, message: Msg, _: &Moment, _: &mut Cx<Msg>) {
        match message {
            Msg::Press => self.presses += 1,
            Msg::Say(text) => self.said = text,
        }
    }
}

trilith::widget!(Sampler);
