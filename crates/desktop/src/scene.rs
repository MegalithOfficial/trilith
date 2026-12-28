//! Draws what a design asked for, and moves it. The design says where things
//! are; the frames in between are made here.

use crate::input::TextInput;
use gpui::{
    AnyElement, App, Background, Bounds, BoxShadow, Corners, Entity, FillRule, FontFallbacks,
    FontStyle, FontWeight, Hsla, Image as Encoded, ImageFormat, LineCap, LineJoin, PathBuilder,
    PathStyle, Pixels, Point, RenderImage, Rgba, ShapedLine, SharedString, SpringConfig,
    SpringState, StrokeOptions, TextRun, Window, canvas, div, font, linear_color_stop,
    linear_gradient, point, prelude::*, px, size, solid_background,
};
use std::{
    collections::HashMap,
    f32::consts::TAU,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Instant,
};
use trilith_runtime::scene::{
    self as wire, Across, Along, Block, Cap, Content, Fit, ImageSource, Layer, Motion, Overflow,
    Paint, Pose, Scene, Spread, Step, Stroke, Text,
};

/// Above this, letters are drawn as shapes: they are sharper that way and
/// don't fill the graphics card's memory with huge glyphs.
const LARGEST_GLYPH: f32 = 110.;

/// Sends a message, with what was typed if there was a field.
pub type Tell = Rc<dyn Fn(&[u8], Option<&str>, &mut App)>;

/// A font file, to draw letters as shapes.
struct Face {
    family: String,
    weight: f32,
    italic: bool,
    bytes: Vec<u8>,
}

/// The files a design brings along.
#[derive(Default)]
pub struct Files {
    images: PathBuf,
    faces: Vec<Face>,
}

impl Files {
    pub fn load(folder: &Path, cx: &App) -> anyhow::Result<Self> {
        let fonts = crate::style::fonts(folder)?;
        let mut faces = Vec::new();
        for bytes in &fonts {
            let face = ttf_parser::Face::parse(bytes, 0)?;
            let family = |id| {
                let mut names = face.names().into_iter();
                names
                    .find(|name| name.name_id == id && name.is_unicode())?
                    .to_string()
            };
            faces.push(Face {
                family: family(ttf_parser::name_id::TYPOGRAPHIC_FAMILY)
                    .or_else(|| family(ttf_parser::name_id::FAMILY))
                    .unwrap_or_default(),
                weight: f32::from(face.weight().to_number()),
                italic: face.is_italic(),
                bytes: bytes.to_vec(),
            });
        }
        if !fonts.is_empty() {
            cx.text_system().add_fonts(fonts)?;
        }
        Ok(Self {
            images: folder.join("images"),
            faces,
        })
    }

    fn face(&self, text: &Text) -> Option<ttf_parser::Face<'_>> {
        let face = self
            .faces
            .iter()
            .filter(|face| face.family == text.family)
            .min_by_key(|face| {
                let weight = (face.weight - text.weight).abs() as u32;
                (face.italic != text.italic, weight)
            })?;
        ttf_parser::Face::parse(&face.bytes, 0).ok()
    }
}

/// Everything about a layer that moves.
#[derive(Clone, Copy)]
struct Moving {
    /// x, y, turn, scale, opacity and how much of the stroke is drawn.
    values: [SpringState; 6],
    /// On the stage's clock.
    began: f64,
}

/// Differences too small to see.
const STILL: [f32; 6] = [0.05, 0.05, 0.0002, 0.001, 0.004, 0.0005];

fn numbers(pose: &Pose, layer: &Layer) -> [f32; 6] {
    let drawn = layer.outline.as_ref().map_or(1., |stroke| stroke.drawn);
    [
        pose.at.x,
        pose.at.y,
        pose.turn,
        pose.scale,
        pose.opacity,
        drawn,
    ]
}

impl Moving {
    fn at(values: [f32; 6], began: f64) -> Self {
        Self {
            values: values.map(|position| SpringState {
                position,
                velocity: 0.,
            }),
            began,
        }
    }

    /// One step towards `target`. Returns whether there is more to go.
    fn step(&mut self, mut target: [f32; 6], motion: Motion, seconds: f32) -> bool {
        // The short way round.
        target[2] += (self.values[2].position - target[2]).round();
        let spring = SpringConfig::new(motion.stiffness, motion.damping, 1.);
        let mut moving = false;
        for (index, value) in self.values.iter_mut().enumerate() {
            *value = spring.step(*value, target[index], seconds);
            let still = STILL[index];
            if (value.position - target[index]).abs() < still && value.velocity.abs() < still * 10.
            {
                *value = SpringState {
                    position: target[index],
                    velocity: 0.,
                };
            } else {
                moving = true;
            }
        }
        moving
    }
}

/// Where a layer ends up on the tile, with its groups counted in.
#[derive(Clone, Copy)]
struct Placed {
    x: f32,
    y: f32,
    turn: f32,
    scale: f32,
    opacity: f32,
    drawn: f32,
    clip: Option<Bounds<Pixels>>,
}

impl Placed {
    const START: Self = Self {
        x: 0.,
        y: 0.,
        turn: 0.,
        scale: 1.,
        opacity: 1.,
        drawn: 1.,
        clip: None,
    };

    fn inside(self, [x, y, turn, scale, opacity, drawn]: [f32; 6]) -> Self {
        let at = self.point(x, y);
        Self {
            x: at.x.into(),
            y: at.y.into(),
            turn: self.turn + turn,
            scale: self.scale * scale,
            opacity: self.opacity * opacity.clamp(0., 1.),
            drawn: drawn.clamp(0., 1.),
            clip: self.clip,
        }
    }

    fn point(&self, x: f32, y: f32) -> Point<Pixels> {
        let (sin, cos) = (self.turn * TAU).sin_cos();
        let (x, y) = (x * self.scale, y * self.scale);
        point(
            px(self.x + x * cos - y * sin),
            px(self.y + x * sin + y * cos),
        )
    }

    /// Where a block goes, when it isn't turned.
    fn bounds(&self, block: &Block) -> Bounds<Pixels> {
        let scale = self.scale.abs();
        Bounds::new(
            point(
                px(self.x + block.left * scale),
                px(self.y + block.top * scale),
            ),
            size(px(block.width * scale), px(block.height * scale)),
        )
    }

    fn is_straight(&self) -> bool {
        (self.turn - self.turn.round()).abs() < 1e-4 && self.scale > 0.
    }
}

/// What one design has on screen.
pub struct Stage {
    files: Rc<Files>,
    moving: HashMap<String, Moving>,
    last: Option<Instant>,
    /// Seconds of movement so far. It stands still while nothing moves.
    clock: f64,
    /// Below 1 is slow motion.
    pub speed: f32,
    hovered: Option<String>,
    held: Option<String>,
    images: HashMap<String, Option<Arc<RenderImage>>>,
    /// Gradients GPUI can't draw, as pictures, and whether they are in use.
    gradients: HashMap<u64, (Arc<RenderImage>, bool)>,
    fields: HashMap<String, Entity<TextInput>>,
}

impl Stage {
    pub fn new(files: Files) -> Self {
        Self {
            files: files.into(),
            moving: HashMap::new(),
            last: None,
            clock: 0.,
            speed: 1.,
            hovered: None,
            held: None,
            images: HashMap::new(),
            gradients: HashMap::new(),
            fields: HashMap::new(),
        }
    }

    /// Shows changed fonts and pictures. Everything stays where it is.
    pub fn set_files(&mut self, files: Files) {
        self.files = files.into();
        self.images.clear();
    }

    /// Lets everything appear again.
    pub fn replay(&mut self) {
        self.moving.clear();
        self.last = None;
        self.clock = 0.;
    }

    /// Layers without a name go by their number.
    fn keys(scene: &Scene) -> Vec<String> {
        let mut seen = HashMap::new();
        scene
            .layers
            .iter()
            .enumerate()
            .map(|(index, layer)| match layer.name.as_str() {
                "" => format!("#{index}"),
                // Two of the same name would fight over their place.
                name => match seen.insert(name, index) {
                    None => name.to_owned(),
                    Some(_) => format!("{name}#{index}"),
                },
            })
            .collect()
    }

    /// Moves everything on by the time that has passed. Returns where the
    /// layers are and whether another frame is needed.
    fn advance(&mut self, scene: &Scene, keys: &[String], now: Instant) -> (Vec<Placed>, bool) {
        // After a pause the first frame starts where the last one ended.
        let seconds = self
            .last
            .map_or(0., |last| (now - last).as_secs_f32().min(1. / 30.))
            * self.speed;
        self.clock += f64::from(seconds);
        let clock = self.clock;
        let mut busy = false;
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
            let moving = self.moving.entry(key.clone()).or_insert_with(|| {
                let from = layer.enter.as_ref().unwrap_or(&layer.pose);
                Moving::at(numbers(from, layer), clock)
            });
            if clock - moving.began < f64::from(motion.delay) / 1000. {
                busy = true;
            } else {
                busy |= moving.step(target, motion, seconds);
            }
            let mut values = moving.values.map(|value| value.position);
            if let Some(cycle) = &layer.cycle {
                busy = true;
                let time = clock / f64::from(cycle.seconds) + f64::from(cycle.phase);
                let mut part = time.fract() as f32;
                if cycle.back {
                    part = 1. - (2. * part - 1.).abs();
                }
                if cycle.smooth {
                    part = part * part * (3. - 2. * part);
                }
                // On top of wherever the spring has it.
                let (from, to) = (numbers(&layer.pose, layer), numbers(&cycle.to, layer));
                for (index, value) in values.iter_mut().enumerate() {
                    *value += (to[index] - from[index]) * part;
                }
            }
            let parent = layer
                .parent
                .map_or(Placed::START, |parent| placed[parent as usize]);
            let mut place = parent.inside(values);
            if let Some(clip) = &layer.clip {
                let clip = place.bounds(clip);
                place.clip = Some(place.clip.map_or(clip, |outer| outer.intersect(&clip)));
            }
            placed.push(place);
        }
        self.moving.retain(|key, _| keys.contains(key));
        self.last = busy.then_some(now);
        (placed, busy)
    }

    pub fn draw(
        this: &Entity<Self>,
        scene: &Arc<Scene>,
        tell: &Tell,
        picture: &dyn Fn(u64) -> Option<Arc<Vec<u8>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let keys = Self::keys(scene);
        let (placed, busy) =
            this.update(cx, |stage, _| stage.advance(scene, &keys, Instant::now()));
        if busy {
            window.request_animation_frame();
        }
        let files = this.read(cx).files.clone();
        let mut tile = div().relative().size_full();
        for (index, (layer, place)) in scene.layers.iter().zip(&placed).enumerate() {
            if place.opacity < 0.002 {
                continue;
            }
            let prepared = this.update(cx, |stage, cx| stage.prepare(layer, picture, window, cx));
            let (scene, place, files) = (scene.clone(), *place, files.clone());
            tile = tile.child(
                div().absolute().inset_0().opacity(place.opacity).child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, cx| {
                            let mut place = place;
                            place.x += f32::from(bounds.origin.x);
                            place.y += f32::from(bounds.origin.y);
                            let clip = place.clip.map(|clip| gpui::ContentMask {
                                bounds: Bounds::new(clip.origin + bounds.origin, clip.size),
                            });
                            window.with_content_mask(clip, |window| {
                                paint(&scene.layers[index], &place, &prepared, &files, window, cx);
                            });
                        },
                    )
                    .size_full(),
                ),
            );
        }
        // On top of all drawing, in the same order, so the front one wins.
        for (index, layer) in scene.layers.iter().enumerate() {
            if let Content::Field(field) = &layer.content {
                let input = Self::field(this, &keys[index], field, tell, cx);
                let bounds = placed[index].bounds(&field.block);
                tile = tile.child(
                    at(div(), bounds)
                        .flex()
                        .items_center()
                        .text_size(px(field.size * placed[index].scale))
                        .text_color(color(field.color))
                        .when(!field.family.is_empty(), |field_| {
                            field_.font_family(field.family.clone())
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

    /// The part of the tile where a layer reacts to the pointer.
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

    /// Fields outlive the scenes they are in, or typing would stop at every
    /// new one.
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

    /// Finds the pictures a layer needs.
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
        // Colours change slowly, so half the pixels are plenty for large ones.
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
        // Only a plain name: the folder is all a design may show.
        let path = Path::new(name);
        if path.components().count() != 1 || path.file_name()? != name {
            return None;
        }
        encoded(name, std::fs::read(self.files.images.join(name)).ok()?)
    }

    /// Lets go of what the last scene no longer shows.
    fn clean(&mut self, keys: &[String], window: &mut Window, cx: &mut App) {
        self.fields.retain(|key, _| keys.contains(key));
        self.gradients.retain(|_, (image, used)| {
            if !*used {
                cx.drop_image(image.clone(), Some(window));
            }
            std::mem::take(used)
        });
        // Album covers come and go. Dropped ones are loaded again when needed.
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

fn color(color: u32) -> Hsla {
    gpui::rgba(color).into()
}

/// The box around a layer and everything in it, on the tile.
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
    Some(place.clip.map_or(bounds, |clip| bounds.intersect(&clip)))
}

fn paint(
    layer: &Layer,
    place: &Placed,
    image: &Option<Arc<RenderImage>>,
    files: &Files,
    window: &mut Window,
    cx: &mut App,
) {
    let block = match &layer.content {
        Content::Block(block) => Some(block),
        Content::Image(image) => Some(&image.block),
        _ => None,
    };
    if let Some(block) = block
        && !layer.shadows.is_empty()
    {
        let scale = place.scale.abs();
        let shadows: Vec<_> = layer
            .shadows
            .iter()
            .map(|shadow| BoxShadow {
                color: color(shadow.color),
                offset: point(px(shadow.across * scale), px(shadow.down * scale)),
                blur_radius: px(shadow.blur * scale),
                spread_radius: px(shadow.spread * scale),
                inset: false,
            })
            .collect();
        window.paint_drop_shadows(place.bounds(block), corners(block, scale), &shadows);
    }
    match &layer.content {
        Content::Group | Content::Field(_) => {}
        Content::Block(block) => {
            // A circle looks the same however it is turned.
            let round = block.radius.top_left * 2. >= block.width.max(block.height) - 0.01
                && (block.left + block.width / 2.).abs() < 0.01
                && (block.top + block.height / 2.).abs() < 0.01;
            if let (Some(image), true) = (image, place.is_straight() || round) {
                let bounds = place.bounds(block);
                let corners = corners(block, place.scale.abs());
                // Fails only when the graphics card is out of memory.
                let _ = window.paint_image(bounds, bounds, corners, image.clone(), 0, false);
            } else if let Some(fill) = &layer.fill {
                if place.is_straight() || round {
                    let quad = gpui::fill(place.bounds(block), background(fill, place.turn))
                        .corner_radii(corners(block, place.scale.abs()));
                    window.paint_quad(quad);
                } else {
                    shape(&outline(block), place, fill, window);
                }
            }
            if let Some(stroke) = &layer.outline {
                line(&outline(block), place, stroke, window);
            }
        }
        Content::Path(steps) => {
            if let Some(fill) = &layer.fill {
                shape(steps, place, fill, window);
            }
            if let Some(stroke) = &layer.outline {
                line(steps, place, stroke, window);
            }
        }
        Content::Image(shown) => {
            if let Some(image) = image {
                let bounds = place.bounds(&shown.block);
                let natural = image.size(0);
                let (w, h) = (
                    natural.width.0.max(1) as f32,
                    natural.height.0.max(1) as f32,
                );
                let across = f32::from(bounds.size.width) / w;
                let down = f32::from(bounds.size.height) / h;
                let (across, down) = match shown.fit {
                    Fit::Cover => (across.max(down), across.max(down)),
                    Fit::Contain => (across.min(down), across.min(down)),
                    Fit::Stretch => (across, down),
                };
                let picture =
                    Bounds::centered_at(bounds.center(), size(px(w * across), px(h * down)));
                let corners = corners(&shown.block, place.scale.abs());
                let _ = window.paint_image(bounds, picture, corners, image.clone(), 0, false);
            } else if let Some(fill) = &layer.fill {
                // Until there is a picture, or in place of one.
                shape(&outline(&shown.block), place, fill, window);
            }
        }
        Content::Text(text) => write(text, layer, place, files, window, cx),
    }
}

fn corners(block: &Block, scale: f32) -> Corners<Pixels> {
    Corners {
        top_left: px(block.radius.top_left * scale),
        top_right: px(block.radius.top_right * scale),
        bottom_right: px(block.radius.bottom_right * scale),
        bottom_left: px(block.radius.bottom_left * scale),
    }
}

fn background(paint: &Paint, turned: f32) -> Background {
    match paint {
        Paint::Solid(solid) => solid_background(color(*solid)),
        Paint::Gradient(gradient) => {
            // Shapes have no pictures behind them: the first and last colour
            // have to do.
            let (Some(first), Some(last)) = (gradient.stops.first(), gradient.stops.last()) else {
                return solid_background(gpui::transparent_black());
            };
            linear_gradient(
                ((gradient.turn + turned) * 360.).rem_euclid(360.),
                linear_color_stop(color(first.color), first.at),
                linear_color_stop(color(last.color), last.at.max(first.at + 0.001)),
            )
        }
    }
}

/// A gradient as a picture.
fn raster(gradient: &wire::Gradient, width: u32, height: u32) -> RenderImage {
    let stops: Vec<(f32, [f32; 4])> = gradient
        .stops
        .iter()
        .map(|stop| {
            let Rgba { r, g, b, a } = gpui::rgba(stop.color);
            (stop.at, [r * a, g * a, b * a, a])
        })
        .collect();
    let shade = |at: f32| {
        let after = stops
            .iter()
            .position(|(stop, _)| *stop > at)
            .unwrap_or(stops.len());
        if after == 0 {
            return stops[0].1;
        }
        let (from, start) = stops[after - 1];
        let Some(&(to, end)) = stops.get(after) else {
            return start;
        };
        let part = (at - from) / (to - from).max(1e-6);
        std::array::from_fn(|index| start[index] + (end[index] - start[index]) * part)
    };
    let (sin, cos) = (gradient.turn * TAU).sin_cos();
    let (w, h) = (width as f32, height as f32);
    let length = (w * sin).abs() + (h * cos).abs();
    let picture = image::RgbaImage::from_fn(width, height, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - w / 2., y as f32 + 0.5 - h / 2.);
        let at = match gradient.spread {
            Spread::Linear => (dx * sin - dy * cos) / length + 0.5,
            Spread::Radial => (dx / w).hypot(dy / h) * 2.,
            Spread::Conic => (dx.atan2(-dy) / TAU - gradient.turn).rem_euclid(1.),
        };
        let [r, g, b, a] = shade(at);
        // Mixed with the opacity counted in, stored without; blue goes first.
        let channel = |value: f32| (value / a.max(1e-4) * 255.).round().clamp(0., 255.) as u8;
        image::Rgba([channel(b), channel(g), channel(r), (a * 255.).round() as u8])
    });
    RenderImage::new(vec![image::Frame::new(picture)])
}

/// A rectangle with round corners as a path.
fn outline(block: &Block) -> Vec<Step> {
    let (l, t) = (block.left, block.top);
    let (r, b) = (l + block.width, t + block.height);
    let radius = &block.radius;
    let at = |x, y| wire::Point { x, y };
    // How far the handles of a curve reach to look like a quarter circle.
    let k = 1. - 0.5523;
    let (a, c, d, e) = (
        radius.top_left,
        radius.top_right,
        radius.bottom_right,
        radius.bottom_left,
    );
    vec![
        Step::MoveTo(at(l + a, t)),
        Step::LineTo(at(r - c, t)),
        Step::CurveTo((at(r - c * k, t), at(r, t + c * k), at(r, t + c))),
        Step::LineTo(at(r, b - d)),
        Step::CurveTo((at(r, b - d * k), at(r - d * k, b), at(r - d, b))),
        Step::LineTo(at(l + e, b)),
        Step::CurveTo((at(l + e * k, b), at(l, b - e * k), at(l, b - e))),
        Step::LineTo(at(l, t + a)),
        Step::CurveTo((at(l, t + a * k), at(l + a * k, t), at(l + a, t))),
        Step::Close,
    ]
}

fn follow(steps: &[Step], place: &Placed, path: &mut PathBuilder) {
    for step in steps {
        match step {
            Step::MoveTo(to) => path.move_to(place.point(to.x, to.y)),
            Step::LineTo(to) => path.line_to(place.point(to.x, to.y)),
            Step::CurveTo((a, b, to)) => path.cubic_bezier_to(
                place.point(to.x, to.y),
                place.point(a.x, a.y),
                place.point(b.x, b.y),
            ),
            Step::Close => path.close(),
        }
    }
}

fn shape(steps: &[Step], place: &Placed, fill: &Paint, window: &mut Window) {
    let mut path = PathBuilder::fill();
    follow(steps, place, &mut path);
    if let Ok(path) = path.build() {
        window.paint_path(path, background(fill, place.turn));
    }
}

fn line(steps: &[Step], place: &Placed, stroke: &Stroke, window: &mut Window) {
    if stroke.width <= 0. || place.drawn < 0.0005 {
        return;
    }
    let scale = place.scale.abs();
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke.width * scale,
        line_cap: match stroke.cap {
            Cap::Butt => LineCap::Butt,
            Cap::Round => LineCap::Round,
            Cap::Square => LineCap::Square,
        },
        line_join: if stroke.cap == Cap::Round {
            LineJoin::Round
        } else {
            LineJoin::Miter
        },
        ..Default::default()
    }));
    if !stroke.dashes.is_empty() {
        let dashes: Vec<_> = stroke
            .dashes
            .iter()
            .map(|length| px(length * scale))
            .collect();
        path = path.dash_array(&dashes);
    }
    if place.drawn < 0.9995 {
        for piece in start_of(steps, place.drawn) {
            for (index, (x, y)) in piece.into_iter().enumerate() {
                let to = place.point(x, y);
                if index == 0 {
                    path.move_to(to)
                } else {
                    path.line_to(to)
                }
            }
        }
    } else {
        follow(steps, place, &mut path);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, background(&stroke.paint, place.turn));
    }
}

/// The first `part` of a path by length, in straight pieces.
fn start_of(steps: &[Step], part: f32) -> Vec<Vec<(f32, f32)>> {
    const PIECES: usize = 20;
    let mut lines: Vec<Vec<(f32, f32)>> = Vec::new();
    for step in steps {
        let from = lines
            .last()
            .and_then(|line| line.last())
            .copied()
            .unwrap_or_default();
        match step {
            Step::MoveTo(to) => {
                lines.push(vec![(to.x, to.y)]);
                continue;
            }
            _ if lines.is_empty() => lines.push(vec![from]),
            _ => {}
        }
        let line = lines.last_mut().expect("there is one by now");
        match step {
            Step::MoveTo(_) => {}
            Step::LineTo(to) => line.push((to.x, to.y)),
            Step::Close => line.push(line[0]),
            Step::CurveTo((a, b, to)) => line.extend((1..=PIECES).map(|piece| {
                let t = piece as f32 / PIECES as f32;
                let u = 1. - t;
                let mix = |p0: f32, p1: f32, p2: f32, p3: f32| {
                    u * u * u * p0 + 3. * u * u * t * p1 + 3. * u * t * t * p2 + t * t * t * p3
                };
                (mix(from.0, a.x, b.x, to.x), mix(from.1, a.y, b.y, to.y))
            })),
        }
    }
    let length = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = lines
        .iter()
        .flat_map(|line| line.windows(2))
        .map(|pair| length(pair[0], pair[1]))
        .sum();
    let mut left = total * part;
    let mut result = Vec::new();
    for line in lines {
        let mut kept = vec![line[0]];
        for pair in line.windows(2) {
            let step = length(pair[0], pair[1]);
            if step >= left {
                let part = left / step.max(1e-6);
                kept.push((
                    pair[0].0 + (pair[1].0 - pair[0].0) * part,
                    pair[0].1 + (pair[1].1 - pair[0].1) * part,
                ));
                result.push(kept);
                return result;
            }
            left -= step;
            kept.push(pair[1]);
        }
        result.push(kept);
    }
    result
}

struct Line {
    shaped: ShapedLine,
    width: f32,
}

/// A text broken into lines, relative to its origin.
struct Set {
    lines: Vec<Line>,
    size: f32,
    /// The baseline of the first line.
    first: f32,
    leading: f32,
}

impl Set {
    fn last(&self) -> f32 {
        self.first + self.leading * self.lines.len().saturating_sub(1) as f32
    }
}

fn set(text: &Text, window: &mut Window) -> Set {
    let mut face = font(if text.family.is_empty() {
        SharedString::from("sans-serif")
    } else {
        text.family.clone().into()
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
    let mut size = text.size;
    let mut lines: Vec<Line> = Vec::new();
    let most = text.width.unwrap_or(f32::INFINITY);
    let cut = |line: &str, size: f32| {
        let whole = shape(line, size);
        if whole.width <= most {
            return whole;
        }
        // Halving finds the longest start that fits in a few steps.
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
                text.content
                    .lines()
                    .map(|line| shape(line, size).width)
                    .fold(0., f32::max)
            };
            let width = widest(size);
            if width > most {
                size = (size * most / width).max(1.);
            }
            lines.extend(text.content.lines().map(|line| shape(line, size)));
        }
        Overflow::Cut => lines.extend(text.content.lines().map(|line| cut(line, size))),
        Overflow::Wrap => {
            let limit = if text.lines == 0 {
                usize::MAX
            } else {
                text.lines as usize
            };
            let mut broken: Vec<String> = Vec::new();
            for paragraph in text.content.lines() {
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
                // The rest goes on the last line, which is then cut off.
                let rest = broken.split_off(limit - 1).join(" ");
                broken.push(rest);
            }
            lines.extend(broken.iter().map(|line| cut(line, size)));
        }
    }
    let leading = size * text.leading;
    let below = leading * lines.len().saturating_sub(1) as f32;
    // The height of capitals and digits, which is what looks centred.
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

/// Collects a letter's outline, with y pointing down as on screen.
struct Letter<'a> {
    path: &'a mut PathBuilder,
    place: &'a Placed,
    scale: f32,
    x: f32,
    y: f32,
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

fn write(
    text: &Text,
    layer: &Layer,
    place: &Placed,
    files: &Files,
    window: &mut Window,
    _cx: &mut App,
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
    // Only fonts the design brings along can be turned into shapes.
    let face = if plain { None } else { files.face(text) };

    // One path for all letters, so that a gradient runs through the whole text.
    let mut letters = PathBuilder::default().with_style(PathStyle::Fill(gpui::FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    let mut edges = layer.outline.as_ref().map(|stroke| {
        PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: stroke.width * place.scale.abs(),
            line_join: LineJoin::Round,
            ..Default::default()
        }))
    });
    for (number, line) in set.lines.iter().enumerate() {
        let left = match text.across {
            Across::Start => 0.,
            Across::Center => -line.width / 2.,
            Across::End => -line.width,
        };
        let y = set.first + set.leading * number as f32;
        let mut count = 0;
        for run in &line.shaped.runs {
            for glyph in run.glyphs.iter() {
                let x = left + f32::from(glyph.position.x) + text.tracking * count as f32;
                let y = y + f32::from(glyph.position.y);
                count += 1;
                if let Some(face) = &face {
                    let id = ttf_parser::GlyphId(glyph.id.0 as u16);
                    let scale = set.size / f32::from(face.units_per_em());
                    for path in std::iter::once(&mut letters).chain(&mut edges) {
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
                    window.paint_glyph(origin, run.font_id, glyph.id, size, color)
                };
            }
        }
    }
    if face.is_none() {
        return;
    }
    if let (Some(fill), Ok(path)) = (fill, letters.build()) {
        window.paint_path(path, background(fill, place.turn));
    }
    if let (Some(stroke), Some(Ok(path))) = (&layer.outline, edges.map(PathBuilder::build)) {
        window.paint_path(path, background(&stroke.paint, place.turn));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(turn: f32) -> Moving {
        Moving::at([0., 0., turn, 1., 1., 1.], 0.)
    }

    #[test]
    fn a_hand_never_goes_back_around() {
        // From second 59 to second 0.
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
        // A quarter turn sends "right" down, twice as far.
        assert!((child.x - 100.).abs() < 0.01 && (child.y - 70.).abs() < 0.01);
        assert_eq!((child.scale, child.opacity), (2., 0.25));
    }
}
