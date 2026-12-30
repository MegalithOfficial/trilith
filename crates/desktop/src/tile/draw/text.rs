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

    pub(super) fn text(&mut self, text: &Text, window: &mut Window) -> AnyElement {
        let kind = self.style.text(text.role);
        let color = match text.tone {
            Tone::Plain if text.role == Role::Quiet => self.quiet(),
            Tone::Plain => self.ink(),
            tone => self.fill(tone).alpha(1.),
        };
        if text.role == Role::Hero && !text.content.contains('\u{1}') {
            return self.number(text, color, window);
        }
        let lit = self.glow.read(&text.content);
        let mut element = self.typed(div(), kind).text_color(color);
        if kind.fit {
            let size = self.fit(&lit.content, kind, window);
            element = element.text_size(px(size)).line_height(px(kind.line(size)));
        } else if text.role == Role::Label && text.align == Align::Center {
            // A little smaller rather than cut off. Its line stays as tall, next
            // to others that fit.
            const SMALLEST: f32 = 0.85;
            let wide = self.measure(&lit.content, kind, kind.size, window).ceil();
            let share = (self.room.width / wide.max(1.)).clamp(SMALLEST, 1.);
            element = element.text_size(px(kind.size * share));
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

    pub(super) fn face(&self, kind: &Type) -> Font {
        let family = kind.font.as_ref().unwrap_or(&self.style.font);
        Font {
            weight: kind.weight(),
            ..font(family.clone())
        }
    }

    pub(super) fn measure(&self, content: &str, kind: &Type, size: f32, window: &Window) -> f32 {
        let line: SharedString = content.lines().next().unwrap_or_default().to_owned().into();
        let run = TextRun {
            len: line.len(),
            font: self.face(kind),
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
}
