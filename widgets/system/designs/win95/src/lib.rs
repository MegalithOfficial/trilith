use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Load {
    load: f32,
}

#[derive(Deserialize)]
struct Memory {
    used: u64,
    total: u64,
    swap_used: u64,
    swap_total: u64,
}

type System = ((Load, Load), Memory);

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

fn draw(((processor, graphics), memory): System, place: &Place) -> Scene {
    let w = place.width;
    let part = |used: u64, total: u64| used as f32 / total.max(1) as f32;
    let percent = |load: f32| format!("{:.0}%", load * 100.);
    let lines = [
        ("Processor", processor.load, 0.95, percent(processor.load)),
        ("Graphics", graphics.load, 0.98, percent(graphics.load)),
        (
            "Memory",
            part(memory.used, memory.total),
            0.9,
            gigabytes(memory.used),
        ),
        (
            "Swap",
            part(memory.swap_used, memory.swap_total),
            0.8,
            gigabytes(memory.swap_used),
        ),
    ];
    let lines = lines.into_iter().enumerate();
    window(place, "System Monitor", Icon::CPU).extend(lines.map(|(index, line)| {
        let (name, level, most, value) = line;
        let color = if level > most { BAD } else { ACCENT };
        group([
            words(name).at(12., 11.),
            progress(204., 22., level, color).at(86., 0.),
            words(value)
                .anchor(Across::End, Along::Middle)
                .at(w - 12., 11.),
        ])
        .at(0., 34. + index as f32 * 35.)
    }))
}

trilith_design::design!(draw);
