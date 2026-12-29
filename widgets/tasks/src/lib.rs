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
        let left = tasks.iter().filter(|task| !task.done).count();
        let shown = tasks.iter().enumerate();
        // Without room for all, only what is left counts.
        let shown = shown.filter(|(_, task)| size.is_tall() || !task.done);
        let lines = shown.map(|(index, task)| {
            item(&task.text)
                .mark(Mark::Checkbox(task.done))
                .dim_if(task.done)
                .press(Msg::Toggle(index))
        });
        let lines = list(lines, "Nothing to do");
        let add = field("Add a task", Msg::Add);
        if !size.is_tall() {
            return col![lines.grow(), add].into();
        }
        let corner = if left < tasks.len() {
            text("Clear done").quiet().press(Msg::Clear)
        } else {
            text(left).quiet().into_part()
        };
        col![
            row![text(&self.title).label(), spacer(), corner],
            lines.grow(),
            add,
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
