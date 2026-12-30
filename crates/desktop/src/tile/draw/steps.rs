use super::*;

/// The most that the lines of a dial take of its radius.
const TICK: f32 = 0.075;

pub(super) fn round_stroke(width: f32) -> PathBuilder {
    let options = StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        ..StrokeOptions::default()
    };
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(options))
}

/// A level around a circle, in the middle of its space.
pub(super) fn arc(level: f32, scale: f32, fill: Hsla, track: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let size = f32::from(bounds.size.width.min(bounds.size.height));
            let thick = (size * 0.06).max(7. * scale);
            let radius = (size - thick) / 2.;
            let mut back = PathBuilder::stroke(px(thick));
            circle(&mut back, bounds.center(), radius);
            if let Ok(path) = back.build() {
                window.paint_path(path, track);
            }
            if level < 0.002 {
                return;
            }
            // The start and the end of a full arc are the same point, which
            // draws nothing.
            let level = level.min(0.999);
            let mut front = round_stroke(thick);
            front.move_to(on_circle(bounds.center(), radius, 0.));
            front.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                level > 0.5,
                true,
                on_circle(bounds.center(), radius, level),
            );
            if let Ok(path) = front.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size_full()
}

impl Draw<'_> {
    pub(super) fn steps(&mut self, steps: &Steps) -> AnyElement {
        let (accent, track) = (self.accent(), self.track());
        let done = match steps.kind {
            StepsKind::Ruler | StepsKind::Dial => self.ink().opacity(0.62),
            StepsKind::Blocks | StepsKind::Dots => accent,
        };
        let now = steps.now;
        let lit = steps.done;
        let color = move |step: u8| match now {
            Some(now) if now == step => accent,
            _ if step < lit => done,
            _ => track,
        };
        let corner = |most: f32| px(self.style.item.radius.min(most * self.scale));
        let row = div().flex().flex_none().w_full();
        match steps.kind {
            StepsKind::Dial => self.dial(steps.count, color),
            StepsKind::Ruler => row
                .h(self.px(14.))
                .items_end()
                .justify_between()
                .children((0..steps.count).map(|step| {
                    let tall = if now == Some(step) { 14. } else { 8. };
                    div()
                        .w(self.px(2.5))
                        .h(self.px(tall))
                        .rounded(corner(1.25))
                        .bg(color(step))
                }))
                .into_any_element(),
            StepsKind::Blocks => row
                .gap(self.px(4.))
                .children((0..steps.count).map(|step| {
                    let block = div().flex_1().h(self.px(5.)).rounded(corner(2.5));
                    block.bg(color(step))
                }))
                .into_any_element(),
            StepsKind::Dots => row
                .gap(self.px(5.))
                .children((0..steps.count).map(|step| {
                    let dot = div().flex_none().size(self.px(9.)).rounded(corner(4.5));
                    dot.bg(color(step))
                }))
                .into_any_element(),
        }
    }

    fn dial(&self, count: u8, color: impl Fn(u8) -> Hsla + 'static) -> AnyElement {
        let thick = 3. * self.scale;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let center = bounds.center();
                let size = bounds.size.width.min(bounds.size.height);
                let radius = (f32::from(size) - thick) / 2.;
                for step in 0..count {
                    let turn = f32::from(step) / f32::from(count);
                    let long = count.is_multiple_of(12) && step.is_multiple_of(count / 12);
                    let length = radius * TICK * if long { 1.5 } else { 1. };
                    let mut line = round_stroke(thick);
                    line.move_to(on_circle(center, radius - length, turn));
                    line.line_to(on_circle(center, radius, turn));
                    if let Ok(path) = line.build() {
                        window.paint_path(path, color(step));
                    }
                }
            },
        )
        .size_full()
        .into_any_element()
    }

    pub(super) fn range(&self, range: &Range) -> AnyElement {
        let height = 5. * self.scale;
        let radius = px(self.style.item.radius.min(height / 2.));
        let stretch = div()
            .absolute()
            .h_full()
            .left(relative(range.start))
            .w(relative(range.end - range.start))
            .rounded(radius)
            .bg(self.fill(Tone::Plain));
        let point = range.point.map(|at| {
            let size = 9. * self.scale;
            let edge = 2.5 * self.scale;
            let back = self.style.tile.back.map(|back| back.on(&self.around));
            let whole = size + 2. * edge;
            div()
                .absolute()
                .left(relative(at))
                .top(px((height - whole) / 2.))
                .ml(px(-whole / 2.))
                .size(px(whole))
                .p(px(edge))
                .rounded_full()
                .bg(back.map_or(gpui::transparent_black(), |back| back.alpha(1.)))
                .child(div().size_full().rounded_full().bg(self.ink()))
        });
        // As tall as a text, so that it lines up with a column of them.
        div()
            .w_full()
            .h(px(self.line_of(Role::Body)))
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(height))
                    .rounded(radius)
                    .bg(self.track())
                    .child(stretch)
                    .children(point),
            )
            .into_any_element()
    }

    pub(super) fn shares(&self, shares: &[Amount]) -> AnyElement {
        let height = 8. * self.scale;
        let whole: f32 = shares.iter().map(|share| share.value).sum();
        let plain = shares.iter().filter(|share| share.tone == Tone::Plain);
        // Those that aren't the point get fainter.
        let mut left = plain.count();
        let parts: Vec<_> = shares
            .iter()
            .map(|share| {
                let color = match share.tone {
                    Tone::Plain => {
                        left -= 1;
                        self.ink().opacity(if left == 0 { 0.28 } else { 0.7 })
                    }
                    tone => self.fill(tone),
                };
                div()
                    .h_full()
                    .min_w(px(height))
                    .flex_shrink(1.)
                    .flex_basis(relative(share.value / whole.max(f32::EPSILON)))
                    .rounded(px(self.style.item.radius.min(height / 2.)))
                    .bg(color)
            })
            .collect();
        div()
            .flex()
            .flex_none()
            .w_full()
            .h(px(height))
            .gap(self.px(3.))
            .children(parts)
            .into_any_element()
    }
}
