// What the page remembers, what buttons do, and when things are drawn again.
"use strict";
{
  const { clamp } = YM;
  const $ = (id) => document.getElementById(id);
  const studio = $("studio"), root = document.documentElement;
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

  const s = {
    kind: "look", // or "widget"
    look: structuredClone(YM.themes[1]),
    widget: structuredClone(YM.widgets[1]),
    group: { look: "wave", widget: "layout" },
    whole: false, // small screens: the whole window instead of only the player
    pictures: { look: null, widget: null },

    track: 0, playing: !calm.matches, position: 83, turned: 0,
    liked: new Set([2]), shuffle: false, repeat: 1, volume: 70, before: 70, sleep: 0,
    queue: [0, 1, 2, 3, 4, 5], at: 0, queueOpen: false,
    section: "player", tab: 0, list: 0, from: null, search: "", notice: "", menu: null,

    shown: true, // the widget
    sizes: {}, // by style, where the widget was dragged to another
    place: null,
  };

  const cover = () => YM.covers[YM.tracks[s.track].cover].color;
  const colors = (kind) => YM.palette(s[kind], cover());
  const sounds = { look: new YM.Spectrum(), widget: new YM.Spectrum() };
  const saved = (kind) => (kind === "look" ? YM.themes : YM.widgets);
  const original = (kind) => saved(kind).find((t) => t.name === s[kind].name);

  // ---- Drawing ----------------------------------------------------------------------

  const app = $("app"), frame = $("frame"), stage = $("stage"), holder = $("holder");
  let scale = 1, zoom = 1;
  const sharp = () => Math.min(devicePixelRatio || 1, 2);
  const narrow = () => frame.clientWidth < 640;

  // Puts new contents in place, without losing focus or where a list was scrolled to.
  const replace = (box, html) => {
    const now = document.activeElement, inside = box.contains(now) ? now : null;
    const name = inside && ["act", "arg", "range", "search"].filter((k) => k in inside.dataset).map((k) => `[data-${k}="${inside.dataset[k]}"]`).join("");
    const caret = inside && "search" in inside.dataset ? inside.selectionStart : null;
    const at = [...box.querySelectorAll(".rows, .queue ul, .lyrics p")].map((e) => e.scrollTop);
    box.innerHTML = html;
    [...box.querySelectorAll(".rows, .queue ul, .lyrics p")].forEach((e, i) => (e.scrollTop = at[i] || 0));
    const next = name && box.querySelector(name);
    if (next) {
      next.focus({ preventScroll: true });
      if (caret !== null) next.setSelectionRange(caret, caret);
    } else if (inside) box.focus({ preventScroll: true });
  };

  const still = () => calm.matches;
  const spectrumOf = (kind) => (still() ? { bands: YM.EXAMPLE, phase: 1.7 } : sounds[kind]);

  const drawWindow = () => {
    const look = s.look, p = colors("look"), room = frame.clientWidth, small = narrow() && !s.whole;
    if (!room) return;
    const most = innerHeight - ($("cards").offsetHeight || 170) - 96;
    let width, height;
    if (small) {
      width = room;
      height = clamp(room * 0.95, 290, Math.max(290, Math.min(innerHeight * 0.45, 440)));
      scale = 1;
    } else {
      width = narrow() ? 900 : clamp(room, 940, 1120);
      scale = room / width;
      height = narrow() ? 590 : clamp(most / scale, 590, (width * 722) / 1120);
    }
    frame.style.height = `${height * scale}px`;
    studio.style.setProperty("--seen", frame.style.height);
    $("view").hidden = !narrow();
    app.style.cssText = Object.entries(YM.inks(look, p)).map(([k, v]) => `${k}:${v}`).join(";")
      + `;width:${width}px;height:${height}px;transform:scale(${scale});--turn:${-s.turned.toFixed(3)}s`;
    app.className = `app${small ? " alone" : ""}${s.playing && !still() ? " playing" : ""}`;
    replace(app, (small ? YM.playerPage(s, look, true) : YM.mainWindow(s, look)) + menu());
    const art = app.querySelector(".art"), ratio = scale * sharp();
    if (art) art.innerHTML = YM.artwork(s, look, art.clientWidth, art.clientHeight, small);
    YM.fill(app, look, p, s, "look", ratio);
    YM.placeWaves(app, look);
    YM.drawWaves(app, look, p, spectrumOf("look"), ratio);
    for (const slider of app.querySelectorAll('[data-range="volume"]')) slider.value = s.volume;
    app.style.setProperty("--volume", s.volume / 100);
    tell();
  };

  const menu = () => s.menu ? `<div class="menu" role="menu" style="left:${s.menu.x}px;top:${s.menu.y}px">${s.menu.items.map(([text, what, arg]) =>
    `<button type="button" role="menuitem" ${YM.act(what, arg)}>${text}</button>`).join("")}</div>` : "";

  const sizeOf = (card) => s.sizes[card.name] || card.window;

  const drawWidget = () => {
    const { width, height } = sizeOf(s.widget), p = colors("widget");
    const [w, h] = [stage.clientWidth, stage.clientHeight];
    if (!w) return;
    studio.style.setProperty("--seen", `${$("desk").offsetHeight}px`);
    zoom = Math.min(1, (w - 24) / width, (h - 24) / height);
    s.place ||= { x: 0.5, y: 0.5 };
    const [left, top] = [(w - width * zoom) * s.place.x, (h - height * zoom) * s.place.y];
    holder.hidden = !s.shown;
    $("gone").hidden = s.shown;
    $("widget-size").textContent = `${width} × ${height}${zoom < 1 ? `, đang thu còn ${Math.round(zoom * 100)}%` : ""}`;
    if (!s.shown) return;
    holder.style.cssText = `left:${left}px;top:${top}px;width:${width}px;height:${height}px;transform:scale(${zoom});--turn:${-s.turned.toFixed(3)}s`;
    holder.className = s.playing && !still() ? "playing" : "";
    replace($("widget"), YM.widgetView(s.widget, p, s, { width, height, live: true }));
    YM.fill($("widget"), asPictured(s.widget), p, s, "widget", zoom * sharp());
    YM.drawWaves($("widget"), s.widget, p, spectrumOf("widget"), zoom * sharp());
    tell();
  };

  // The layout with the cover behind everything shows it whatever the background is.
  const asPictured = (card) => card.layout === "backdrop" && card.background.kind !== "picture"
    ? { ...card, background: { ...card.background, kind: "cover" } } : card;

  // The page wears the theme as well, but keeps its text readable.
  const dress = () => {
    const look = s.look, p = colors("look"), readable = { ...p, text: p.readable };
    for (const [name, value] of Object.entries(YM.inks({ ...look, text: { ...look.text, size: 100 } }, readable))) root.style.setProperty(name, value);
    root.style.colorScheme = p.readable[0] > 100 ? "dark" : "light";
    document.querySelector('meta[name="theme-color"]').content = YM.hex(p.background);
    const behind = { ...look, background: { ...look.background, blur: Math.max(look.background.blur, 40), dim: Math.max(look.background.dim, 68) } };
    $("sky").innerHTML = YM.backdrop(behind);
    YM.fill($("sky"), behind, p, s, "look", 1);
  };

  const drawCards = () => {
    const kind = s.kind, box = $("cards"), all = saved(kind), track = YM.tracks[s.track];
    const looks = all.map((card) => [card, YM.palette(card, cover())]);
    replace(box, looks.map(([card, p], i) => {
      const inside = kind === "look" ? YM.miniature(card, p, track) : "";
      const vars = Object.entries(YM.inks(card, p)).map(([k, v]) => `${k}:${v}`).join(";").replaceAll('"', "'");
      return `<li><button type="button" class="look${kind === "widget" ? " floats" : ""}" ${YM.act("choose", i)} aria-label="${card.name}" aria-pressed="${card.name === s[kind].name}">
        <span class="shot" style="${vars}">${inside}</span><span class="tag">${card.name}</span></button></li>`;
    }).join(""));
    looks.forEach(([card, p], i) => {
      const shot = box.children[i].querySelector(".shot");
      if (kind === "widget") {
        const { width, height } = card.window, fit = Math.min(1, 168 / width, 100 / height);
        shot.innerHTML = `<div style="width:${width * fit}px;height:${height * fit}px"><div style="transform:scale(${fit});transform-origin:0 0">${YM.widgetView(card, p, s, { width, height })}</div></div>`;
        const ratio = fit * sharp();
        YM.fill(shot, asPictured(card), p, s, "widget", ratio);
        YM.stillWaves(shot, card, p, ratio);
      } else {
        YM.fill(shot, card, p, s, "look", sharp());
        YM.stillWaves(shot, card, p, sharp());
      }
    });
  };

  // Only what follows the music: where it is and how loud it is.
  const tell = () => {
    const long = YM.tracks[s.track].length, time = YM.clock(s.position);
    studio.style.setProperty("--at", (s.position / long).toFixed(4));
    for (const text of studio.querySelectorAll("[data-time]")) if (text.textContent !== time) text.textContent = time;
    for (const slider of studio.querySelectorAll('[data-range="position"]')) {
      if (!slider.matches(":active")) slider.value = s.position;
      slider.setAttribute("aria-valuetext", time);
    }
  };

  const wanted = new Set();
  let asked = 0;
  // Draws at most once a frame, however much has changed.
  const redraw = (...parts) => {
    parts.forEach((p) => wanted.add(p));
    asked ||= requestAnimationFrame(() => {
      asked = 0;
      const now = new Set(wanted);
      wanted.clear();
      if (now.has("page")) dress();
      if (now.has("cards")) drawCards();
      if (now.has("view")) s.kind === "look" ? drawWindow() : drawWidget();
      if (now.has("panel")) for (const p of Object.values(panels)) p.sync();
    });
  };

  // ---- The settings beside it -----------------------------------------------------------

  // Shows a place where a change can be seen.
  const see = (where) => {
    if (where === "player") s.section = "player";
    if (where === "bar" && s.section === "player") s.section = "home";
    if (where === "bar" || where === "window") s.whole = true;
    if (where === "player") s.whole = s.whole && !narrow();
    if (where === "waves" && s.look.wave.player && !s.look.wave.bar) s.section = "player";
    if (where === "backdrop" && !s.look.background.everywhere) s.section = "player";
  };

  const status = () => {
    const draft = s[s.kind], first = original(s.kind);
    $("restore").hidden = !first || same(first, draft);
    if (document.activeElement !== $("name")) $("name").value = draft.name;
    $("name").setAttribute("aria-label", s.kind === "look" ? "Tên giao diện" : "Tên kiểu");
    $("folder").textContent = s.kind === "look" ? "%APPDATA%\\ytmr\\themes" : "%APPDATA%\\ytmr\\widgets";
    for (const button of $("cards").querySelectorAll(".look")) button.setAttribute("aria-pressed", saved(s.kind)[button.dataset.arg].name === draft.name);
    for (const button of $("view").children) button.setAttribute("aria-pressed", (button.dataset.arg === "whole") === s.whole);
  };

  const panels = {};
  for (const kind of ["look", "widget"]) {
    panels[kind] = YM.buildPanel(kind, {
      draft: () => s[kind],
      colors: () => colors(kind),
      choosePicture: (quiet) => {
        if (!quiet || !s.pictures[kind]) $("picture").click();
      },
      edited: (where) => {
        if (kind === "look") see(where);
        else if (where === "size") delete s.sizes[s.widget.name];
        else s.shown = true;
        status();
        redraw("view", ...(kind === "look" ? ["page"] : []));
      },
    });
    $("groups").append(...panels[kind].groups);
  }

  const showGroup = () => {
    const own = panels[s.kind].groups;
    for (const kind of ["look", "widget"]) for (const g of panels[kind].groups) g.hidden = g.id !== `${s.kind}-${s.group[s.kind]}`;
    $("tabs").replaceChildren(...own.map((g) => {
      const name = g.id.slice(s.kind.length + 1);
      return YM.el("button", { type: "button", class: "chip", "data-act": "group", "data-arg": name, "aria-pressed": s.group[s.kind] === name, "aria-controls": g.id }, g.dataset.title);
    }));
  };

  const showKind = () => {
    studio.dataset.kind = s.kind;
    for (const button of $("kinds").children) button.setAttribute("aria-pressed", button.dataset.arg === s.kind);
    $("cards").setAttribute("aria-label", s.kind === "look" ? "Giao diện có sẵn" : "Kiểu widget có sẵn");
    $("cards").scrollLeft = 0;
    s.menu = null;
    showGroup();
    drawCards();
    status();
    redraw("view", "panel");
  };

  // ---- What buttons do -------------------------------------------------------------------

  let noticeTimer;
  const notice = (text) => {
    s.notice = text;
    $("said").textContent = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => {
      s.notice = "";
      redraw("view");
    }, 4500);
  };

  const play = (track, position = 0) => {
    const other = track !== s.track;
    s.track = track;
    s.position = position;
    if (other) redraw("page", "cards", "panel");
  };
  const mixed = (list) => {
    const out = [...list];
    for (let i = out.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [out[i], out[j]] = [out[j], out[i]];
    }
    return out;
  };
  const playList = (shuffled) => {
    const { tracks } = YM.lists[s.list];
    s.queue = shuffled ? mixed(tracks) : [...tracks];
    s.shuffle = shuffled;
    s.from = s.list;
    s.at = 0;
    s.playing = true;
    play(s.queue[0]);
  };
  const jump = (by, own) => {
    if (own && s.repeat === 2) return play(s.track);
    let next = s.at + by;
    if (s.shuffle && by > 0 && s.queue.length > 1) {
      do next = Math.floor(Math.random() * s.queue.length); while (next === s.at);
    }
    s.at = (next + s.queue.length) % s.queue.length;
    play(s.queue[s.at]);
  };
  const openMenu = (button, items) => {
    const at = button.getBoundingClientRect(), box = app.getBoundingClientRect();
    s.menu = {
      x: clamp((at.right - box.left) / scale - 220, 8, app.clientWidth - 228),
      y: clamp((at.top - box.top) / scale - (items.length * 34 + 14), 8, app.clientHeight),
      items, from: button.dataset.act,
    };
  };

  const ACTS = {
    toggle: () => (s.playing = !s.playing),
    next: () => jump(1),
    previous: () => (s.position > 5 ? play(s.track) : jump(-1)),
    shuffle: () => (s.shuffle = !s.shuffle),
    repeat: () => (s.repeat = (s.repeat + 1) % 3),
    like: () => s.liked.delete(s.track) || s.liked.add(s.track),
    mute: () => {
      if (s.volume) s.before = s.volume;
      s.volume = s.volume ? 0 : s.before;
    },
    queue: () => (s.queueOpen = !s.queueOpen),
    jump: (at) => {
      s.at = Number(at);
      s.playing = true;
      play(s.queue[s.at]);
    },
    remove: (at) => {
      s.queue.splice(at, 1);
      if (at < s.at) s.at--;
    },
    timer: (_, button) => openMenu(button, [...[15, 30, 60].map((m) => [`Tắt nhạc sau ${m} phút`, "sleep", m]), ["Hủy hẹn giờ", "sleep", 0]]),
    sleep: (minutes) => (s.sleep = Number(minutes)),
    more: (index, button) => openMenu(button, [["Phát ngay", "play", index], ["Phát tiếp theo", "soon", index], ["Thêm vào cuối hàng đợi", "later", index]]),
    soon: (index) => {
      s.queue.splice(s.at + 1, 0, Number(index));
      notice("Đã thêm vào sau bài đang phát");
    },
    later: (index) => {
      s.queue.push(Number(index));
      notice("Đã thêm vào cuối hàng đợi");
    },
    play: (index) => {
      index = Number(index);
      if (!s.queue.includes(index)) s.queue.splice(s.at + 1, 0, index);
      s.at = s.queue.indexOf(index);
      s.playing = true;
      play(index);
    },
    list: () => (s.from === s.list ? (s.playing = !s.playing) : playList(false)),
    "list-start": () => playList(false),
    "list-shuffled": () => playList(true),
    open: (list) => {
      s.list = Number(list);
      s.section = "detail";
    },
    back: () => (s.section = "library"),
    go: (section) => (s.section = section),
    tab: (tab) => (s.tab = Number(tab)),
    elsewhere: (what) => {
      if (what === "look" || what === "widget") return kindOf(what);
      notice({
        playstyle: "Playstyle chỉnh tiếng, mà bản xem thử không có tiếng. Có danh sách ở phần dưới trang.",
        language: "App có tiếng Việt, Anh, Nhật, Hàn và Tây Ban Nha.",
        account: "Trong app, bạn đăng nhập ở đây bằng trang của Google.",
      }[what]);
    },
    "open-app": () => kindOf("look"),
    hide: () => (s.shown = false),
    unhide: () => (s.shown = true),
    kind: (kind) => kindOf(kind),
    view: (view) => (s.whole = view === "whole"),
    group: (name) => {
      s.group[s.kind] = name;
      showGroup();
      $("tabs").querySelector('[aria-pressed="true"]').focus({ preventScroll: true });
    },
    choose: (index) => {
      const card = structuredClone(saved(s.kind)[index]);
      s[s.kind] = card;
      s.shown = true;
      if (s.kind === "look") s.section = "player";
      redraw("page", "panel");
    },
    restore: () => {
      delete s.sizes[s[s.kind].name];
      s[s.kind] = structuredClone(original(s.kind));
      redraw("page", "panel");
      $("name").focus({ preventScroll: true });
    },
    download: () => {
      const link = document.createElement("a");
      const plain = s[s.kind].name.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/gi, "d").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
      link.href = URL.createObjectURL(new Blob([YM.toml(s[s.kind])], { type: "application/toml" }));
      link.download = `${plain || "cua-toi"}.toml`;
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    },
  };

  const kindOf = (kind) => {
    if (s.kind === kind) return;
    s.kind = kind;
    showKind();
  };

  studio.addEventListener("click", (event) => {
    const button = event.target.closest("[data-act]");
    const open = s.menu;
    s.menu = null;
    if (!button) {
      if (open) redraw("view");
      return;
    }
    // The same button closes its menu again.
    if (!(open && open.from === button.dataset.act)) ACTS[button.dataset.act](button.dataset.arg, button);
    status();
    redraw("view");
    if (s.menu) requestAnimationFrame(() => app.querySelector(".menu button")?.focus({ preventScroll: true }));
  });

  studio.addEventListener("input", ({ target }) => {
    if (target.dataset.range === "position") {
      s.position = Number(target.value);
      tell();
    } else if (target.dataset.range === "volume") {
      const silent = !s.volume;
      s.volume = Number(target.value);
      app.style.setProperty("--volume", s.volume / 100);
      if (silent !== !s.volume) redraw("view");
    } else if ("search" in target.dataset) {
      s.search = target.value;
      app.querySelector("[data-found]").innerHTML = YM.found(s);
    } else if (target === $("name")) {
      s[s.kind].name = target.value.trim().slice(0, 40) || original(s.kind)?.name || "Của tôi";
      status();
    }
  });
  $("name").addEventListener("blur", status);

  // A browser leaves a card where it is when only a part of it can be seen.
  $("cards").addEventListener("focusin", ({ target }) => {
    if (target.matches(":focus-visible")) target.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  app.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && s.menu) {
      const { from } = s.menu;
      s.menu = null;
      drawWindow();
      app.querySelector(`[data-act="${from}"]`)?.focus({ preventScroll: true });
    }
    const items = [...app.querySelectorAll(".menu button")], at = items.indexOf(document.activeElement);
    if (at >= 0 && /^Arrow(Up|Down)$/.test(event.key)) {
      event.preventDefault();
      items[(at + (event.key === "ArrowDown" ? 1 : items.length - 1)) % items.length].focus();
    }
  });

  $("picture").addEventListener("change", async ({ target }) => {
    const [file] = target.files, kind = s.kind;
    target.value = "";
    if (!file) return;
    try {
      const whole = await createImageBitmap(file), less = Math.min(1, 1600 / Math.max(whole.width, whole.height));
      const picture = document.createElement("canvas");
      picture.width = Math.max(1, Math.round(whole.width * less));
      picture.height = Math.max(1, Math.round(whole.height * less));
      picture.getContext("2d").drawImage(whole, 0, 0, picture.width, picture.height);
      s.pictures[kind] = { id: `own ${Date.now()}`, picture };
      s[kind].background.kind = "picture";
      $("picture-error").textContent = "";
      redraw("page", "view", "panel");
    } catch {
      $("picture-error").textContent = "Không mở được ảnh này. Hãy thử file JPG, PNG hoặc WebP.";
    }
  });

  // ---- Moving and resizing the widget --------------------------------------------------------

  let grab = null;
  holder.addEventListener("pointerdown", (event) => {
    const edge = event.target.dataset.edge;
    if (event.button || (!edge && event.target.closest("button, input"))) return;
    const { width, height } = sizeOf(s.widget);
    grab = { edge, x: event.clientX, y: event.clientY, width, height, left: holder.offsetLeft, top: holder.offsetTop };
    holder.setPointerCapture(event.pointerId);
  });
  const settle = (left, top, width, height) => {
    const room = [stage.clientWidth - width * zoom, stage.clientHeight - height * zoom];
    s.place = { x: room[0] > 0 ? clamp(left / room[0], 0, 1) : 0.5, y: room[1] > 0 ? clamp(top / room[1], 0, 1) : 0.5 };
  };
  holder.addEventListener("pointermove", (event) => {
    if (!grab) return;
    const [dx, dy] = [event.clientX - grab.x, event.clientY - grab.y];
    if (!grab.edge) settle(grab.left + dx, grab.top + dy, grab.width, grab.height);
    else {
      const from = (letter) => grab.edge.includes(letter);
      const wide = clamp(grab.width + ((from("e") ? dx : from("w") ? -dx : 0) / zoom), 200, Math.min(640, Math.max(200, stage.clientWidth - 24)));
      const high = clamp(grab.height + ((from("s") ? dy : from("n") ? -dy : 0) / zoom), 56, Math.min(480, Math.max(56, stage.clientHeight - 24)));
      const size = { width: Math.round(wide), height: Math.round(high) };
      s.sizes[s.widget.name] = size;
      settle(from("w") ? grab.left + (grab.width - size.width) * zoom : grab.left, from("n") ? grab.top + (grab.height - size.height) * zoom : grab.top, size.width, size.height);
    }
    redraw("view");
  });
  for (const end of ["pointerup", "pointercancel"]) holder.addEventListener(end, () => (grab = null));
  holder.addEventListener("dblclick", (event) => {
    if (event.target.closest("button, input")) return;
    delete s.sizes[s.widget.name];
    redraw("view");
  });
  holder.addEventListener("keydown", (event) => {
    if (event.target !== holder) return;
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key];
    if (!by) return;
    event.preventDefault();
    const size = { ...sizeOf(s.widget) };
    if (event.shiftKey) {
      size.width = clamp(size.width + by[0] * 10, 200, 640);
      size.height = clamp(size.height + by[1] * 10, 56, 480);
      s.sizes[s.widget.name] = { width: size.width, height: size.height };
    } else settle(holder.offsetLeft + by[0] * 12, holder.offsetTop + by[1] * 12, size.width, size.height);
    redraw("view");
  });

  // ---- Time ------------------------------------------------------------------------------------

  let last = 0, told = 0, drawn = 0, visible = true;
  const tick = (now) => {
    requestAnimationFrame(tick);
    const passed = Math.min((now - last) / 1000, 0.2);
    last = now;
    if (!visible) return;
    if (s.playing) {
      s.position += passed;
      s.turned = (s.turned + passed) % 1800;
      if (s.position >= YM.tracks[s.track].length) {
        jump(1, true);
        redraw("view");
      }
      if (now - told > 200) {
        told = now;
        tell();
      }
    }
    const kind = s.kind, sound = sounds[kind], box = kind === "look" ? app : $("widget");
    // As often as in the app.
    const pause = kind === "look" ? 40 : 50;
    if (still() || now - drawn < pause || !box.querySelector("[data-wave]") || (!s.playing && sound.rests)) return;
    const seconds = Math.min((now - drawn) / 1000, 0.2);
    drawn = now;
    const heard = s.playing ? YM.imagined(s.position, YM.tracks[s.track].beat) : YM.EXAMPLE.map(() => 0);
    sound.step(heard, seconds, s[kind].wave.smooth / 100);
    YM.drawWaves(box, s[kind], colors(kind), sound, (kind === "look" ? scale : zoom) * sharp());
  };

  new IntersectionObserver(([entry]) => (visible = entry.isIntersecting)).observe(studio);
  let before = 0;
  new ResizeObserver(() => {
    if (studio.clientWidth === before) return;
    before = studio.clientWidth;
    redraw("view", "page");
  }).observe(studio);
  calm.addEventListener("change", () => redraw("view"));

  dress();
  showKind();
  requestAnimationFrame(tick);

  // ---- The rest of the page -----------------------------------------------------------------------

  $("presets").innerHTML = YM.presets.map(([name, text, bands]) => `<li><div class="eq" aria-hidden="true">${bands.map((db) =>
    `<i style="--db:${db}"></i>`).join("")}</div><b>${name}</b><span>${text}</span></li>`).join("");

  for (const button of document.querySelectorAll("[data-copy]")) {
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(button.parentElement.querySelector("code").textContent);
        button.textContent = "Đã chép";
      } catch {
        button.textContent = "Không chép được";
      }
      setTimeout(() => (button.textContent = "Chép"), 1800);
    });
  }
}
