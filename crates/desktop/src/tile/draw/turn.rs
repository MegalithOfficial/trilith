use super::*;
use std::{collections::HashSet, mem};

const GONE: f32 = 0.4;
const COMES: f32 = 0.4;
/// Keeps the ids of what goes away apart from those of what stays.
const LEAVING: usize = 5_000;

/// From what was there before a press to what is there now.
#[derive(Clone, Copy)]
pub struct Turn<'a> {
    pub before: &'a Node,
    pub share: f32,
    /// Where the button is that opened the text field, in the window.
    pub from: Option<Point<Pixels>>,
}

#[derive(Clone, Copy)]
pub struct Passing {
    pub opacity: f32,
    leaves: bool,
    /// How far the text field has grown out of its button.
    open: Option<f32>,
}

/// Whether one can become the other without a transition.
pub(super) fn alike(before: &Node, now: &Node) -> bool {
    if let (Part::Items(before), Part::Items(now)) = (&before.part, &now.part) {
        let titles = |items: &Items| -> HashSet<String> {
            let titles = items.items.iter().map(|item| item.text.clone());
            titles.collect()
        };
        // Adding, removing or renaming one line isn't a different list.
        return titles(before).symmetric_difference(&titles(now)).count() <= 2;
    }
    mem::discriminant(&before.part) == mem::discriminant(&now.part)
        && before.children.len() == now.children.len()
}

impl Draw<'_> {
    pub(super) fn swap(
        &mut self,
        before: &Node,
        now: &Node,
        turn: Turn,
        window: &mut Window,
    ) -> AnyElement {
        let share = turn.share;
        let grown = 1. - (1. - share).powi(3);
        let opens = turn.from.is_some() && before.children.len() != now.children.len();

        let next = self.next;
        self.next += LEAVING;
        let press = mem::replace(&mut self.press, Rc::new(|_, _, _| {}));
        self.passing = Some(Passing {
            opacity: (1. - share / GONE).max(0.),
            leaves: true,
            open: opens.then_some(1. - grown),
        });
        let gone = self.node(before, None, window);
        self.next = next;
        self.press = press;
        self.passing = Some(Passing {
            opacity: ((share - COMES) / (1. - COMES)).max(0.),
            leaves: false,
            open: opens.then_some(grown),
        });
        let comes = self.node(now, None, window);
        self.passing = None;

        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .when(now.grow, |both| both.flex_1().min_h_0())
            .child(div().absolute().inset_0().flex().flex_col().child(gone))
            .child(comes)
            .into_any_element()
    }

    pub(super) fn text_field(&mut self) -> AnyElement {
        let height = self.style.item.height.max(36. * self.scale);
        let radius = px(self.style.item.radius);
        let well = self.well();
        let field = div()
            .relative()
            .h(px(height))
            .px(self.px(14.))
            .flex()
            .items_center()
            .text_size(px(self.style.text(Role::Body).size));
        let Some(passing) = self.passing else {
            let field = field.rounded(radius).bg(well);
            return field.children(self.field.take()).into_any_element();
        };
        let content = (!passing.leaves).then(|| self.field.take()).flatten();
        let content = content.map(|content| {
            let content = div().flex_1().min_w_0().child(content);
            content.opacity(passing.opacity)
        });
        let grown = passing.open.zip(self.turn.and_then(|turn| turn.from));
        let Some((open, from)) = grown else {
            let back = div().absolute().inset_0().rounded(radius).bg(well);
            return field
                .child(back.opacity(passing.opacity))
                .children(content)
                .into_any_element();
        };
        let button = self.px(36.);
        // The button it shrinks into has the same colour.
        let back = canvas(
            |_, _, _| {},
            move |whole, _, window, _| {
                let left = (from.x - button / 2.).clamp(whole.left(), whole.right() - button);
                let left = whole.left() + (left - whole.left()) * (1. - open);
                let right = (from.x + button / 2.).clamp(whole.left() + button, whole.right());
                let right = whole.right() - (whole.right() - right) * (1. - open);
                let bounds =
                    Bounds::from_corners(point(left, whole.top()), point(right, whole.bottom()));
                window.paint_quad(gpui::fill(bounds, well).corner_radii(radius));
            },
        );
        field
            .child(back.absolute().inset_0())
            .children(content)
            .into_any_element()
    }
}
