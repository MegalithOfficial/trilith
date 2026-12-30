use crate::bindings::trilith::widget::view::{self, Align, Message, Part, Tile};
use anyhow::{Context, Result, ensure};

const MOST_NODES: usize = 2000;
const DEEPEST: usize = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    pub tile: Tile,
    pub root: Node,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub part: Part,
    pub children: Vec<Node>,
    pub grow: bool,
    pub press: Option<Message>,
}

impl Node {
    pub fn align(&self) -> Align {
        match &self.part {
            Part::Row(group) | Part::Column(group) | Part::Stack(group) => group.align,
            _ => Align::Start,
        }
    }

    pub fn walk(&self) -> Box<dyn Iterator<Item = &Node> + '_> {
        Box::new(std::iter::once(self).chain(self.children.iter().flat_map(Node::walk)))
    }
}

impl Tree {
    pub(crate) fn new(view: view::View) -> Result<Self> {
        ensure!(view.nodes.len() <= MOST_NODES, "a view has too many parts");
        let mut nodes: Vec<_> = view.nodes.into_iter().map(Some).collect();
        let mut tile = view.tile;
        tile.level = tile.level.map(part_of_one);
        Ok(Self {
            tile,
            root: take(&mut nodes, 0, 0)?,
        })
    }
}

/// NaN and infinity included.
fn part_of_one(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        0.
    }
}

fn number(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-1e6, 1e6)
    } else {
        0.
    }
}

fn take(nodes: &mut [Option<view::Node>], index: usize, depth: usize) -> Result<Node> {
    ensure!(depth < DEEPEST, "a view is nested too deeply");
    // Taken out of the list, so no node can have two parents or contain itself.
    let mut node = nodes
        .get_mut(index)
        .and_then(Option::take)
        .context("a view refers to a part that isn't there")?;
    let children = match &mut node.part {
        Part::Row(group) | Part::Column(group) | Part::Stack(group) => {
            std::mem::take(&mut group.children)
        }
        Part::Grid(grid) => {
            grid.columns = grid.columns.clamp(1, 16);
            std::mem::take(&mut grid.children)
        }
        Part::Level(amount) | Part::Ring(amount) => {
            amount.value = part_of_one(amount.value);
            Vec::new()
        }
        Part::Chart(chart) => {
            chart.values.truncate(1000);
            chart
                .values
                .iter_mut()
                .for_each(|value| *value = number(*value));
            chart.most = chart.most.map(|most| number(most).max(0.));
            Vec::new()
        }
        Part::Steps(steps) => {
            steps.count = steps.count.max(1);
            steps.done = steps.done.min(steps.count);
            Vec::new()
        }
        Part::Range(range) => {
            range.start = part_of_one(range.start);
            range.end = part_of_one(range.end).max(range.start);
            range.point = range.point.map(part_of_one);
            Vec::new()
        }
        Part::Shares(shares) => {
            for share in shares {
                share.value = part_of_one(share.value);
            }
            Vec::new()
        }
        Part::Verses(verses) => {
            let lines = verses.lines.len() as u32;
            verses.now = verses.now.filter(|now| *now < lines);
            Vec::new()
        }
        Part::Items(items) => {
            for item in &mut items.items {
                item.level = item.level.map(part_of_one);
            }
            Vec::new()
        }
        Part::Month(month) => {
            month.days = month.days.clamp(28, 31);
            month.offset %= 7;
            Vec::new()
        }
        Part::Heat(heat) => {
            let weeks = &mut heat.weeks;
            weeks.truncate(60);
            weeks.iter_mut().for_each(|week| {
                week.truncate(7);
                week.iter_mut().for_each(|day| *day = (*day).min(4));
            });
            Vec::new()
        }
        Part::Drawing(drawing) => {
            drawing.width = number(drawing.width).max(1.);
            drawing.height = number(drawing.height).max(1.);
            for shape in &mut drawing.shapes {
                shape.outline = shape.outline.map(|width| number(width).max(0.));
                let fix = |point: &mut view::Point| {
                    point.x = number(point.x);
                    point.y = number(point.y);
                };
                match &mut shape.form {
                    view::Form::Box((point, width, height, radius)) => {
                        fix(point);
                        for value in [width, height, radius] {
                            *value = number(*value).max(0.);
                        }
                    }
                    view::Form::Circle((point, radius)) => {
                        fix(point);
                        *radius = number(*radius).max(0.);
                    }
                    view::Form::Line(points) => points.iter_mut().for_each(fix),
                }
            }
            Vec::new()
        }
        _ => Vec::new(),
    };
    Ok(Node {
        part: node.part,
        children: children
            .into_iter()
            .map(|child| take(nodes, child as usize, depth + 1))
            .collect::<Result<_>>()?,
        grow: node.grow,
        press: node.press,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(children: Vec<u32>) -> view::Node {
        view::Node {
            part: Part::Row(view::Group {
                children,
                align: Align::Start,
                spread: false,
                spacing: view::Spacing::Normal,
            }),
            grow: false,
            press: None,
        }
    }

    fn tree(nodes: Vec<view::Node>) -> Result<Tree> {
        Tree::new(view::View {
            tile: Tile {
                level: Some(f32::NAN),
                tone: view::Tone::Plain,
                sky: None,
                press: None,
            },
            nodes,
        })
    }

    #[test]
    fn broken_trees_are_refused() {
        let good = tree(vec![group(vec![1, 2]), group(vec![]), group(vec![])]).unwrap();
        assert_eq!(good.root.children.len(), 2);
        assert_eq!(good.tile.level, Some(0.));
        assert!(tree(vec![]).is_err(), "empty");
        assert!(tree(vec![group(vec![0])]).is_err(), "contains itself");
        assert!(
            tree(vec![group(vec![1, 1]), group(vec![])]).is_err(),
            "two parents"
        );
        assert!(tree(vec![group(vec![9])]).is_err(), "missing");
        let deep = (1..=100)
            .map(|next| group(vec![next]))
            .chain([group(vec![])]);
        assert!(tree(deep.collect()).is_err(), "too deep");
    }
}
