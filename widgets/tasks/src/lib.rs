use trilith::prelude::*;

#[derive(Clone, Serialize, Deserialize)]
struct Task {
    text: String,
    done: bool,
}

#[derive(Clone, Deserialize)]
enum Msg {
    Add(String),
    Toggle(usize),
    Clear,
}

struct Tasks {
    title: String,
}

impl Widget for Tasks {
    type Data = Vec<Task>;
    type Msg = Msg;

    fn new(settings: &Settings) -> Self {
        Self {
            title: settings.text("title").into(),
        }
    }

    fn data(&self) -> Source<Vec<Task>> {
        storage::kept("tasks")
    }

    fn view(&self, tasks: &Vec<Task>, size: Size) -> View<Msg> {
        let (done, left): (Vec<_>, Vec<_>) =
            tasks.iter().enumerate().partition(|(_, task)| task.done);
        let title = text(&self.title).label();
        let progress = blocks(tasks.len(), done.len());
        if size.is_small() {
            let (count, note) = match left.first() {
                Some((_, next)) => (left.len(), format!("Next: {}", next.text)),
                None => (0, "Nothing left to do".to_owned()),
            };
            return col![
                row![title, spacer(), icon(Icon::CHECK_CIRCLE).label()],
                spacer(),
                col![text(count).hero(), text(note).quiet()].tight(),
                progress,
            ]
            .into();
        }
        let lines = left.iter().chain(&done).map(|(index, task)| {
            item(&task.text)
                .mark(Mark::Checkbox(task.done))
                .dim_if(task.done)
                .press(Msg::Toggle(*index))
        });
        let lines = list(lines, "Nothing to do yet");
        let lines = if tasks.is_empty() {
            lines
        } else {
            lines.snug()
        };
        let add = field("Add a task", Msg::Add);
        if !size.is_tall() {
            return col![lines, spacer(), add].into();
        }
        let corner = if done.is_empty() {
            text(format!("{} left", left.len())).quiet().into_part()
        } else {
            let clear = text(format!("Clear {} done", done.len()));
            clear.quiet().press(Msg::Clear)
        };
        if tasks.is_empty() {
            return col![title, lines, add].into();
        }
        col![
            row![title, spacer(), corner],
            progress,
            lines,
            add,
            spacer()
        ]
        .into()
    }

    fn act(&mut self, message: Msg, tasks: &Vec<Task>, cx: &mut Cx<Msg>) {
        let mut tasks = tasks.clone();
        match message {
            Msg::Add(text) if text.trim().is_empty() => return,
            Msg::Add(text) => tasks.push(Task { text, done: false }),
            Msg::Toggle(index) => {
                if let Some(task) = tasks.get_mut(index) {
                    task.done = !task.done;
                }
            }
            Msg::Clear => tasks.retain(|task| !task.done),
        }
        cx.keep("tasks", &tasks);
    }
}

trilith::widget!(Tasks);
