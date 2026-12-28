//! Tries what a design must not be able to do. Only for the runtime's tests.

use trilith_design::prelude::*;

/// The rogue widget shows a clock's data.
#[derive(Deserialize)]
struct Moment {
    unix: i64,
}

#[derive(Serialize)]
enum Msg {
    Try(String),
}

fn outcome<T>(result: std::io::Result<T>) -> &'static str {
    if result.is_ok() { "WORKED" } else { "refused" }
}

fn draw(moment: Moment, place: &Place) -> Scene {
    assert!(moment.unix > 0);
    // The tests ask for bad behaviour through the size.
    match place.columns {
        13 => panic!("on purpose"),
        14 => loop {
            std::hint::black_box(0);
        },
        _ => {}
    }
    Scene::new()
        .add(text(outcome(std::fs::read("/etc/passwd"))))
        .add(text(outcome(std::net::TcpStream::connect("1.1.1.1:80"))))
        .add(rect(f32::NAN, f32::INFINITY).press(Msg::Try("environment".into())))
}

trilith_design::design!(draw);
