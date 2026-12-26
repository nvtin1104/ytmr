//! Moving parts of the player looks. The CPU renderer cannot rotate pictures,
//! so they are drawn here, at the exact size they are shown.

use std::f32::consts::TAU;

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

/// The round label in the middle of a record, turned by `angle` degrees.
pub fn label(cover_art: &Image, size: u32, angle: f32) -> Image {
    let Some(art) = cover_art.to_rgb8().filter(|a| a.width() > 1) else {
        return Image::default();
    };
    let (width, height, art) = (art.width() as usize, art.height() as usize, art.as_slice());
    let half = size as f32 / 2.0;
    let (sin, cos) = (-angle.to_radians()).sin_cos();
    paint(size, |x, y| {
        let r = x.hypot(y);
        let alpha = cover((1.0 - r) * half) * cover((r - 0.06) * half);
        if alpha == 0.0 {
            return [0.0; 4];
        }
        let u =
            ((x * cos - y * sin + 1.0) / 2.0 * width as f32 - 0.5).clamp(0.0, width as f32 - 1.001);
        let v = ((x * sin + y * cos + 1.0) / 2.0 * height as f32 - 0.5)
            .clamp(0.0, height as f32 - 1.001);
        let (column, line) = (u as usize, v as usize);
        let (fx, fy) = (u.fract(), v.fract());
        let at = |c: usize, l: usize| {
            let p = art[l * width + c];
            [p.r as f32, p.g as f32, p.b as f32]
        };
        let corners = [
            (at(column, line), (1.0 - fx) * (1.0 - fy)),
            (at(column + 1, line), fx * (1.0 - fy)),
            (at(column, line + 1), (1.0 - fx) * fy),
            (at(column + 1, line + 1), fx * fy),
        ];
        let mix = |i: usize| corners.iter().map(|(c, w)| c[i] * w).sum::<f32>() / 255.0 * alpha;
        [mix(0), mix(1), mix(2), alpha]
    })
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
    use super::*;

    fn pixel(image: &Image, x: u32, y: u32) -> Rgba8Pixel {
        let pixels = image.to_rgba8_premultiplied().unwrap();
        pixels.as_slice()[(y * pixels.width() + x) as usize]
    }

    #[test]
    fn label_turns_the_cover() {
        let mut art = SharedPixelBuffer::<slint::Rgb8Pixel>::new(100, 100);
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
    fn missing_cover_and_tiny_sizes() {
        assert_eq!(label(&Image::default(), 50, 0.0).size().width, 0);
        for size in [0, 1, 2] {
            record(size);
            tonearm(size, true);
            reel(size, 10.0);
        }
    }
}
