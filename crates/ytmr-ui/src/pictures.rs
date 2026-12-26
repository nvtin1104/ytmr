//! Loads cover art in the background and keeps a bounded amount of it.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use image::{RgbImage, imageops::FilterType};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};
use ytmr_core::model;

type Key = (String, u32);
type Pixels = SharedPixelBuffer<Rgb8Pixel>;

struct Entry {
    /// `None` while loading, and for good when it failed.
    image: Option<Image>,
    bytes: usize,
    used: u64,
}

struct Pictures {
    entries: HashMap<Key, Entry>,
    jobs: mpsc::Sender<Key>,
    budget: usize,
    clock: u64,
    changed: Rc<dyn Fn()>,
    announced: bool,
}

thread_local! {
    static PICTURES: RefCell<Option<Pictures>> = const { RefCell::new(None) };
}

/// `changed` runs on the UI thread some time after new pictures arrived.
pub fn start(budget: usize, workers: usize, changed: impl Fn() + 'static) {
    let (jobs, queue) = mpsc::channel::<Key>();
    let queue = Arc::new(Mutex::new(queue));
    for _ in 0..workers {
        let queue = queue.clone();
        std::thread::spawn(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(15)))
                .https_only(true)
                .build()
                .into();
            loop {
                let job = queue.lock().ok().and_then(|q| q.recv().ok());
                let Some(key) = job else { return };
                let pixels = load(&agent, &key.0, key.1);
                if slint::invoke_from_event_loop(move || arrived(key, pixels)).is_err() {
                    return;
                }
            }
        });
    }
    PICTURES.set(Some(Pictures {
        entries: HashMap::new(),
        jobs,
        budget,
        clock: 0,
        changed: Rc::new(changed),
        announced: false,
    }));
}

/// The picture if it is there, otherwise an empty one while it is fetched.
pub fn get(url: &str, size: u32) -> Image {
    PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures else {
            return Image::default();
        };
        p.clock += 1;
        let key = (url.to_owned(), size);
        if let Some(entry) = p.entries.get_mut(&key) {
            entry.used = p.clock;
            return entry.image.clone().unwrap_or_default();
        }
        let _ = p.jobs.send(key.clone());
        p.entries.insert(
            key,
            Entry {
                image: None,
                bytes: 0,
                used: p.clock,
            },
        );
        Image::default()
    })
}

fn arrived(key: Key, pixels: Option<Pixels>) {
    let announce = PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures else { return false };
        if let (Some(entry), Some(pixels)) = (p.entries.get_mut(&key), pixels) {
            entry.bytes = pixels.as_bytes().len();
            entry.image = Some(Image::from_rgb8(pixels));
        }
        p.trim();
        !std::mem::replace(&mut p.announced, true)
    });
    if announce {
        // Several usually arrive together; redraw once.
        slint::Timer::single_shot(Duration::from_millis(40), || {
            let changed = PICTURES.with_borrow_mut(|p| {
                let p = p.as_mut()?;
                p.announced = false;
                Some(p.changed.clone())
            });
            // It will ask for pictures itself.
            if let Some(changed) = changed {
                changed();
            }
        });
    }
}

impl Pictures {
    fn trim(&mut self) {
        let mut total: usize = self.entries.values().map(|e| e.bytes).sum();
        while total > self.budget {
            let oldest = self
                .entries
                .iter()
                .filter(|(_, e)| e.bytes > 0)
                .min_by_key(|(_, e)| e.used)
                .map(|(key, _)| key.clone());
            let Some(entry) = oldest.and_then(|key| self.entries.remove(&key)) else {
                break;
            };
            total -= entry.bytes;
        }
    }
}

fn load(agent: &ureq::Agent, url: &str, size: u32) -> Option<Pixels> {
    let mut response = agent.get(model::sized_picture(url, size)).call().ok()?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .ok()?;
    let picture = image::load_from_memory(&bytes).ok()?.into_rgb8();
    let picture = square(&picture, size);
    Some(Pixels::clone_from_slice(
        picture.as_raw(),
        picture.width(),
        picture.height(),
    ))
}

/// Center crop, scaled to `size` on each side.
fn square(picture: &RgbImage, size: u32) -> RgbImage {
    let (w, h) = picture.dimensions();
    // 4:3 video stills have black bars above and below a 16:9 picture.
    let content = if w * 3 == h * 4 { w * 9 / 16 } else { h };
    let side = w.min(content).max(1);
    let (x, y) = ((w - side.min(w)) / 2, (h - side.min(h)) / 2);
    let crop = image::imageops::crop_imm(picture, x, y, side, side);
    image::imageops::resize(&*crop, size, size, FilterType::Triangle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_to_a_square() {
        for (w, h) in [(480, 360), (100, 100), (1, 9), (320, 180)] {
            assert_eq!(square(&RgbImage::new(w, h), 96).dimensions(), (96, 96));
        }
    }
}
