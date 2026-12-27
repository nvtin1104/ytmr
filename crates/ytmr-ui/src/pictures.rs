//! Loads cover art and backgrounds away from the UI, and keeps a bounded amount.

use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use image::{RgbImage, imageops::FilterType};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};
use ytmr_core::{model, paths};

/// A picture in the exact size it is shown.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    /// Address of a cover, or name of one of the user's own pictures.
    source: String,
    width: u32,
    height: u32,
    kind: Kind,
}

/// Backgrounds come with their blur, from 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Cover,
    /// As large as the window, or as the preview of a theme.
    Background(u32),
    /// On the card of a theme. There can be many, but they are small.
    Small(u32),
}

impl Key {
    fn is_large(&self) -> bool {
        matches!(self.kind, Kind::Background(_))
    }
}

type Pixels = SharedPixelBuffer<Rgb8Pixel>;

struct Entry {
    /// `None` while loading, and for good when it failed too often.
    image: Option<Image>,
    failures: u32,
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
    paused: bool,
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
                let pixels = load(&agent, &key);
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
        paused: false,
    }));
}

/// While paused nothing is fetched, and what is there stands in for sizes that are
/// not. For windows whose size changes with every movement of the mouse.
pub fn pause(paused: bool) {
    let changed = PICTURES.with_borrow_mut(|p| {
        let p = p.as_mut()?;
        (std::mem::replace(&mut p.paused, paused) && !paused).then(|| p.changed.clone())
    });
    // It will ask for pictures itself.
    if let Some(changed) = changed {
        changed();
    }
}

/// The picture if it is there. While it is fetched, the same one in another size,
/// or an empty one.
pub fn get(url: &str, size: u32) -> Image {
    PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures else {
            return Image::default();
        };
        p.find(cover_key(url, size)).unwrap_or_default()
    })
}

/// The picture only if it is there in this very size, otherwise an empty one while
/// it is fetched.
pub fn get_exact(url: &str, size: u32) -> Image {
    let key = cover_key(url, size);
    PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures else {
            return Image::default();
        };
        p.find(key.clone());
        let entry = p.entries.get(&key);
        entry.and_then(|e| e.image.clone()).unwrap_or_default()
    })
}

fn cover_key(url: &str, size: u32) -> Key {
    Key {
        source: url.to_owned(),
        width: size,
        height: size,
        kind: Kind::Cover,
    }
}

/// A cover or one of the user's pictures as a background. Until it is there, the
/// one before stays.
pub fn background(source: &str, width: u32, height: u32, blur: u32) -> Image {
    PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures.as_mut().filter(|_| !source.is_empty()) else {
            return Image::default();
        };
        let key = Key {
            source: source.to_owned(),
            width: width.max(1),
            height: height.max(1),
            kind: Kind::Background(blur),
        };
        p.find(key).unwrap_or_else(|| {
            let before = p.entries.iter().find(|(k, e)| k.is_large() && e.bytes > 0);
            before
                .and_then(|(_, e)| e.image.clone())
                .unwrap_or_default()
        })
    })
}

/// The same for the card of a theme.
pub fn small_background(source: &str, width: u32, height: u32, blur: u32) -> Image {
    PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures.as_mut().filter(|_| !source.is_empty()) else {
            return Image::default();
        };
        p.find(Key {
            source: source.to_owned(),
            width,
            height,
            kind: Kind::Small(blur),
        })
        .unwrap_or_default()
    })
}

/// Fetches a picture again that failed, unless it did so too often. The network
/// may be back by then.
fn retry(key: Key) {
    const TIMES: u32 = 5;
    let failures = PICTURES.with_borrow_mut(|p| {
        let entry = p.as_mut()?.entries.get_mut(&key)?;
        entry.failures += 1;
        Some(entry.failures)
    });
    let Some(failures) = failures.filter(|f| *f <= TIMES) else {
        return;
    };
    slint::Timer::single_shot(Duration::from_secs(1 << failures), move || {
        PICTURES.with_borrow(|p| {
            if let Some(p) = p {
                let _ = p.jobs.send(key);
            }
        });
    });
}

fn arrived(key: Key, pixels: Option<Pixels>) {
    if pixels.is_none() {
        // The user's own pictures do not come back.
        if key.source.starts_with("https://") {
            retry(key);
        }
        return;
    }
    let announce = PICTURES.with_borrow_mut(|pictures| {
        let Some(p) = pictures else { return false };
        if key.is_large() && pixels.is_some() {
            p.drop_backgrounds(&key);
        }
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
    /// Backgrounds are large. Two can be on screen, behind the window and in the
    /// preview of a theme, so makes room for `new` next to the latest other one.
    fn drop_backgrounds(&mut self, new: &Key) {
        let is_other = |k: &Key, e: &Entry| k.is_large() && k != new && e.bytes > 0;
        let others = self.entries.iter().filter(|(k, e)| is_other(k, e));
        let latest = others.map(|(_, e)| e.used).max();
        self.entries
            .retain(|k, e| !is_other(k, e) || Some(e.used) == latest);
    }

    /// Has it fetched when it was not asked for before.
    fn find(&mut self, key: Key) -> Option<Image> {
        self.clock += 1;
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.used = self.clock;
            if entry.image.is_some() {
                return entry.image.clone();
            }
        } else if !self.paused {
            let _ = self.jobs.send(key.clone());
            let entry = Entry {
                image: None,
                failures: 0,
                bytes: 0,
                used: self.clock,
            };
            self.entries.insert(key.clone(), entry);
        }
        self.similar(&key)
    }

    /// The same picture in the nearest size there is. A sharp background is the
    /// cover itself, and windows cut it to their shape.
    fn similar(&self, key: &Key) -> Option<Image> {
        let sharp = matches!(key.kind, Kind::Background(0) | Kind::Small(0));
        let fits = |k: &Key| {
            k.source == key.source && (k.kind == key.kind || sharp && k.kind == Kind::Cover)
        };
        let known = self.entries.iter().filter(|(k, e)| fits(k) && e.bytes > 0);
        let nearest = known.min_by_key(|(k, _)| k.width.abs_diff(key.width));
        nearest.and_then(|(_, e)| e.image.clone())
    }

    /// Leaves out backgrounds: on a huge screen one alone could be too much, and
    /// would be made again and again.
    fn trim(&mut self) {
        let covers = self.entries.iter().filter(|(k, _)| !k.is_large());
        let mut total: usize = covers.map(|(_, e)| e.bytes).sum();
        while total > self.budget {
            let oldest = self
                .entries
                .iter()
                .filter(|(k, e)| !k.is_large() && e.bytes > 0)
                .min_by_key(|(_, e)| e.used)
                .map(|(key, _)| key.clone());
            let Some(entry) = oldest.and_then(|key| self.entries.remove(&key)) else {
                break;
            };
            total -= entry.bytes;
        }
    }
}

fn load(agent: &ureq::Agent, key: &Key) -> Option<Pixels> {
    // Large enough for a background, which is mostly blurred.
    const COVER: u32 = 544;
    let bytes = if key.source.starts_with("https://") {
        let size = if key.kind == Kind::Cover {
            key.width
        } else {
            COVER
        };
        let mut response = agent
            .get(model::sized_picture(&key.source, size))
            .call()
            .ok()?;
        response
            .body_mut()
            .with_config()
            .limit(8 * 1024 * 1024)
            .read_to_vec()
            .ok()?
    } else {
        // Never leaves the folder, whatever the name says.
        fs::read(folder()?.join(Path::new(&key.source).file_name()?)).ok()?
    };
    let picture = image::load_from_memory(&bytes).ok()?.into_rgb8();
    let picture = match key.kind {
        Kind::Cover => square(&picture, key.width),
        Kind::Background(blur) | Kind::Small(blur) => {
            backdrop(&picture, key.width, key.height, blur)
        }
    };
    Some(Pixels::clone_from_slice(
        picture.as_raw(),
        picture.width(),
        picture.height(),
    ))
}

/// What was asked for and is not there: width, height, kind.
#[cfg(test)]
pub fn wanted() -> Vec<(u32, u32, Kind)> {
    PICTURES.with_borrow(|p| {
        let entries = p.iter().flat_map(|p| &p.entries);
        let missing = entries.filter(|(k, e)| e.image.is_none() && !k.source.is_empty());
        missing.map(|(k, _)| (k.width, k.height, k.kind)).collect()
    })
}

/// Puts a picture where it would be fetched to.
#[cfg(test)]
pub fn pretend(url: &str, (width, height, kind): (u32, u32, Kind), picture: &RgbImage) {
    let picture = match kind {
        Kind::Cover => square(picture, width),
        Kind::Background(blur) | Kind::Small(blur) => backdrop(picture, width, height, blur),
    };
    let pixels = Pixels::clone_from_slice(picture.as_raw(), width, height);
    let key = Key {
        source: url.to_owned(),
        width,
        height,
        kind,
    };
    PICTURES.with_borrow_mut(|p| {
        let entry = Entry {
            image: Some(Image::from_rgb8(pixels.clone())),
            failures: 0,
            bytes: pixels.as_bytes().len(),
            used: 0,
        };
        p.as_mut().unwrap().entries.insert(key, entry);
    });
}

/// Where the user's own pictures are kept.
fn folder() -> Option<PathBuf> {
    Some(paths::local_dir()?.join("backgrounds"))
}

/// Takes over a picture of the user, so that it stays when the original goes.
/// Returns the name to use as a source. Slow; not for the UI thread.
pub fn import(path: &Path) -> Option<String> {
    let picture = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let picture = if picture.width() > 1920 || picture.height() > 1200 {
        picture.resize(1920, 1200, FilterType::Triangle)
    } else {
        picture
    };
    let mut bytes = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 90);
    picture.into_rgb8().write_with_encoder(encoder).ok()?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    let name = format!("{:016x}.jpg", hasher.finish());
    let folder = folder()?;
    fs::create_dir_all(&folder).ok()?;
    fs::write(folder.join(&name), bytes).ok()?;
    Some(name)
}

/// The largest part in the middle with these proportions.
fn middle(picture: &RgbImage, width: u32, height: u32) -> RgbImage {
    let (w, h) = picture.dimensions();
    // 4:3 video stills have black bars above and below a 16:9 picture.
    let content = if w * 3 == h * 4 && w <= 640 {
        w * 9 / 16
    } else {
        h
    };
    let ratio = f64::from(width) / f64::from(height);
    let wide = f64::from(w).min(f64::from(content) * ratio);
    let (cw, ch) = (
        (wide.round() as u32).clamp(1, w.max(1)),
        ((wide / ratio).round() as u32).clamp(1, h.max(1)),
    );
    let (x, y) = ((w - cw.min(w)) / 2, (h - ch.min(h)) / 2);
    image::imageops::crop_imm(picture, x, y, cw, ch).to_image()
}

/// Center crop, scaled to `size` on each side.
fn square(picture: &RgbImage, size: u32) -> RgbImage {
    let crop = middle(picture, 1, 1);
    image::imageops::resize(&crop, size, size, FilterType::Triangle)
}

fn backdrop(picture: &RgbImage, width: u32, height: u32, blur: u32) -> RgbImage {
    let crop = middle(picture, width, height);
    if blur == 0 {
        return image::imageops::resize(&crop, width, height, FilterType::Triangle);
    }
    // Blurring a small copy looks the same and takes a fraction of the time.
    let less = 1.0 + blur as f32 / 4.0;
    let small = |v: u32| ((v as f32 / less) as u32).max(4);
    let crop = image::imageops::resize(&crop, small(width), small(height), FilterType::Triangle);
    let crop = image::imageops::blur(&crop, 2.0);
    image::imageops::resize(&crop, width, height, FilterType::CatmullRom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_to_a_square() {
        for (w, h) in [(480, 360), (100, 100), (1, 9), (320, 180)] {
            let picture = RgbImage::new(w, h);
            assert_eq!(square(&picture, 96).dimensions(), (96, 96));
            for blur in [0, 1, 100] {
                let back = backdrop(&picture, 200, 90, blur);
                assert_eq!(back.dimensions(), (200, 90));
            }
        }
    }

    #[test]
    fn makes_do_with_what_is_there_while_paused() {
        start(1000, 0, || {});
        let key = |size| Key {
            source: "a".into(),
            width: size,
            height: size,
            kind: Kind::Cover,
        };
        for size in [4, 9] {
            get("a", size);
            arrived(key(size), Some(Pixels::new(size, size)));
        }
        pause(true);
        assert_eq!(get("a", 5).size().width, 4);
        assert_eq!(get("a", 8).size().width, 9);
        assert_eq!(get("b", 8).size().width, 0);
        assert!(wanted().is_empty());
        pause(false);
        assert_eq!(get("a", 5).size().width, 4);
        assert_eq!(wanted().len(), 1);
    }

    #[test]
    fn shows_another_size_until_the_right_one_is_there() {
        start(1000, 0, || {});
        let url = "https://example.com/a";
        get(url, 4);
        arrived(cover_key(url, 4), Some(Pixels::new(4, 4)));
        assert_eq!(get(url, 9).size().width, 4);
        assert_eq!(get_exact(url, 9).size().width, 0);
        assert_eq!(small_background(url, 20, 10, 0).size().width, 4);
        assert_eq!(background(url, 20, 10, 0).size().width, 4);
        assert_eq!(small_background(url, 20, 10, 50).size().width, 0);
        // Failing changes nothing, and it can still arrive later.
        arrived(cover_key(url, 9), None);
        assert_eq!(get(url, 9).size().width, 4);
        arrived(cover_key(url, 9), Some(Pixels::new(9, 9)));
        assert_eq!(get(url, 9).size().width, 9);
        assert_eq!(get_exact(url, 9).size().width, 9);
    }

    #[test]
    fn keeps_the_backgrounds_of_the_window_and_the_preview() {
        // No room at all, which must not matter for backgrounds.
        start(0, 0, || {});
        let show = |size: u32| {
            background("a", size, size, 50);
            let key = Key {
                source: "a".into(),
                width: size,
                height: size,
                kind: Kind::Background(50),
            };
            arrived(key, Some(Pixels::new(size, size)));
            background("a", size, size, 50);
        };
        let sizes = || {
            PICTURES.with_borrow(|p| {
                let entries = &p.as_ref().unwrap().entries;
                let mut sizes: Vec<u32> = entries.keys().map(|k| k.width).collect();
                sizes.sort();
                sizes
            })
        };
        show(10);
        show(20);
        assert_eq!(sizes(), [10, 20]);
        // The window got another size.
        show(30);
        assert_eq!(sizes(), [20, 30]);
        // Those on cards have to fit among the covers instead.
        small_background("a", 5, 5, 50);
        assert_eq!(sizes(), [5, 20, 30]);
        show(40);
        assert_eq!(sizes(), [5, 30, 40]);
    }
}
