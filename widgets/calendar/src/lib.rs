use trilith::prelude::*;

struct Calendar;

impl Widget for Calendar {
    type Data = Moment;
    type Msg = ();

    fn new(_: &Settings) -> Self {
        Self
    }

    fn data(&self) -> Source<Moment> {
        clock::minutes()
    }

    fn view(&self, now: &Moment, _: Size) -> View<()> {
        let left = match now.days_in_month - now.day {
            0 => format!("Last day of {}", now.month_name()),
            1 => format!("{}, 1 day left", now.month_name()),
            days => format!("{}, {days} days left", now.month_name()),
        };
        col![
            col![
                text(format!("{} {}", now.weekday_name(), now.day)).title(),
                text(left).quiet(),
            ]
            .tight(),
            month(now),
        ]
        .into()
    }
}

trilith::widget!(Calendar);
