//! Waves that move with the music. Listens and draws only while they are on
//! screen and something plays.

use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
    time::{Duration, Instant},
};

use slint::{Color, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use ytmr_core::theme::Wave;

use crate::audio::{BANDS, Listener, Spectrum};

type Bands = [f32; BANDS];

/// Kinds of waves, numbered as in `Look.wave-style`.
const FLOW: i32 = 0;
const BARS: i32 = 1;
const MIRROR: i32 = 2;
const LINE: i32 = 3;
const RING: i32 = 4;

/// Where bars of a ring start, as a part of its radius. `Wave` in `wave.slint`
/// fits covers inside.
const RING_START: f32 = 0.8;

struct State {
    look: Wave,
    colors: [Color; 2],
    /// The process to listen to.
    process: Option<u32>,
    playing: bool,
    shown: bool,

    spectrum: Spectrum,
    phase: f32,
    listener: Option<Listener>,
    timer: Timer,
    interval: Duration,
    last: Instant,
    ring: Ring,
    spares: Spares,
    /// Asks for all waves to be drawn again.
    redraw: Box<dyn Fn()>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with(f: impl FnOnce(&mut State)) {
    STATE.with_borrow_mut(|s| {
        if let Some(s) = s {
            f(s);
        }
    });
}

pub fn start(interval: Duration, redraw: impl Fn() + 'static) {
    STATE.set(Some(State {
        look: Wave::default(),
        colors: [Color::default(); 2],
        process: None,
        playing: false,
        shown: false,
        spectrum: Spectrum::default(),
        phase: 0.0,
        listener: None,
        timer: Timer::default(),
        interval,
        last: Instant::now(),
        ring: Ring::default(),
        spares: Spares::default(),
        redraw: Box::new(redraw),
    }));
}

pub fn set_look(look: &Wave, colors: [Color; 2]) {
    with(|s| {
        if s.look != *look || s.colors != colors {
            s.look = look.clone();
            s.colors = colors;
            (s.redraw)();
        }
    });
}

pub fn set_process(process: Option<u32>) {
    with(|s| {
        if s.process != process {
            s.process = process;
            s.listener = None;
            s.run();
        }
    });
}

/// `shown`: some wave can be seen right now.
pub fn update(playing: bool, shown: bool) {
    with(|s| {
        if (s.playing, s.shown) != (playing, shown) {
            (s.playing, s.shown) = (playing, shown);
            s.run();
        }
    });
}

/// One frame of the given kind in the size it is shown. All but the ring fill
/// their picture, which is made as high as the theme wants them.
pub fn draw(style: i32, width: i32, height: i32) -> Image {
    let (width, height) = (width.clamp(0, 5000) as u32, height.clamp(0, 3000) as u32);
    if width == 0 || height == 0 {
        return Image::default();
    }
    STATE.with_borrow_mut(|s| match s {
        Some(s) => s.draw(style, width, height),
        None => Image::default(),
    })
}

impl State {
    /// Starts or stops what the current situation needs.
    fn run(&mut self) {
        if !self.shown {
            self.spares.0.clear();
            self.listener = None;
            self.timer.stop();
            return;
        }
        if !self.playing {
            // The timer goes on until the waves have come to rest.
            self.listener = None;
        } else if self.listener.is_none() {
            self.listener = self.process.map(Listener::start);
        }
        if !self.timer.running() {
            self.last = Instant::now();
            self.timer
                .start(TimerMode::Repeated, self.interval, || with(State::step));
        }
    }

    fn step(&mut self) {
        let seconds = self.last.elapsed().as_secs_f32().min(0.2);
        self.last = Instant::now();
        let rested = self.spectrum.at_rest();
        let smooth = self.look.smooth as f32 / 100.0;
        self.spectrum
            .update(self.listener.as_ref(), seconds, smooth);
        if rested && self.spectrum.at_rest() {
            // Nothing moves, so there is nothing to draw.
            if !self.playing {
                self.timer.stop();
            }
            return;
        }
        let energy = self.spectrum.bands.iter().sum::<f32>() / BANDS as f32;
        // Comes back to the same picture after this many turns.
        self.phase = (self.phase + seconds * (0.15 + 0.9 * energy)) % 1000.0;
        (self.redraw)();
    }

    fn draw(&mut self, style: i32, width: u32, height: u32) -> Image {
        let gain = self.look.sensitivity as f32 / 100.0;
        let bands = self.spectrum.bands.map(|b| (b * gain).min(1.0));
        let opacity = self.look.opacity as f32 / 100.0;
        if style == RING {
            let kind = (style, width, width);
            let mut pixels = self.spares.take(kind);
            let tall = self.look.height as f32 / 100.0;
            self.ring
                .draw(&mut pixels, &bands, self.colors, opacity, tall);
            return self.spares.show(kind, pixels);
        }
        let kind = (style, width, height);
        let mut canvas = Canvas {
            pixels: self.spares.take(kind),
            colors: self.colors,
        };
        paint(&mut canvas, style, &bands, self.phase, opacity);
        self.spares.show(kind, canvas.pixels)
    }
}

/// All but the ring.
fn paint(canvas: &mut Canvas, style: i32, bands: &Bands, phase: f32, opacity: f32) {
    match style {
        BARS => bars(canvas, bands, opacity, false),
        MIRROR => bars(canvas, bands, opacity, true),
        LINE => line(canvas, bands, phase, opacity),
        FLOW => flow(canvas, bands, phase, opacity),
        _ => {}
    }
}

/// How loud some imagined music is.
pub fn example() -> Bands {
    std::array::from_fn(|i| {
        let x = i as f32;
        (0.75 - 0.010 * x + 0.22 * (x * 1.3).sin() + 0.12 * (x * 3.7).cos()).clamp(0.05, 1.0)
    })
}

/// A picture of waves for a theme that is not in use. `opacity` and `tall` are
/// in percent.
pub fn still(
    style: i32,
    (width, height): (i32, i32),
    colors: [Color; 2],
    opacity: f32,
    tall: f32,
) -> Image {
    let (width, height) = (width.clamp(0, 2000) as u32, height.clamp(0, 2000) as u32);
    if width == 0 || height == 0 {
        return Image::default();
    }
    let (bands, opacity) = (example(), opacity / 100.0);
    if style == RING {
        let mut pixels = Pixels::new(width, width);
        Ring::default().draw(&mut pixels, &bands, colors, opacity, tall / 100.0);
        return Image::from_rgba8_premultiplied(pixels);
    }
    let mut canvas = Canvas {
        pixels: Pixels::new(width, height),
        colors,
    };
    paint(&mut canvas, style, &bands, 1.7, opacity);
    Image::from_rgba8_premultiplied(canvas.pixels)
}

/// Style, width and height.
type Kind = (i32, u32, u32);
type Pixels = SharedPixelBuffer<Rgba8Pixel>;

/// The last pictures. The window shows the latest of a kind, so the one before
/// can be painted over, which saves getting and clearing memory for every frame.
#[derive(Default)]
struct Spares(Vec<(Kind, Pixels)>);

impl Spares {
    /// Empty, or an older picture of the same kind.
    fn take(&mut self, kind: Kind) -> Pixels {
        let mut same = (0..self.0.len()).filter(|i| self.0[*i].0 == kind);
        match (same.next(), same.next()) {
            (Some(oldest), Some(_)) => self.0.remove(oldest).1,
            _ => Pixels::new(kind.1, kind.2),
        }
    }

    fn show(&mut self, kind: Kind, pixels: Pixels) -> Image {
        // Two kinds are visible at most: one on the page and one in the bar.
        if self.0.len() >= 4 {
            self.0.remove(0);
        }
        self.0.push((kind, pixels.clone()));
        Image::from_rgba8_premultiplied(pixels)
    }
}

/// The value at `position` from 0 to 1, without corners in between.
fn between(bands: &[f32], position: f32) -> f32 {
    let at = position.clamp(0.0, 1.0) * (bands.len() - 1) as f32;
    let (left, share) = (at as usize, at.fract());
    let right = (left + 1).min(bands.len() - 1);
    let share = share * share * (3.0 - 2.0 * share);
    bands[left] + (bands[right] - bands[left]) * share
}

/// The same without any corners, a bit away from the single bands (a cubic
/// B-spline).
fn around(bands: &[f32], position: f32) -> f32 {
    let last = bands.len() - 1;
    let at = position.clamp(0.0, 1.0) * last as f32;
    let (left, t) = (at as usize, at.fract());
    let shares = [
        (1.0 - t).powi(3),
        3.0 * t.powi(3) - 6.0 * t * t + 4.0,
        -3.0 * t.powi(3) + 3.0 * t * t + 3.0 * t + 1.0,
        t.powi(3),
    ];
    let near = [
        left.saturating_sub(1),
        left,
        (left + 1).min(last),
        (left + 2).min(last),
    ];
    std::iter::zip(near, shares)
        .map(|(i, s)| bands[i] * s)
        .sum::<f32>()
        / 6.0
}

fn mix(from: Color, to: Color, share: f32) -> [f32; 3] {
    let part = |a: u8, b: u8| f32::from(a) + (f32::from(b) - f32::from(a)) * share;
    [
        part(from.red(), to.red()),
        part(from.green(), to.green()),
        part(from.blue(), to.blue()),
    ]
}

fn pixel(color: [f32; 3], alpha: f32) -> Rgba8Pixel {
    let part = |v: f32| (v * alpha + 0.5) as u8;
    Rgba8Pixel {
        r: part(color[0]),
        g: part(color[1]),
        b: part(color[2]),
        a: part(255.0),
    }
}

/// Everything here is made of upright strips, one pixel wide, whose ends are
/// smooth. Colors run from left to right.
struct Canvas {
    pixels: Pixels,
    colors: [Color; 2],
}

/// From top to bottom in pixels.
struct Strip {
    from: f32,
    to: f32,
    alpha: f32,
}

impl Canvas {
    fn size(&self) -> (f32, f32) {
        (self.pixels.width() as f32, self.pixels.height() as f32)
    }

    /// `strips` get the middle of a column in pixels and lie over each other.
    /// This runs many times a second for much of the window. Most pixels look
    /// like the one above them, so lines are copied, and only pixels where a
    /// strip begins or ends are worked out.
    fn fill<const N: usize>(&mut self, strips: impl Fn(f32) -> [Strip; N]) {
        let (width, height) = (self.pixels.width() as usize, self.pixels.height() as usize);
        let bottom = height as f32;
        let columns: Vec<([Strip; N], [f32; 3])> = (0..width)
            .map(|x| {
                let strips = strips(x as f32 + 0.5).map(|s| {
                    let from = s.from.clamp(0.0, bottom);
                    let to = s.to.clamp(from, bottom);
                    Strip { from, to, ..s }
                });
                let share = x as f32 / width.max(2) as f32;
                (strips, mix(self.colors[0], self.colors[1], share))
            })
            .collect();
        // Which columns change in which line.
        let mut changes = vec![Vec::new(); height];
        for (x, (strips, _)) in columns.iter().enumerate() {
            for edge in strips.iter().flat_map(|s| [s.from, s.to]) {
                let line = edge as usize;
                for changed in changes.iter_mut().skip(line).take(2) {
                    changed.push(x as u32);
                }
            }
        }
        let pixels = self.pixels.make_mut_slice();
        for (y, changed) in changes.iter().enumerate() {
            let start = y * width;
            if y == 0 {
                pixels[..width].fill(Rgba8Pixel::default());
            } else {
                pixels.copy_within(start - width..start, start);
            }
            let (top, bottom) = (y as f32, y as f32 + 1.0);
            for x in changed.iter().map(|x| *x as usize) {
                let (strips, color) = &columns[x];
                let covered = strips.iter().fold(0.0, |covered, s| {
                    let part = (s.to.min(bottom) - s.from.max(top)).max(0.0) * s.alpha;
                    covered + part * (1.0 - covered)
                });
                pixels[start + x] = pixel(*color, covered);
            }
        }
    }
}

/// Three hills that drift past each other: low, middle and high tones.
fn flow(canvas: &mut Canvas, bands: &Bands, phase: f32, opacity: f32) {
    let (width, height) = canvas.size();
    // Part of the bands, humps over the width, speed, strength.
    let layers = [
        (&bands[0..18], 1.3, 0.55, 0.22),
        (&bands[10..34], 1.9, -0.75, 0.27),
        (&bands[24..48], 2.7, 1.0, 0.33),
    ];
    let beat = bands[..8].iter().sum::<f32>() / 8.0;
    canvas.fill(|x| {
        let x = x / width;
        std::array::from_fn::<_, 3, _>(|i| {
            let (bands, humps, speed, alpha) = layers[i];
            let turn = TAU * (x * humps + phase * speed * 0.25) + i as f32 * 2.1;
            let hump = 0.5 + 0.5 * turn.sin();
            // The bands wander too, so that a hill is not stuck to its place.
            let place = 0.5 + 0.5 * (TAU * (x * 0.5 + phase * speed * 0.03) + i as f32).sin();
            let level = 0.3 * beat + 0.7 * around(bands, place);
            let low = 1.0 - 0.18 * i as f32;
            let top = height * (0.05 + 0.95 * level * (0.35 + 0.65 * hump)) * low;
            Strip {
                from: height - top,
                to: height,
                alpha: alpha * opacity,
            }
        })
    });
}

/// Bars with round ends, on the ground or around the middle. Fainter than the
/// thinner kinds, as there is text in front of them.
fn bars(canvas: &mut Canvas, bands: &Bands, opacity: f32, mirror: bool) {
    let (width, height) = canvas.size();
    let count = (width / 13.0).round().clamp(8.0, 96.0);
    let step = width / count;
    let half = step * 0.31;
    canvas.fill(|x| {
        let bar = (x / step).floor().min(count - 1.0);
        let aside = (x - (bar + 0.5) * step).abs();
        let place = bar / (count - 1.0);
        let level = if mirror {
            // Low tones in the middle, high ones on both sides.
            between(bands, (place * 2.0 - 1.0).abs())
        } else {
            between(bands, place)
        };
        let long = (level * height).max(half * 2.0);
        let round = half - (half * half - aside * aside).max(0.0).sqrt();
        let (from, to) = if mirror {
            let middle = height / 2.0;
            (middle - long / 2.0 + round, middle + long / 2.0 - round)
        } else {
            (height - long + round, height)
        };
        [Strip {
            from,
            to,
            alpha: (half - aside + 0.5).clamp(0.0, 1.0) * opacity * 0.65,
        }]
    });
}

/// A string that swings, with a fainter one behind it.
fn line(canvas: &mut Canvas, bands: &Bands, phase: f32, opacity: f32) {
    let (width, height) = canvas.size();
    let part = |range: std::ops::Range<usize>| {
        let n = range.len() as f32;
        bands[range].iter().sum::<f32>() / n
    };
    let (low, middle, high) = (part(0..14), part(14..32), part(32..48));
    let curve = |x: f32, i: usize| {
        let (x, i) = (x / width, i as f32);
        let ends = (PI * x).sin();
        let swing = 0.55 * low * (TAU * (x * 1.6 + phase * 0.8) + i).sin()
            + 0.40 * middle * (TAU * (x * 4.3 - phase * 1.3) + i * 2.0).sin()
            + 0.30 * high * (TAU * (x * 11.0 + phase * 2.1) + i * 3.0).sin();
        height * (0.5 + 0.46 * ends * swing.clamp(-1.0, 1.0))
    };
    let thick = (height / 54.0).clamp(1.6, 4.0);
    canvas.fill(|x| {
        std::array::from_fn::<_, 2, _>(|i| {
            let y = curve(x, i);
            let slope = curve(x + 0.5, i) - curve(x - 0.5, i);
            let half = thick / 2.0 * (1.0 + slope * slope).sqrt();
            Strip {
                from: y - half,
                to: y + half,
                alpha: opacity * if i == 0 { 1.0 } else { 0.4 },
            }
        })
    });
}

/// A line that waves gently, for the played part of a progress bar.
pub fn squiggle(width: i32, height: i32, thick: f32, color: Color) -> Image {
    let (width, height) = (width.clamp(0, 5000) as u32, height.clamp(0, 200) as u32);
    if width == 0 || height == 0 {
        return Image::default();
    }
    let mut canvas = Canvas {
        pixels: Pixels::new(width, height),
        colors: [color; 2],
    };
    let (_, high) = canvas.size();
    let (swing, turn) = (high * 0.16, TAU / (high * 1.1));
    canvas.fill(|x| {
        let slope = swing * turn * (x * turn).cos();
        let half = thick / 2.0 * (1.0 + slope * slope).sqrt();
        let y = high / 2.0 + swing * (x * turn).sin();
        [Strip {
            from: y - half,
            to: y + half,
            alpha: 1.0,
        }]
    });
    Image::from_rgba8_premultiplied(canvas.pixels)
}

/// Bars that stand around a circle. Where each pixel lies is worked out once
/// for a size, which is most of the work.
#[derive(Default)]
struct Ring {
    size: u32,
    places: Vec<Place>,
}

struct Place {
    index: u32,
    bar: u16,
    /// Distance from the center in pixels.
    radius: f32,
    /// How much of it the width of the bar covers.
    alpha: f32,
}

impl Ring {
    const BARS: usize = 96;

    fn measure(&mut self, size: u32) {
        self.size = size;
        self.places.clear();
        let half = size as f32 / 2.0;
        let start = half * RING_START;
        let wide = TAU * start / Self::BARS as f32 * 0.29;
        for index in 0..size * size {
            let x = (index % size) as f32 + 0.5 - half;
            let y = (index / size) as f32 + 0.5 - half;
            let radius = x.hypot(y);
            if radius < start - 1.0 || radius > half + 1.0 {
                continue;
            }
            // From the top, clockwise.
            let turn = (x.atan2(-y) / TAU).rem_euclid(1.0) * Self::BARS as f32;
            let bar = (turn as usize).min(Self::BARS - 1);
            let aside = radius * ((turn - bar as f32 - 0.5) / Self::BARS as f32 * TAU).sin();
            let alpha = (wide - aside.abs() + 0.5).clamp(0.0, 1.0);
            if alpha > 0.0 {
                self.places.push(Place {
                    index,
                    bar: bar as u16,
                    radius,
                    alpha,
                });
            }
        }
    }

    /// `pixels` are empty or an older ring of the same size.
    fn draw(
        &mut self,
        pixels: &mut Pixels,
        bands: &Bands,
        colors: [Color; 2],
        opacity: f32,
        tall: f32,
    ) {
        let size = pixels.width();
        if self.size != size {
            self.measure(size);
        }
        let half = size as f32 / 2.0;
        let start = half * RING_START;
        let bars: [_; Self::BARS] = std::array::from_fn(|bar| {
            // Low tones at the bottom, the same on both sides.
            let place = (bar as f32 + 0.5) / Self::BARS as f32;
            let up = (1.0 - (place * 2.0 - 1.0).abs()).clamp(0.0, 1.0);
            let level = between(bands, 1.0 - up);
            // The height setting is made for waves with more room.
            let long = (0.06 + 0.94 * level) * (tall * 1.4).min(1.0);
            (start + long * (half - start), mix(colors[0], colors[1], up))
        });
        let out = pixels.make_mut_slice();
        for place in &self.places {
            let (end, color) = bars[place.bar as usize];
            let ends = (end - place.radius + 0.5).clamp(0.0, 1.0)
                * (place.radius - start + 0.5).clamp(0.0, 1.0);
            out[place.index as usize] = pixel(color, place.alpha * ends * opacity);
        }
    }
}

/// Pretends that this is being played.
#[cfg(test)]
pub fn set_sound(bands: Bands, phase: f32) {
    with(|s| (s.spectrum.bands, s.phase) = (bands, phase));
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [Color; 2] = [Color::from_rgb_u8(255, 255, 255); 2];

    fn painted(style: i32, size: (i32, i32), level: f32) -> Vec<u8> {
        start(Duration::from_millis(33), || {});
        let look = Wave {
            opacity: 100,
            height: 100,
            ..Default::default()
        };
        set_look(&look, WHITE);
        set_sound([level; BANDS], 0.0);
        let image = draw(style, size.0, size.1);
        let pixels = image.to_rgba8_premultiplied();
        pixels.map_or(Vec::new(), |p| p.as_slice().iter().map(|p| p.a).collect())
    }

    #[test]
    fn every_style_fits_every_size() {
        for style in FLOW..=RING {
            for size in [(0, 0), (1, 1), (2, 1), (1, 2), (0, 9), (333, 97), (-4, 5)] {
                for level in [0.0, 0.5, 1.0] {
                    painted(style, size, level);
                }
                still(style, size, WHITE, 100.0, 100.0);
            }
        }
        for size in [0, 1, 2, 77] {
            squiggle(size, 20, 3.0, WHITE[0]);
            squiggle(77, size, 3.0, WHITE[0]);
        }
    }

    #[test]
    fn louder_music_paints_more_except_for_the_line() {
        for style in [FLOW, BARS, MIRROR, RING] {
            let sum = |level| -> u64 {
                let pixels = painted(style, (200, 200), level);
                pixels.iter().map(|a| u64::from(*a)).sum()
            };
            assert!(sum(0.0) > 0, "{style} vanishes at rest");
            assert!(sum(1.0) > sum(0.4) && sum(0.4) > sum(0.0), "{style}");
        }
    }

    #[test]
    fn older_pictures_leave_no_trace() {
        for style in FLOW..=RING {
            let fresh = painted(style, (120, 120), 0.3);
            for level in [1.0, 0.6, 0.0, 0.3] {
                set_sound([level; BANDS], 0.0);
                draw(style, 120, 120);
            }
            let image = draw(style, 120, 120);
            let pixels = image.to_rgba8_premultiplied().unwrap();
            assert!(pixels.as_slice().iter().map(|p| p.a).eq(fresh), "{style}");
        }
    }

    #[test]
    fn mirrored_bars_are_even() {
        let pixels = painted(MIRROR, (130, 64), 0.7);
        for x in 0..130 {
            for y in 0..32 {
                let (up, down) = (pixels[y * 130 + x], pixels[(63 - y) * 130 + x]);
                assert!(up.abs_diff(down) <= 1, "{x} {y}");
            }
        }
    }
}
