use trilith::prelude::*;

/// Where Linux starts to hand out ports by itself.
const EPHEMERAL: u16 = 32768;

#[derive(Clone, Deserialize)]
enum Msg {
    Open(u16),
}

struct Servers {
    all: bool,
}

impl Widget for Servers {
    type Data = Vec<Server>;
    type Msg = Msg;

    fn new(settings: &Settings) -> Self {
        Self {
            all: settings.toggle("all"),
        }
    }

    fn data(&self) -> Source<Vec<Server>> {
        let all = self.all;
        system::servers().map(move |mut servers| {
            servers.retain(|server| all || server.port < EPHEMERAL);
            servers
        })
    }

    fn view(&self, servers: &Vec<Server>, size: Size) -> View<Msg> {
        let lines = servers.iter().map(|server| {
            item(&server.program)
                .value(server.port)
                .fact(format!("{} MB", server.memory / 1_000_000))
                .press(Msg::Open(server.port))
        });
        let lines = list(lines, "Nothing is listening");
        if !size.is_tall() {
            return lines.into();
        }
        col![
            row![
                text("Local servers").label(),
                spacer(),
                text(servers.len()).quiet(),
            ],
            lines.grow(),
        ]
        .into()
    }

    fn act(&mut self, Msg::Open(port): Msg, _: &Vec<Server>, cx: &mut Cx<Msg>) {
        cx.open(&format!("http://localhost:{port}"));
    }
}

trilith::widget!(Servers);
