// The main window, rebuilt from `crates/ytmr-ui/ui`: app, player, transport, pages and
// the small pictures of themes. Sizes are the ones of the app.
"use strict";
{
  const { css, mix, darker, brighter, clamp, covers } = YM;

  // Drawn for this page; the app uses the icon font of Windows.
  const LINES = {
    shuffle: "M3 7h3.5c4.5 0 6 10 10.5 10H21M3 17h3.5c1.6 0 2.8-1.2 3.8-2.8M13.2 9.8C14.1 8.2 15.2 7 17 7h4M18.5 4.5 21 7l-2.5 2.5M18.5 14.5 21 17l-2.5 2.5",
    repeat: "M4 11V9.5A3.5 3.5 0 0 1 7.5 6H20M17.5 3.5 20 6l-2.5 2.5M20 13v1.5a3.5 3.5 0 0 1-3.5 3.5H4M6.5 20.5 4 18l2.5-2.5",
    "repeat-one": "M4 11V9.5A3.5 3.5 0 0 1 7.5 6H20M17.5 3.5 20 6l-2.5 2.5M20 13v1.5a3.5 3.5 0 0 1-3.5 3.5H4M6.5 20.5 4 18l2.5-2.5M10.8 10.8l1.7-1.2V15",
    volume: "M4 9.5v5h3.5L12 19V5L7.5 9.5zM15 9.5a4 4 0 0 1 0 5M17.5 7a7.5 7.5 0 0 1 0 10",
    mute: "M4 9.5v5h3.5L12 19V5L7.5 9.5zM15.5 9.7l5 5M20.5 9.7l-5 5",
    heart: "M12 20C5 15 3 11.8 3 8.7A4.7 4.7 0 0 1 12 6.8a4.7 4.7 0 0 1 9 1.9C21 11.8 19 15 12 20z",
    search: "M10.5 4a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.3 15.3 21 21",
    home: "M4 10.5 12 4l8 6.5V20h-5.5v-5.5h-5V20H4z",
    library: "M5 4v16M9.5 4v16M14 5.2l4.8 14.3",
    back: "M20 12H4.5M11 5l-7 7 7 7",
    close: "M5 5l14 14M19 5 5 19",
    queue: "M8.5 6H21M8.5 12H21M8.5 18H21M4 6h.6M4 12h.6M4 18h.6",
    play: "M7 4.3v15.4c0 .8.9 1.3 1.6.9l12-7.7c.7-.4.7-1.4 0-1.8l-12-7.7C7.9 3 7 3.5 7 4.3z",
    pause: "M6.5 4h2.5a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H6.5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h2.5a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H15a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z",
    next: "M4.5 5v14L15 12zM19.5 4.5v15",
    previous: "M19.5 5v14L9 12zM4.5 4.5v15",
    person: "M12 4a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM4.5 20.5c.5-4 3.5-6 7.5-6s7 2 7.5 6",
    music: "M13 17.5V3.5l5 2v4l-5-2M13 17.5a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    palette: "M12 3.5a8.5 8.5 0 1 0 0 17c1.5 0 2-1 1.6-2.2-.5-1.6.4-2.8 2-2.8h2A3.4 3.4 0 0 0 20.5 12C20.5 7 16.7 3.5 12 3.5zM8 11.5v.01M11 7.5v.01M15.5 8.5v.01",
    globe: "M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17zM3.5 12h17M12 3.5c-5 5-5 12 0 17M12 3.5c5 5 5 12 0 17",
    sound: "M6 4v5M6 13v7M12 4v9M12 17v3M18 4v2M18 10v10M4 11h4M10 15h4M16 8h4",
    widget: "M11 5H6.5A2.5 2.5 0 0 0 4 7.5v10A2.5 2.5 0 0 0 6.5 20h10a2.5 2.5 0 0 0 2.5-2.5V13M14 4h6v6M20 4 11.5 12.5",
    show: "M2.5 12C5 7.5 8.2 5.5 12 5.5s7 2 9.5 6.5c-2.5 4.5-5.7 6.5-9.5 6.5S5 16.5 2.5 12zM12 9a3 3 0 1 1 0 6 3 3 0 0 1 0-6z",
    timer: "M12 6a7.5 7.5 0 1 1 0 15 7.5 7.5 0 0 1 0-15zM12 9.5V14M9.5 2.8h5",
    left: "M15 5l-7 7 7 7",
    right: "M9 5l7 7-7 7",
    minimize: "M5 12h14",
    maximize: "M6 6h12v12H6z",
  };
  const FILLED = {
    "heart-full": LINES.heart,
    more: "M5 10.3a1.7 1.7 0 1 1 0 3.4 1.7 1.7 0 0 1 0-3.4zM12 10.3a1.7 1.7 0 1 1 0 3.4 1.7 1.7 0 0 1 0-3.4zM19 10.3a1.7 1.7 0 1 1 0 3.4 1.7 1.7 0 0 1 0-3.4z",
  };
  const icon = (name, size = 16, style = "") =>
    `<svg class="ic${FILLED[name] ? " full" : ""}" viewBox="0 0 24 24" width="${size}" height="${size}" style="${style}" aria-hidden="true"><path d="${FILLED[name] || LINES[name]}"/></svg>`;

  const clock = (seconds) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
  const act = (what, arg) => `data-act="${what}"${arg === undefined ? "" : ` data-arg="${arg}"`}`;
  const picture = (track, extra = "") => `<img src="${covers[track.cover].url}" alt="" decoding="sync" draggable="false" ${extra}>`;

  // What `Theme` offers, as CSS variables.
  const inks = (look, p) => ({
    "--accent": css(p.accent),
    "--accent-hot": css(brighter(p.accent, 0.12)),
    "--on-accent": css(p.onAccent),
    "--second": css(p.second),
    "--bg": css(p.background),
    "--fade": css(p.fade),
    "--text": css(p.text),
    "--surface": css(p.text, 0.06),
    "--hover": css(p.text, 0.11),
    "--line": css(p.text, 0.14),
    "--dim": css(p.text, 0.62),
    "--glow": css(mix(p.background, p.accent, 0.72)),
    "--shell": css(mix(p.background, p.text, 0.8)),
    "--shell-dark": css(darker(mix(p.background, p.text, 0.8), 0.35)),
    "--radius": `${look.window.radius}px`,
    "--small-radius": `${Math.min(look.window.radius, 10)}px`,
    "--scale": look.text.size / 100,
    "--font": YM.fontStack(look.text.font),
  });

  const iconButton = (name, label, what, { arg, size = 36, inner = size * 0.45, active, filled, off } = {}) =>
    `<button type="button" class="ib${filled ? " filled" : ""}${active ? " active" : ""}" ${act(what, arg)} aria-label="${label}" title="${label}" style="--s:${size}px"${off ? " disabled" : ""}>${icon(name, inner)}</button>`;
  const chip = (text, what, arg, active) =>
    `<button type="button" class="chip" ${act(what, arg)} aria-pressed="${!!active}">${text}</button>`;
  const cover = (track, size, look, round) => {
    const themed = look?.player.cover_shape;
    const radius = round || themed === "round" ? "50%" : themed === "square" ? "0" : `min(var(--radius), ${size / 8}px)`;
    return `<span class="cover" style="width:${size}px;height:${size}px;border-radius:${radius}">${picture(track)}</span>`;
  };

  // The played part is as wide as `--at` or `--volume` says, set by main.js.
  const bar = (kind, look, label, max) => `
    <div class="bar ${look}" data-bar="${kind}">
      <i class="rest"></i>${look === "wavy" ? '<i class="played"><canvas data-draw="squiggle"></canvas></i>' : '<i class="played"></i>'}<i class="knob"></i>
      <input type="range" min="0" max="${max}" step="1" data-range="${kind}" aria-label="${label}">
    </div>`;

  // ---- Playback controls ---------------------------------------------------------

  const like = (s) => {
    const on = s.liked.has(s.track);
    return iconButton(on ? "heart-full" : "heart", on ? "Bỏ thích" : "Thích", "like", { active: on });
  };

  const transport = (s, look, size) => {
    const zoom = look.player.button_size / 100, p = look.player;
    const again = ["Lặp lại: tắt", "Lặp lại: tất cả", "Lặp lại: một bài"][s.repeat];
    return `<div class="transport">
      ${p.shuffle ? iconButton("shuffle", "Trộn bài", "shuffle", { size: 34 * zoom, active: s.shuffle }) : ""}
      ${iconButton("previous", "Bài trước", "previous", { size: 36 * zoom })}
      ${iconButton(s.playing ? "pause" : "play", s.playing ? "Tạm dừng" : "Phát", "toggle", { size, filled: true })}
      ${iconButton("next", "Bài tiếp", "next", { size: 36 * zoom })}
      ${p.repeat ? iconButton(s.repeat === 2 ? "repeat-one" : "repeat", again, "repeat", { size: 34 * zoom, active: s.repeat }) : ""}
    </div>`;
  };

  const progress = (s, look) => `<div class="progress"><span data-time></span>
    ${bar("position", look.player.progress, "Vị trí phát", YM.tracks[s.track].length)}
    <span>${clock(YM.tracks[s.track].length)}</span></div>`;

  const extras = (s, look) => `<div class="extras">
    ${s.sleep ? `<span class="sleep">Tắt sau ${s.sleep}:00</span>` : ""}
    ${look.player.timer ? iconButton("timer", "Hẹn giờ tắt", "timer", { active: s.sleep }) : ""}
    ${look.player.volume ? iconButton(s.volume ? "volume" : "mute", "Tắt tiếng", "mute") + `<div class="loud">${bar("volume", "thin", "Âm lượng", 100)}</div>` : ""}
    ${look.player.queue ? iconButton("queue", "Hàng đợi", "queue", { active: s.queueOpen }) : ""}</div>`;

  const playerBar = (s, look) => {
    const low = look.window.compact_bar, track = YM.tracks[s.track], zoom = look.player.button_size / 100;
    return `<footer class="playerbar${low ? " low" : ""}">
      ${look.wave.bar ? '<canvas class="wave" data-wave="bar"></canvas>' : ""}
      ${low ? `<div class="edge">${bar("position", "thin", "Vị trí phát", track.length)}</div>` : ""}
      <div class="now">
        <button type="button" class="plain" ${act("go", "player")} aria-label="Mở trang Đang phát">${cover(track, low ? 40 : 64, look)}</button>
        <div class="words"><b>${track.title}</b><span>${track.artist}</span></div>
        ${look.player.like ? like(s) : ""}
      </div>
      <div class="middle">${transport(s, look, Math.round((low ? 36 : 40) * zoom))}${low ? "" : progress(s, look)}</div>
      ${extras(s, look)}</footer>`;
  };

  // ---- The player page -----------------------------------------------------------

  const backdrop = (look, className = "") => `<div class="backdrop ${className}" data-kind="${look.background.kind}" style="--angle:${look.background.angle}deg">
    ${["cover", "picture"].includes(look.background.kind) ? `<canvas data-draw="scene"></canvas><i style="opacity:${look.background.dim / 100}"></i>` : ""}</div>`;

  const cassette = (s) => {
    const track = YM.tracks[s.track];
    const hub = `<div class="reel"><i></i><canvas class="spin slow" data-draw="reel"></canvas></div>`;
    return `<div class="cassette"><u></u><u></u><u></u><u></u>
      <div class="paper"><b>${track.title}</b><i></i><i></i><div class="hole">${hub}${hub}</div><span>${track.artist}</span></div>
      <div class="foot"><u></u><u></u><u></u><u></u></div></div>`;
  };

  // A record of the given size in CSS pixels.
  const disc = (track, size, playing) => {
    const label = Math.round(size * 0.46);
    return `<div class="disc" style="width:${size}px;height:${size}px;--label:${label}px"><canvas data-draw="record"></canvas>
      <span class="label">${picture(track, 'class="spin"')}</span><i class="pin"></i>
      <canvas class="arm" data-draw="tonearm" data-playing="${playing ? 1 : ""}"></canvas></div>`;
  };

  // What fills the middle, once its room is known.
  const artwork = (s, look, width, height, small) => {
    const p = look.player, track = YM.tracks[s.track], ring = look.wave.player && look.wave.style === "ring";
    const fit = (least) => Math.max(least, Math.floor((Math.min(width, height) * p.cover_size) / 100 / 24) * 24);
    const spot = (size, inner) =>
      `<div class="spot" style="width:${size}px;height:${size}px">${ring ? '<canvas class="wave" data-wave="ring"></canvas>' : ""}${inner}</div>`;
    if (p.layout === "cover") {
      const size = fit(120);
      return spot(size, cover(track, ring ? Math.round(size * (p.cover_shape === "round" ? 0.74 : 0.56)) : size, look));
    }
    if (p.layout === "vinyl") {
      const size = fit(160);
      return spot(size, disc(track, ring ? Math.round(size * 0.75) : size, s.playing));
    }
    if (p.layout === "cassette") {
      const w = Math.max(200, (Math.min(width, height * 1.55, 640) * p.cover_size) / 100);
      return `<div style="width:${w}px;height:${w / 1.55}px">${cassette(s)}</div>`;
    }
    if (p.layout === "minimal") {
      const size = (track.title.length > 40 ? 36 : 54) * (width < 500 ? 0.6 : 1);
      return `<div class="minimal"><span>${track.artist}</span><b style="--size:${size}px">${track.title}</b><time data-time></time></div>`;
    }
    const aside = small ? 96 : 220;
    return `<div class="lyrics${small ? " small" : ""}"><div style="width:${aside}px">${cover(track, aside, look)}<b>${track.title}</b><span>${track.artist}</span></div>
      <p tabindex="0" aria-label="Lời bài hát">${YM.lyrics}<small>Lời tự viết cho trang này.</small></p></div>`;
  };

  const playerPage = (s, look, small) => {
    const p = look.player, track = YM.tracks[s.track], main = Math.round((48 * p.button_size) / 100);
    const titled = p.layout === "cover" || p.layout === "vinyl";
    const waves = look.wave.player && (look.wave.style !== "ring" || !titled);
    return `<section class="player ${p.controls}${small ? " small" : ""}">
      ${small || !look.background.everywhere ? backdrop(look) : ""}
      ${waves ? '<canvas class="wave" data-wave="player"></canvas>' : ""}
      <div class="art"></div>
      ${titled ? `<b class="title">${track.title}</b><span class="artist">${track.artist}</span>` : ""}
      ${progress(s, look)}
      <div class="controls" style="height:${main + 4}px">${transport(s, look, main)}
        ${small ? "" : extras(s, look)}${p.like && !small ? `<div class="heart">${like(s)}</div>` : ""}</div>
    </section>`;
  };

  // ---- Lists ----------------------------------------------------------------------

  const row = (s, index) => {
    const track = YM.tracks[index];
    return `<li class="${index === s.track ? "current" : ""}"><button type="button" class="hit" ${act("play", index)} aria-label="Phát ${track.title}, ${track.artist}"></button>
      ${cover(track, 44)}<div class="words"><b>${track.title}</b><span>${track.artist}</span></div><time>${clock(track.length)}</time>
      ${iconButton("more", "Thao tác khác", "more", { arg: index, size: 32 })}</li>`;
  };
  const card = (title, subtitle, track, what, arg, playing) => `<li class="card${playing ? " current" : ""}">
    <button type="button" class="hit" ${act(what, arg)} aria-label="${title}, ${subtitle}"></button>${cover(track, 148)}<b>${title}</b><span>${subtitle}</span></li>`;
  const listCard = (list, i) => card(list.title, `Playlist • ${list.tracks.length} bài`, YM.tracks[list.cover], "open", i);

  const found = (s) => {
    const wanted = s.search.trim().toLowerCase();
    const all = YM.tracks.map((t, i) => [t, i]).filter(([t]) => `${t.title} ${t.artist}`.toLowerCase().includes(wanted));
    return all.length ? all.map(([, i]) => row(s, i)).join("") : '<li class="empty">Không có bài mẫu nào khớp.</li>';
  };

  const browse = (s) => {
    if (s.section === "home") {
      return `<header><h3>Trang chủ</h3></header><div class="rows" tabindex="-1"><h4>Nghe lại</h4>
        <ul class="cards">${YM.lists.map(listCard).join("")}${card(YM.tracks[3].title, YM.tracks[3].artist, YM.tracks[3], "play", 3, s.track === 3)}</ul>
        <h4>Bài hát</h4><ul>${YM.tracks.map((_, i) => row(s, i)).join("")}</ul></div>`;
    }
    if (s.section === "search") {
      return `<header><label class="field"><input type="search" data-search placeholder="Tìm bài hát, album, nghệ sĩ…" aria-label="Tìm trong các bài mẫu" value="${s.search.replace(/[&"<]/g, (c) => `&#${c.charCodeAt()};`)}"></label></header>
        <div class="rows"><ul data-found>${found(s)}</ul></div>`;
    }
    if (s.section === "library") {
      const tabs = ["Playlist", "Bài hát", "Album", "Nghệ sĩ", "Lịch sử"].map((name, i) => chip(name, "tab", i, s.tab === i)).join("");
      const lists = `<ul class="cards">${YM.lists.map(listCard).join("")}</ul>`, songs = `<ul>${YM.tracks.map((_, i) => row(s, i)).join("")}</ul>`;
      return `<header>${tabs}</header><div class="rows">${[lists, songs][s.tab] || '<p class="empty">Bản xem thử chỉ có vài playlist và bài hát mẫu.</p>'}</div>`;
    }
    const list = YM.lists[s.list], current = s.from === s.list, playing = current && s.playing;
    return `<header>${iconButton("back", "Quay lại", "back")}</header><div class="rows"><div class="head">${cover(YM.tracks[list.cover], 168)}
      <div><h3>${list.title}</h3><span>Playlist • ${list.tracks.length} bài hát</span><div>
        ${iconButton(playing ? "pause" : "play", playing ? "Tạm dừng" : "Phát tất cả", "list", { size: 44, filled: true })}
        ${chip("Phát từ đầu", "list-start")}${chip("Trộn bài", "list-shuffled", undefined, current && s.shuffle)}</div></div></div>
      <ul>${list.tracks.map((i) => row(s, i)).join("")}</ul></div>`;
  };

  const queue = (s) => `<aside class="queue"><header><b>Hàng đợi</b>${iconButton("close", "Đóng hàng đợi", "queue", { size: 32, inner: 12 })}</header>
    <ul>${s.queue.map((index, at) => `<li class="${at === s.at ? "current" : ""}"><button type="button" class="hit" ${act("jump", at)} aria-label="Phát ${YM.tracks[index].title}"></button>
      ${cover(YM.tracks[index], 40)}<div class="words"><b>${YM.tracks[index].title}</b><span>${YM.tracks[index].artist}</span></div><time>${clock(YM.tracks[index].length)}</time>
      ${at === s.at ? "" : `<button type="button" class="ib out" style="--s:28px" ${act("remove", at)} aria-label="Bỏ ${YM.tracks[index].title} khỏi hàng đợi">${icon("close", 11)}</button>`}</li>`).join("")}</ul></aside>`;

  // ---- The window -------------------------------------------------------------------

  const mainWindow = (s, look) => {
    const nav = (name, text, what, arg, active) =>
      `<button type="button" class="nav" ${act(what, arg)} ${active ? 'aria-current="page"' : ""} ${look.window.icons_only ? `aria-label="${text}" title="${text}"` : ""}>${icon(name, 17)}<span>${text}</span></button>`;
    const page = (name, text, section) => nav(name, text, "go", section, s.section === section || (section === "library" && s.section === "detail"));
    const track = YM.tracks[s.track];
    return `${look.background.everywhere ? backdrop(look, "whole") : ""}
      <div class="titlebar"><i></i><span>${track.title} - ${track.artist}</span>${icon("minimize", 13)}${icon("maximize", 12)}${icon("close", 13)}</div>
      <div class="body"><nav class="side${look.window.icons_only ? " narrow" : ""}" aria-label="Thanh bên của app">
        ${page("home", "Trang chủ", "home")}${page("search", "Tìm kiếm", "search")}${page("library", "Thư viện", "library")}
        ${page("music", "Đang phát", "player")}${nav("sound", "Playstyle", "elsewhere", "playstyle")}${nav("palette", "Giao diện", "elsewhere", "look")}
        <div class="gap"></div>${nav("widget", "Widget nổi", "elsewhere", "widget")}${nav("globe", "Ngôn ngữ", "elsewhere", "language")}${nav("person", "Tài khoản", "elsewhere", "account")}</nav>
        <div class="content">${s.section === "player" ? playerPage(s, look, false) : `<section class="browse">${browse(s)}</section>`}
          ${s.notice ? `<div class="notice">${s.notice}</div>` : ""}</div>
        ${s.queueOpen ? queue(s) : ""}</div>
      ${s.section === "player" ? "" : playerBar(s, look)}`;
  };

  // ---- A theme on a card ------------------------------------------------------------

  const miniature = (look, p, track) => {
    const w = look.wave, titled = ["cover", "vinyl"].includes(look.player.layout), high = titled ? 54 : 68;
    const ring = w.player && w.style === "ring" && titled;
    const size = Math.round((high * look.player.cover_size) / 100), shape = look.player.cover_shape;
    const art = (side) => `<span class="cover" style="width:${side}px;height:${side}px;border-radius:${shape === "round" ? "50%" : shape === "square" ? 0 : Math.min(look.window.radius, side / 8) + "px"}">${picture(track)}</span>`;
    const inside = {
      cover: () => art(ring ? Math.round(size * (shape === "round" ? 0.74 : 0.56)) : size),
      vinyl: () => disc(track, ring ? Math.round(size * 0.75) : size, true),
      cassette: () => `<div class="tape" style="height:${size}px;width:${size * 1.55}px"><div><i></i><span><canvas data-draw="reel"></canvas><canvas data-draw="reel"></canvas></span></div><i></i></div>`,
      minimal: () => `<div class="mini-words"><span>${track.artist}</span><b>${track.title}</b><time>1:23</time></div>`,
      lyrics: () => `${art(48)}<div class="mini-lines">${[75, 95, 60, 85, 50].map((l) => `<i style="width:${l}%"></i>`).join("")}</div>`,
    }[look.player.layout]();
    return `<div class="mini ${look.player.controls} ${look.player.layout}">${backdrop(look)}
      ${w.player && !ring ? `<canvas class="wave" data-wave="mini"></canvas>` : ""}
      <div class="mini-art" style="height:${high}px">${ring ? `<canvas class="wave ring" data-wave="mini-ring" style="width:${size}px;height:${size}px"></canvas>` : ""}${inside}</div>
      ${titled ? `<b class="mini-title">${track.title}</b>` : ""}
      <div class="mini-bar ${look.player.progress}"><i class="rest"></i><i class="played">${look.player.progress === "wavy" ? '<canvas data-draw="squiggle" data-thick="2"></canvas>' : ""}</i></div>
      <div class="mini-keys">${icon("previous", 10)}<span>${icon("play", 9)}</span>${icon("next", 10)}</div></div>`;
  };

  // ---- Drawing what was laid out -------------------------------------------------------

  const userPicture = (s, kind) => s.pictures[kind] || null;

  // Fills every still canvas below `root`. `ratio` is real pixels per CSS pixel there.
  const fill = (root, look, p, s, kind, ratio) => {
    for (const canvas of root.querySelectorAll("canvas[data-draw]")) {
      const [w, h] = [canvas.clientWidth, canvas.clientHeight];
      if (!w || !h) continue;
      switch (canvas.dataset.draw) {
        case "scene": {
          const own = look.background.kind === "picture" ? userPicture(s, kind) : null;
          const name = YM.tracks[s.track].cover;
          if (look.background.kind === "picture" && !own) break;
          YM.copy(canvas, YM.scene(own ? own.id : name, own ? own.picture : covers[name].picture, w, h, look.background.blur));
          break;
        }
        case "record": YM.copy(canvas, YM.record(w * ratio)); break;
        case "tonearm": YM.tonearm(canvas, w, !!canvas.dataset.playing, ratio); break;
        case "reel": YM.reel(canvas, w, ratio); break;
        case "squiggle": YM.squiggle(canvas, w, h, Number(canvas.dataset.thick || 3), p.accent, ratio); break;
      }
    }
  };

  // Where waves are. Those of the player swing around the artwork or stand below it.
  const placeWaves = (root, look) => {
    const kind = look.wave.style === "ring" ? "flow" : look.wave.style, middle = kind === "mirror" || kind === "line";
    const low = root.querySelector('[data-wave="bar"]');
    if (low) {
      const all = low.parentElement.clientHeight, high = Math.round((all * look.wave.height) / 100);
      low.style.height = `${high}px`;
      low.style.top = `${Math.round(middle ? (all - high) / 2 : all - high)}px`;
    }
    const page = root.querySelector(".player"), wave = page?.querySelector('[data-wave="player"]');
    if (!wave) return;
    const art = page.querySelector(".art");
    const room = middle ? art.offsetHeight : page.clientHeight * 0.6, high = Math.round((room * look.wave.height) / 100);
    wave.style.height = `${high}px`;
    wave.style.top = `${Math.round(middle ? art.offsetTop + (art.offsetHeight - high) / 2 : page.clientHeight - high)}px`;
  };

  // One frame of every wave below `root`.
  const drawWaves = (root, look, p, spectrum, ratio) => {
    for (const canvas of root.querySelectorAll("canvas[data-wave]")) {
      const ring = canvas.dataset.wave === "ring", flat = look.wave.style === "ring" ? "flow" : look.wave.style;
      YM.wave(canvas, {
        style: ring ? "ring" : flat, width: canvas.clientWidth, height: canvas.clientHeight, ratio,
        bands: spectrum.bands.map((b) => Math.min(1, (b * look.wave.sensitivity) / 100)), phase: spectrum.phase,
        colors: p.wave, opacity: look.wave.opacity / 100, tall: look.wave.height / 100,
      });
    }
  };

  // The waves on a card, which stand still.
  const stillWaves = (root, look, p, ratio) => {
    const w = look.wave, still = { ratio, bands: YM.EXAMPLE, phase: 1.7, colors: p.wave, opacity: w.opacity / 100, tall: w.height / 100 };
    for (const canvas of root.querySelectorAll("canvas[data-wave]")) {
      if (canvas.dataset.wave === "mini") {
        const kind = w.style === "ring" ? "flow" : w.style, middle = kind === "mirror" || kind === "line";
        const art = root.querySelector(".mini-art"), high = Math.round(((middle ? art.offsetHeight : 114 * 0.6) * w.height) / 100);
        canvas.style.height = `${high}px`;
        canvas.style.top = `${Math.round(middle ? 9 + (art.offsetHeight - high) / 2 : 114 - high)}px`;
      }
      YM.wave(canvas, { ...still, style: canvas.dataset.wave === "mini-ring" ? "ring" : w.style === "ring" ? "flow" : w.style, width: canvas.clientWidth, height: canvas.clientHeight });
    }
  };

  Object.assign(YM, {
    icon, clock, inks, bar, disc, cover, picture, act, backdrop, artwork, playerPage, mainWindow, miniature, found, fill, placeWaves, drawWaves, stillWaves,
  });
}
