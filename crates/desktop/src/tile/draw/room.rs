use super::*;

/// What fits in a circle, as a part of its width.
const IN_CIRCLE: f32 = 0.64;

/// Whether the other parts of a stack are in the middle of a circle.
fn is_around(node: &Node) -> bool {
    match node.children.first().map(|child| &child.part) {
        Some(Part::Ring(_)) => true,
        Some(Part::Steps(steps)) => steps.kind == StepsKind::Dial,
        _ => false,
    }
}

/// As wide as it is tall, however much space there is next to it.
pub(super) fn is_square(node: &Node) -> bool {
    match &node.part {
        _ if node.grow => false,
        Part::Image(_) => true,
        Part::Stack(_) => is_around(node) && node.children[0].grow,
        _ => false,
    }
}

impl Draw<'_> {
    pub(super) fn gap(&self, group: &Group) -> f32 {
        let tile = &self.style.tile;
        match group.spacing {
            Spacing::Normal => tile.gap,
            Spacing::Tight => tile.tight,
            Spacing::Loose => tile.gap + 12. * self.scale,
        }
    }

    pub(super) fn line_of(&self, role: Role) -> f32 {
        let kind = self.style.text(role);
        kind.line(kind.size)
    }

    /// How tall a part is when nothing makes it grow. 0 for those that take what
    /// they get.
    fn tall(&self, node: &Node) -> f32 {
        let children = || node.children.iter().map(|child| self.tall(child));
        let caption = |amount: &Amount| {
            if amount.caption.is_empty() {
                0.
            } else {
                4. * self.scale + self.line_of(Role::Quiet)
            }
        };
        match &node.part {
            Part::Row(_) => children().fold(0., f32::max),
            Part::Column(group) => {
                let gaps = node.children.len().saturating_sub(1) as f32 * self.gap(group);
                children().sum::<f32>() + gaps
            }
            Part::Stack(_) => children().next().unwrap_or(0.),
            Part::Text(text) if text.role == Role::Hero => 0.,
            Part::Text(text) => self.line_of(text.role),
            Part::Icon(symbol) => self.icon_height(symbol.role),
            Part::Button(_) => 36. * self.scale,
            Part::Field(_) => self.field_height(),
            Part::Level(amount) => 5. * self.scale + caption(amount),
            Part::Ring(amount) if !node.grow => 64. * self.scale + caption(amount),
            Part::Steps(steps) => match steps.kind {
                StepsKind::Ruler => 14. * self.scale,
                StepsKind::Blocks => 5. * self.scale,
                StepsKind::Dots => 9. * self.scale,
                StepsKind::Dial => 0.,
            },
            Part::Range(_) => self.line_of(Role::Body),
            Part::Shares(_) => 8. * self.scale,
            Part::Tabs(_) => 30. * self.scale,
            Part::Sky(_) => 56. * self.scale,
            Part::Heat(_) => 95. * self.scale,
            // Any lower and all the bars look the same.
            Part::Chart(_) => 24. * self.scale,
            Part::Items(items) if !node.grow => {
                items.items.len() as f32 * (self.row_height(items) + self.style.item.gap)
            }
            _ => 0.,
        }
    }

    fn wide(&self, node: &Node, window: &Window) -> f32 {
        let children = || node.children.iter().map(|child| self.wide(child, window));
        match &node.part {
            _ if node.grow => 0.,
            Part::Row(group) => {
                let gaps = node.children.len().saturating_sub(1) as f32 * self.gap(group);
                children().sum::<f32>() + gaps
            }
            _ if is_square(node) => self.room.height,
            Part::Column(_) | Part::Stack(_) => children().fold(0., f32::max),
            Part::Text(text) if text.role == Role::Hero => 0.,
            Part::Text(text) => {
                let kind = self.style.text(text.role);
                self.measure(&text.content, kind, kind.size, window).ceil() + 1.
            }
            Part::Icon(symbol) => self.style.text(symbol.role).size * 1.25,
            Part::Button(_) => 36. * self.scale,
            Part::Ring(_) => 64. * self.scale,
            _ => 0.,
        }
    }

    /// The space each child of a group gets, which large texts and lists need to
    /// know before anything is laid out.
    pub(super) fn rooms(&self, node: &Node, window: &Window) -> Vec<Size<f32>> {
        let room = self.room;
        let share = |whole: f32, needs: &[f32], index: usize, gap: f32| {
            let others = needs.iter().sum::<f32>() - needs[index];
            let growing = node
                .children
                .iter()
                .filter(|child| child.grow && !matches!(child.part, Part::Spacer));
            let growing = growing.count().max(1) as f32;
            let left = whole - gap * needs.len().saturating_sub(1) as f32;
            match node.children[index].grow {
                true => (left - others) / growing,
                false => left - others,
            }
        };
        let count = node.children.len();
        match &node.part {
            Part::Row(group) => {
                let children = node.children.iter();
                let needs: Vec<_> = children.map(|child| self.wide(child, window)).collect();
                let width = |index| share(room.width, &needs, index, self.gap(group));
                (0..count)
                    .map(|index| size(width(index), room.height))
                    .collect()
            }
            Part::Column(group) => {
                let needs: Vec<_> = node.children.iter().map(|child| self.tall(child)).collect();
                let height = |index| {
                    let others = needs.iter().sum::<f32>() - needs[index];
                    room.height - others - self.gap(group) * count.saturating_sub(1) as f32
                };
                (0..count)
                    .map(|index| size(room.width, height(index)))
                    .collect()
            }
            Part::Stack(_) => {
                let round = is_around(node);
                let inside = room.width.min(room.height) * IN_CIRCLE;
                let place = |index| match round && index > 0 {
                    true => size(inside, inside),
                    false => room,
                };
                (0..count).map(place).collect()
            }
            _ => vec![room; count],
        }
    }

    /// The size of a text that shrinks to the space there is.
    pub(super) fn fit(&self, content: &str, kind: &Type, window: &Window) -> f32 {
        const TRIED: f32 = 100.;
        let shaped = self.measure(content, kind, TRIED, window).max(1.) / TRIED;
        kind.size
            .min(self.room.width / shaped)
            .min(self.room.height / kind.line(1.))
            .max(12. * self.scale)
    }
}
