use trilith::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
enum Phase {
    #[default]
    Ready,
    /// Until this second.
    Running(i64),
    /// With this many seconds left.
    Paused(i64),
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Timer {
    phase: Phase,
    rest: bool,
    day: (i32, u8, u8),
    rounds: u32,
}

#[derive(Clone, Deserialize)]
enum Msg {
    Toggle,
    Reset,
    Over(i64),
}

#[derive(Serialize)]
struct Facts {
    left: i64,
    total: i64,
    running: bool,
    rest: bool,
    rounds: u32,
}

struct Focus {
    work: i64,
    rest: i64,
}

fn day(now: &Moment) -> (i32, u8, u8) {
    (now.year, now.month, now.day)
}

impl Focus {
    fn total(&self, timer: &Timer) -> i64 {
        if timer.rest { self.rest } else { self.work }
    }

    fn left(&self, (now, timer): &(Moment, Timer)) -> i64 {
        match timer.phase {
            Phase::Ready => self.total(timer),
            Phase::Running(until) => (until - now.unix).max(0),
            Phase::Paused(left) => left,
        }
    }

    fn rounds((now, timer): &(Moment, Timer)) -> u32 {
        if timer.day == day(now) {
            timer.rounds
        } else {
            0
        }
    }

    /// Moves on to the break, or back to work.
    fn finish(&self, now: &Moment, timer: &mut Timer) {
        if !timer.rest {
            timer.rounds = if timer.day == day(now) {
                timer.rounds + 1
            } else {
                1
            };
            timer.day = day(now);
        }
        timer.rest = !timer.rest;
        timer.phase = Phase::Ready;
    }
}

impl Widget for Focus {
    type Data = (Moment, Timer);
    type Msg = Msg;

    fn new(settings: &Settings) -> Self {
        let seconds = |name| (settings.number(name).max(1.) * 60.) as i64;
        Self {
            work: seconds("minutes"),
            rest: seconds("rest"),
        }
    }

    fn data(&self) -> Source<Self::Data> {
        clock::seconds().and(storage::kept("timer"))
    }

    fn view(&self, data: &Self::Data, size: Size) -> View<Msg> {
        let timer = &data.1;
        let (left, total) = (self.left(data), self.total(timer));
        let running = matches!(timer.phase, Phase::Running(_));
        let name = if timer.rest { "Break" } else { "Focus" };
        let time = format!("{}:{:02}", left / 60, left % 60);
        let started = timer.phase != Phase::Ready;
        let ring = ring(left as f32 / total.max(1) as f32).tone(Tone::Active);
        let clock = |note: &str| {
            let note = text(note).quiet().align(Align::Center);
            let words = col![text(time.clone()).hero().align(Align::Center), note].tight();
            stack![ring.grow(), middle(words.align(Align::Center))].press(Msg::Toggle)
        };
        if size.is_small() {
            return clock(match timer.phase {
                Phase::Running(_) => name,
                Phase::Paused(_) => "Paused",
                Phase::Ready => "Start",
            })
            .into();
        }

        let rounds = Self::rounds(data);
        let said = match rounds {
            0 => "No rounds yet today".to_owned(),
            1 => "1 round today".to_owned(),
            rounds => format!("{rounds} rounds today"),
        };
        let done = rounds as usize;
        let mut buttons = vec![if running {
            main_button("Pause", Msg::Toggle)
        } else {
            main_button("Start", Msg::Toggle)
        }];
        if started {
            let reset = button(Icon::ARROW_COUNTER_CLOCKWISE, "Start over", Msg::Reset);
            buttons.push(reset);
        }
        row![
            clock(match timer.phase {
                Phase::Running(_) => "left",
                Phase::Paused(_) => "paused",
                Phase::Ready => "ready",
            }),
            col![
                col![text(name).label(), text(said).quiet()].tight(),
                dots(done.clamp(6, 12), done),
                spacer(),
                row(buttons),
            ]
            .grow(),
        ]
        .loose()
        .into()
    }

    fn act(&mut self, message: Msg, data: &Self::Data, cx: &mut Cx<Msg>) {
        let (now, timer) = data;
        let left = self.left(data);
        let mut timer = timer.clone();
        match message {
            Msg::Toggle => match timer.phase {
                Phase::Running(_) if left == 0 => self.finish(now, &mut timer),
                Phase::Running(_) => timer.phase = Phase::Paused(left),
                Phase::Ready | Phase::Paused(_) => {
                    let until = now.unix + left;
                    timer.phase = Phase::Running(until);
                    cx.spawn(async move {
                        trilith::sleep(left as u32 * 1000).await;
                        Msg::Over(until)
                    });
                }
            },
            Msg::Reset => timer.phase = Phase::Ready,
            // It may have been paused or started again since.
            Msg::Over(until) if timer.phase == Phase::Running(until) => {
                if timer.rest {
                    cx.notify("The break is over", "Click the timer to start working.");
                } else {
                    cx.notify("Time for a break", "Click the timer to start it.");
                }
                self.finish(now, &mut timer);
            }
            Msg::Over(_) => return,
        }
        cx.keep("timer", &timer);
    }

    fn facts(&self, data: &Self::Data) -> impl Serialize {
        Facts {
            left: self.left(data),
            total: self.total(&data.1),
            running: matches!(data.1.phase, Phase::Running(_)),
            rest: data.1.rest,
            rounds: Self::rounds(data),
        }
    }
}

trilith::widget!(Focus);
