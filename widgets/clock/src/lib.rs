use trilith::prelude::*;

struct Clock {
    hours24: bool,
    seconds: bool,
}

/// What designs get.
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

    fn view(&self, now: &Moment, _: Size) -> View<()> {
        let (hour, half) = match now.hour {
            hour if self.hours24 => (hour, ""),
            hour if hour < 12 => (hour, "AM"),
            hour => (hour - 12, "PM"),
        };
        let hour = if hour == 0 && !self.hours24 { 12 } else { hour };
        let minutes = u32::from(now.hour) * 60 + u32::from(now.minute);
        let time = format!("{hour}:{:02}", now.minute);
        let date = format!("{} {}", now.month_name(), now.day);
        figure(now.weekday_name(), time, half, date).level(minutes as f32 / 1440.)
    }
}

trilith::widget!(Clock);
