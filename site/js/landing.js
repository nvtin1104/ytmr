"use strict";

function detectOS({ userAgentData, userAgent, platform, maxTouchPoints }) {
  // iPadOS can report a desktop Mac when requesting the desktop site.
  if (platform === "MacIntel" && maxTouchPoints > 1) return "iPadOS";
  const system = userAgentData?.platform || userAgent || platform || "";
  if (/Windows Phone/i.test(system)) return "Windows Phone";
  if (/iPad/i.test(system)) return "iPadOS";
  if (/iPhone|iPod|iOS/i.test(system)) return "iOS";
  if (/Android/i.test(system)) return "Android";
  if (/\bCrOS\b|Chrome ?OS/i.test(system)) return "ChromeOS";
  if (/Windows|^Win(32|64)/i.test(system)) return "Windows";
  if (/Macintosh|MacIntel|Mac ?OS/i.test(system)) return "macOS";
  if (/Linux/i.test(system)) {
    const arch = [platform, userAgent].join(" ");
    if (/aarch64|arm64|armv\d/i.test(arch)) return "Linux ARM";
    const other = arch.match(/i[3-6]86|riscv\w*|ppc64\w*|s390x/i);
    if (other) return "Linux " + other[0];
    return "Linux";
  }
  return "";
}

const os = detectOS(navigator);
const unavailable = document.querySelector(".actions .unavailable");
for (const link of document.querySelectorAll(".actions a[download]")) {
  if (link.dataset.os !== os) link.remove();
}
unavailable.hidden = !!document.querySelector(".actions a[download]");
const platformLabel = document.querySelector(".platform span");
if (os === "Linux") platformLabel.dataset.t = "linuxPlatform";
if (os === "Windows") platformLabel.dataset.t = "windowsPlatform";
if (os !== "Windows") {
  document.querySelector(".platform .solid").remove();
  document.querySelector(".platform svg").removeAttribute("hidden");
}

const widget = document.querySelector("#widget");
const showcase = document.querySelector(".showcase");
const player = showcase.querySelector(".player");
const audio = player.querySelector("audio");
const toggles = document.querySelectorAll(".play-toggle");
const sliders = document.querySelectorAll("#seek, #widget-seek");
const wave = player.querySelector(".wave");
const time = player.querySelector(".duration");
const artistName = player.querySelector(".track span").textContent;
const track = player.querySelector("strong").textContent;
const elapsed = widget.querySelector(".elapsed");
const total = widget.querySelector(".total");
const defaultDuration = Number(sliders[0].max);
let failed = false;

widget.querySelector(".track strong").textContent = track;
widget.querySelector("#widget-play").append(...Array.from(player.querySelector("#play").children, icon => icon.cloneNode(true)));

const effects = setupVisualizer(audio, widget);
const previewArea = document.querySelector(".preview");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
let transition;

// Use stable IDs so changing languages or reordering the options preserves choices.
const widgetEffects = new Map();
const effectKey = style => "ymwrap.effect." + style;
const defaultEffect = widget.dataset.effect;

function rememberEffect() {
  const { style, effect } = widget.dataset;
  widgetEffects.set(style, effect);
  try { localStorage.setItem(effectKey(style), effect); } catch { /* Keep the in-memory choice. */ }
}

function restoreEffect() {
  const style = widget.dataset.style;
  let effect = widgetEffects.get(style);
  if (!effect) {
    try { effect = localStorage.getItem(effectKey(style)); } catch { /* Storage is optional. */ }
  }
  effectPicker.showSelection(effect || defaultEffect);
}

function setupPicker(key, optionKey) {
  const group = document.querySelector('[data-picker="' + key + '"]');
  const options = Array.from(group.querySelectorAll(".style-strip button"));
  const range = group.querySelector("input");
  const caption = group.querySelector('[aria-live]');
  let current;

  // Restoring a saved option updates the controls without triggering another save.
  function showSelection(value = widget.dataset[key]) {
    current = Math.max(0, options.findIndex(button => button.dataset[optionKey] === value));
    const selected = options[current];
    widget.dataset[key] = selected.dataset[optionKey];
    for (const button of options) button.setAttribute("aria-pressed", button === selected);
    range.value = current;
    range.setAttribute("aria-valuetext", selected.title);
    caption.textContent = selected.title;
  }

  function select(index, direction = Math.sign(index - current)) {
    const selected = options[(index + options.length) % options.length];
    showSelection(selected.dataset[optionKey]);
    if (key === "style") restoreEffect();
    else rememberEffect();
    describeWidget();
    effects.refresh();
    if (key !== "style") return;
    transition?.cancel();
    if (direction && !reducedMotion.matches) {
      transition = widget.animate([
        { transform: "translateX(" + direction * 26 + "%) scale(.965)", opacity: 0 },
        { transform: "translateX(0) scale(1)", opacity: 1 },
      ], { duration: 330, easing: "cubic-bezier(.2,.75,.23,1)" });
    }
  }

  function step(direction) {
    select(current + direction, direction);
  }

  range.max = options.length - 1;
  range.addEventListener("input", () => select(range.valueAsNumber));
  options.forEach((button, index) => button.addEventListener("click", () => select(index)));
  for (const button of group.querySelectorAll("[data-direction]")) {
    button.addEventListener("click", () => step(Number(button.dataset.direction)));
  }
  group.addEventListener("keydown", event => {
    if (event.target === range || !["ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    step(event.key === "ArrowLeft" ? -1 : 1);
    if (options.includes(event.target)) options[current].focus({ preventScroll: true });
  });

  function translate(text) {
    for (const button of options) {
      button.title = text[button.dataset[optionKey]];
      button.setAttribute("aria-label", button.title);
    }
    showSelection();
  }
  return { step, translate, showSelection };
}

const stylePicker = setupPicker("style", "widget");
const effectPicker = setupPicker("effect", "effect");
restoreEffect();

function describeWidget() {
  const text = languages[document.documentElement.lang];
  widget.setAttribute("aria-label", text[widget.dataset.style] + " · " + text[widget.dataset.effect]);
}

// A horizontal swipe changes styles. The progress slider retains its own drag.
let swipe;
previewArea.addEventListener("pointerdown", event => {
  if (!event.isPrimary || event.button !== 0 || event.target.closest("button, label, input")) return;
  swipe = { x: event.clientX, y: event.clientY, id: event.pointerId };
  previewArea.setPointerCapture(event.pointerId);
});
previewArea.addEventListener("pointerup", event => {
  if (swipe?.id !== event.pointerId) return;
  const dx = swipe.x - event.clientX;
  const dy = swipe.y - event.clientY;
  if (Math.abs(dx) > Math.max(36, Math.abs(dy) * 1.5)) stylePicker.step(Math.sign(dx));
  swipe = null;
});
previewArea.addEventListener("pointercancel", () => { swipe = null; });

function updatePlayback() {
  const text = languages[document.documentElement.lang];
  const playing = !audio.paused && !failed;
  document.querySelector('[data-t="hint"]').textContent = playing ? text.playingHint : text.hint;
  for (const view of [showcase, widget]) {
    view.classList.toggle("playing", playing);
    view.querySelector(".track span").textContent = failed ? text.error : artistName;
  }
  for (const button of toggles) button.setAttribute("aria-label", (playing ? text.pause : text.play) + " " + track);
}

setupLanguagePicker(text => {
  if (!unavailable.hidden) unavailable.querySelector("span").textContent = text.unavailable(os);
  stylePicker.translate(text);
  effectPicker.translate(text);
  describeWidget();
  updatePlayback();
});

// RMS samples from the recording. The audio file loads only on demand.
const heights = [12, 12, 33, 14, 13, 28, 24, 19, 24, 23, 17, 24, 23, 13,
  7, 13, 25, 13, 12, 24, 20, 14, 20, 20, 13, 15, 17, 17,
  34, 19, 27, 14, 23, 25, 15, 15, 23, 23, 28, 31, 26, 13,
  17, 20, 12, 12, 23, 16, 14, 16, 24, 20, 29, 32, 20, 4];
for (const height of heights) {
  const bar = document.createElement("i");
  bar.style.height = height + "px";
  wave.append(bar);
}

function clock(seconds) {
  return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
}

function updateProgress() {
  const duration = audio.duration || defaultDuration;
  const position = audio.ended ? 0 : Math.min(audio.currentTime, duration);
  elapsed.textContent = clock(Math.floor(position));
  total.textContent = clock(Math.ceil(duration));
  time.textContent = clock(Math.ceil(duration - position));
  widget.style.setProperty("--progress", position / duration * 100 + "%");
  widget.style.setProperty("--arm-angle", position / duration * 8 + "deg");
  for (const slider of sliders) {
    slider.max = duration;
    slider.value = position;
    slider.setAttribute("aria-valuetext", elapsed.textContent + " / " + total.textContent);
  }
  const played = Math.round(position / duration * heights.length);
  for (let i = 0; i < heights.length; i++) wave.children[i].classList.toggle("played", i < played);
}

async function togglePlayback() {
  if (!audio.paused) return audio.pause();
  try {
    failed = false;
    if (audio.error) audio.load();
    effects.connect();
    await audio.play();
  } catch (error) {
    failed = error.name !== "AbortError";
    updatePlayback();
  }
}

function seekTo(seconds) {
  audio.currentTime = Math.max(0, Math.min(seconds, audio.duration || defaultDuration));
  updateProgress();
}
for (const button of toggles) button.addEventListener("click", togglePlayback);
for (const slider of sliders) slider.addEventListener("input", () => seekTo(slider.valueAsNumber));
for (const button of widget.querySelectorAll("[data-offset]")) {
  button.addEventListener("click", () => seekTo((audio.ended ? 0 : audio.currentTime) + Number(button.dataset.offset)));
}
for (const event of ["loadedmetadata", "timeupdate", "seeked", "ended"]) audio.addEventListener(event, updateProgress);
audio.addEventListener("play", updatePlayback);
audio.addEventListener("pause", updatePlayback);
audio.addEventListener("error", () => {
  failed = true;
  updatePlayback();
});

// Initialise the canvas after the preview has a layout.
updateProgress();
player.hidden = false;
widget.hidden = false;
effects.refresh();
