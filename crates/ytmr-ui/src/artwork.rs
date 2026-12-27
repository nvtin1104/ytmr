//! Moving parts of the player looks. The CPU renderer cannot rotate pictures,
//! so they are drawn here, at the exact size they are shown.

use std::{
    cell::Cell,
    f32::consts::TAU,
    time::{Duration, Instant},
};

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Calls `color` with the position of every pixel relative to the center,
/// where 1.0 is the edge, and expects premultiplied red, green, blue, alpha.
fn paint(size: u32, color: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let mut pixels = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    let half = size as f32 / 2.0;
    for (i, pixel) in pixels.make_mut_slice().iter_mut().enumerate() {
        let x = ((i as u32 % size) as f32 + 0.5 - half) / half;
        let y = ((i as u32 / size) as f32 + 0.5 - half) / half;
        let [r, g, b, a] = color(x, y).map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        *pixel = Rgba8Pixel { r, g, b, a };
    }
    Image::from_rgba8_premultiplied(pixels)
}

/// Coverage of a shape whose border is `distance` pixels away (inside is
/// positive), for smooth edges.
fn cover(distance: f32) -> f32 {
    (distance + 0.5).clamp(0.0, 1.0)
}

/// The still part of a record: grooves and the light on them.
pub fn record(size: u32) -> Image {
    let half = size as f32 / 2.0;
    paint(size, |x, y| {
        let r = x.hypot(y);
        let alpha = cover((1.0 - r) * half);
        let groove = (r * half * 1.7).sin() * 0.012;
        // Wider gaps between songs.
        let gap = [0.62, 0.74, 0.87]
            .iter()
            .any(|g| (r - g).abs() * half < 1.0);
        let light = (y.atan2(x) + 0.9).cos().abs().powi(14) * 0.16;
        let rim = if r > 0.975 { 0.05 } else { 0.0 };
        let v = 0.065 + groove + light + rim - if gap { 0.035 } else { 0.0 };
        [v * alpha, v * alpha, v * alpha * 1.04, alpha]
    })
}

/// Where a playing record has got to since the last call, in degrees. Goes by the
/// clock, so that late frames do not slow it down.
pub fn turn(angle: f32) -> f32 {
    // 33 1/3 turns a minute.
    const SPEED: f32 = 200.0;
    thread_local! {
        static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
    }
    let now = Instant::now();
    let passed = LAST.replace(Some(now)).map(|last| now - last);
    // It stood still in between; carry on from there without a jump.
    let passed = passed.filter(|p| *p < Duration::from_millis(250));
    (angle + passed.unwrap_or_default().as_secs_f32() * SPEED) % 360.0
}

/// The round label in the middle of a record, turned by `angle` degrees. Runs for
/// every frame while a record turns, so it does without `paint`.
pub fn label(cover_art: &Image, size: u32, angle: f32) -> Image {
    let Some(art) = cover_art
        .to_rgb8()
        .filter(|a| a.width() > 1 && a.height() > 1)
    else {
        return Image::default();
    };
    let (width, height, art) = (art.width() as usize, art.height() as usize, art.as_slice());
    let mut pixels = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    if size == 0 {
        return Image::from_rgba8_premultiplied(pixels);
    }
    let half = size as f32 / 2.0;
    let hole = half * 0.06;
    let (sin, cos) = (-angle.to_radians()).sin_cos();
    let (across, down) = (width as f32 / size as f32, height as f32 / size as f32);
    // Closer to the middle than the first and farther than the second, squared, a
    // pixel is covered as a whole.
    let whole = ((half - 0.5).max(0.0).powi(2), (hole + 0.5).powi(2));
    // The last positions in the cover, with 8 bits after the point.
    let last = ((width as i32 - 1) * 256 - 1, (height as i32 - 1) * 256 - 1);
    // Steps along a line, with 16 bits after the point.
    let fixed = |v: f32| (v * 65536.0) as i32;
    let step = (fixed(cos * across), fixed(sin * down));
    let lines = pixels.make_mut_slice().chunks_exact_mut(size as usize);
    for (line, out) in lines.enumerate() {
        let y = line as f32 + 0.5 - half;
        // What is left and right of the circle stays empty.
        let reach = ((half + 0.5).powi(2) - y * y).max(0.0).sqrt();
        let from = (half - reach).max(0.0) as usize;
        let to = ((half + reach).ceil() as usize).min(out.len());
        let x = from as f32 + 0.5 - half;
        let mut u = fixed((x * cos - y * sin + half) * across - 0.5);
        let mut v = fixed((x * sin + y * cos + half) * down - 0.5);
        for (column, pixel) in out.iter_mut().enumerate().take(to).skip(from) {
            let x = column as f32 + 0.5 - half;
            let column = (u >> 8).clamp(0, last.0) as usize;
            let row = (v >> 8).clamp(0, last.1) as usize;
            (u, v) = (u + step.0, v + step.1);
            let (fx, fy) = (column as u32 % 256, row as u32 % 256);
            let at = row / 256 * width + column / 256;
            // How much of each of the four pixels around, 65536 in all.
            let shares = [
                (256 - fx) * (256 - fy),
                fx * (256 - fy),
                (256 - fx) * fy,
                fx * fy,
            ];
            let (above, below) = (&art[at..at + 2], &art[at + width..at + width + 2]);
            let (mut r, mut g, mut b) = (1 << 15, 1 << 15, 1 << 15);
            for (p, share) in [above[0], above[1], below[0], below[1]].iter().zip(shares) {
                r += u32::from(p.r) * share;
                g += u32::from(p.g) * share;
                b += u32::from(p.b) * share;
            }
            let (r, g, b) = (r >> 16, g >> 16, b >> 16);
            let far = x * x + y * y;
            let alpha = if far < whole.0 && far > whole.1 {
                256
            } else {
                let r = far.sqrt();
                (cover(half - r) * cover(r - hole) * 256.0) as u32
            };
            let part = |v: u32| ((v * alpha) >> 8) as u8;
            *pixel = Rgba8Pixel {
                r: part(r),
                g: part(g),
                b: part(b),
                a: part(255),
            };
        }
    }
    Image::from_rgba8_premultiplied(pixels)
}

/// The arm over a record, resting beside it when nothing plays.
pub fn tonearm(size: u32, playing: bool) -> Image {
    let half = size as f32 / 2.0;
    let pivot = (0.84, -0.78);
    let (elbow, head) = if playing {
        ((0.74, 0.12), (0.46, 0.50))
    } else {
        ((0.93, 0.14), (0.82, 0.60))
    };
    let distance = |x: f32, y: f32, a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
    };
    let tip = {
        let (dx, dy) = (head.0 - elbow.0, head.1 - elbow.1);
        let length = f32::hypot(dx, dy);
        (head.0 - dx / length * 0.12, head.1 - dy / length * 0.12)
    };
    paint(size, |x, y| {
        let arm = distance(x, y, pivot, elbow).min(distance(x, y, elbow, head));
        let shell = distance(x, y, tip, head);
        let base = (x - pivot.0).hypot(y - pivot.1);
        let layers = [
            (cover((0.115 - base) * half), 0.16),
            (cover((0.014 - arm) * half), 0.78),
            (cover((0.034 - shell) * half), 0.60),
            (cover((0.06 - base) * half), 0.62),
        ];
        let mut out = [0.0; 4];
        for (a, v) in layers {
            out = [
                v * a + out[0] * (1.0 - a),
                v * a + out[1] * (1.0 - a),
                v * a + out[2] * (1.0 - a),
                a + out[3] * (1.0 - a),
            ];
        }
        out
    })
}

/// Hub of a cassette reel, turned by `angle` degrees.
pub fn reel(size: u32, angle: f32) -> Image {
    let half = size as f32 / 2.0;
    let teeth = 6.0;
    paint(size, |x, y| {
        let r = x.hypot(y);
        let turn = (y.atan2(x) - angle.to_radians()).rem_euclid(TAU / teeth) - TAU / teeth / 2.0;
        // Sideways distance to the middle of the nearest tooth.
        let tooth = cover((0.09 - r * turn.sin().abs()) * half) * cover((r - 0.36) * half);
        let ring = cover((r - 0.62) * half).max(tooth);
        let alpha = cover((1.0 - r) * half);
        let v = (0.10 + ring * 0.80) * alpha;
        [v, v * 0.98, v * 0.94, alpha]
    })
}

#[cfg(test)]
mod tests {
    use slint::Rgb8Pixel;

    use super::*;

    fn pixel(image: &Image, x: u32, y: u32) -> Rgba8Pixel {
        let pixels = image.to_rgba8_premultiplied().unwrap();
        pixels.as_slice()[(y * pixels.width() + x) as usize]
    }

    #[test]
    fn label_turns_the_cover() {
        let mut art = SharedPixelBuffer::<Rgb8Pixel>::new(100, 100);
        for (i, p) in art.make_mut_slice().iter_mut().enumerate() {
            p.r = if i / 100 < 50 { 255 } else { 0 };
        }
        let art = Image::from_rgb8(art);
        // Red on top; a quarter turn clockwise moves it to the right.
        assert_eq!(pixel(&label(&art, 100, 0.0), 50, 10).r, 255);
        let turned = label(&art, 100, 90.0);
        assert_eq!(pixel(&turned, 90, 50).r, 255);
        assert_eq!(pixel(&turned, 10, 50).r, 0);
        // The corners and the hole are see-through.
        assert_eq!(pixel(&turned, 0, 0).a, 0);
        assert_eq!(pixel(&turned, 50, 50).a, 0);
    }

    #[test]
    fn record_turns_by_the_clock() {
        turn(0.0);
        std::thread::sleep(Duration::from_millis(50));
        let angle = turn(10.0);
        assert!((19.0..60.0).contains(&angle), "{angle}");
        // Not while it stood still.
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(turn(10.0), 10.0);
    }

    #[test]
    fn missing_cover_and_tiny_sizes() {
        assert_eq!(label(&Image::default(), 50, 0.0).size().width, 0);
        let art = Image::from_rgb8(SharedPixelBuffer::<Rgb8Pixel>::new(2, 3));
        for size in [0, 1, 2, 7] {
            for angle in [0.0, 45.0, 359.9] {
                assert_eq!(label(&art, size, angle).size().width, size);
            }
        }
        for size in [0, 1, 2] {
            record(size);
            tonearm(size, true);
            reel(size, 10.0);
        }
    }
}
