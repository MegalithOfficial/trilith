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
        let total = format!("free of {} GB", disk.total / GB);
        figure("Disk", disk.free / GB, "GB", total)
            .level(disk.used())
            .warn_if(disk.used() > 0.92)
    }
}

trilith::widget!(DiskSpace);
