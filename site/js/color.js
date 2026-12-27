// Colors of a theme or a widget style, worked out as in `crates/ytmr-ui/src/palette.rs`.
"use strict";
{
  const parse = (text) => {
    const digits = String(text).trim().replace(/^#+/, "");
    if (!/^[0-9a-f]{6}$/i.test(digits)) return null;
    const value = parseInt(digits, 16);
    return [value >> 16, (value >> 8) & 255, value & 255];
  };
  const hex = (c) => "#" + c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
  const css = (c, alpha = 1) => `rgb(${c.map((v) => Math.round(v)).join(" ")} / ${+alpha.toFixed(3)})`;

  const toHsv = ([r, g, b]) => {
    const most = Math.max(r, g, b), span = most - Math.min(r, g, b);
    let hue = 0;
    if (span) {
      if (most === r) hue = ((g - b) / span + 6) % 6;
      else if (most === g) hue = (b - r) / span + 2;
      else hue = (r - g) / span + 4;
    }
    return [hue * 60, most ? span / most : 0, most / 255];
  };
  const fromHsv = (h, s, v) => {
    const part = (n) => {
      const k = (n + h / 60) % 6;
      return 255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1)));
    };
    return [part(5), part(3), part(1)];
  };

  // `share` of the first color, the rest of the second, like `mix` in Slint.
  const mix = (a, b, share) => a.map((v, i) => v * share + b[i] * (1 - share));
  const brighter = (c, by) => {
    const [h, s, v] = toHsv(c);
    return fromHsv(h, s, Math.min(1, v * (1 + by)));
  };
  const darker = (c, by) => {
    const [h, s, v] = toHsv(c);
    return fromHsv(h, s, v / (1 + by));
  };

  const DARK = [0x14, 0x14, 0x16], LIGHT = [0xf4, 0xf4, 0xf5];
  const readableOn = ([r, g, b]) => (0.299 * r + 0.587 * g + 0.114 * b > 150 ? DARK : LIGHT);

  // A color that goes well beside this one.
  const neighbor = (c) => {
    const [h, s, v] = toHsv(c);
    return fromHsv((h + 45) % 360, s, v);
  };

  const clamp = (v, low, high) => Math.min(high, Math.max(low, v));

  // `cover` is the main color of the cover, when there is one.
  const palette = (look, cover) => {
    let bright = [0xff, 0x4d, 0x5e], ground = [0x12, 0x12, 0x14];
    if (cover) {
      const [h, s] = toHsv(cover);
      bright = fromHsv(h, clamp(s, 0.35, 0.72), 0.95);
      ground = fromHsv(h, Math.min(s, 0.45), 0.1);
    }
    const accent = parse(look.colors.accent) || bright;
    const second = parse(look.colors.second) || neighbor(accent);
    const background = parse(look.colors.background) || ground;
    return {
      accent, second, background,
      text: parse(look.colors.text) || readableOn(background),
      readable: readableOn(background),
      onAccent: readableOn(accent),
      fade: parse(look.background.second) || accent,
      wave: { accent: [accent, accent], two: [accent, second], cover: [bright, neighbor(bright)] }[look.wave.color],
    };
  };

  // The most prominent colorful hue of some RGBA pixels, or null.
  const mainColor = (pixels) => {
    const HUES = 24;
    const weight = Array(HUES).fill(0), sum = Array.from({ length: HUES }, () => [0, 0, 0]);
    for (let i = 0; i < pixels.length; i += 4) {
      const c = [pixels[i], pixels[i + 1], pixels[i + 2]];
      const [h, s, v] = toHsv(c);
      if (s < 0.2 || v < 0.2) continue;
      const hue = Math.floor((h / 360) * HUES) % HUES;
      weight[hue] += s * v;
      c.forEach((p, n) => (sum[hue][n] += p * s * v));
    }
    const group = (i) => [(i + HUES - 1) % HUES, i, (i + 1) % HUES];
    const total = (i) => group(i).reduce((all, n) => all + weight[n], 0);
    const best = (list, of) => list.reduce((a, b) => (of(b) > of(a) ? b : a));
    const middle = best([...weight.keys()], total);
    if (total(middle) <= (pixels.length / 4) * 0.01) return null;
    const hue = best(group(middle), (n) => weight[n]);
    return sum[hue].map((v) => v / weight[hue]);
  };

  Object.assign(YM, { parse, hex, css, toHsv, fromHsv, mix, brighter, darker, palette, mainColor, clamp });
}
