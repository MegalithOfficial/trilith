use super::*;

/// Larger letters are drawn as paths, which are sharper and don't fill the
/// glyph atlas.
pub(super) const LARGEST_GLYPH: f32 = 110.;

pub(super) struct Line {
    shaped: ShapedLine,
    pub(super) width: f32,
}

pub(super) struct Set {
    pub(super) lines: Vec<Line>,
    pub(super) size: f32,
    pub(super) first: f32,
    leading: f32,
}

impl Set {
    pub(super) fn last(&self) -> f32 {
        self.first + self.leading * self.lines.len().saturating_sub(1) as f32
    }
}

pub(super) fn set(text: &Text, window: &mut Window) -> Set {
    let mut face = font(if text.family.is_empty() {
        SharedString::from("sans-serif")
    } else {
        style::installed(&text.family).into()
    });
    face.weight = FontWeight(text.weight);
    face.fallbacks = Some(FontFallbacks::from_fonts(vec!["sans-serif".into()]));
    if text.italic {
        face.style = FontStyle::Italic;
    }
    let shape = |content: &str, size: f32| {
        let run = TextRun {
            len: content.len(),
            font: face.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let content = SharedString::from(content.to_owned());
        let shaped = window
            .text_system()
            .shape_line(content, px(size), &[run], None);
        let letters = shaped.text.chars().count().saturating_sub(1) as f32;
        let width = f32::from(shaped.width) + text.tracking * letters;
        Line { shaped, width }
    };
    let content = Lit::read(&text.content).content;
    let mut size = text.size;
    let mut lines: Vec<Line> = Vec::new();
    let most = text.width.unwrap_or(f32::INFINITY);
    let cut = |line: &str, size: f32| {
        let whole = shape(line, size);
        if whole.width <= most {
            return whole;
        }
        let ends: Vec<usize> = line.char_indices().map(|(index, _)| index).collect();
        let (mut fits, mut over) = (0, ends.len());
        while over - fits > 1 {
            let middle = (fits + over) / 2;
            let start = format!("{}…", line[..ends[middle]].trim_end());
            if shape(&start, size).width <= most {
                fits = middle
            } else {
                over = middle
            }
        }
        shape(&format!("{}…", line[..ends[fits]].trim_end()), size)
    };
    match text.overflow {
        Overflow::Shrink => {
            let widest = |size: f32| {
                content
                    .lines()
                    .map(|line| shape(line, size).width)
                    .fold(0., f32::max)
            };
            let width = widest(size);
            if width > most {
                size = (size * most / width).max(1.);
            }
            lines.extend(content.lines().map(|line| shape(line, size)));
        }
        Overflow::Cut => lines.extend(content.lines().map(|line| cut(line, size))),
        Overflow::Wrap => {
            let limit = if text.lines == 0 {
                usize::MAX
            } else {
                text.lines as usize
            };
            let mut broken: Vec<String> = Vec::new();
            for paragraph in content.lines() {
                let mut line = String::new();
                for word in paragraph.split_whitespace() {
                    let longer = if line.is_empty() {
                        word.to_owned()
                    } else {
                        format!("{line} {word}")
                    };
                    if !line.is_empty() && shape(&longer, size).width > most {
                        broken.push(std::mem::replace(&mut line, word.to_owned()));
                    } else {
                        line = longer;
                    }
                }
                broken.push(line);
            }
            if broken.len() > limit {
                let rest = broken.split_off(limit - 1).join(" ");
                broken.push(rest);
            }
            lines.extend(broken.iter().map(|line| cut(line, size)));
        }
    }
    let leading = size * text.leading;
    let below = leading * lines.len().saturating_sub(1) as f32;
    // Centred by the height of capitals and digits, not by the line height.
    let capital = size * 0.7;
    let first = match text.along {
        Along::Baseline => 0.,
        Along::Top => capital,
        Along::Middle => (capital - below) / 2.,
        Along::Bottom => -below,
    };
    Set {
        lines,
        size,
        first,
        leading,
    }
}

pub(super) struct Letter<'a> {
    path: &'a mut PathBuilder,
    place: &'a Placed,
    pub(super) scale: f32,
    pub(super) x: f32,
    pub(super) y: f32,
}

impl Letter<'_> {
    fn to(&self, x: f32, y: f32) -> Point<Pixels> {
        self.place
            .point(self.x + x * self.scale, self.y - y * self.scale)
    }
}

impl ttf_parser::OutlineBuilder for Letter<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.to(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.to(x, y));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.path.curve_to(self.to(x, y), self.to(a, b));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.path
            .cubic_bezier_to(self.to(x, y), self.to(a, b), self.to(c, d));
    }
    fn close(&mut self) {
        self.path.close();
    }
}

pub(super) fn write(
    text: &Text,
    layer: &Layer,
    place: &Placed,
    lit: &Lit,
    files: &Files,
    window: &mut Window,
) {
    let set = set(text, window);
    let black = Paint::Solid(0xff);
    let fill = layer
        .fill
        .as_ref()
        .or(layer.outline.is_none().then_some(&black));
    let plain = matches!(fill, Some(Paint::Solid(_)))
        && layer.outline.is_none()
        && place.is_straight()
        && (place.scale - 1.).abs() < 1e-3
        && set.size <= LARGEST_GLYPH;
    // Only fonts from the design's folder can be drawn as paths.
    let face = if plain { None } else { files.face(text) };

    // One path for all letters, so that a gradient runs through the whole text.
    let filled = || {
        PathBuilder::default().with_style(PathStyle::Fill(gpui::FillOptions {
            fill_rule: FillRule::NonZero,
        }))
    };
    let (mut letters, mut faint_letters) = (filled(), filled());
    let mut edges = layer.outline.as_ref().map(|stroke| {
        PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: stroke.width * place.scale.abs(),
            line_join: LineJoin::Round,
            ..Default::default()
        }))
    });
    let is_even = lit.is_even();
    let mut before = 0;
    for (number, line) in set.lines.iter().enumerate() {
        let left = match text.across {
            Across::Start => 0.,
            Across::Center => -line.width / 2.,
            Across::End => -line.width,
        };
        let y = set.first + set.leading * number as f32;
        let mut glyphs = 0;
        for run in &line.shaped.runs {
            for glyph in run.glyphs.iter() {
                let x = left + f32::from(glyph.position.x) + text.tracking * glyphs as f32;
                let y = y + f32::from(glyph.position.y);
                glyphs += 1;
                let light = if is_even {
                    1.
                } else {
                    lit.at(before + count(&line.shaped.text[..glyph.index]))
                };
                if let Some(face) = &face {
                    let id = ttf_parser::GlyphId(glyph.id.0 as u16);
                    let scale = set.size / f32::from(face.units_per_em());
                    for path in std::iter::once(if light < 0.5 {
                        &mut faint_letters
                    } else {
                        &mut letters
                    })
                    .chain(&mut edges)
                    {
                        face.outline_glyph(
                            id,
                            &mut Letter {
                                path,
                                place,
                                scale,
                                x,
                                y,
                            },
                        );
                    }
                    continue;
                }
                let origin = place.point(x, y);
                let size = px(set.size * place.scale.abs());
                let _ = if glyph.is_emoji {
                    window.paint_emoji(origin, run.font_id, glyph.id, size)
                } else {
                    let color = match fill {
                        Some(Paint::Solid(solid)) => color(*solid),
                        Some(Paint::Gradient(gradient)) => gradient
                            .stops
                            .first()
                            .map_or(gpui::black(), |stop| color(stop.color)),
                        None => gpui::black(),
                    };
                    let color = color.opacity(light);
                    window.paint_glyph(origin, run.font_id, glyph.id, size, color)
                };
            }
        }
        before += count(&line.shaped.text);
    }
    if face.is_none() {
        return;
    }
    if let Some(fill) = fill {
        for (letters, fill) in [
            (letters, fill.clone()),
            (faint_letters, faint(fill, lit.at(usize::MAX))),
        ] {
            if let Ok(path) = letters.build() {
                window.paint_path(path, background(&fill, place.turn));
            }
        }
    }
    if let (Some(stroke), Some(Ok(path))) = (&layer.outline, edges.map(PathBuilder::build)) {
        window.paint_path(path, background(&stroke.paint, place.turn));
    }
}
