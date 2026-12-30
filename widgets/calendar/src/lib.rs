use trilith::prelude::*;

#[derive(Clone, Deserialize)]
enum Msg {
    Back,
    Forth,
    Today,
}

struct Calendar {
    /// How many months from this one.
    away: i32,
}

/// The month that is `away` from now, as a grid.
fn page(now: &Moment, away: i32) -> Part<Msg> {
    if away == 0 {
        return month(now);
    }
    let shown = now.month_from_now(away);
    let today = if away < 0 { shown.days_in_month + 1 } else { 0 };
    days(today, shown.days_in_month, shown.weekday)
}

impl Widget for Calendar {
    type Data = Moment;
    type Msg = Msg;

    fn new(_: &Settings) -> Self {
        Self { away: 0 }
    }

    fn data(&self) -> Source<Moment> {
        clock::minutes()
    }

    fn view(&self, now: &Moment, size: Size) -> View<Msg> {
        let left = match now.days_in_month - now.day {
            0 => "Last day".to_owned(),
            1 => "1 day left".to_owned(),
            days => format!("{days} days left"),
        };
        if !size.is_tall() {
            let day = col![
                text(now.weekday_name()).label(),
                spacer(),
                text(now.day).hero(),
                col![text(now.month_name()).quiet(), text(left).quiet()].tight(),
            ];
            return if size.is_small() {
                day.into()
            } else {
                row![day, month(now)].loose().into()
            };
        }

        let shown = now.month_from_now(self.away);
        let note = if self.away == 0 {
            format!("{}, {}", now.weekday_name(), left.to_lowercase())
        } else {
            shown.year.to_string()
        };
        let mut top = vec![
            col![text(shown.month_name()).title(), text(note).quiet()]
                .tight()
                .grow(),
        ];
        if self.away != 0 {
            top.push(button(Icon::CALENDAR_DOT, "Today", Msg::Today));
        }
        top.push(button(Icon::CARET_LEFT, "Month before", Msg::Back));
        top.push(button(Icon::CARET_RIGHT, "Next month", Msg::Forth));
        col![row(top), page(now, self.away)].into()
    }

    fn act(&mut self, message: Msg, _: &Moment, _: &mut Cx<Msg>) {
        match message {
            Msg::Back => self.away -= 1,
            Msg::Forth => self.away += 1,
            Msg::Today => self.away = 0,
        }
    }
}

trilith::widget!(Calendar);
