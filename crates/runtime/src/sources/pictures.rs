use crate::web;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::Notify;

/// Widgets only get the number of a picture, never its bytes.
#[derive(Default)]
pub struct Pictures(Mutex<Vec<Picture>>);

struct Picture {
    url: String,
    id: u64,
    /// Empty while it loads, and when it couldn't be loaded.
    bytes: Arc<Vec<u8>>,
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
        });
        drop(pictures);
        let (this, url, loaded) = (self.clone(), url.to_owned(), loaded.clone());
        std::thread::spawn(move || {
            let Ok(bytes) = web::picture(&url) else {
                return;
            };
            if let Some(place) = this.lock().iter_mut().find(|picture| picture.url == url) {
                place.bytes = Arc::new(bytes);
            }
            loaded.notify_one();
        });
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn covers_load_in_the_background() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("cover.png");
        std::fs::write(&file, b"cover").unwrap();
        let url = format!("file://{}", file.display());
        let (pictures, loaded) = (Arc::new(Pictures::default()), Arc::new(Notify::new()));
        assert_eq!(pictures.cover(&url, &loaded), None);
        loaded.notified().await;
        let id = pictures.cover(&url, &loaded).unwrap();
        assert_eq!(*pictures.get(id).unwrap(), b"cover");
    }
}
