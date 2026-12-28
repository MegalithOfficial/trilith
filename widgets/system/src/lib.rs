use trilith::prelude::*;

struct System;

fn percent(part: f32) -> String {
    format!("{:.0}%", part * 100.)
}

fn part(used: u64, total: u64) -> f32 {
    used as f32 / total.max(1) as f32
}

impl Widget for System {
    type Data = ((Processor, Graphics), Memory);
    type Msg = ();

    fn new(_: &Settings) -> Self {
        Self
    }

    fn data(&self) -> Source<Self::Data> {
        system::processor()
            .and(system::graphics())
            .and(system::memory())
    }

    fn view(&self, ((cpu, gpu), memory): &Self::Data, size: Size) -> View<()> {
        if size.columns < 4 {
            let heat = cpu
                .celsius
                .map_or(String::new(), |celsius| format!("{celsius:.0} °C"));
            return figure("Processor", percent(cpu.load), "", heat).level(cpu.load);
        }
        let used = part(memory.used, memory.total);
        let swap = part(memory.swap_used, memory.swap_total);
        let gigabytes = |bytes: u64| format!("{:.1} GB", bytes as f32 / GB as f32);
        list(
            [
                item("Processor").value(percent(cpu.load)).level(cpu.load),
                item("Graphics").value(percent(gpu.load)).level(gpu.load),
                item("Memory")
                    .value(gigabytes(memory.used))
                    .level(used)
                    .warn_if(used > 0.9),
                item("Swap")
                    .value(gigabytes(memory.swap_used))
                    .level(swap)
                    .warn_if(swap > 0.8),
            ],
            "",
        )
        .into()
    }
}

trilith::widget!(System);
