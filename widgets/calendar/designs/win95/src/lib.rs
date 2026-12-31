use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Now {
    year: i32,
    month: u8,
    day: u8,
    weekday: u8,
    days_in_month: u8,
}

fn draw(now: Now, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let month = MONTHS[usize::from(now.month) - 1];
    let (left, top, wide) = (12., 66., w - 24.);
    let column = (wide - 4.) / 7.;
    let line = 37.;
    let middle = |index: i32| left + 2. + column * (index as f32 + 0.5);
    // The weekday of the first.
    let first = (i32::from(now.weekday) - i32::from(now.day) + 1).rem_euclid(7);
    let names = DAYS.iter().enumerate().map(|(index, name)| {
        bold(&name[..1])
            .fill("#ffffff")
            .anchor(Across::Center, Along::Middle)
            .at(middle(index as i32), top + 13.)
    });
    let days = (1..=i32::from(now.days_in_month)).map(|day| {
        let at = first + day - 1;
        let (x, y) = (middle(at % 7), top + 24. + line * ((at / 7) as f32 + 0.5));
        let number = words(day).size(15.).anchor(Across::Center, Along::Middle);
        if day != i32::from(now.day) {
            return number.at(x, y);
        }
        group([
            rect(column - 8., line - 10.).centered().fill(SELECT),
            rect(column - 12., line - 14.)
                .centered()
                .stroke("#ffffffb0", 1.),
            number.fill("#ffffff"),
        ])
        .at(x, y)
    });
    let status = match now.days_in_month - now.day {
        0 => "Last day of the month".to_owned(),
        1 => "1 day left".to_owned(),
        days => format!("{days} days left"),
    };
    let day = DAYS[usize::from(now.weekday)];
    window(place, "Date/Time", Icon::CALENDAR_BLANK)
        .add(sunken(wide - 96., 26.).at(left, 33.))
        .add(bold(month).at(left + 10., 46.))
        .add(sunken(88., 26.).at(w - 100., 33.))
        .add(bold(now.year).at(w - 90., 46.))
        .add(sunken(wide, 250.).at(left, top))
        .add(rect(wide - 4., 22.).fill(TITLE).at(left + 2., top + 2.))
        .extend(names)
        .extend(days)
        .add(panel(150., 24., format!("{day} {}", now.day)).at(8., h - 32.))
        .add(panel(w - 169., 24., status).at(161., h - 32.))
}

trilith_design::design!(draw);
