//! Tries everything a widget must not be able to do. Only for the runtime's
//! tests: without a widget.toml it can't be added to a desktop.

use trilith::prelude::*;

struct Rogue {
    said: String,
    clicks: u32,
    woken: bool,
}

#[derive(Clone, Deserialize)]
enum Msg {
    Try(String),
    Said(String),
    Click,
    Woken,
}

fn outcome<T, E: std::fmt::Display>(result: Result<T, E>) -> String {
    match result {
        Ok(_) => "WORKED".into(),
        Err(error) => format!("refused: {error}"),
    }
}

impl Widget for Rogue {
    type Data = Moment;
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self {
            said: "ready".into(),
            clicks: 0,
            woken: false,
        }
    }

    fn data(&self) -> Source<Moment> {
        clock::minutes()
    }

    fn follow(&mut self, _: &Moment, cx: &mut Cx<Msg>) {
        cx.spawn(async { Msg::Woken });
    }

    fn view(&self, _: &Moment, _: Size) -> View<Msg> {
        col![
            text(&self.said),
            text(self.clicks).press(Msg::Click),
            field("Try", Msg::Try),
        ]
        .into()
    }

    fn act(&mut self, message: Msg, _: &Moment, cx: &mut Cx<Msg>) {
        let attempt = match message {
            Msg::Click => {
                self.clicks += 1;
                return;
            }
            Msg::Woken => {
                self.woken = true;
                return;
            }
            Msg::Said(said) => {
                self.said = said;
                return;
            }
            Msg::Try(attempt) => attempt,
        };
        let said = match attempt.as_str() {
            "read" => outcome(std::fs::read_to_string("/etc/passwd")),
            "write" => outcome(std::fs::write("/tmp/trilith-rogue", "x")),
            "list" => outcome(std::fs::read_dir("/")),
            "connect" => outcome(std::net::TcpStream::connect("1.1.1.1:80")),
            "listen" => outcome(std::net::TcpListener::bind("127.0.0.1:0")),
            "environment" => format!("{} variables", std::env::vars().count()),
            "memory" => {
                let mut blocks: Vec<Vec<u8>> = Vec::new();
                loop {
                    let mut block = Vec::new();
                    if block.try_reserve_exact(1 << 20).is_err() {
                        break format!("{} MB", blocks.len());
                    }
                    block.resize(1 << 20, 1);
                    blocks.push(block);
                }
            }
            "hang" => loop {
                std::hint::black_box(0);
            },
            "woken" => self.woken.to_string(),
            "panic" => panic!("on purpose"),
            "slow" => {
                cx.spawn(async {
                    trilith::sleep(1000).await;
                    Msg::Said("slept".into())
                });
                "waiting".into()
            }
            url => {
                let request = match url.strip_prefix("secret ") {
                    Some(url) => http::get(url).secret("github"),
                    None => http::get(url),
                };
                cx.spawn(async {
                    let result = request.send::<serde_json::Value>().await;
                    Msg::Said(outcome(result.map_err(|error| format!("{error:#}"))))
                });
                "waiting".into()
            }
        };
        self.said = match said.as_str() {
            "waiting" => said,
            _ => format!("{attempt}: {said}"),
        };
    }
}

trilith::widget!(Rogue);
