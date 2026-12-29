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
        let lit = self.glow.read(&text.content);
        let mut element = self.typed(div(), kind).text_color(color);
        if kind.fit {
            let size = self.fit(&lit.content, kind, window);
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
        let mut faint: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
        if !lit.is_even() {
            for (at, letter) in lit.content.char_indices() {
                let light = lit.at(count(&lit.content[..at]));
                if light < 1. && !letter.is_whitespace() {
                    let style = HighlightStyle {
                        fade_out: Some(1. - light),
                        ..Default::default()
                    };
                    let range = at..at + letter.len_utf8();
                    match faint.last_mut() {
                        Some((last, same)) if last.end == at && *same == style => {
                            last.end = range.end;
                        }
                        _ => faint.push((range, style)),
                    }
                }
            }
        }
        element
            .child(StyledText::new(lit.content).with_highlights(faint))
            .into_any_element()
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
                self.measure(&text.content, kind, kind.size, window).ceil() + gap + 1.
            })
            .sum()
    }

    pub(super) fn fit(&self, content: &str, kind: &Type, window: &Window) -> f32 {
        const TRIED: f32 = 100.;
        let look = &self.style.tile;
        let line = |role| {
            let kind = self.style.text(role);
            kind.line(kind.size)
        };
        let width = self.width - look.padding * 2. - self.beside;
        let gauge = match look.gauge {
            Gauge::Pixels => 20.,
            Gauge::Cells => 12.,
            _ => 8.,
        } * self.scale
            + look.gap;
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
