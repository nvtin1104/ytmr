// Everything that is drawn: covers, blurred backgrounds, waves, the record and the
// reels. Shapes and numbers follow `wave.rs` and `artwork.rs` in the app.
"use strict";
{
  const TAU = Math.PI * 2;
  const { clamp, css, mix } = YM;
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

  // ---- Covers of songs that do not exist -------------------------------------

  const SIDE = 480;
  const fade = (g, colors, x0 = 0, y0 = 0, x1 = 0, y1 = SIDE) => {
    const out = g.createLinearGradient(x0, y0, x1, y1);
    colors.forEach((c, i) => out.addColorStop(i / (colors.length - 1), c));
    return out;
  };
  const block = (g, color, x, y, w, h) => {
    g.fillStyle = color;
    g.fillRect(x, y, w, h);
  };
  const disc = (g, color, x, y, r) => {
    g.fillStyle = color;
    g.beginPath();
    g.arc(x, y, r, 0, TAU);
    g.fill();
  };
  const shape = (g, color, path) => {
    g.fillStyle = color;
    g.fill(new Path2D(path));
  };

  const PAINT = {
    street(g) {
      block(g, fade(g, ["#4a1f4f", "#c4483f", "#f7a04b"]), 0, 0, SIDE, SIDE);
      disc(g, "#ffd28a", 118, 292, 54);
      shape(g, "#8d3145", "M0 262h70v-46h64v74h52v-108h74v62h58v-34h72v82h90v188H0z");
      shape(g, "#5c1f3d", "M0 330h46v-88h86v60h70v-124h96v138h64v-70h60v54h58v180H0z");
      for (const [x, y] of [[66, 262], [98, 262], [66, 296], [222, 200], [258, 200], [222, 236], [258, 272], [382, 268]]) {
        block(g, "#ffc56e", x, y, 16, 20);
      }
      block(g, fade(g, ["#3a1633", "#1f0d22"], 0, 380, 0, SIDE), 0, 384, SIDE, 96);
      shape(g, "#ffb75a55", "M346 150L236 480h230z");
      shape(g, "#200c20", "M346 480h14V150c0-26 10-40 34-44l-2-12c-32 4-46 24-46 56z");
      shape(g, "#200c20", "M376 88h58l10 22h-78z");
      shape(g, "#fff0c4", "M372 110h66l-8 14h-50z");
      shape(g, "#ffd28a66", "M150 414h160l40 12H110zM60 446h210l30 10H20z");
    },
    moon(g) {
      block(g, fade(g, ["#0d1550", "#2348a8", "#3f86d8"]), 0, 0, SIDE, SIDE);
      disc(g, "#5b9be422", 300, 170, 170);
      disc(g, "#f3f0d8", 300, 170, 112);
      for (const [x, y, r] of [[262, 140, 20], [330, 206, 27], [334, 122, 12], [282, 220, 9]]) disc(g, "#d9d6bd", x, y, r);
      block(g, fade(g, ["#1c3f9c", "#0b1a55"], 0, 290, 0, SIDE), 0, 292, SIDE, 188);
      g.fillStyle = "#f3f0d8aa";
      [[214, 306, 172], [236, 326, 128], [222, 346, 150], [258, 368, 88], [272, 390, 58]].forEach(([x, y, w]) => {
        g.beginPath();
        g.roundRect(x, y, w, 8, 4);
        g.fill();
      });
      shape(g, "#ff9a6b", "M62 398c38-52 122-54 164-4l46-30c-10 26-10 44 2 70l-50-24c-42 40-122 38-162-12z");
      shape(g, "#e0704c", "M62 398c40 24 118 26 164-2-42 54-122 56-164 2z");
      shape(g, "#ffc5a0", "M132 366c18-22 40-26 58-20-4 14-10 24-20 32z");
      g.strokeStyle = "#3b1a2a";
      g.lineWidth = 5;
      g.lineCap = "round";
      g.beginPath();
      g.arc(100, 390, 9, 0.15 * Math.PI, 0.85 * Math.PI);
      g.stroke();
    },
    wind(g) {
      block(g, fade(g, ["#bfeee4", "#5cc9bd", "#1f8f8f"]), 0, 0, SIDE, SIDE);
      disc(g, "#f5fff6", 366, 104, 46);
      shape(g, "#2ea39c", "M0 300c80-50 150-34 220-6s160 30 260-24v210H0z");
      shape(g, "#14716f", "M0 356c90-34 170-20 250 4s150 20 230-8v128H0z");
      block(g, "#0b4a4d", 0, 372, SIDE, 14);
      for (let x = 14; x < SIDE; x += 44) block(g, "#0b4a4d", x, 384, 9, 96);
      shape(g, "#e9fbf4", "M0 0h176c-18 80 30 140 96 172 50 24 70 60 40 108-34-44-84-34-126-62C120 176 130 300 60 372 40 392 20 398 0 400z");
      shape(g, "#a9ddd2", "M0 0h74c-6 90 24 160-18 252-14 34-34 60-56 70z");
      shape(g, "#c9eee4", "M112 0h38c-8 92 34 146 98 184-66-10-130-70-136-184z");
    },
    ferry(g) {
      block(g, fade(g, ["#ffd9d2", "#ff94a3", "#d9486f"]), 0, 0, SIDE, SIDE);
      disc(g, "#fff3dc", 154, 236, 66);
      shape(g, "#c63d66", "M0 276c60-40 110-34 160-14s90-30 150-22 110 36 170 18v60H0z");
      block(g, fade(g, ["#a52a58", "#571442"], 0, 300, 0, SIDE), 0, 300, SIDE, 180);
      g.fillStyle = "#ffd9c477";
      [[92, 312, 124], [112, 332, 92], [80, 354, 140], [128, 378, 60]].forEach(([x, y, w]) => g.fillRect(x, y, w, 6));
      shape(g, "#fff1ea", "M250 262h150v46H250zM276 226h84v36h-84z");
      shape(g, "#f0c3c0", "M360 262h40v46h-40zM336 226h24v36h-24z");
      shape(g, "#3b0f33", "M212 306h240l-34 58H246z");
      shape(g, "#ffb44f", "M218 316h228l-6 11H224z");
      block(g, "#3b0f33", 368, 190, 22, 72);
      block(g, "#ffb44f", 368, 204, 22, 12);
      for (const x of [262, 292, 322]) block(g, "#8c2450", x, 276, 18, 16);
      shape(g, "#fff1eaaa", "M376 182c-6-24 18-26 14-48 26 14 14 34 30 40-16 12-30 0-44 8z");
      shape(g, "#ffd9c455", "M200 372h270l-24 9H214zM150 420h240l-30 8H170z");
    },
    phone(g) {
      block(g, fade(g, ["#8b4dff", "#5b21c9"], 0, 0, SIDE, SIDE), 0, 0, SIDE, SIDE);
      disc(g, "#a673ff", 380, 96, 150);
      g.save();
      g.translate(240, 246);
      g.rotate(-0.24);
      g.fillStyle = "#2c0e73";
      g.beginPath();
      g.roundRect(-84, -150, 200, 340, 34);
      g.fill();
      g.fillStyle = "#1a1030";
      g.beginPath();
      g.roundRect(-104, -170, 200, 340, 34);
      g.fill();
      g.fillStyle = fade(g, ["#3a2a5e", "#22163d"], -90, -150, 80, 150);
      g.beginPath();
      g.roundRect(-92, -158, 176, 316, 24);
      g.fill();
      g.strokeStyle = "#f4ecff";
      g.lineWidth = 9;
      g.beginPath();
      g.roundRect(-58, -34, 100, 54, 12);
      g.stroke();
      g.fillStyle = "#f4ecff";
      g.fillRect(50, -20, 11, 26);
      g.fillStyle = "#ff5470";
      g.fillRect(-46, -22, 16, 30);
      g.restore();
      shape(g, "#ffd34d", "M70 336l46-14-10 40 34-6-62 74 12-48-34 8z");
    },
    leaves(g) {
      block(g, fade(g, ["#cfe28a", "#7cb342", "#3b7a2c"]), 0, 0, SIDE, SIDE);
      disc(g, "#e6f0b0", 120, 110, 70);
      g.strokeStyle = "#28431d";
      g.lineWidth = 16;
      g.lineCap = "round";
      g.stroke(new Path2D("M480 40C380 90 300 170 250 300M330 160C270 150 210 160 160 200M282 236c40 20 90 20 130 0"));
      const leaf = (x, y, turn, size, light, dark) => {
        g.save();
        g.translate(x, y);
        g.rotate(turn);
        g.scale(size, size);
        shape(g, light, "M0 0c-46-30-62-84-40-138C-22-160 22-160 40-138 62-84 46-30 0 0z");
        shape(g, dark, "M0 0c46-30 62-84 40-138C30-150 14-155 0-155z");
        g.strokeStyle = "#ffffff55";
        g.lineWidth = 4;
        g.stroke(new Path2D("M0 0v-140M0-40l-32-26M0-40l32-26M0-82l-34-26M0-82l34-26"));
        g.restore();
      };
      leaf(250, 300, 2.9, 1.15, "#4f8f2e", "#356b20");
      leaf(160, 200, -1.9, 0.95, "#6aa83a", "#4a8428");
      leaf(412, 236, 2.2, 0.95, "#5b9a34", "#3f7624");
      leaf(330, 160, 3.5, 0.85, "#e2683c", "#bf4527");
      leaf(150, 440, 1.2, 0.7, "#d9553a", "#ad3524");
    },
  };

  // The landing page only needs the waves and record. Paint demo covers
  // lazily so using these renderers does not encode unused JPEGs on load.
  function paintCover(paint) {
    const canvas = sheet(SIDE, SIDE);
    paint(canvas.getContext("2d"));
    const tiny = sheet(48, 48);
    const g = tiny.getContext("2d", { willReadFrequently: true });
    g.imageSmoothingQuality = "high";
    g.drawImage(canvas, 0, 0, 48, 48);
    return {
      picture: canvas,
      url: canvas.toDataURL("image/jpeg", 0.92),
      color: YM.mainColor(g.getImageData(0, 0, 48, 48).data),
    };
  }
  const covers = {};
  for (const [name, paint] of Object.entries(PAINT)) {
    let cached;
    Object.defineProperty(covers, name, { enumerable: true, get: () => cached ??= paintCover(paint) });
  }

  // ---- Backgrounds -------------------------------------------------------------

  // A Gauss filter of two pixels on RGB data, edges repeated.
  const soften = (canvas) => {
    const { width, height } = canvas, g = canvas.getContext("2d", { willReadFrequently: true });
    const image = g.getImageData(0, 0, width, height);
    const shares = Array.from({ length: 13 }, (_, i) => Math.exp(-((i - 6) ** 2) / 8));
    const whole = sum(shares);
    const pass = (from, to, step, count, across, lines) => {
      for (let line = 0; line < lines; line++) {
        for (let i = 0; i < count; i++) {
          let r = 0, gr = 0, b = 0;
          for (let n = 0; n < 13; n++) {
            const at = line * across + clamp(i + n - 6, 0, count - 1) * step;
            r += from[at] * shares[n];
            gr += from[at + 1] * shares[n];
            b += from[at + 2] * shares[n];
          }
          const at = line * across + i * step;
          to[at] = r / whole;
          to[at + 1] = gr / whole;
          to[at + 2] = b / whole;
          to[at + 3] = 255;
        }
      }
    };
    const between = new Float32Array(image.data.length);
    pass(image.data, between, 4, width, width * 4, height);
    pass(between, image.data, width * 4, height, 4, width);
    g.putImageData(image, 0, 0);
  };

  const scenes = new Map();
  // `picture` cut to the shape of width and height, blurred by 0 to 100. Small, to be
  // stretched by the page.
  const scene = (key, picture, width, height, blur) => {
    [width, height] = [Math.ceil(width / 32) * 32, Math.ceil(height / 32) * 32];
    const id = `${key} ${width} ${height} ${blur}`;
    let out = scenes.get(id);
    if (!out) {
      const less = blur ? 1 + blur / 4 : 1;
      out = sheet(Math.max(4, Math.floor(width / less)), Math.max(4, Math.floor(height / less)));
      const [w, h] = [picture.width, picture.height];
      const part = Math.min(w / width, h / height);
      const g = out.getContext("2d", { willReadFrequently: blur > 0 });
      g.imageSmoothingQuality = "high";
      g.drawImage(picture, (w - width * part) / 2, (h - height * part) / 2, width * part, height * part, 0, 0, out.width, out.height);
      if (blur) soften(out);
      if (scenes.size > 60) scenes.delete(scenes.keys().next().value);
      scenes.set(id, out);
    }
    return out;
  };

  // ---- Waves -------------------------------------------------------------------

  const BANDS = 48;

  // Music that is only imagined, as the page makes no sound: a beat, something high
  // in between and a tune that wanders.
  const imagined = (time, beat) => {
    const at = (time * beat) / 60, near = (x, middle, wide) => Math.exp(-(((x - middle) / wide) ** 2));
    const [kick, clap, hat] = [Math.exp(-4.5 * (at % 1)), Math.exp(-6 * ((at + 1) % 2)), Math.exp(-7 * ((at * 2) % 1))];
    const note = Math.floor(at * 2), tune = 0.3 + 0.17 * Math.sin(note * 2.4) + 0.1 * Math.sin(note * 0.7);
    const held = Math.exp(-1.6 * ((at * 2) % 1));
    return Array.from({ length: BANDS }, (_, i) => {
      const x = i / (BANDS - 1);
      return clamp(
        0.30 - 0.12 * x + 0.07 * Math.sin(i * 1.9 + time * 2.3) + 0.06 * Math.sin(i * 0.8 - time * 3.1)
          + 0.68 * kick * near(x, 0, 0.17) + 0.42 * clap * near(x, 0.5, 0.2) + 0.40 * hat * near(x, 0.86, 0.16)
          + 0.46 * held * near(x, tune, 0.07) + 0.30 * held * near(x, tune + 0.24, 0.06), 0, 1);
    });
  };

  // How loud each band is shown, moving smoothly. Rises faster than it falls.
  class Spectrum {
    bands = Array(BANDS).fill(0);
    phase = 0;
    step(wanted, seconds, smooth) {
      const share = (time) => 1 - Math.exp(-seconds / time);
      const [up, down] = [share(0.02 + 0.1 * smooth), share(0.08 + 0.45 * smooth)];
      this.bands = this.bands.map((b, i) => b + (wanted[i] - b) * (wanted[i] > b ? up : down));
      this.phase = (this.phase + seconds * (0.15 + 0.9 * (sum(this.bands) / BANDS))) % 1000;
    }
    get rests() {
      return this.bands.every((b) => b < 0.004);
    }
  }

  // The same picture of waves on every card.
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

  // `tall` only matters for rings; the others fill their picture.
  const wave = (canvas, { style, width, height, ratio, bands, phase, colors, opacity, tall, rotation = 0 }) => {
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
      const long = (0.06 + 0.94 * between(bands, 1 - up)) * Math.min(tall * 1.4, 1) * (half - start);
      g.save();
      g.rotate(place * TAU);
      g.fillStyle = css(mix(colors[1], colors[0], up));
      g.fillRect(-wide, -start - long, wide * 2, long);
      g.restore();
    }
  };

  // A line that waves gently, for the played part of a progress bar.
  const squiggle = (canvas, width, height, thick, color, ratio) => {
    const g = ready(canvas, width, height, ratio);
    const swing = height * 0.16, turn = TAU / (height * 1.1);
    g.beginPath();
    for (let x = 0; x <= width; x++) g.lineTo(x, height / 2 + swing * Math.sin(x * turn));
    g.lineWidth = thick;
    g.strokeStyle = css(color);
    g.stroke();
  };

  // ---- Record and cassette -------------------------------------------------------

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
  // The arm over a record, resting beside it when nothing plays.
  const tonearm = (canvas, size, playing, ratio) => {
    const g = ready(canvas, size, size, ratio), half = size / 2;
    g.translate(half, half);
    g.scale(half, half);
    g.lineCap = "round";
    g.lineJoin = "round";
    const pivot = [0.84, -0.78];
    const [elbow, head] = playing ? [[0.74, 0.12], [0.46, 0.5]] : [[0.93, 0.14], [0.82, 0.6]];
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

  // Hub of a cassette reel.
  const reel = (canvas, size, ratio) => {
    const g = ready(canvas, size, size, ratio), half = size / 2, light = css([230, 225, 216]);
    g.translate(half, half);
    g.scale(half, half);
    disc(g, light, 0, 0, 1);
    disc(g, css([26, 25, 24]), 0, 0, 0.62);
    g.fillStyle = light;
    for (let i = 0; i < 6; i++) {
      g.rotate(TAU / 6);
      g.fillRect(0.36, -0.09, 0.28, 0.18);
    }
  };

  // Shows a finished picture on a canvas of the page.
  const copy = (canvas, picture) => {
    canvas.width = picture.width;
    canvas.height = picture.height;
    canvas.getContext("2d").drawImage(picture, 0, 0);
  };

  Object.assign(YM, { covers, scene, wave, squiggle, record, tonearm, reel, copy, Spectrum, imagined, EXAMPLE });
}
