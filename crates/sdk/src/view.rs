use crate::bindings::trilith::widget::view as wire;
use std::rc::Rc;
pub use trilith_icons::Icon;
pub use wire::{Align, Mark, Paint, Sky, Tone};

enum Handler<M> {
    Press(M),
    Submit(Rc<dyn Fn(String) -> M>),
}

/// The messages in one view, numbered from `first`.
pub(crate) struct Handlers<M> {
    first: u32,
    list: Vec<Handler<M>>,
}

impl<M: Clone> Handlers<M> {
    pub fn starting_at(first: u32) -> Self {
        Self {
            first,
            list: Vec::new(),
        }
    }

    pub fn first(&self) -> u32 {
        self.first
    }

    pub fn end(&self) -> u32 {
        self.first.wrapping_add(self.list.len() as u32)
    }

    fn add(&mut self, handler: Handler<M>) -> u32 {
        let number = self.end();
        self.list.push(handler);
        number
    }

    fn press(&mut self, message: M) -> u32 {
        self.add(Handler::Press(message))
    }

    pub fn message(&self, number: u32, text: Option<String>) -> Option<M> {
        match self.list.get(number.wrapping_sub(self.first) as usize)? {
            Handler::Press(message) => Some(message.clone()),
            Handler::Submit(make) => Some(make(text?)),
        }
    }
}

type Lower<M> = Box<dyn FnOnce(&mut Handlers<M>) -> wire::Part>;

enum Kind<M> {
    Group(fn(wire::Group) -> wire::Part, Vec<Part<M>>),
    Grid(u8, Vec<Part<M>>),
    Leaf(Lower<M>),
}

/// Something in a view: a piece of text, a chart, or a group of other parts.
pub struct Part<M> {
    kind: Kind<M>,
    align: Align,
    spread: bool,
    spacing: wire::Spacing,
    grow: bool,
    press: Option<M>,
}

impl<M: Clone + 'static> Part<M> {
    fn of(kind: Kind<M>) -> Self {
        Self {
            kind,
            align: Align::Start,
            spread: false,
            spacing: wire::Spacing::Normal,
            grow: false,
            press: None,
        }
    }

    fn leaf(part: wire::Part) -> Self {
        Self::of(Kind::Leaf(Box::new(move |_| part)))
    }

    fn lazy(make: impl FnOnce(&mut Handlers<M>) -> wire::Part + 'static) -> Self {
        Self::of(Kind::Leaf(Box::new(make)))
    }

    /// Takes up the space that is left.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    /// Takes only the space it needs, for a list with something right below it.
    pub fn snug(mut self) -> Self {
        self.grow = false;
        self
    }

    /// Lines the children up across the group's direction.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Pushes the children apart to fill the space.
    pub fn spread(mut self) -> Self {
        self.spread = true;
        self
    }

    /// Keeps the children close, as parts of one thing.
    pub fn tight(mut self) -> Self {
        self.spacing = wire::Spacing::Tight;
        self
    }

    /// Keeps the children further apart than usual, such as a picture and the
    /// text next to it.
    pub fn loose(mut self) -> Self {
        self.spacing = wire::Spacing::Loose;
        self
    }

    pub fn press(mut self, message: M) -> Self {
        self.press = Some(message);
        self
    }

    /// Children come after their parent, so the result can't have loops.
    fn lower(self, nodes: &mut Vec<wire::Node>, handlers: &mut Handlers<M>) -> u32 {
        let index = nodes.len();
        nodes.push(wire::Node {
            part: wire::Part::Spacer,
            grow: self.grow,
            press: self.press.map(|message| handlers.press(message)),
        });
        let part = match self.kind {
            Kind::Leaf(make) => make(handlers),
            Kind::Grid(columns, children) => wire::Part::Grid(wire::Grid {
                children: children
                    .into_iter()
                    .map(|child| child.lower(nodes, handlers))
                    .collect(),
                columns,
            }),
            Kind::Group(make, children) => make(wire::Group {
                children: children
                    .into_iter()
                    .map(|child| child.lower(nodes, handlers))
                    .collect(),
                align: self.align,
                spread: self.spread,
                spacing: self.spacing,
            }),
        };
        nodes[index].part = part;
        index as u32
    }
}

/// Parts can be given as they are, as builders, or as plain text.
pub trait IntoPart<M> {
    fn into_part(self) -> Part<M>;
}

impl<M> IntoPart<M> for Part<M> {
    fn into_part(self) -> Part<M> {
        self
    }
}

impl<M: Clone + 'static> IntoPart<M> for &str {
    fn into_part(self) -> Part<M> {
        text(self).into_part()
    }
}

impl<M: Clone + 'static> IntoPart<M> for String {
    fn into_part(self) -> Part<M> {
        text(self).into_part()
    }
}

/// Side by side: `row!["Memory", text("47%").quiet()]`.
#[macro_export]
macro_rules! row {
    ($($part:expr),* $(,)?) => {
        $crate::row(vec![$($crate::IntoPart::into_part($part)),*])
    };
}

/// Above each other.
#[macro_export]
macro_rules! col {
    ($($part:expr),* $(,)?) => {
        $crate::column(vec![$($crate::IntoPart::into_part($part)),*])
    };
}

/// On top of each other.
#[macro_export]
macro_rules! stack {
    ($($part:expr),* $(,)?) => {
        $crate::stack(vec![$($crate::IntoPart::into_part($part)),*])
    };
}

pub fn row<M: Clone + 'static>(parts: Vec<Part<M>>) -> Part<M> {
    Part::of(Kind::Group(wire::Part::Row, parts))
}

pub fn column<M: Clone + 'static>(parts: Vec<Part<M>>) -> Part<M> {
    Part::of(Kind::Group(wire::Part::Column, parts))
}

pub fn stack<M: Clone + 'static>(parts: Vec<Part<M>>) -> Part<M> {
    Part::of(Kind::Group(wire::Part::Stack, parts))
}

pub fn grid<M: Clone + 'static>(columns: u8, parts: Vec<Part<M>>) -> Part<M> {
    Part::of(Kind::Grid(columns.max(1), parts))
}

/// Empty space that grows.
pub fn spacer<M: Clone + 'static>() -> Part<M> {
    Part::leaf(wire::Part::Spacer).grow()
}

macro_rules! builder {
    ($name:ident, |$self:ident| $part:expr) => {
        impl<M: Clone + 'static> IntoPart<M> for $name {
            fn into_part(self) -> Part<M> {
                let $self = self;
                Part::leaf($part)
            }
        }

        impl<M: Clone + 'static> From<$name> for View<M> {
            fn from(part: $name) -> Self {
                part.into_part().into()
            }
        }

        impl $name {
            /// Takes up the space that is left.
            pub fn grow<M: Clone + 'static>(self) -> Part<M> {
                self.into_part().grow()
            }

            pub fn press<M: Clone + 'static>(self, message: M) -> Part<M> {
                self.into_part().press(message)
            }
        }
    };
}

pub struct Text(wire::Text);

pub fn text(content: impl ToString) -> Text {
    Text(wire::Text {
        content: content.to_string(),
        role: wire::Role::Body,
        tone: Tone::Plain,
        align: Align::Start,
    })
}

builder!(Text, |text| wire::Part::Text(text.0));

impl Text {
    fn role(mut self, role: wire::Role) -> Self {
        self.0.role = role;
        self
    }

    /// The one thing to see from across the room. A widget has one of these.
    pub fn hero(self) -> Self {
        self.role(wire::Role::Hero)
    }

    pub fn title(self) -> Self {
        self.role(wire::Role::Title)
    }

    /// Names something else.
    pub fn label(self) -> Self {
        self.role(wire::Role::Label)
    }

    pub fn quiet(self) -> Self {
        self.role(wire::Role::Quiet)
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.0.tone = tone;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.0.align = align;
        self
    }

    /// Draws what comes after this many bytes faintly, such as words that
    /// haven't been sung yet.
    pub fn faint_from(mut self, at: usize) -> Self {
        let at = self.0.content.floor_char_boundary(at);
        self.0.content.insert(at, '\u{1}');
        self
    }

    /// Lights up the letters between these two positions one after another in
    /// this many milliseconds. What comes after them is faint.
    pub fn light_up(mut self, from: usize, to: usize, milliseconds: u32) -> Self {
        let (from, to) = (
            self.0.content.floor_char_boundary(from),
            self.0.content.floor_char_boundary(to),
        );
        if from < to {
            self.0.content.insert(to, '\u{2}');
            self.0
                .content
                .insert_str(from, &format!("\u{1}{milliseconds}\u{2}"));
        } else {
            self.0.content.insert(from, '\u{1}');
        }
        self
    }
}

pub struct Symbol(wire::Symbol);

/// One of the built-in icons: `icon(Icon::CLOUD_RAIN).title()`. It is as large
/// as a text of the same kind, and the style decides how thick its lines are.
pub fn icon(icon: Icon) -> Symbol {
    Symbol(wire::Symbol {
        icon: icon.name().into(),
        role: wire::Role::Body,
        tone: Tone::Plain,
    })
}

builder!(Symbol, |icon| wire::Part::Icon(icon.0));

impl Symbol {
    /// The one thing to see from across the room.
    pub fn hero(mut self) -> Self {
        self.0.role = wire::Role::Hero;
        self
    }

    pub fn title(mut self) -> Self {
        self.0.role = wire::Role::Title;
        self
    }

    pub fn label(mut self) -> Self {
        self.0.role = wire::Role::Label;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.0.role = wire::Role::Quiet;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.0.tone = tone;
        self
    }
}

pub struct Image(wire::Image);

/// A picture the runtime holds. `None` shows a stand-in.
pub fn image(picture: Option<u64>, label: impl Into<String>) -> Image {
    Image(wire::Image {
        picture,
        label: label.into(),
        wide: false,
        rests: false,
    })
}

builder!(Image, |image| wire::Part::Image(image.0));

impl Image {
    /// Reaches to the edges of the widget. Only for the first part of a view.
    pub fn wide(mut self) -> Self {
        self.0.wide = true;
        self
    }

    /// Makes it stand back a little, such as the cover of a paused song.
    pub fn rest_if(mut self, rests: bool) -> Self {
        self.0.rests = rests;
        self
    }
}

/// The label is shown when there is room, and read aloud when there isn't.
pub fn button<M: Clone + 'static>(icon: Icon, label: impl Into<String>, message: M) -> Part<M> {
    toggle(icon, label, false, message)
}

/// A button for something that is on or off, or for the most important of a few.
pub fn toggle<M: Clone + 'static>(
    icon: Icon,
    label: impl Into<String>,
    active: bool,
    message: M,
) -> Part<M> {
    let label = label.into();
    pressed(Some(icon), label, active, message)
}

/// The one thing to do here, in words.
pub fn main_button<M: Clone + 'static>(label: impl Into<String>, message: M) -> Part<M> {
    pressed(None, label.into(), true, message)
}

fn pressed<M: Clone + 'static>(
    icon: Option<Icon>,
    label: String,
    active: bool,
    message: M,
) -> Part<M> {
    Part::lazy(move |handlers| {
        wire::Part::Button(wire::Button {
            icon: icon.map(|icon| icon.name().into()),
            label,
            active,
            press: handlers.press(message),
        })
    })
}

/// A text field, for example `field("Add a task", Msg::Add)`.
pub fn field<M: Clone + 'static>(
    placeholder: impl Into<String>,
    submit: impl Fn(String) -> M + 'static,
) -> Part<M> {
    text_field(placeholder.into(), submit, false)
}

/// A field that sends its text after every letter, such as a search.
pub fn live_field<M: Clone + 'static>(
    placeholder: impl Into<String>,
    change: impl Fn(String) -> M + 'static,
) -> Part<M> {
    text_field(placeholder.into(), change, true)
}

fn text_field<M: Clone + 'static>(
    placeholder: String,
    submit: impl Fn(String) -> M + 'static,
    live: bool,
) -> Part<M> {
    Part::lazy(move |handlers| {
        wire::Part::Field(wire::Field {
            placeholder,
            submit: handlers.add(Handler::Submit(Rc::new(submit))),
            live,
        })
    })
}

pub struct Level(wire::Amount, bool);

/// An amount from 0 to 1, as a bar.
pub fn level(value: f32) -> Level {
    Level(
        wire::Amount {
            value: value.clamp(0., 1.),
            tone: Tone::Plain,
            caption: String::new(),
        },
        false,
    )
}

/// An amount from 0 to 1, as a circle. It fills its space if it grows, and
/// something else can go in it: `stack![ring(0.4), middle(icon(Icon::CPU))]`.
pub fn ring(value: f32) -> Level {
    Level(level(value).0, true)
}

builder!(Level, |level| if level.1 {
    wire::Part::Ring(level.0)
} else {
    wire::Part::Level(level.0)
});

impl Level {
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.0.caption = caption.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.0.tone = tone;
        self
    }

    pub fn warn_if(self, warn: bool) -> Self {
        if warn { self.tone(Tone::Warning) } else { self }
    }
}

pub struct Chart(wire::Chart);

fn chart(kind: wire::ChartKind, values: impl IntoIterator<Item = f32>) -> Chart {
    Chart(wire::Chart {
        kind,
        values: values.into_iter().collect(),
        labels: Vec::new(),
        marked: None,
        most: None,
    })
}

pub fn line_chart(values: impl IntoIterator<Item = f32>) -> Chart {
    chart(wire::ChartKind::Line, values)
}

pub fn bar_chart(values: impl IntoIterator<Item = f32>) -> Chart {
    chart(wire::ChartKind::Bars, values)
}

builder!(Chart, |chart| wire::Part::Chart(chart.0));

impl Chart {
    /// Below the values, evenly spread. May be fewer than the values.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Makes one value stand out.
    pub fn mark(mut self, index: usize) -> Self {
        self.0.marked = Some(index as u32);
        self
    }

    /// What a full bar stands for. Without it, the highest value fills one.
    pub fn most(mut self, most: f32) -> Self {
        self.0.most = Some(most);
        self
    }
}

pub struct Steps(wire::Steps);

fn steps(kind: wire::StepsKind, count: usize, done: usize) -> Steps {
    Steps(wire::Steps {
        kind,
        count: count.min(255) as u8,
        done: done.min(255) as u8,
        now: None,
    })
}

/// Thin lines next to each other, up to `done` of them clear.
pub fn ruler(count: usize, done: usize) -> Steps {
    steps(wire::StepsKind::Ruler, count, done)
}

/// A [`ruler`] around a circle, with space for something in it.
pub fn dial(count: usize, done: usize) -> Steps {
    steps(wire::StepsKind::Dial, count, done)
}

/// Blocks that fill the width, such as one for each task.
pub fn blocks(count: usize, done: usize) -> Steps {
    steps(wire::StepsKind::Blocks, count, done)
}

pub fn dots(count: usize, done: usize) -> Steps {
    steps(wire::StepsKind::Dots, count, done)
}

builder!(Steps, |steps| wire::Part::Steps(steps.0));

impl Steps {
    /// Makes one of them stand out.
    pub fn mark(mut self, index: usize) -> Self {
        self.0.now = Some(index.min(255) as u8);
        self
    }
}

pub struct Range(wire::Range);

/// A stretch of a scale from 0 to 1, such as the coldest to the warmest hour of
/// a day.
pub fn range(start: f32, end: f32) -> Range {
    Range(wire::Range {
        start,
        end,
        point: None,
    })
}

builder!(Range, |range| wire::Part::Range(range.0));

impl Range {
    pub fn point(mut self, at: f32) -> Self {
        self.0.point = Some(at);
        self
    }
}

/// Parts of one whole next to each other. `Tone::Active` is for the one that
/// the number above them is about.
pub fn shares<M: Clone + 'static>(shares: impl IntoIterator<Item = (f32, Tone)>) -> Part<M> {
    let share = |(value, tone)| level(value).tone(tone).0;
    Part::leaf(wire::Part::Shares(shares.into_iter().map(share).collect()))
}

/// Lines that are read one after another, such as lyrics. They move on with the
/// one at `now`.
pub fn verses<M: Clone + 'static>(
    lines: impl IntoIterator<Item = Text>,
    now: Option<usize>,
) -> Part<M> {
    Part::leaf(wire::Part::Verses(wire::Verses {
        lines: lines.into_iter().map(|line| line.0.content).collect(),
        now: now.map(|now| now as u32),
    }))
    .grow()
}

/// A line in a [`list`].
pub struct Item<M> {
    item: wire::Item,
    press: Option<M>,
}

pub fn item<M>(text: impl Into<String>) -> Item<M> {
    Item {
        item: wire::Item {
            mark: Mark::None,
            lead: String::new(),
            text: text.into(),
            note: String::new(),
            value: String::new(),
            facts: Vec::new(),
            level: None,
            tone: Tone::Plain,
            dim: false,
            press: None,
        },
        press: None,
    }
}

impl<M> Item<M> {
    pub fn value(mut self, value: impl ToString) -> Self {
        self.item.value = value.to_string();
        self
    }

    /// Comes first and stands out, such as a port or a time.
    pub fn lead(mut self, lead: impl ToString) -> Self {
        self.item.lead = lead.to_string();
        self
    }

    /// A second line below the text.
    pub fn note(mut self, note: impl ToString) -> Self {
        self.item.note = note.to_string();
        self
    }

    /// A smaller fact, dropped when there is no room.
    pub fn fact(self, fact: impl ToString) -> Self {
        self.with_fact(fact, Tone::Plain)
    }

    /// A fact that is new to whoever looks at it.
    pub fn news(self, fact: impl ToString) -> Self {
        self.with_fact(fact, Tone::Active)
    }

    fn with_fact(mut self, fact: impl ToString, tone: Tone) -> Self {
        let text = fact.to_string();
        self.item.facts.push(wire::Fact { text, tone });
        self
    }

    pub fn level(mut self, level: f32) -> Self {
        self.item.level = Some(level.clamp(0., 1.));
        self
    }

    pub fn mark(mut self, mark: Mark) -> Self {
        self.item.mark = mark;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.item.tone = tone;
        self
    }

    pub fn warn_if(self, warn: bool) -> Self {
        if warn { self.tone(Tone::Warning) } else { self }
    }

    pub fn dim_if(mut self, dim: bool) -> Self {
        self.item.dim = dim;
        self
    }

    pub fn press(mut self, message: M) -> Self {
        self.press = Some(message);
        self
    }
}

/// Lines that scroll when there are too many. `empty` stands in for them when
/// there are none.
pub fn list<M: Clone + 'static>(
    items: impl IntoIterator<Item = Item<M>>,
    empty: impl Into<String>,
) -> Part<M> {
    let items: Vec<_> = items.into_iter().collect();
    let empty = empty.into();
    Part::lazy(move |handlers| {
        wire::Part::Items(wire::Items {
            items: items
                .into_iter()
                .map(|Item { mut item, press }| {
                    item.press = press.map(|message| handlers.press(message));
                    item
                })
                .collect(),
            empty,
        })
    })
    .grow()
}

pub struct Tab<M> {
    name: String,
    count: Option<u32>,
    selected: bool,
    message: M,
}

pub fn tab<M>(name: impl Into<String>, selected: bool, message: M) -> Tab<M> {
    Tab {
        name: name.into(),
        count: None,
        selected,
        message,
    }
}

impl<M> Tab<M> {
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count as u32);
        self
    }
}

pub fn tabs<M: Clone + 'static>(tabs: impl IntoIterator<Item = Tab<M>>) -> Part<M> {
    let tabs: Vec<_> = tabs.into_iter().collect();
    Part::lazy(move |handlers| {
        wire::Part::Tabs(
            tabs.into_iter()
                .map(|tab| wire::Tab {
                    name: tab.name,
                    count: tab.count,
                    selected: tab.selected,
                    press: handlers.press(tab.message),
                })
                .collect(),
        )
    })
}

/// The month `now` is in, with today marked.
pub fn month<M: Clone + 'static>(now: &crate::source::types::Moment) -> Part<M> {
    let offset = (i32::from(now.weekday) - (i32::from(now.day) - 1)).rem_euclid(7);
    days(now.day, now.days_in_month, offset as u8)
}

/// Any month. `offset` is how many days of its first week belong to the one
/// before. `today` is 0 if it is still to come, and after the last day if it is
/// over.
pub fn days<M: Clone + 'static>(today: u8, days: u8, offset: u8) -> Part<M> {
    Part::leaf(wire::Part::Month(wire::Month {
        today,
        days,
        offset,
    }))
    .grow()
}

pub struct Heat(wire::Heat);

/// Weeks of seven days, each from 0 to 4. The last one is today.
pub fn heat(weeks: Vec<Vec<u8>>) -> Heat {
    Heat(wire::Heat {
        weeks,
        notes: Vec::new(),
    })
}

builder!(Heat, |heat| wire::Part::Heat(heat.0));

impl Heat {
    /// What to say about each day when the pointer is on it.
    pub fn notes(mut self, notes: impl IntoIterator<Item = String>) -> Self {
        self.0.notes = notes.into_iter().collect();
        self
    }
}

pub fn sky<M: Clone + 'static>(sky: Sky, night: bool) -> Part<M> {
    Part::leaf(wire::Part::Sky((sky, night)))
}

/// Shapes of your own, in a space of any size that is scaled to fit. The paints
/// are names for the style's colours.
pub struct Drawing(wire::Drawing);

pub fn drawing(width: f32, height: f32, label: impl Into<String>) -> Drawing {
    Drawing(wire::Drawing {
        width,
        height,
        shapes: Vec::new(),
        label: label.into(),
    })
}

builder!(Drawing, |drawing| wire::Part::Drawing(drawing.0));

impl Drawing {
    fn shape(mut self, form: wire::Form, paint: Paint) -> Self {
        self.0.shapes.push(wire::Shape {
            form,
            paint,
            outline: None,
        });
        self
    }

    pub fn rect(self, x: f32, y: f32, width: f32, height: f32, radius: f32, paint: Paint) -> Self {
        let form = wire::Form::Box((wire::Point { x, y }, width, height, radius));
        self.shape(form, paint)
    }

    pub fn circle(self, x: f32, y: f32, radius: f32, paint: Paint) -> Self {
        self.shape(wire::Form::Circle((wire::Point { x, y }, radius)), paint)
    }

    /// A line through these points, this thick.
    pub fn line(
        self,
        points: impl IntoIterator<Item = (f32, f32)>,
        thickness: f32,
        paint: Paint,
    ) -> Self {
        let points = points.into_iter().map(|(x, y)| wire::Point { x, y });
        self.shape(wire::Form::Line(points.collect()), paint)
            .outline(thickness)
    }

    /// Draws the last shape's outline in place of its inside.
    pub fn outline(mut self, thickness: f32) -> Self {
        if let Some(shape) = self.0.shapes.last_mut() {
            shape.outline = Some(thickness);
        }
        self
    }
}

/// Everything a widget shows: a part, and the surface it sits on.
pub struct View<M> {
    part: Part<M>,
    level: Option<f32>,
    tone: Tone,
    sky: Option<(Sky, bool)>,
    press: Option<M>,
}

impl<M: Clone + 'static> From<Part<M>> for View<M> {
    fn from(part: Part<M>) -> Self {
        Self {
            part: part.grow(),
            level: None,
            tone: Tone::Plain,
            sky: None,
            press: None,
        }
    }
}

impl<M: Clone + 'static> View<M> {
    pub fn new(part: impl IntoPart<M>) -> Self {
        part.into_part().into()
    }

    /// How full the whole widget is, from 0 to 1.
    pub fn level(mut self, level: f32) -> Self {
        self.level = Some(level.clamp(0., 1.));
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn warn_if(self, warn: bool) -> Self {
        if warn { self.tone(Tone::Warning) } else { self }
    }

    /// Lets the style draw the weather behind everything.
    pub fn sky(mut self, sky: Sky, night: bool) -> Self {
        self.sky = Some((sky, night));
        self
    }

    /// Makes the whole widget a button.
    pub fn press(mut self, message: M) -> Self {
        self.press = Some(message);
        self
    }

    pub(crate) fn lower(self, handlers: &mut Handlers<M>) -> wire::View {
        let mut nodes = Vec::new();
        self.part.lower(&mut nodes, handlers);
        wire::View {
            tile: wire::Tile {
                level: self.level,
                tone: self.tone,
                sky: self.sky,
                press: self.press.map(|message| handlers.press(message)),
            },
            nodes,
        }
    }
}

/// The usual small widget: a name, one number and a note.
pub fn figure<M: Clone + 'static>(
    label: impl ToString,
    value: impl ToString,
    unit: impl ToString,
    note: impl ToString,
) -> View<M> {
    let unit = unit.to_string();
    let mut value = vec![text(value).hero().into_part()];
    if !unit.is_empty() {
        value.push(text(unit).title().into_part());
    }
    col![
        text(label).label(),
        col![row(value).tight().align(Align::End), text(note).quiet()].tight(),
    ]
    .spread()
    .into()
}

/// In the middle of the space there is, such as in a [`ring`].
pub fn middle<M: Clone + 'static>(part: impl IntoPart<M>) -> Part<M> {
    col![spacer(), part, spacer()].align(Align::Center).grow()
}

/// Nothing to show yet, and what to do about it.
pub fn notice<M: Clone + 'static>(
    icon: Icon,
    title: impl ToString,
    body: impl ToString,
) -> View<M> {
    let words = col![
        text(title).label().align(Align::Center),
        text(body).quiet().align(Align::Center),
    ];
    middle(col![self::icon(icon).title(), words.tight()].align(Align::Center)).into()
}
