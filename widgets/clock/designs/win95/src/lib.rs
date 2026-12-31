use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Time {
    now: Now,
    hours24: bool,
    seconds: bool,
}

#[derive(Deserialize)]
struct Now {
    year: i32,
    month: u8,
    day: u8,
    weekday: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

fn draw(
    Time {
        now,
        hours24,
        seconds,
    }: Time,
    place: &Place,
) -> Scene {
    let w = place.width;
    let hour = match now.hour {
        hour if hours24 => hour,
        hour => (hour + 11) % 12 + 1,
    };
    let mut time = format!("{hour}:{:02}", now.minute);
    if seconds {
        time += &format!(":{:02}", now.second);
    }
    let half = match now.hour {
        _ if hours24 => "",
        ..12 => "AM",
        _ => "PM",
    };
    let day = DAYS[usize::from(now.weekday)];
    let month = MONTHS[usize::from(now.month) - 1];
    let wide = w - 16.;
    window(place, "Clock", Icon::CLOCK)
        .add(sunken(wide, 82.).at(8., TOP + 3.))
        .add(
            words(time)
                .size(50.)
                .fill(ACCENT)
                .shrink(wide - 16.)
                .anchor(Across::Center, Along::Middle)
                .at(w / 2., TOP + 44.),
        )
        .add(panel(if hours24 { wide } else { wide - 40. }, 23., day).at(8., 117.))
        .add_if(!hours24, || panel(37., 23., half).at(w - 45., 117.))
        .add(panel(wide, 23., format!("{month} {}, {}", now.day, now.year)).at(8., 144.))
}

trilith_design::design!(draw);
