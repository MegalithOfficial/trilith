//! Text, as large as there is room for.

use super::*;

impl Draw<'_> {
    pub(super) fn typed(&self, element: gpui::Div, kind: &Type) -> gpui::Div {
        let element = element
            .text_size(px(kind.size))
            .line_height(px(kind.line(kind.size)))
            .font_weight(kind.weight());
        match &kind.font {
            Some(font) => element.font_family(font.clone()),
            None => element,
        }
    }

    pub(super) fn text(&self, text: &Text, window: &mut Window) -> AnyElement {
        let kind = self.style.text(text.role);
        let color = match text.tone {
            Tone::Plain if text.role == Role::Quiet => self.quiet(),
            Tone::Plain => self.ink(),
            tone => self.fill(tone).alpha(1.),
        };
        let mut element = self.typed(div(), kind).text_color(color);
        if kind.fit {
            let size = self.fit(&text.content, kind, window);
            element = element.text_size(px(size)).line_height(px(kind.line(size)));
        }
        element = match text.align {
            Align::Start => element,
            Align::Center => element.text_center(),
            Align::End => element.text_right(),
        };
        if text.role == Role::Hero {
            element = element.whitespace_nowrap();
        } else if text.role != Role::Body {
            element = element.truncate();
        }
        element.child(text.content.clone()).into_any_element()
    }

    pub(super) fn measure(&self, content: &str, kind: &Type, size: f32, window: &Window) -> f32 {
        let mut face = font(kind.font.clone().unwrap_or_else(|| self.style.font.clone()));
        face.weight = kind.weight();
        let line: SharedString = content.lines().next().unwrap_or_default().to_owned().into();
        let run = TextRun {
            len: line.len(),
            font: face,
            color: self.ink(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(line, px(size), &[run], None)
            .width
            .into()
    }

    /// The width of the texts that share a row with a hero.
    pub(super) fn widths_beside_hero(&self, row: &Node, gap: f32, window: &Window) -> f32 {
        let texts = || {
            row.children.iter().filter_map(|child| match &child.part {
                Part::Text(text) => Some(text),
                _ => None,
            })
        };
        if !texts().any(|text| text.role == Role::Hero) {
            return self.beside;
        }
        texts()
            .filter(|text| text.role != Role::Hero)
            .map(|text| {
                let kind = self.style.text(text.role);
                // Rounded up, as a hair too little already cuts the text off.
                self.measure(&text.content, kind, kind.size, window).ceil() + gap + 1.
            })
            .sum()
    }

    /// The largest size at which a hero fits with a label above it and a note
    /// and a gauge below.
    pub(super) fn fit(&self, content: &str, kind: &Type, window: &Window) -> f32 {
        const TRIED: f32 = 100.;
        let look = &self.style.tile;
        let line = |role| {
            let kind = self.style.text(role);
            kind.line(kind.size)
        };
        let width = self.width - look.padding * 2. - self.beside;
        let gauge = if look.gauge == Gauge::Pixels { 20. } else { 8. } * self.scale + look.gap;
        let height = self.height
            - look.padding * 2.
            - line(Role::Label)
            - line(Role::Quiet)
            - look.tight
            - gauge;
        let shaped = self.measure(content, kind, TRIED, window).max(1.) / TRIED;
        kind.size
            .min(width / shaped)
            .min(height / kind.line(1.))
            .max(12. * self.scale)
    }
}
