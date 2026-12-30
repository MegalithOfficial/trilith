use trilith::prelude::*;

struct DiskSpace {
    path: String,
}

impl Widget for DiskSpace {
    type Data = Disk;
    type Msg = ();

    fn new(settings: &Settings) -> Self {
        Self {
            path: settings.text("path").into(),
        }
    }

    fn data(&self) -> Source<Disk> {
        system::disk(&self.path)
    }

    fn view(&self, disk: &Disk, _: Size) -> View<()> {
        let is_full = disk.used() > 0.92;
        let (title, shape, tone) = if is_full {
            ("Nearly full", Icon::WARNING, Tone::Warning)
        } else {
            ("Disk", Icon::HARD_DRIVE, Tone::Active)
        };
        let shape = icon(shape).label();
        let shape = if is_full { shape.tone(tone) } else { shape };
        let (free, unit) = size(disk.free);
        let (total, total_unit) = size(disk.total);
        col![
            row![text(title).label(), spacer(), shape],
            spacer(),
            col![
                row![text(free).hero(), text(unit).title()]
                    .tight()
                    .align(Align::End),
                text(format!("free of {total} {total_unit}")).quiet(),
            ]
            .tight(),
            shares([(disk.used(), Tone::Plain), (1. - disk.used(), tone)]),
        ]
        .into()
    }
}

/// In the unit that makes it a short number.
fn size(bytes: u64) -> (String, &'static str) {
    let terabytes = bytes as f64 / (1000 * GB) as f64;
    if terabytes < 1. {
        return ((bytes / GB).to_string(), "GB");
    }
    let rounded = format!("{terabytes:.1}");
    (rounded.trim_end_matches(".0").to_owned(), "TB")
}

trilith::widget!(DiskSpace);
