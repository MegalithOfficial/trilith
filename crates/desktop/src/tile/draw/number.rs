use super::*;

/// A character that is on its way.
struct Glyph {
    text: SharedString,
    left: f32,
    /// How far down it is, as a part of the height of a line.
    down: f32,
    light: f32,
}

/// Where each character of a line starts, from its right end.
fn places(line: &ShapedLine, text: &str) -> Vec<(char, f32)> {
    let width = f32::from(line.width);
    let at = |(index, letter)| (letter, width - f32::from(line.x_for_index(index)));
    text.char_indices().map(at).collect()
}

impl Draw<'_> {
    /// The largest text of a widget. When it changes, only the digits that are
    /// different roll on.
    pub(super) fn number(&mut self, text: &Text, color: Hsla, window: &mut Window) -> AnyElement {
        self.next += 1;
        let kind = self.style.text(text.role);
        let size = match kind.fit {
            true => self.fit(&text.content, kind, window),
            false => kind.size,
        };
        let height = kind.line(size);
        let shape = |content: &str, color, window: &Window| {
            let run = TextRun {
                len: content.len(),
                font: self.face(kind),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let content = SharedString::from(content.replace('\n', " "));
            window
                .text_system()
                .shape_line(content, px(size), &[run], None)
        };
        let now = shape(&text.content, color, window);
        let width = f32::from(now.width);
        let before = self.past.text(self.next, &text.content, window);
        let mut glyphs = Vec::new();
        if let Some((before, share)) = &before {
            let line = shape(before, color, window);
            let old = places(&line, before);
            let new = places(&now, &text.content);
            let missing = (width - f32::from(line.width)) * (1. - share);
            let end = match text.align {
                Align::Start => width - missing,
                Align::Center => width - missing / 2.,
                Align::End => width,
            };
            for back in 1..=old.len().max(new.len()) {
                let old = old.len().checked_sub(back).map(|index| old[index]);
                let new = new.len().checked_sub(back).map(|index| new[index]);
                let mut add = |(letter, right): (char, f32), down, light| {
                    glyphs.push(Glyph {
                        text: letter.to_string().into(),
                        left: end - right,
                        down,
                        light,
                    });
                };
                match (old, new) {
                    (Some((old, from)), Some((new, to))) if old == new => {
                        add((new, from + (to - from) * share), 0., 1.);
                    }
                    (old, new) => {
                        if let Some(old) = old {
                            add(old, -0.7 * share, 1. - share);
                        }
                        if let Some(new) = new {
                            add(new, 0.7 * (1. - share), *share);
                        }
                    }
                }
            }
        }
        let shaped: Vec<_> = glyphs
            .into_iter()
            .map(|glyph| {
                let line = shape(&glyph.text, color.opacity(glyph.light), window);
                (line, glyph.left, glyph.down)
            })
            .collect();
        let align = text.align;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let free = bounds.size.width - now.width;
                let origin = bounds.origin
                    + match align {
                        Align::Start => point(px(0.), px(0.)),
                        Align::Center => point(free / 2., px(0.)),
                        Align::End => point(free, px(0.)),
                    };
                let line = px(height);
                if shaped.is_empty() {
                    let _ = now.paint(origin, line, TextAlign::Left, None, window, cx);
                }
                for (glyph, left, down) in &shaped {
                    let at = origin + point(px(*left), px(down * height));
                    let _ = glyph.paint(at, line, TextAlign::Left, None, window, cx);
                }
            },
        )
        .w(px(width.ceil()))
        .max_w_full()
        .min_w(px(width.ceil()))
        .h(px(height))
        .flex_none()
        .into_any_element()
    }
}
