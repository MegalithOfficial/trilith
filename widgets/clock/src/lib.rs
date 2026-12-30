use trilith::prelude::*;

struct Clock {
    hours24: bool,
    seconds: bool,
}

#[derive(Serialize)]
struct Time<'a> {
    now: &'a Moment,
    hours24: bool,
    seconds: bool,
}

impl Widget for Clock {
    type Data = Moment;
    type Msg = ();

    fn new(settings: &Settings) -> Self {
        Self {
            hours24: settings.toggle("hours24"),
            seconds: settings.toggle("seconds"),
        }
    }

    fn data(&self) -> Source<Moment> {
        if self.seconds {
            clock::seconds()
        } else {
            clock::minutes()
        }
    }

    fn facts(&self, now: &Moment) -> impl Serialize {
        Time {
            now,
            hours24: self.hours24,
            seconds: self.seconds,
        }
    }

    fn view(&self, now: &Moment, size: Size) -> View<()> {
        let (hour, half) = match now.hour {
            hour if self.hours24 => (hour, ""),
            hour if hour < 12 => (hour, "AM"),
            hour => (hour - 12, "PM"),
        };
        let hour = if hour == 0 && !self.hours24 { 12 } else { hour };
        let time = text(format!("{hour}:{:02}", now.minute)).hero();
        let date = format!("{} {}", now.month_name(), now.day);
        let day = text(now.weekday_name()).label();
        let half = text(half).quiet();
        // Shows how much of the day has passed.
        let hours = |count: usize| {
            let minutes = usize::from(now.hour) * 60 + usize::from(now.minute);
            let passed = minutes * count / 1440;
            ruler(count, passed).mark(passed)
        };

        if size.is_small() {
            return col![
                row![day, spacer(), half],
                spacer(),
                col![time, text(date).quiet()].tight(),
                hours(24),
            ]
            .into();
        }
        if size.is_tall() {
            let mark = if self.seconds { now.second } else { now.minute };
            let ring = dial(60, usize::from(now.minute) + 1).mark(mark.into());
            let words = col![day, time.align(Align::Center), text(date).quiet()];
            return stack![ring.grow(), middle(words.align(Align::Center))].into();
        }
        if size.is_wide() {
            return row![
                col![row![day, half], spacer(), time].grow(),
                col![
                    text(now.month_name()).label(),
                    spacer(),
                    week(now),
                    spacer(),
                    hours(48)
                ]
                .grow(),
            ]
            .loose()
            .into();
        }
        let names = ["0", "6", "12", "18"].map(|hour| text(hour).quiet().grow());
        col![
            row![day, spacer(), half],
            spacer(),
            row![time, spacer(), text(date).quiet()].align(Align::End),
            col![hours(48), row(names.into())].tight(),
        ]
        .into()
    }
}

/// The days of this week, with today marked.
fn week(now: &Moment) -> Part<()> {
    let monday = i32::from(now.day) - i32::from(now.weekday);
    let before = i32::from(now.month_from_now(-1).days_in_month);
    let days = (0..7).map(|index| {
        let day = monday + index;
        let number = match day {
            ..1 => day + before,
            day if day > i32::from(now.days_in_month) => day - i32::from(now.days_in_month),
            day => day,
        };
        let is_today = index == i32::from(now.weekday);
        let number = text(number).align(Align::Center);
        let number = if is_today {
            number.label().tone(Tone::Active)
        } else {
            number
        };
        let letter = ["M", "T", "W", "T", "F", "S", "S"][index as usize];
        col![text(letter).quiet().align(Align::Center), number]
            .tight()
            .grow()
    });
    row(days.collect())
}

trilith::widget!(Clock);
