use trilith_design::prelude::*;
use trilith_win95::*;

#[derive(Deserialize)]
struct Task {
    text: String,
    done: bool,
}

#[derive(Serialize)]
enum Msg {
    Add(String),
    Toggle(usize),
    Clear,
}

const LINE: f32 = 25.;

fn draw(tasks: Vec<Task>, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let (done, left): (Vec<_>, Vec<_>) = tasks.iter().enumerate().partition(|(_, task)| task.done);
    let (top, wide, high) = (67., w - 24., h - 67. - 40.);
    let lines = left
        .iter()
        .chain(&done)
        .enumerate()
        .map(|(line, (index, task))| {
            let mark = icon(Icon::CHECK, 12.).style(Weight::Bold).fill(ACCENT);
            let mut parts = vec![
                // Makes all of the line something to press.
                rect(wide - 4., LINE).fill("#ffffff01"),
                sunken(15., 15.).at(8., 5.),
                words(&task.text)
                    .fill(if task.done { QUIET } else { TEXT })
                    .cut(wide - 46.)
                    .at(32., LINE / 2.),
            ];
            if task.done {
                parts.push(mark.at(15.5, 12.5));
            }
            group(parts)
                .label(&task.text)
                .press(Msg::Toggle(*index))
                .at(14., top + 4. + line as f32 * LINE)
        });
    let clear = button(96., 26., caption("Clear done"), "Clear done");
    window(place, "Tasks", Icon::NOTE_PENCIL)
        .add(sunken(wide, 28.).at(12., 33.))
        .add(
            field(wide - 16., 28., "Type a task and press Enter", Msg::Add)
                .font(FONT)
                .size(13.)
                .fill(TEXT)
                .at(20., 33.),
        )
        .add(sunken(wide, high).at(12., top))
        .add_if(tasks.is_empty(), || {
            caption("Nothing to do yet")
                .fill(QUIET)
                .at(w / 2., top + high / 2.)
        })
        .add(
            group(lines)
                .name("tasks")
                .clip(14., top + 2., wide - 4., high - 4.),
        )
        .add(
            panel(
                wide - if done.is_empty() { 0. } else { 102. },
                24.,
                format!("{} to do, {} done", left.len(), done.len()),
            )
            .at(12., h - 33.),
        )
        .add_if(!done.is_empty(), || {
            clear.press(Msg::Clear).at(w - 108., h - 34.)
        })
}

trilith_design::design!(draw);
