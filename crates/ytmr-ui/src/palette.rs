//! Colors of a playstyle, fixed or taken from the cover.

use slint::{Color, Rgb8Pixel};
use ytmr_core::preset::Look;

use crate::Theme;

pub const ACCENT: Color = Color::from_rgb_u8(0xff, 0x4d, 0x5e);
pub const BACKGROUND: Color = Color::from_rgb_u8(0x12, 0x12, 0x14);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub accent: Color,
    pub background: Color,
    pub text: Color,
    pub on_accent: Color,
}

impl Palette {
    /// `cover` is the main hue of the cover, when there is one.
    pub fn new(look: &Look, cover: Option<Color>) -> Self {
        let accent = parse(&look.accent).unwrap_or_else(|| match cover {
            Some(color) => {
                let hsv = color.to_hsva();
                Color::from_hsva(hsv.hue, hsv.saturation.clamp(0.35, 0.72), 0.95, 1.0)
            }
            None => ACCENT,
        });
        let background = parse(&look.background).unwrap_or_else(|| match cover {
            Some(color) => {
                let hsv = color.to_hsva();
                Color::from_hsva(hsv.hue, hsv.saturation.min(0.45), 0.10, 1.0)
            }
            None => BACKGROUND,
        });
        Self {
            accent,
            background,
            text: readable_on(background),
            on_accent: readable_on(accent),
        }
    }

    pub fn apply(&self, theme: &Theme, look: &Look) {
        theme.set_accent(self.accent);
        theme.set_background(self.background);
        theme.set_text(self.text);
        theme.set_on_accent(self.on_accent);
        theme.set_font(look.font.as_str().into());
        theme.set_radius(look.radius as f32);
    }
}

/// `#rrggbb`, with or without the hash.
pub fn parse(text: &str) -> Option<Color> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some(Color::from_argb_encoded(0xff00_0000 | value))
}

fn readable_on(color: Color) -> Color {
    let light = 0.299 * f32::from(color.red())
        + 0.587 * f32::from(color.green())
        + 0.114 * f32::from(color.blue());
    if light > 150.0 {
        Color::from_rgb_u8(0x14, 0x14, 0x16)
    } else {
        Color::from_rgb_u8(0xf4, 0xf4, 0xf5)
    }
}

/// The most prominent colorful hue. `None` for black and white covers.
pub fn main_color(pixels: &[Rgb8Pixel]) -> Option<Color> {
    const HUES: usize = 24;
    let mut weight = [0.0f32; HUES];
    let mut sum = [[0.0f32; 3]; HUES];
    for p in pixels {
        let hsv = Color::from_rgb_u8(p.r, p.g, p.b).to_hsva();
        let w = hsv.saturation * hsv.value;
        if hsv.saturation < 0.2 || hsv.value < 0.2 {
            continue;
        }
        let hue = (hsv.hue / 360.0 * HUES as f32) as usize % HUES;
        weight[hue] += w;
        for (total, v) in sum[hue].iter_mut().zip([p.r, p.g, p.b]) {
            *total += f32::from(v) * w;
        }
    }
    // One color often falls on both sides of a boundary.
    let group = |i: usize| [(i + HUES - 1) % HUES, i, (i + 1) % HUES];
    let total = |i: usize| group(i).iter().map(|&n| weight[n]).sum::<f32>();
    let middle = (0..HUES).max_by(|&a, &b| total(a).total_cmp(&total(b)))?;
    if total(middle) <= pixels.len() as f32 * 0.01 {
        return None;
    }
    let best = group(middle)
        .into_iter()
        .max_by(|&a, &b| weight[a].total_cmp(&weight[b]))?;
    let [r, g, b] = sum[best].map(|v| (v / weight[best]) as u8);
    Some(Color::from_rgb_u8(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_from_text() {
        assert_eq!(parse("#FF4d5e"), Some(ACCENT));
        assert_eq!(parse("121214"), Some(BACKGROUND));
        for bad in ["", "#fff", "#gggggg", "#+12345", "đỏ thẫm"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn finds_the_colorful_part() {
        let gray = Rgb8Pixel::new(90, 90, 90);
        let mut cover = vec![gray; 900];
        assert_eq!(main_color(&cover), None);
        cover.extend([Rgb8Pixel::new(20, 60, 200); 100]);
        let found = main_color(&cover).unwrap();
        assert!(found.blue() > 180 && found.red() < 40, "{found:?}");
        assert_eq!(main_color(&[]), None);
    }

    #[test]
    fn text_stays_readable() {
        let look = Look {
            background: "#ffffff".into(),
            accent: "#000000".into(),
            ..Default::default()
        };
        let palette = Palette::new(&look, None);
        assert!(palette.text.red() < 50);
        assert!(palette.on_accent.red() > 200);
    }
}
