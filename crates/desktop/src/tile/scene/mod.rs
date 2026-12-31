mod files;
mod icon;
mod motion;
mod paint;
mod path;
mod text;

use crate::{
    tile::{
        glow::{Glow, Lit, count},
        style,
    },
    ui::input::TextInput,
};
use gpui::{
    AnyElement, App, Background, Bounds, BoxShadow, Corners, Entity, FillRule, FontFallbacks,
    FontStyle, FontWeight, Hsla, Image as Encoded, ImageFormat, LineCap, LineJoin, PathBuilder,
    PathStyle, Pixels, Point, RenderImage, Rgba, ShapedLine, SharedString, SpringConfig,
    SpringState, StrokeOptions, Task, TextRun, Window, canvas, div, font, linear_color_stop,
    linear_gradient, point, prelude::*, px, size, solid_background,
};
use icon::icon;
use motion::*;
use paint::*;
use path::*;
use std::{
    collections::HashMap,
    f32::consts::TAU,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use text::*;
use trilith_runtime::scene::{
    self as wire, Across, Along, Block, Cap, Content, Fit, ImageSource, Layer, Motion, Overflow,
    Paint, Pose, Scene, Spread, Step, Stroke, Text,
};

pub use files::Files;

pub type Tell = Rc<dyn Fn(&[u8], Option<&str>, &mut App)>;

/// Slow cycles are only drawn again once something has moved this many pixels.
const STEP: f32 = 0.5;
/// In seconds. Slower than this looks like stuttering.
const LONGEST_NAP: f32 = 1. / 15.;
/// Shorter ones are left to the screen's own rhythm.
const SHORTEST_NAP: Duration = Duration::from_millis(20);

pub struct Stage {
    files: Rc<Files>,
    moving: HashMap<String, Moving>,
    last: Option<Instant>,
    clock: f64,
    pub speed: f32,
    pub rests: bool,
    hovered: Option<String>,
    held: Option<String>,
    images: HashMap<String, Option<Arc<RenderImage>>>,
    /// The flag says whether the current scene uses it.
    gradients: HashMap<u64, (Arc<RenderImage>, bool)>,
    fields: HashMap<String, Entity<TextInput>>,
    scrolled: HashMap<String, f32>,
    nap: Option<Task<()>>,
}

impl Stage {
    pub fn new(files: Files) -> Self {
        Self {
            files: files.into(),
            moving: HashMap::new(),
            last: None,
            clock: 0.,
            speed: 1.,
            rests: false,
            hovered: None,
            held: None,
            images: HashMap::new(),
            gradients: HashMap::new(),
            fields: HashMap::new(),
            scrolled: HashMap::new(),
            nap: None,
        }
    }

    pub fn files(&self) -> Rc<Files> {
        self.files.clone()
    }

    pub fn use_files(&mut self, files: Rc<Files>) {
        if !Rc::ptr_eq(&self.files, &files) {
            self.files = files;
            self.images.clear();
        }
    }

    pub fn set_files(&mut self, files: Files) {
        self.files = files.into();
        self.images.clear();
    }

    pub fn replay(&mut self) {
        self.moving.clear();
        self.last = None;
        self.clock = 0.;
    }

    fn keys(scene: &Scene) -> Vec<String> {
        let mut seen = HashMap::new();
        scene
            .layers
            .iter()
            .enumerate()
            .map(|(index, layer)| match layer.name.as_str() {
                "" => format!("#{index}"),
                name => match seen.insert(name, index) {
                    None => name.to_owned(),
                    Some(_) => format!("{name}#{index}"),
                },
            })
            .collect()
    }

    fn advance(
        &mut self,
        scene: &Scene,
        keys: &[String],
        scale: f32,
        now: Instant,
    ) -> (Vec<Placed>, Option<Duration>) {
        /* The clock stops while nothing moves, so the time since the last frame
        can be long. */
        let passed = self.last.map_or(0., |last| (now - last).as_secs_f32());
        self.clock += f64::from(passed.min(2. * LONGEST_NAP) * self.speed);
        let seconds = passed.min(1. / 30.) * self.speed;
        let clock = self.clock;
        let start = Placed {
            scale,
            ..Placed::START
        };
        let mut busy = false;
        // How many pixels the fastest cycle moves in a second.
        let mut fastest = 0f32;
        // The seconds until the next one that moves in steps does.
        let mut jump = f32::INFINITY;
        let mut placed: Vec<Placed> = Vec::with_capacity(scene.layers.len());
        for (layer, key) in scene.layers.iter().zip(keys) {
            let motion = layer.motion.unwrap_or(Motion {
                stiffness: 170.,
                damping: 26.,
                delay: 0,
            });
            let target = match (&layer.held, &layer.hover) {
                (Some(held), _) if self.held.as_ref() == Some(key) => held,
                (_, Some(hover)) if self.hovered.as_ref() == Some(key) => hover,
                _ => &layer.pose,
            };
            let target = numbers(target, layer);
            let is_new = !self.moving.contains_key(key);
            let moving = self.moving.entry(key.clone()).or_insert_with(|| {
                let from = layer.enter.as_ref().unwrap_or(&layer.pose);
                Moving::at(numbers(from, layer), clock)
            });
            let cycled = layer.cycle.as_ref().map(|cycle| {
                let (steps, phase) = ((cycle.phase / 1000.).floor(), cycle.phase % 1000.);
                let time = clock / f64::from(cycle.seconds) + f64::from(phase);
                let mut part = time.fract() as f32;
                if steps > 0. {
                    let left = 1. - (part * steps).fract();
                    let seconds = left * cycle.seconds / steps / self.speed;
                    // A bit later, or it would still be before the jump.
                    jump = jump.min(seconds + 0.001);
                    part = (part * steps).floor() / steps;
                }
                if cycle.back {
                    part = 1. - (2. * part - 1.).abs();
                }
                if cycle.smooth {
                    part = part * part * (3. - 2. * part);
                }
                let (from, to) = (numbers(&layer.pose, layer), numbers(&cycle.to, layer));
                let by: [f32; 6] = std::array::from_fn(|index| to[index] - from[index]);
                if steps == 0. {
                    fastest = fastest.max(pace(&by, cycle, layer) * scale * self.speed);
                }
                by.map(|by| by * part)
            });
            if is_new {
                moving.cycled = cycled;
                moving.home = numbers(&layer.pose, layer);
            } else if layer.name.is_empty() {
                moving.settle(numbers(&layer.pose, layer), cycled);
            }
            if clock - moving.began < f64::from(motion.delay) / 1000. {
                busy = true;
            } else {
                busy |= moving.step(target, motion, seconds);
            }
            let by = moving.cycle(cycled);
            let values = std::array::from_fn(|index| moving.values[index].position + by[index]);
            let parent = layer.parent.map_or(start, |parent| placed[parent as usize]);
            let mut place = parent.inside(values);
            if let Some(block) = &layer.clip {
                let clip = place.bounds(block);
                let round = corners(block, place.scale.abs());
                if round.max() > px(0.) {
                    place.round = Some((clip, round));
                }
                place.clip = Some(place.clip.map_or(clip, |outer| outer.intersect(&clip)));
                place.y -= self.scrolled.get(key).copied().unwrap_or(0.);
            }
            placed.push(place);
        }
        self.moving.retain(|key, _| keys.contains(key));
        let wait = if busy {
            Some(Duration::ZERO)
        } else if fastest > 0. || jump.is_finite() {
            let even = if fastest > 0. {
                (STEP / fastest).min(LONGEST_NAP)
            } else {
                2. * LONGEST_NAP
            };
            Some(Duration::from_secs_f32(even.min(jump)))
        } else {
            None
        };
        self.last = wait.map(|_| now);
        (placed, wait)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        this: &Entity<Self>,
        scene: &Arc<Scene>,
        scale: f32,
        tell: &Tell,
        picture: &dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
        glow: &Glow,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let keys = Self::keys(scene);
        let (placed, wait) = this.update(cx, |stage, _| {
            stage.advance(scene, &keys, scale, Instant::now())
        });
        let rests = this.read(cx).rests;
        let nap = wait.filter(|_| !rests).and_then(|wait| {
            if wait < SHORTEST_NAP {
                window.request_animation_frame();
                return None;
            }
            Some(window.spawn(cx, async move |cx| {
                cx.background_executor().timer(wait).await;
                let _ = cx.update(|window, _| window.refresh());
            }))
        });
        this.update(cx, |stage, _| stage.nap = nap);
        let files = this.read(cx).files.clone();
        let mut tile = div().relative().size_full();
        // An element for each layer would take longer to lay out than to paint.
        let mut sheets: Vec<(f32, Vec<_>)> = Vec::new();
        for (index, (layer, place)) in scene.layers.iter().zip(&placed).enumerate() {
            if place.opacity < 0.002 || matches!(layer.content, Content::Group) {
                continue;
            }
            let prepared = this.update(cx, |stage, cx| stage.prepare(layer, picture, window, cx));
            let lit = match &layer.content {
                Content::Text(text) => Some(glow.read(&text.content)),
                _ => None,
            };
            let ready = (index, *place, prepared, lit);
            match sheets.last_mut() {
                Some((opacity, sheet)) if *opacity == place.opacity => sheet.push(ready),
                _ => sheets.push((place.opacity, vec![ready])),
            }
        }
        for (opacity, sheet) in sheets {
            let (scene, files) = (scene.clone(), files.clone());
            let painted = canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    for (index, mut place, prepared, lit) in sheet {
                        place.x += f32::from(bounds.origin.x);
                        place.y += f32::from(bounds.origin.y);
                        if let Some((clip, _)) = &mut place.round {
                            clip.origin += bounds.origin;
                        }
                        let clip = place.clip.map(|clip| gpui::ContentMask {
                            bounds: Bounds::new(clip.origin + bounds.origin, clip.size),
                        });
                        window.with_content_mask(clip, |window| {
                            if window.content_mask().bounds.is_empty() {
                                return;
                            }
                            paint(
                                &scene.layers[index],
                                &place,
                                &prepared,
                                lit.as_ref(),
                                &files,
                                window,
                            );
                        });
                    }
                },
            );
            let sheet = div().absolute().inset_0().opacity(opacity);
            tile = tile.child(sheet.child(painted.size_full()));
        }
        /* Hit areas go on top of all drawing. They keep the order of the
        layers, so the front one gets the click. */
        for (index, clip, most) in scrolling(scene, &placed, window) {
            let scrolled = this.read(cx).scrolled.get(&keys[index]).copied();
            let most = (most + scrolled.unwrap_or(0.)).max(0.);
            if most > 0. || scrolled.is_some() {
                tile = tile.child(Self::scroller(this, &keys[index], clip, most, window, cx));
            }
        }
        for (index, layer) in scene.layers.iter().enumerate() {
            if let Content::Field(field) = &layer.content {
                let input = Self::field(this, &keys[index], field, tell, cx);
                let bounds = placed[index].bounds(&field.block);
                tile = tile.child(
                    at(div(), bounds)
                        .occlude()
                        .flex()
                        .items_center()
                        .text_size(px(field.size * placed[index].scale))
                        .text_color(color(field.color))
                        .when(!field.family.is_empty(), |field_| {
                            field_.font_family(style::installed(&field.family))
                        })
                        .child(input),
                );
            }
            if layer.press.is_none() && layer.hover.is_none() && layer.held.is_none() {
                continue;
            }
            let Some(bounds) = reach(scene, &placed, index, window) else {
                continue;
            };
            let bounds = placed[index]
                .clip
                .map_or(bounds, |clip| bounds.intersect(&clip));
            if bounds.is_empty() {
                continue;
            }
            tile = tile.child(Self::pointer(
                this,
                index,
                &keys[index],
                layer,
                bounds,
                tell,
            ));
        }
        this.update(cx, |stage, cx| stage.clean(&keys, window, cx));
        tile.into_any_element()
    }

    fn scroller(
        this: &Entity<Self>,
        key: &str,
        clip: Bounds<Pixels>,
        most: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        this.update(cx, |stage, _| {
            // There may be less to show than before.
            if let Some(scrolled) = stage.scrolled.get_mut(key)
                && *scrolled > most
            {
                *scrolled = most;
                window.request_animation_frame();
            }
        });
        let (this, key) = (this.clone(), key.to_owned());
        at(div(), clip)
            .id(SharedString::from(format!("scroll {key}")))
            .on_scroll(move |event, window, cx| {
                let by = f32::from(event.delta.pixel_delta(px(48.)).y);
                this.update(cx, |stage, _| {
                    let scrolled = stage.scrolled.entry(key.clone()).or_default();
                    *scrolled = (*scrolled - by).clamp(0., most);
                });
                window.refresh();
            })
            .into_any_element()
    }

    fn pointer(
        this: &Entity<Self>,
        index: usize,
        key: &str,
        layer: &Layer,
        bounds: Bounds<Pixels>,
        tell: &Tell,
    ) -> AnyElement {
        let change = |held: bool, on: bool| {
            let (this, key) = (this.clone(), key.to_owned());
            move |window: &mut Window, cx: &mut App| {
                this.update(cx, |stage, _| {
                    let slot = if held {
                        &mut stage.held
                    } else {
                        &mut stage.hovered
                    };
                    if on {
                        *slot = Some(key.clone());
                    } else if slot.as_ref() == Some(&key) {
                        *slot = None;
                    }
                });
                window.refresh();
            }
        };
        let (enter, leave) = (change(false, true), change(false, false));
        let (down, up, out) = (change(true, true), change(true, false), change(true, false));
        let mut area = at(div(), bounds)
            .id(("layer", index))
            .on_hover(move |on, window, cx| {
                if *on {
                    enter(window, cx)
                } else {
                    leave(window, cx)
                }
            })
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                down(window, cx)
            })
            .on_mouse_up(gpui::MouseButton::Left, move |_, window, cx| up(window, cx))
            .on_mouse_up_out(gpui::MouseButton::Left, move |_, window, cx| {
                out(window, cx)
            });
        if !layer.label.is_empty() {
            area = area.aria_label(layer.label.clone());
        }
        if let Some(message) = layer.press.clone() {
            let tell = tell.clone();
            area = area
                .cursor_pointer()
                .on_click(move |_, _, cx| tell(&message, None, cx));
        }
        area.into_any_element()
    }

    /// Kept across scenes, or typing would lose focus.
    fn field(
        this: &Entity<Self>,
        key: &str,
        field: &wire::Field,
        tell: &Tell,
        cx: &mut App,
    ) -> Entity<TextInput> {
        let known = this.read(cx).fields.get(key).cloned();
        let input = known.unwrap_or_else(|| {
            let input = cx.new(TextInput::new);
            this.update(cx, |stage, _| {
                stage.fields.insert(key.to_owned(), input.clone())
            });
            input
        });
        let (tell, submit) = (tell.clone(), field.submit.clone());
        input.update(cx, |input, _| {
            input.placeholder = field.placeholder.clone().into();
            input.on_submit = Some(Rc::new(move |text, cx| tell(&submit, Some(&text), cx)));
        });
        input
    }

    fn prepare(
        &mut self,
        layer: &Layer,
        picture: &dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let block = match &layer.content {
            Content::Image(image) => {
                let key = match &image.source {
                    ImageSource::File(name) => format!("file {name}"),
                    ImageSource::Picture(number) => format!("picture {number}"),
                };
                if let Some(known) = self.images.get(&key) {
                    return known.clone();
                }
                let loaded = match &image.source {
                    ImageSource::File(name) => self.file(name),
                    ImageSource::Picture(number) => {
                        picture(*number).and_then(|bytes| encoded("", bytes.to_vec()))
                    }
                }
                .and_then(|image| image.to_image_data(cx.svg_renderer()).ok());
                if loaded.is_none() {
                    eprintln!("trilith: couldn't show the {key} in a design");
                }
                self.images.insert(key, loaded.clone());
                return loaded;
            }
            Content::Block(block) => block,
            _ => return None,
        };
        let Some(Paint::Gradient(gradient)) = &layer.fill else {
            return None;
        };
        if gradient.spread == Spread::Linear && gradient.stops.len() <= 2 {
            return None;
        }
        let scale = window.scale_factor();
        let pixels = |length: f32| ((length * scale) as u32).clamp(1, 384);
        let (width, height) = (pixels(block.width), pixels(block.height));
        let key = {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut hasher = DefaultHasher::new();
            (
                width,
                height,
                gradient.spread as u8,
                gradient.turn.to_bits(),
            )
                .hash(&mut hasher);
            for stop in &gradient.stops {
                (stop.at.to_bits(), stop.color).hash(&mut hasher);
            }
            hasher.finish()
        };
        let (image, used) = self
            .gradients
            .entry(key)
            .or_insert_with(|| (Arc::new(raster(gradient, width, height)), true));
        *used = true;
        Some(image.clone())
    }

    fn file(&self, name: &str) -> Option<Encoded> {
        let path = Path::new(name);
        if path.components().count() != 1 || path.file_name()? != name {
            return None;
        }
        encoded(name, std::fs::read(self.files.images.join(name)).ok()?)
    }

    fn clean(&mut self, keys: &[String], window: &mut Window, cx: &mut App) {
        self.fields.retain(|key, _| keys.contains(key));
        self.scrolled.retain(|key, _| keys.contains(key));
        self.gradients.retain(|_, (image, used)| {
            if !*used {
                cx.drop_image(image.clone(), Some(window));
            }
            std::mem::take(used)
        });
        if self.images.len() > 24 {
            for image in self.images.drain().filter_map(|(_, image)| image) {
                cx.drop_image(image, Some(window));
            }
        }
    }
}

fn at(element: gpui::Div, bounds: Bounds<Pixels>) -> gpui::Div {
    element
        .absolute()
        .left(bounds.origin.x)
        .top(bounds.origin.y)
        .w(bounds.size.width)
        .h(bounds.size.height)
}

fn encoded(name: &str, bytes: Vec<u8>) -> Option<Encoded> {
    let format = match bytes.get(..4)? {
        [0x89, b'P', ..] => ImageFormat::Png,
        [0xff, 0xd8, ..] => ImageFormat::Jpeg,
        [b'R', b'I', b'F', b'F'] => ImageFormat::Webp,
        _ if name.ends_with(".svg") => ImageFormat::Svg,
        _ => return None,
    };
    Some(Encoded::from_bytes(format, bytes))
}

fn reach(
    scene: &Scene,
    placed: &[Placed],
    index: usize,
    window: &mut Window,
) -> Option<Bounds<Pixels>> {
    let place = &placed[index];
    let around = |points: &[(f32, f32)]| {
        points
            .iter()
            .map(|&(x, y)| Bounds::new(place.point(x, y), size(px(0.), px(0.))))
            .reduce(|a, b| a.union(&b))
    };
    let block = |block: &Block| {
        let (right, bottom) = (block.left + block.width, block.top + block.height);
        let (left, top) = (block.left, block.top);
        around(&[(left, top), (right, top), (right, bottom), (left, bottom)])
    };
    let bounds = match &scene.layers[index].content {
        Content::Group => scene
            .layers
            .iter()
            .enumerate()
            .skip(index + 1)
            .filter(|(_, layer)| layer.parent == Some(index as u32))
            .filter_map(|(child, _)| reach(scene, placed, child, window))
            .reduce(|a, b| a.union(&b)),
        Content::Block(shape) => block(shape),
        Content::Image(image) => block(&image.block),
        Content::Field(field) => block(&field.block),
        Content::Icon(icon) => {
            let half = icon.size / 2.;
            around(&[(-half, -half), (half, -half), (half, half), (-half, half)])
        }
        Content::Path(steps) => {
            let points: Vec<_> = steps
                .iter()
                .flat_map(|step| match step {
                    Step::MoveTo(to) | Step::LineTo(to) => vec![(to.x, to.y)],
                    Step::CurveTo((a, b, to)) => vec![(a.x, a.y), (b.x, b.y), (to.x, to.y)],
                    Step::Close => Vec::new(),
                })
                .collect();
            around(&points)
        }
        Content::Text(text) => {
            let set = set(text, window);
            let width = set.lines.iter().map(|line| line.width).fold(0., f32::max);
            let left = match text.across {
                Across::Start => 0.,
                Across::Center => -width / 2.,
                Across::End => -width,
            };
            let (top, bottom) = (set.first - set.size, set.last() + set.size * 0.25);
            around(&[
                (left, top),
                (left + width, top),
                (left + width, bottom),
                (left, bottom),
            ])
        }
    }?;
    Some(bounds)
}

/// The clipped groups with something to press, and how far that is below them.
fn scrolling(
    scene: &Scene,
    placed: &[Placed],
    window: &mut Window,
) -> Vec<(usize, Bounds<Pixels>, f32)> {
    let mut found: Vec<(usize, Bounds<Pixels>, f32)> = Vec::new();
    for (index, layer) in scene.layers.iter().enumerate() {
        if layer.press.is_none() {
            continue;
        }
        let mut above = layer.parent;
        while let Some(parent) = above {
            let group = &scene.layers[parent as usize];
            if group.clip.is_none() {
                above = group.parent;
                continue;
            }
            let index_of_group = parent as usize;
            if let (Some(clip), Some(bounds)) = (
                placed[index_of_group].clip,
                reach(scene, placed, index, window),
            ) {
                let below = f32::from(bounds.bottom() - clip.bottom());
                match found
                    .iter_mut()
                    .find(|(group, ..)| *group == index_of_group)
                {
                    Some((.., most)) => *most = most.max(below),
                    None => found.push((index_of_group, clip, below)),
                }
            }
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(turn: f32) -> Moving {
        Moving::at([0., 0., turn, 1., 1., 1.], 0.)
    }

    #[test]
    fn a_hand_never_goes_back_around() {
        let mut hand = moving(59. / 60.);
        let motion = Motion {
            stiffness: 900.,
            damping: 60.,
            delay: 0,
        };
        let mut most = 0f32;
        while hand.step([0., 0., 0., 1., 1., 1.], motion, 1. / 165.) {
            most = most.max((hand.values[2].position - 1.).abs());
        }
        assert!(most < 0.02, "it went {most} turns away");
        assert_eq!(hand.values[2].position, 1.);
    }

    #[test]
    fn nothing_jumps_when_a_cycle_ends() {
        let mut layer = moving(0.);
        let at = |layer: &Moving, by: [f32; 6]| layer.values[0].position + by[0];
        let by = layer.cycle(Some([30., 0., 0., 0., 0., 0.]));
        assert_eq!(at(&layer, by), 0.);
        let by = layer.cycle(Some([50., 0., 0., 0., 0., 0.]));
        assert_eq!(at(&layer, by), 20.);
        let by = layer.cycle(None);
        assert_eq!(at(&layer, by), 20.);
    }

    #[test]
    fn layers_without_a_name_only_move_for_the_pointer() {
        let motion = Motion {
            stiffness: 170.,
            damping: 26.,
            delay: 0,
        };
        let (home, hover) = ([0., 0., 0., 1., 1., 1.], [9., 0., 0., 1., 1., 1.]);
        let mut layer = moving(0.);
        layer.settle(home, None);
        assert!(layer.step(hover, motion, 0.02));
        layer.settle(home, None);
        assert!(layer.values[0].position > 0.);

        let other = [200., 40., 0., 1., 1., 1.];
        layer.settle(other, None);
        assert!(!layer.step(other, motion, 0.02));
        assert_eq!(layer.values[0].position, 200.);
    }

    #[test]
    fn round_clips_only_round_their_own_corners() {
        let clip = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(100.)));
        let place = Placed {
            x: 50.,
            y: -20.,
            round: Some((clip, Corners::all(px(28.)))),
            ..Placed::START
        };
        let block = Block {
            left: 0.,
            top: 0.,
            width: 90.,
            height: 90.,
            radius: wire::Corners {
                top_left: 0.,
                top_right: 0.,
                bottom_right: 0.,
                bottom_left: 9.,
            },
        };
        let (shown, corners) = place.cut(&block);
        assert_eq!(shown.size, size(px(50.), px(70.)));
        assert_eq!(corners.top_right, px(28.));
        assert_eq!(corners.bottom_left, px(9.));
        assert_eq!(corners.bottom_right, px(0.));
    }

    #[test]
    fn half_a_square_is_two_sides() {
        let at = |x, y| wire::Point { x, y };
        let square = [
            Step::MoveTo(at(0., 0.)),
            Step::LineTo(at(10., 0.)),
            Step::LineTo(at(10., 10.)),
            Step::LineTo(at(0., 10.)),
            Step::Close,
        ];
        let half = start_of(&square, 0.5);
        assert_eq!(half.len(), 1);
        assert_eq!(half[0].last(), Some(&(10., 10.)));
    }

    #[test]
    fn groups_carry_their_layers_along() {
        let group = Placed::START.inside([100., 50., 0.25, 2., 0.5, 1.]);
        let child = group.inside([10., 0., 0., 1., 0.5, 1.]);
        assert!((child.x - 100.).abs() < 0.01 && (child.y - 70.).abs() < 0.01);
        assert_eq!((child.scale, child.opacity), (2., 0.25));
    }
}
