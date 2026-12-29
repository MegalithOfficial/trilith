use crate::web;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::Notify;

/// Widgets only get the number of a picture, never its bytes.
#[derive(Default)]
pub struct Pictures(Mutex<Vec<Picture>>);

struct Picture {
    url: String,
    id: u64,
    /// Empty while it loads, and when it couldn't be loaded.
    bytes: Arc<Vec<u8>>,
    colors: Vec<u32>,
}

impl Pictures {
    const MOST: usize = 32;

    fn lock(&self) -> MutexGuard<'_, Vec<Picture>> {
        self.0.lock().expect("nothing panics while holding this")
    }

    pub fn get(&self, id: u64) -> Option<Arc<Vec<u8>>> {
        let pictures = self.lock();
        let picture = pictures.iter().find(|picture| picture.id == id)?;
        Some(picture.bytes.clone())
    }

    pub fn colors(&self, id: u64) -> Vec<u32> {
        let pictures = self.lock();
        let picture = pictures.iter().find(|picture| picture.id == id);
        picture.map_or(Vec::new(), |picture| picture.colors.clone())
    }

    /// None while it loads. It can take many seconds, and the song shouldn't
    /// wait for it, so `loaded` is told when it is there.
    pub(crate) fn cover(self: &Arc<Self>, url: &str, loaded: &Arc<Notify>) -> Option<u64> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        if url.is_empty() {
            return None;
        }
        let mut pictures = self.lock();
        if let Some(known) = pictures.iter().find(|picture| picture.url == url) {
            return (!known.bytes.is_empty()).then_some(known.id);
        }
        let mut hasher = DefaultHasher::new();
        url.hash(&mut hasher);
        if pictures.len() >= Self::MOST {
            pictures.remove(0);
        }
        pictures.push(Picture {
            url: url.to_owned(),
            id: hasher.finish(),
            bytes: Arc::default(),
            colors: Vec::new(),
        });
        drop(pictures);
        let (this, url, loaded) = (self.clone(), url.to_owned(), loaded.clone());
        std::thread::spawn(move || {
            let Ok(bytes) = web::picture(&url) else {
                return;
            };
            let colors = main_colors(&bytes);
            if let Some(place) = this.lock().iter_mut().find(|picture| picture.url == url) {
                (place.bytes, place.colors) = (Arc::new(bytes), colors);
            }
            loaded.notify_one();
        });
        None
    }
}

fn main_colors(bytes: &[u8]) -> Vec<u32> {
    const MOST: usize = 5;
    const APART: f32 = 60.;

    let Ok(picture) = image::load_from_memory(bytes) else {
        return Vec::new();
    };
    // Similar colours together: how many, and their sum.
    let mut groups: HashMap<[u8; 3], (f32, [f32; 3])> = HashMap::new();
    for pixel in picture.thumbnail(64, 64).to_rgb8().pixels() {
        let (count, sum) = groups.entry(pixel.0.map(|part| part >> 5)).or_default();
        *count += 1.;
        for (sum, part) in sum.iter_mut().zip(pixel.0) {
            *sum += f32::from(part);
        }
    }
    let mut colors: Vec<(f32, [f32; 3])> = groups
        .into_values()
        .map(|(count, sum)| {
            let color = sum.map(|part| part / count);
            let most = color.into_iter().fold(0., f32::max);
            let least = color.into_iter().fold(255., f32::min);
            (count * (20. + most - least), color)
        })
        .collect();
    colors.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1[0].total_cmp(&b.1[0])));
    let mut chosen: Vec<[f32; 3]> = Vec::new();
    for (_, color) in colors {
        let apart = |other: &[f32; 3]| {
            let parts = color.iter().zip(other).map(|(a, b)| (a - b).powi(2));
            parts.sum::<f32>().sqrt() > APART
        };
        if chosen.len() < MOST && chosen.iter().all(apart) {
            chosen.push(color);
        }
    }
    let number = |color: [f32; 3]| {
        color
            .into_iter()
            .fold(0, |number, part| number << 8 | part.round() as u32)
    };
    chosen.into_iter().map(number).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn covers_load_in_the_background() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("cover.png");
        let cover = image::RgbImage::from_fn(90, 90, |x, _| {
            image::Rgb(if x < 60 { [30, 30, 30] } else { [220, 40, 60] })
        });
        cover.save(&file).unwrap();
        let url = format!("file://{}", file.display());
        let (pictures, loaded) = (Arc::new(Pictures::default()), Arc::new(Notify::new()));
        assert_eq!(pictures.cover(&url, &loaded), None);
        loaded.notified().await;
        let id = pictures.cover(&url, &loaded).unwrap();
        assert_eq!(*pictures.get(id).unwrap(), std::fs::read(file).unwrap());
        assert_eq!(pictures.colors(id)[..2], [0xdc283c, 0x1e1e1e]);
    }
}
