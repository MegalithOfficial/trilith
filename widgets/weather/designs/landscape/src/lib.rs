use trilith_design::prelude::*;

#[derive(Deserialize)]
enum Weather {
    NoPlace,
    Found(Vec<City>),
    Forecast(Forecast),
}

#[derive(Deserialize)]
struct City {
    name: String,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
    admin1: Option<String>,
}

#[derive(Deserialize)]
struct Forecast {
    temperature: f32,
    high: f32,
    low: f32,
    kind: Kind,
    night: bool,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
enum Kind {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

#[derive(Serialize)]
enum Msg {
    Search(String),
    Choose(String),
}

const RADIUS: f32 = 28.;

/// The sky from top to bottom, and the hills from far to near.
fn colors(kind: Kind, night: bool) -> [&'static str; 4] {
    match (kind, night) {
        (Kind::Snow, false) => ["#a9bccd", "#dfe8ef", "#eef4f8", "#ffffff"],
        (Kind::Snow, true) => ["#1d2740", "#465474", "#5b6d93", "#7384a8"],
        (Kind::Storm, _) => ["#23263a", "#535a77", "#2e4a45", "#1c322f"],
        (_, true) => ["#0d1335", "#2d3670", "#1d3a45", "#12272f"],
        (Kind::Clear | Kind::Partly, _) => ["#3787cf", "#bfe3f5", "#7cb868", "#2f7350"],
        (Kind::Fog, _) => ["#74858f", "#c3ced2", "#87a192", "#4f7162"],
        (Kind::Cloudy | Kind::Rain, _) => ["#5a90b8", "#b3cfdf", "#61a05c", "#1f5a3d"],
    }
}

fn hill(w: f32, h: f32, left: f32, right: f32, bump: f32) -> Layer {
    let k = RADIUS * 0.45;
    path(|p| {
        p.start(0., left)
            .curve((w * 0.3, left - bump), (w * 0.62, right + bump), (w, right))
            .line(w, h - RADIUS)
            .curve((w, h - k), (w - k, h), (w - RADIUS, h))
            .line(RADIUS, h)
            .curve((k, h), (0., h - k), (0., h - RADIUS))
            .close()
    })
}

fn cloud(size: f32, color: &str) -> Layer {
    group([
        rect(size * 2., size * 0.62)
            .radius(size * 0.31)
            .fill(color)
            .at(-size, -size * 0.31),
        circle(size * 0.42)
            .fill(color)
            .at(-size * 0.42, -size * 0.3),
        circle(size * 0.58)
            .fill(color)
            .at(size * 0.22, -size * 0.42),
    ])
}

/// Between 0 and 1, and the same every time.
fn spread(index: usize, step: f32) -> f32 {
    ((index + 1) as f32 * step).fract()
}

fn falling(kind: Kind, w: f32, h: f32) -> Vec<Layer> {
    let count = match kind {
        Kind::Rain | Kind::Storm => (w / 11.) as usize,
        Kind::Snow => (w / 9.) as usize,
        _ => 0,
    };
    let drops = (0..count).map(|index| {
        // They drift to the left, so some start beyond the right edge.
        let x = w * (0.04 + 1.16 * spread(index, 0.618));
        if kind == Kind::Snow {
            circle(1.4 + 1.8 * spread(index, 0.37))
                .fill("#ffffff")
                .at(x, -6.)
                .repeat(6. + 4. * spread(index, 0.73), |to| {
                    to.by(-w * 0.08, h + 12.)
                })
                .phase(spread(index, 0.414))
        } else {
            path(|p| p.start(0., 0.).line(-4., 13.))
                .stroke("#ffffffb8", 2.)
                .cap(Cap::Round)
                .at(x, -14.)
                .repeat(0.9 + 0.4 * spread(index, 0.73), |to| {
                    to.by(-h * 0.3, h + 14.)
                })
                .phase(spread(index, 0.414))
        }
    });
    drops.collect()
}

fn words(content: String, size: f32, weight: f32) -> Layer {
    text(content)
        .font("Trilith Bricolage")
        .size(size)
        .weight(weight)
        .fill("#ffffff")
}

/// Asks for a city, or which one of these it is.
fn choose(cities: &[City], place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let sky = rect(w, h).radius(RADIUS);
    let scene = Scene::new().add(sky.fill(gradient("#4a9ee2", "#8cc6ea")));
    if cities.is_empty() {
        return scene
            .add(words("Which city?".into(), 17., 600.).at(20., 36.))
            .add(
                rect(w - 32., 40.)
                    .radius(14.)
                    .fill("#ffffff")
                    .at(16., h - 56.),
            )
            .add(
                field(w - 60., 40., "City", Msg::Search)
                    .fill("#17151c")
                    .at(30., h - 56.),
            );
    }
    let fits = ((h - 24.) / 38.) as usize;
    scene.extend(cities.iter().take(fits).enumerate().map(|(index, city)| {
        let parts = [
            Some(&city.name),
            city.admin1.as_ref(),
            city.country.as_ref(),
        ];
        let parts: Vec<_> = parts.into_iter().flatten().map(String::as_str).collect();
        let place = format!("{} @ {}, {}", city.name, city.latitude, city.longitude);
        group([
            rect(w - 24., 34.).radius(17.).fill("#ffffff2e"),
            words(parts.join(", "), 14., 600.)
                .cut(w - 52.)
                .anchor(Across::Start, Along::Middle)
                .at(14., 17.),
        ])
        .at(12., 12. + index as f32 * 38.)
        .held(|to| to.opacity(0.6))
        .press(Msg::Choose(place))
    }))
}

fn draw(weather: Weather, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let now = match weather {
        Weather::Forecast(now) => now,
        Weather::NoPlace => return choose(&[], place),
        Weather::Found(cities) => return choose(&cities, place),
    };
    let Forecast { kind, night, .. } = now;
    let [top, bottom, far, near] = colors(kind, night);
    let (small, tall) = (place.columns < 4, place.rows >= 4);
    let unit = h.min(w);
    let grey = match kind {
        Kind::Storm => "#747a94",
        Kind::Rain | Kind::Cloudy => "#eef3f6",
        _ => "#ffffff",
    };
    let covered = !matches!(kind, Kind::Clear);
    let light = !matches!(kind, Kind::Storm | Kind::Fog | Kind::Snow);
    let size = unit * if tall { 0.13 } else { 0.17 };
    let sun = (
        w * if small { 0.7 } else { 0.76 },
        h * if tall { 0.2 } else { 0.27 },
    );
    let warm = Color::from(if night { "#e9ecff" } else { "#fff0a0" });
    let stars = (0..24).filter(|_| night).map(|index| {
        circle(0.7 + spread(index, 0.37))
            .fill("#ffffff")
            .opacity(0.3 + 0.6 * spread(index, 0.73))
            .at(
                w * (0.04 + 0.92 * spread(index, 0.618)),
                h * (0.05 + 0.5 * spread(index, 0.414)),
            )
    });
    let degrees = |temperature: f32| {
        let rounded = temperature.round() as i32;
        let sign = if rounded < 0 { "−" } else { "" };
        format!("{sign}{}°", rounded.abs())
    };
    let name = match kind {
        Kind::Clear => "Clear",
        Kind::Partly => "Partly cloudy",
        Kind::Cloudy => "Cloudy",
        Kind::Fog => "Fog",
        Kind::Rain => "Rain",
        Kind::Snow => "Snow",
        Kind::Storm => "Thunderstorm",
    };
    // Everything is bright on a day with snow.
    let ink = if kind == Kind::Snow && !night {
        "#2b3a55"
    } else {
        "#ffffff"
    };
    let big = if tall { 104. } else { 62. };
    let base = h - if tall { 28. } else { 20. };

    let mut air = Vec::new();
    if light {
        air.push(
            // It fades out before the edge, as the corners are round.
            circle((w - sun.0).min(sun.1).min(size * 2.6))
                .fill(radial(warm.alpha(0.5), warm.alpha(0.)))
                .at(sun.0, sun.1),
        );
        air.push(circle(size).fill(warm).at(sun.0, sun.1).name("sun"));
    }
    air.extend(falling(kind, w, h));
    if covered && kind != Kind::Fog {
        let wide = size * if tall { 1.75 } else { 1.45 };
        air.push(
            cloud(wide, grey)
                .at(sun.0 - size * 0.9, sun.1 + size * 0.75)
                .name("cloud")
                .sway(9., |to| to.by(size * 0.35, 0.)),
        );
        if tall && kind != Kind::Partly {
            air.push(
                cloud(wide * 0.62, grey)
                    .opacity(0.75)
                    .at(w * 0.24, sun.1 + size * 0.2)
                    .sway(12., |to| to.by(-size * 0.3, 0.)),
            );
        }
    }
    let mists = (0..4).filter(|_| kind == Kind::Fog).map(|index| {
        let line = index as f32;
        rect(w * (0.9 - 0.12 * line), 9.)
            .radius(4.5)
            .fill("#ffffff80")
            .at(w * (0.03 + 0.07 * line), h * (0.24 + 0.11 * line))
            .sway(8. + line, |to| to.by(w * 0.07, 0.))
    });

    Scene::new()
        .add(rect(w, h).radius(RADIUS).fill(gradient(top, bottom)))
        .extend(stars)
        // The corners are round and a clip isn't, so it stays away from them.
        .add(group(air).clip(0., RADIUS * 0.3, w, h - RADIUS * 1.3))
        .add(hill(w, h, h * 0.72, h * 0.64, h * 0.14).fill(far))
        .extend(mists)
        .add(hill(w, h, h * 0.76, h * 0.86, h * 0.12).fill(near))
        .add(
            words(degrees(now.temperature), big, 700.)
                .tracking(-big * 0.03)
                .fill(ink)
                .at(20., base),
        )
        .add(words(name.into(), 15., 600.).fill(ink).at(20., 33.))
        .add_if(!small, || {
            words(format!("High {}", degrees(now.high)), 15., 600.)
                .fill(ink)
                .anchor(Across::End, Along::Baseline)
                .at(w - 20., base - 20.)
        })
        .add_if(!small, || {
            words(format!("Low {}", degrees(now.low)), 15., 600.)
                .fill(ink)
                .anchor(Across::End, Along::Baseline)
                .at(w - 20., base)
        })
}

trilith_design::design!(draw);
