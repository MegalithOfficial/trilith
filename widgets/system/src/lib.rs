use std::collections::VecDeque;
use trilith::prelude::*;

/// How many readings the small widget shows.
const REMEMBERED: usize = 24;

#[derive(Clone, Copy, PartialEq)]
enum Meter {
    Processor,
    Graphics,
    Memory,
    Swap,
}

struct Reading {
    level: f32,
    value: String,
    /// More about it, for the corner.
    note: String,
}

struct System {
    shown: Meter,
    in_bars: bool,
    /// Of the one that is shown, the newest last.
    history: VecDeque<f32>,
}

type Load = ((Processor, Graphics), Memory);

impl Meter {
    const ALL: [Self; 4] = [Self::Processor, Self::Graphics, Self::Memory, Self::Swap];

    fn name(self) -> &'static str {
        match self {
            Self::Processor => "Processor",
            Self::Graphics => "Graphics",
            Self::Memory => "Memory",
            Self::Swap => "Swap",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Processor => Icon::CPU,
            Self::Graphics => Icon::GRAPHICS_CARD,
            Self::Memory => Icon::MEMORY,
            Self::Swap => Icon::SWAP,
        }
    }

    /// From here on it slows the computer down.
    fn most(self) -> f32 {
        match self {
            Self::Processor => 0.95,
            Self::Graphics => 0.98,
            Self::Memory => 0.9,
            Self::Swap => 0.8,
        }
    }

    fn read(self, ((cpu, gpu), memory): &Load) -> Reading {
        let load = |level: f32, celsius: Option<f32>| Reading {
            level,
            value: percent(level),
            note: celsius.map_or(String::new(), |celsius| format!("{celsius:.0}°")),
        };
        let bytes = |used: u64, total: u64| Reading {
            level: used as f32 / total.max(1) as f32,
            value: gigabytes(used),
            note: gigabytes(used),
        };
        match self {
            Self::Processor => load(cpu.load, cpu.celsius),
            Self::Graphics => load(gpu.load, gpu.celsius),
            Self::Memory => bytes(memory.used, memory.total),
            Self::Swap => bytes(memory.swap_used, memory.swap_total),
        }
    }
}

fn percent(part: f32) -> String {
    format!("{:.0}%", part * 100.)
}

fn gigabytes(bytes: u64) -> String {
    let amount = bytes as f32 / GB as f32;
    if amount < 10. {
        format!("{amount:.1} GB")
    } else {
        format!("{amount:.0} GB")
    }
}

impl System {
    fn small(&self, load: &Load) -> View<()> {
        let reading = self.shown.read(load);
        // The oldest are still missing after a start.
        let missing = REMEMBERED - self.history.len();
        let history = std::iter::repeat_n(0., missing).chain(self.history.iter().copied());
        col![
            row![
                text(self.shown.name()).label(),
                spacer(),
                text(reading.note).quiet(),
            ],
            text(percent(reading.level)).hero(),
            bar_chart(history).most(1.).mark(REMEMBERED - 1).grow(),
        ]
        .into()
    }
}

impl Widget for System {
    type Data = Load;
    type Msg = ();

    fn new(settings: &Settings) -> Self {
        let shown = settings.text("shown");
        let meter = Meter::ALL.into_iter().find(|meter| meter.name() == shown);
        Self {
            shown: meter.unwrap_or(Meter::Processor),
            in_bars: settings.text("layout") == "Bars",
            history: VecDeque::new(),
        }
    }

    fn data(&self) -> Source<Load> {
        system::processor()
            .and(system::graphics())
            .and(system::memory())
    }

    fn follow(&mut self, load: &Load, _: &mut Cx<()>) {
        self.history.push_back(self.shown.read(load).level);
        if self.history.len() > REMEMBERED {
            self.history.pop_front();
        }
    }

    fn view(&self, load: &Load, size: Size) -> View<()> {
        if size.is_small() {
            return self.small(load);
        }
        if self.in_bars {
            list(Meter::ALL.map(|meter| bar(meter, load)), "").into()
        } else {
            row(Meter::ALL.map(|meter| gauge(meter, load)).into()).into()
        }
    }
}

fn bar(meter: Meter, load: &Load) -> Item<()> {
    let reading = meter.read(load);
    item(meter.name())
        .value(reading.value)
        .level(reading.level)
        .warn_if(reading.level > meter.most())
}

fn gauge(meter: Meter, load: &Load) -> Part<()> {
    let reading = meter.read(load);
    let tone = if reading.level > meter.most() {
        Tone::Warning
    } else {
        Tone::Active
    };
    let ring = ring(reading.level).tone(tone);
    col![
        stack![ring.grow(), middle(icon(meter.icon()).title())].grow(),
        col![
            text(meter.name()).label().align(Align::Center),
            text(reading.value).quiet().align(Align::Center),
        ]
        .tight(),
    ]
    .grow()
}

trilith::widget!(System);
