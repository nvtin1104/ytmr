"use strict";

// color.js and art.js share their renderers through this namespace.
const YM = {};

function setupVisualizer(audio, widget) {
  const art = widget.querySelector(".widget-art");
  const platter = art.querySelector(".platter");
  const arm = art.querySelector(".arm");
  const canvas = widget.querySelector(".visualizer");
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  const spectrum = new YM.Spectrum();
  const levels = new Float32Array(spectrum.bands.length);
  const colors = {
    ring: [[255, 211, 133], [255, 132, 67]],
    mirror: [[255, 106, 78], [255, 197, 139]],
    bars: [[255, 175, 109], [255, 240, 184]],
    flow: [[255, 93, 61], [255, 209, 116]],
    line: [[255, 111, 80], [255, 199, 143]],
  };
  let context, analyser, bins, samples, edges;
  let visible = false, running = false, frame = 0, last = 0;
  let width, height, ratio;

  // Connect once, on a user gesture. Changing styles only changes the drawing.
  function connect() {
    if (motion.matches || !window.AudioContext || location.protocol === "file:") return;
    try {
      if (!context) {
        context = new AudioContext();
        analyser = context.createAnalyser();
        analyser.fftSize = 4096;
        analyser.smoothingTimeConstant = .48;
        bins = new Uint8Array(analyser.frequencyBinCount);
        samples = new Float32Array(1024);
        // Logarithmic bands from 65 Hz to 8 kHz, covering the piano and its harmonics.
        edges = Array.from({ length: levels.length + 1 }, (_, i) =>
          Math.round(65 * (8000 / 65) ** (i / levels.length) * analyser.fftSize / context.sampleRate));
        const source = context.createMediaElementSource(audio);
        source.connect(context.destination);
        source.connect(analyser);
      }
      if (context.state !== "running") context.resume();
    } catch {
      // Native playback remains available when Web Audio is unavailable.
      analyser = null;
    }
  }

  function sample(seconds) {
    analyser.getByteFrequencyData(bins);
    analyser.getFloatTimeDomainData(samples);
    for (let i = 0; i < levels.length; i++) {
      let peak = 0;
      const end = Math.max(edges[i] + 1, edges[i + 1]);
      for (let bin = edges[i]; bin < end; bin++) peak = Math.max(peak, bins[bin]);
      levels[i] = Math.min(1, (peak / 205) ** .85);
    }
    spectrum.step(levels, seconds, .36);
  }

  function drawScope(live) {
    const w = Math.round(width * ratio), h = Math.round(height * ratio);
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    const g = canvas.getContext("2d");
    // A previous effect can leave a scaled coordinate system on the same canvas.
    g.resetTransform();
    g.globalAlpha = 1;
    g.clearRect(0, 0, w, h);
    g.lineWidth = ratio * 1.4;
    g.lineJoin = "round";
    g.strokeStyle = "#fff";
    g.beginPath();
    if (!live) {
      // Use the selector's waveform silhouette before the first audio sample.
      const trace = [0, .06, -.15, .3, -.56, .14, .92, -.77, .4, -.51, .24, -.07, .32, 0];
      trace.forEach((v, i) => g.lineTo(i / (trace.length - 1) * w, (.5 - v * .46) * h));
      g.stroke();
      return;
    }
    let peak = .09;
    for (const voltage of samples) peak = Math.max(peak, Math.abs(voltage));
    const gain = 4 / Math.sqrt(peak);
    let start = 0;
    while (start < 256 && !(samples[start] < 0 && samples[start + 1] >= 0)) start++;
    for (let x = 0; x <= w; x++) {
      const level = samples[start + Math.floor(x / w * 720)];
      g.lineTo(x, h * (.5 - .46 * Math.tanh(level * gain)));
    }
    g.stroke();
  }

  function draw() {
    if (!width || !height) return;
    const effect = widget.dataset.effect;
    const live = analyser && !motion.matches && audio.currentTime > 0 && !audio.ended;
    const seconds = motion.matches || audio.ended ? 0 : audio.currentTime;
    // The record always turns, regardless of the active wave shape.
    if (widget.dataset.style === "vinyl") {
      art.style.setProperty("--turn", seconds / 4.5 + "turn");
    }
    if (effect === "scope") return drawScope(live);
    YM.wave(canvas, {
      style: effect,
      width, height, ratio, bands: live ? spectrum.bands : YM.EXAMPLE,
      phase: seconds * .62, rotation: seconds * 2 * Math.PI / 13,
      colors: colors[effect],
      opacity: effect === "bars" || effect === "mirror" ? 1.45 : 1, tall: 1,
    });
  }

  function refresh() {
    const { style, effect } = widget.dataset;
    const wrapArt = effect === "ring" && style !== "minimal" && style !== "backdrop";
    const host = style === "cover" || wrapArt ? art : widget;
    if (canvas.parentNode !== host) host.append(canvas);
    ratio = YM.clamp(window.devicePixelRatio, 2, 3);
    width = canvas.clientWidth;
    height = canvas.clientHeight;
    if (style === "vinyl" && platter.clientWidth) {
      const size = platter.clientWidth;
      YM.copy(platter, YM.record(size * ratio));
      // CSS pivots the arm around the bearing drawn at (92%, 11%).
      YM.tonearm(arm, size, true, ratio);
    }
    draw();
  }

  function tick(now) {
    frame = requestAnimationFrame(tick);
    if (now - last < 1000 / 30) return;
    if (analyser) sample(Math.min(.12, (now - last) / 1000));
    last = now;
    draw();
  }

  function sync() {
    cancelAnimationFrame(frame);
    if (visible && running && !motion.matches) frame = requestAnimationFrame(tick);
    refresh();
  }
  audio.addEventListener("playing", () => { running = true; sync(); });
  for (const event of ["pause", "waiting", "ended", "error"]) {
    audio.addEventListener(event, () => { running = false; sync(); });
  }
  audio.addEventListener("seeked", draw);
  motion.addEventListener("change", sync);
  new ResizeObserver(refresh).observe(widget);
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    sync();
  }).observe(widget);
  return { connect, refresh };
}
