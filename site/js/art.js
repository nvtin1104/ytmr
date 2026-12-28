// Waveforms and vinyl artwork for the widget preview.
"use strict";

const YM = (() => {
  const TAU = Math.PI * 2;
  const clamp = (v, low, high) => Math.min(high, Math.max(low, v));
  const css = (c) => `rgb(${c.map(Math.round).join(" ")} / 1)`;
  const mix = (a, b, share) => a.map((v, i) => v * share + b[i] * (1 - share));
  const sum = (list) => list.reduce((a, b) => a + b, 0);

  const sheet = (width, height) => {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    return canvas;
  };

  // Gives a canvas on the page the size it is shown at, and coordinates in CSS pixels.
  const ready = (canvas, width, height, ratio) => {
    const w = Math.max(1, Math.round(width * ratio)), h = Math.max(1, Math.round(height * ratio));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    const g = canvas.getContext("2d");
    g.setTransform(w / width, 0, 0, h / height, 0, 0);
    g.clearRect(0, 0, width, height);
    return g;
  };

  const disc = (g, color, x, y, r) => {
    g.fillStyle = color;
    g.beginPath();
    g.arc(x, y, r, 0, TAU);
    g.fill();
  };

  const BANDS = 48;

  // How loud each band is shown, moving smoothly. Rises faster than it falls.
  class Spectrum {
    bands = Array(BANDS).fill(0);
    step(wanted, seconds, smooth) {
      const share = (time) => 1 - Math.exp(-seconds / time);
      const [up, down] = [share(0.02 + 0.1 * smooth), share(0.08 + 0.45 * smooth)];
      this.bands = this.bands.map((b, i) => b + (wanted[i] - b) * (wanted[i] > b ? up : down));
    }
  }

  // Fallback waveform before playback or when analysis is unavailable.
  const EXAMPLE = Array.from({ length: BANDS }, (_, i) =>
    clamp(0.75 - 0.01 * i + 0.22 * Math.sin(i * 1.3) + 0.12 * Math.cos(i * 3.7), 0.05, 1));

  const between = (bands, position) => {
    const at = clamp(position, 0, 1) * (bands.length - 1), left = Math.floor(at);
    const t = at - left, share = t * t * (3 - 2 * t);
    return bands[left] + (bands[Math.min(left + 1, bands.length - 1)] - bands[left]) * share;
  };
  const around = (bands, position) => {
    const last = bands.length - 1, at = clamp(position, 0, 1) * last, left = Math.floor(at), t = at - left;
    return (bands[Math.max(left - 1, 0)] * (1 - t) ** 3 + bands[left] * (3 * t ** 3 - 6 * t * t + 4)
      + bands[Math.min(left + 1, last)] * (-3 * t ** 3 + 3 * t * t + 3 * t + 1) + bands[Math.min(left + 2, last)] * t ** 3) / 6;
  };

  const DRAW = {
    // Three hills that drift past each other: low, middle and high tones.
    flow(g, w, h, bands, phase, ink, opacity) {
      const beat = sum(bands.slice(0, 8)) / 8;
      [[0, 18, 1.3, 0.55, 0.22], [10, 34, 1.9, -0.75, 0.27], [24, 48, 2.7, 1, 0.33]].forEach(([from, to, humps, speed, alpha], i) => {
        const part = bands.slice(from, to), low = 1 - 0.18 * i;
        g.beginPath();
        g.moveTo(0, h);
        for (let x = 0; x <= w + 3; x += 3) {
          const p = x / w;
          const hump = 0.5 + 0.5 * Math.sin(TAU * (p * humps + phase * speed * 0.25) + i * 2.1);
          const place = 0.5 + 0.5 * Math.sin(TAU * (p * 0.5 + phase * speed * 0.03) + i);
          const level = 0.3 * beat + 0.7 * around(part, place);
          g.lineTo(x, h - h * (0.05 + 0.95 * level * (0.35 + 0.65 * hump)) * low);
        }
        g.lineTo(w + 3, h);
        g.globalAlpha = alpha * opacity;
        g.fillStyle = ink;
        g.fill();
      });
    },
    bars(g, w, h, bands, phase, ink, opacity, mirror = false) {
      // Short strips need narrower bars so quiet bands still change height.
      const spacing = clamp(h / 6, 4, 13);
      const count = clamp(Math.round(w / spacing), 8, 96), step = w / count, half = step * 0.31;
      g.beginPath();
      for (let i = 0; i < count; i++) {
        const place = i / (count - 1);
        const long = Math.max(between(bands, mirror ? Math.abs(place * 2 - 1) : place) * h, half * 2);
        const x = (i + 0.5) * step - half;
        if (mirror) g.roundRect(x, (h - long) / 2, half * 2, long, half);
        else g.roundRect(x, h - long, half * 2, long, [half, half, 0, 0]);
      }
      g.globalAlpha = opacity * 0.65;
      g.fillStyle = ink;
      g.fill();
    },
    mirror(...all) {
      DRAW.bars(...all, true);
    },
    // A string that swings, with a fainter one behind it.
    line(g, w, h, bands, phase, ink, opacity) {
      const part = (from, to) => sum(bands.slice(from, to)) / (to - from);
      const [low, middle, high] = [part(0, 14), part(14, 32), part(32, 48)];
      g.strokeStyle = ink;
      g.lineWidth = clamp(h / 54, 1.6, 4);
      g.lineJoin = "round";
      for (const i of [1, 0]) {
        g.beginPath();
        for (let x = 0; x <= w + 2; x += 2) {
          const p = x / w;
          const swing = 0.55 * low * Math.sin(TAU * (p * 1.6 + phase * 0.8) + i)
            + 0.4 * middle * Math.sin(TAU * (p * 4.3 - phase * 1.3) + i * 2)
            + 0.3 * high * Math.sin(TAU * (p * 11 + phase * 2.1) + i * 3);
          g.lineTo(x, h * (0.5 + 0.46 * Math.sin(Math.PI * Math.min(p, 1)) * clamp(swing, -1, 1)));
        }
        g.globalAlpha = opacity * (i ? 0.4 : 1);
        g.stroke();
      }
    },
  };

  const wave = (canvas, { style, width, height, ratio, bands, phase, colors, opacity, rotation }) => {
    if (width < 1 || height < 1) return;
    const g = ready(canvas, width, height, ratio);
    if (style !== "ring") {
      const ink = g.createLinearGradient(0, 0, width, 0);
      colors.forEach((c, i) => ink.addColorStop(i, css(c)));
      DRAW[style](g, width, height, bands, phase, ink, opacity);
      return;
    }
    const COUNT = clamp(Math.round(width * .8), 26, 96);
    const half = width / 2, start = half * 0.8, wide = ((TAU * start) / COUNT) * 0.29;
    g.translate(half, half);
    g.rotate(rotation);
    g.globalAlpha = opacity;
    for (let bar = 0; bar < COUNT; bar++) {
      const place = (bar + 0.5) / COUNT, up = 1 - Math.abs(place * 2 - 1);
      const long = (0.06 + 0.94 * between(bands, 1 - up)) * (half - start);
      g.save();
      g.rotate(place * TAU);
      g.fillStyle = css(mix(colors[1], colors[0], up));
      g.fillRect(-wide, -start - long, wide * 2, long);
      g.restore();
    }
  };

  const records = new Map();
  // Grooves and the light on them. `size` in real pixels.
  const record = (size) => {
    size = clamp(Math.round(size), 8, 900);
    let out = records.get(size);
    if (!out) {
      out = sheet(size, size);
      const g = out.getContext("2d"), image = g.createImageData(size, size), half = size / 2;
      for (let i = 0; i < size * size; i++) {
        const x = ((i % size) + 0.5 - half) / half, y = (Math.floor(i / size) + 0.5 - half) / half;
        const r = Math.hypot(x, y);
        const gap = [0.62, 0.74, 0.87].some((at) => Math.abs(r - at) * half < 1);
        const light = Math.abs(Math.cos(Math.atan2(y, x) + 0.9)) ** 14 * 0.16;
        const v = 255 * (0.065 + Math.sin(r * half * 1.7) * 0.012 + light + (r > 0.975 ? 0.05 : 0) - (gap ? 0.035 : 0));
        image.data.set([v, v, v * 1.04, 255 * clamp((1 - r) * half + 0.5, 0, 1)], i * 4);
      }
      g.putImageData(image, 0, 0);
      if (records.size > 12) records.delete(records.keys().next().value);
      records.set(size, out);
    }
    return out;
  };

  const grey = (v) => css([v * 255, v * 255, v * 255]);
  const tonearm = (canvas, size, ratio) => {
    const g = ready(canvas, size, size, ratio), half = size / 2;
    g.translate(half, half);
    g.scale(half, half);
    g.lineCap = "round";
    g.lineJoin = "round";
    const pivot = [0.84, -0.78];
    const [elbow, head] = [[0.74, 0.12], [0.46, 0.5]];
    const [dx, dy] = [head[0] - elbow[0], head[1] - elbow[1]], long = Math.hypot(dx, dy);
    const stroke = (points, wide, v) => {
      g.beginPath();
      points.forEach((p) => g.lineTo(...p));
      g.lineWidth = wide;
      g.strokeStyle = grey(v);
      g.stroke();
    };
    disc(g, grey(0.16), ...pivot, 0.115);
    stroke([pivot, elbow, head], 0.028, 0.78);
    stroke([[head[0] - (dx / long) * 0.12, head[1] - (dy / long) * 0.12], head], 0.068, 0.6);
    disc(g, grey(0.62), ...pivot, 0.06);
  };

  // Shows a finished picture on a canvas of the page.
  const copy = (canvas, picture) => {
    canvas.width = picture.width;
    canvas.height = picture.height;
    canvas.getContext("2d").drawImage(picture, 0, 0);
  };

  return { clamp, wave, record, tonearm, copy, Spectrum, EXAMPLE };
})();
