// The settings of the pages "Giao diện" and "Widget nổi", with the names, ranges and
// steps of `look.slint`, `groups.slint` and `widget-page.slint`. Built once for each of
// the two; `sync` then shows what the draft says.
"use strict";
{
  const { css, hex, toHsv, fromHsv, clamp, icon } = YM;
  let ids = 0;

  const el = (tag, props = {}, ...children) => {
    const out = document.createElement(tag);
    for (const [key, value] of Object.entries(props)) {
      if (key.startsWith("on")) out.addEventListener(key.slice(2), value);
      else if (key === "html") out.innerHTML = value;
      else if (key.startsWith("aria-")) out.setAttribute(key, value);
      else if (value !== false && value !== undefined) out.setAttribute(key, value === true ? "" : value);
    }
    out.append(...children.filter((c) => c !== null && c !== undefined));
    return out;
  };

  const SWATCHES = {
    accent: ["#ff4d5e", "#ff9f43", "#3ddc97", "#4dabf7", "#b388ff"],
    second: ["#ff5fd2", "#ffd166", "#5eead4", "#4dabf7", "#a78bfa"],
    background: ["#121214", "#1c1512", "#10131f", "#0f1f1a", "#f3f0ea"],
    text: ["#ffffff", "#ffe8c7", "#c7e8ff", "#141416"],
    fade: ["#2a1c4d", "#4a1d3f", "#12395c", "#0f4a3c", "#5c3512"],
  };

  // Whether this computer has a font: its letters are then wider or narrower than
  // those of the ones to fall back on.
  const pen = document.createElement("canvas").getContext("2d");
  const wide = (font) => {
    pen.font = `72px ${font}`;
    return pen.measureText("Đĩa than wii 0123 MQ").width;
  };
  const installed = (name) => ["monospace", "serif"].some((other) => wide(`"${name.replace(/["\\]/g, "")}", ${other}`) !== wide(other));

  // `draft` gives the theme or style, `colors` its palette. `edited(see)` is told where
  // to look for what was changed.
  const build = (kind, { draft, colors, edited, choosePicture }) => {
    const syncs = [];
    const sync = () => syncs.forEach((f) => f());
    const change = (set, see) => (value) => {
      set(draft(), value);
      edited(see);
      sync();
    };
    const only = (node, when) => {
      syncs.push(() => (node.hidden = !when(draft())));
      return node;
    };

    const group = (id, title, ...children) => el("section", { class: "group", id: `${kind}-${id}`, "data-title": title }, el("h3", {}, title), ...children);

    const setting = (text, ...children) => {
      const id = `label-${++ids}`, value = el("output", {});
      return [el("div", { class: "setting", role: "group", "aria-labelledby": id }, el("div", { class: "name" }, el("span", { id }, text), value), ...children), value];
    };

    const chips = (options, get, pick) => {
      const box = el("div", { class: "chips" });
      const buttons = options.map(([value, text]) => {
        const button = el("button", { type: "button", class: "chip", onclick: () => pick(value) }, text);
        syncs.push(() => button.setAttribute("aria-pressed", get(draft()) === value));
        return button;
      });
      box.append(...buttons);
      return box;
    };

    const choice = (text, options, get, set, see) => {
      const box = chips(options, get, change(set, see));
      if (text) return setting(text, box)[0];
      box.setAttribute("role", "group");
      return box;
    };

    const toggle = (text, get, set, see) => {
      const button = el("button", { type: "button", class: "toggle", role: "switch", onclick: () => change(set, see)(!get(draft())) }, el("span", {}, text), el("i", {}));
      syncs.push(() => button.setAttribute("aria-checked", get(draft())));
      return button;
    };

    const slider = (text, get, set, { low = 0, high = 100, step = 5, unit = "%" } = {}, see) => {
      const input = el("input", { type: "range", min: low, max: high, step, "aria-label": text });
      const [box, value] = setting(text, input);
      input.addEventListener("input", () => change(set, see)(Number(input.value)));
      syncs.push(() => {
        const now = get(draft());
        input.value = now;
        input.style.setProperty("--part", (now - low) / (high - low));
        input.setAttribute("aria-valuetext", now + unit);
        value.textContent = now + unit;
      });
      return box;
    };

    // Any color: a field for how strong and light it is, and a bar for its hue.
    const color = (name, text, automatic, get, set, shown, see) => {
      const pick = change(set, see);
      let hsv = [0, 0, 0], open = false;
      const swatches = SWATCHES[name].map((value) => {
        const button = el("button", { type: "button", class: "swatch", style: `--c:${value}`, "aria-label": `${text} ${value}`, onclick: () => pick(value) });
        syncs.push(() => button.setAttribute("aria-pressed", get(draft()) === value));
        return button;
      });
      const auto = el("button", { type: "button", class: "chip", onclick: () => pick("") }, automatic);
      const any = el("button", { type: "button", class: "swatch any", "aria-label": `${text}: màu bất kỳ`, title: "Màu bất kỳ", html: icon("palette", 13), onclick: () => {
        open = !open;
        hsv = toHsv(colors()[shown]);
        sync();
      } });
      const take = () => pick(hex(fromHsv(...hsv)));
      const plane = el("div", { class: "plane", tabindex: 0, role: "slider", "aria-label": `${text}: độ đậm và độ sáng`, "aria-valuemin": 0, "aria-valuemax": 100 }, el("i", {}));
      const drag = (event) => {
        const box = plane.getBoundingClientRect();
        hsv = [hsv[0], clamp((event.clientX - box.left) / box.width, 0, 1), clamp(1 - (event.clientY - box.top) / box.height, 0, 1)];
        take();
      };
      plane.addEventListener("pointerdown", (event) => {
        plane.setPointerCapture(event.pointerId);
        drag(event);
      });
      plane.addEventListener("pointermove", (event) => plane.hasPointerCapture(event.pointerId) && drag(event));
      plane.addEventListener("keydown", (event) => {
        const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[event.key];
        if (!by) return;
        event.preventDefault();
        hsv = [hsv[0], clamp(hsv[1] + by[0] * 0.05, 0, 1), clamp(hsv[2] + by[1] * 0.05, 0, 1)];
        take();
      });
      const hue = el("input", { type: "range", class: "hue", min: 0, max: 359, step: 1, "aria-label": `${text}: sắc màu`, oninput: () => {
        // On a grey, nothing would seem to happen.
        hsv = [Number(hue.value), Math.max(hsv[1], 0.05), hsv[2]];
        take();
      } });
      const field = el("input", { type: "text", spellcheck: "false", maxlength: 7, placeholder: `${text}, ví dụ #ff4d5e`, "aria-label": `${text} dạng #rrggbb`, onchange: () => {
        const typed = YM.parse(field.value);
        if (typed || !field.value.trim()) {
          if (typed) hsv = toHsv(typed);
          pick(typed ? hex(typed) : "");
        } else field.setAttribute("aria-invalid", "true");
      } });
      const picker = el("div", { class: "picker" }, plane, hue, el("label", { class: "field" }, field));
      syncs.push(() => {
        const now = get(draft()), c = colors()[shown];
        auto.setAttribute("aria-pressed", now === "");
        any.style.setProperty("--c", css(c));
        any.style.color = toHsv(c)[2] > 0.7 ? "#000" : "#fff";
        any.setAttribute("aria-expanded", open);
        picker.hidden = !open;
        // What was dragged to is kept, as grey and black have no hue of their own.
        if (hex(fromHsv(...hsv)) !== hex(c)) hsv = toHsv(c);
        plane.style.setProperty("--hue", css(fromHsv(hsv[0], 1, 1)));
        plane.style.setProperty("--x", hsv[1]);
        plane.style.setProperty("--y", 1 - hsv[2]);
        plane.classList.toggle("light", hsv[2] > 0.6 && hsv[1] < 0.5);
        plane.setAttribute("aria-valuenow", Math.round(hsv[1] * 100));
        plane.setAttribute("aria-valuetext", `đậm ${Math.round(hsv[1] * 100)}%, sáng ${Math.round(hsv[2] * 100)}%`);
        hue.value = hsv[0];
        if (document.activeElement !== field) {
          field.value = now;
          field.removeAttribute("aria-invalid");
        }
      });
      return setting(text, el("div", { class: "colors" }, auto, ...swatches, any), picker)[0];
    };

    const font = () => {
      const pick = change((d, v) => (d.text.font = v), "player");
      const box = el("div", { class: "chips" }), hint = el("p", { class: "hint" });
      const search = el("input", { type: "search", placeholder: "Tìm font trên máy này", "aria-label": "Tìm font trên máy này", oninput: () => sync() });
      const [out, value] = setting("Phông chữ", el("label", { class: "field" }, search), box, hint);
      let shown = "";
      syncs.push(() => {
        const wanted = search.value.trim(), now = draft().text.font;
        const names = Object.keys(YM.fonts).filter((f) => f.toLowerCase().includes(wanted.toLowerCase()));
        const own = wanted.length > 2 && !names.some((f) => f.toLowerCase() === wanted.toLowerCase()) && installed(wanted);
        if (own) names.unshift(wanted);
        if (names.join() !== shown || !box.children.length) {
          shown = names.join();
          box.replaceChildren(...names.map((name) => el("button", { type: "button", class: "chip", "data-font": name, onclick: () => pick(name) }, name)));
        }
        for (const button of box.children) button.setAttribute("aria-pressed", button.dataset.font === now);
        value.textContent = now;
        hint.textContent = !names.length ? "Không thấy font này trên máy bạn. Gõ đủ tên font để thử."
          : installed(now) ? "Gõ tên một font có trên máy để thử. Trong app, danh sách có mọi font của máy."
          : `Máy này không có ${now}, nên đang hiện bằng font gần giống.`;
      });
      return out;
    };

    const colorGroup = () => {
      const of = (name, text, automatic) => color(name, text, automatic, (d) => d.colors[name], (d, v) => (d.colors[name] = v), name, name === "second" ? "waves" : "player");
      return group("colors", "Màu và chữ", of("accent", "Màu nhấn", "Theo bìa"), of("second", "Màu thứ hai", "Tự động"),
        only(el("p", { class: "hint" }, "Màu thứ hai dùng cho sóng nhạc hai màu."), (d) => d.wave.color !== "two" || !(d.wave.player || d.wave.bar || d.wave.show)),
        of("background", "Màu nền", "Theo bìa"), of("text", "Màu chữ", "Tự động"), font(),
        slider("Cỡ chữ", (d) => d.text.size, (d, v) => (d.text.size = v), { low: 85, high: 120 }, "player"));
    };

    const backgroundGroup = (...children) => {
      const of = (name) => [(d) => d.background[name], (d, v) => (d.background[name] = v)];
      // One layout of the widget always has a picture there.
      const picturesOnly = (d) => d.layout === "backdrop";
      const now = (d) => (picturesOnly(d) && d.background.kind !== "picture" ? "cover" : d.background.kind);
      const set = (d, v) => {
        d.background.kind = v;
        if (v === "picture") choosePicture(true);
      };
      const all = [["glow", "Ánh sáng nhẹ"], ["plain", "Một màu"], ["gradient", "Chuyển màu"], ["cover", "Bìa album"], ["picture", "Ảnh của bạn"]];
      const pictured = (d) => ["cover", "picture"].includes(now(d));
      return group("background", "Nền",
        only(choice("", all, now, set, "backdrop"), (d) => !picturesOnly(d)),
        only(choice("", all.slice(3), now, set, "backdrop"), picturesOnly),
        only(color("fade", "Màu nền thứ hai", "Màu nhấn", (d) => d.background.second, (d, v) => (d.background.second = v), "fade", "backdrop"), (d) => now(d) === "gradient"),
        only(slider("Hướng", ...of("angle"), { high: 355, unit: "°" }, "backdrop"), (d) => now(d) === "gradient"),
        only(el("div", {}, el("button", { type: "button", class: "chip", onclick: () => choosePicture(false) }, "Chọn ảnh…"),
          el("p", { class: "hint" }, "Ảnh chỉ mở trong trình duyệt này, không gửi đi đâu.")), (d) => now(d) === "picture"),
        only(slider("Độ mờ", ...of("blur"), {}, "backdrop"), pictured),
        only(slider("Phủ màu nền lên ảnh", ...of("dim"), { high: 95 }, "backdrop"), pictured),
        ...children);
    };

    const waveGroup = (ring, ...places) => {
      const of = (name) => [(d) => d.wave[name], (d, v) => (d.wave[name] = v)];
      const styles = [["flow", "Dòng chảy"], ["bars", "Cột"], ["mirror", "Cột đối xứng"], ["line", "Đường"], ["ring", "Vòng quanh bìa"]];
      return group("wave", "Sóng nhạc", ...places,
        only(el("p", { class: "hint" }, "Sóng đang tắt. Bật ở trên để thấy những thay đổi bên dưới."), (d) => !(d.wave.player || d.wave.bar || d.wave.show)),
        choice("Kiểu", ring ? styles : styles.slice(0, 4), ...of("style"), "waves"),
        ring ? only(el("p", { class: "hint" }, "Chạy quanh bìa lớn và đĩa than. Ở những chỗ khác sẽ hiện kiểu Dòng chảy."), (d) => d.wave.style === "ring") : null,
        choice("Màu", [["accent", "Màu nhấn"], ["two", "Hai màu"], ["cover", "Theo bìa"]], ...of("color"), "waves"),
        slider("Độ nhạy", ...of("sensitivity"), { low: 30, high: 200 }, "waves"), slider("Chiều cao", ...of("height"), { low: 20 }, "waves"),
        slider("Độ mượt", ...of("smooth"), {}, "waves"), slider("Độ đậm", ...of("opacity"), { low: 10 }, "waves"));
    };

    const SHAPES = [["rounded", "Bo góc"], ["square", "Vuông"], ["round", "Tròn"]];
    const LINES = [["thin", "Mảnh"], ["thick", "Dày"], ["wavy", "Gợn sóng"]];
    const player = (name) => [(d) => d.player[name], (d, v) => (d.player[name] = v)];
    const inWindow = (name) => [(d) => d.window[name], (d, v) => (d.window[name] = v)];
    const flag = (part, name, text, see) => toggle(text, (d) => d[part][name], (d, v) => (d[part][name] = v), see);

    const groups = kind === "look" ? [
      waveGroup(true, flag("wave", "player", "Ở trang Đang phát", "player"), flag("wave", "bar", "Ở thanh phát dưới cùng", "bar")),
      backgroundGroup(flag("background", "everywhere", "Dùng cho cả cửa sổ", "window")),
      colorGroup(),
      group("player", "Trình phát",
        choice("Bố cục trình phát", [["cover", "Bìa lớn"], ["vinyl", "Đĩa than"], ["cassette", "Cassette"], ["minimal", "Tối giản"], ["lyrics", "Lời"]], ...player("layout"), "player"),
        only(slider("Cỡ bìa", ...player("cover_size"), { low: 40 }, "player"), (d) => ["cover", "vinyl", "cassette"].includes(d.player.layout)),
        choice("Hình bìa", SHAPES, ...player("cover_shape"), "player"),
        choice("Thanh tiến trình", LINES, ...player("progress"), "player"),
        choice("Vị trí nút trong trình phát", [["left", "Trái"], ["center", "Giữa"], ["right", "Phải"]], ...player("controls"), "player"),
        slider("Cỡ nút", ...player("button_size"), { low: 80, high: 130 }, "player"),
        setting("Nút được hiện", el("div", {}, flag("player", "shuffle", "Trộn bài"), flag("player", "repeat", "Lặp lại"), flag("player", "like", "Thích", "window"),
          flag("player", "timer", "Hẹn giờ tắt", "window"), flag("player", "volume", "Âm lượng", "window"), flag("player", "queue", "Hàng đợi", "window")))[0]),
      group("window", "Cửa sổ", slider("Bo góc", ...inWindow("radius"), { high: 40, step: 1, unit: " px" }),
        flag("window", "icons_only", "Thanh bên chỉ có biểu tượng", "window"), flag("window", "compact_bar", "Thanh phát gọn", "bar")),
    ] : [
      group("layout", "Bố cục",
        choice("", [["cover", "Bìa"], ["vinyl", "Đĩa than"], ["minimal", "Tối giản"], ["backdrop", "Bìa làm nền"]], (d) => d.layout, (d, v) => (d.layout = v)),
        only(choice("Hình bìa", SHAPES, ...player("cover_shape")), (d) => d.layout === "cover"),
        choice("Thanh tiến trình", LINES, ...player("progress")),
        setting("Hiện khi đủ chỗ", el("div", {}, flag("player", "skip", "Bài trước và bài sau"), flag("player", "like", "Thích"), flag("player", "time", "Thời gian")))[0]),
      backgroundGroup(),
      colorGroup(),
      waveGroup(false, flag("wave", "show", "Ở widget nổi")),
      group("size", "Kích thước và cửa sổ",
        slider("Chiều rộng gốc", ...inWindow("width"), { low: 200, high: 640, step: 10, unit: " px" }, "size"),
        slider("Chiều cao gốc", ...inWindow("height"), { low: 56, high: 480, step: 4, unit: " px" }, "size"),
        slider("Bo góc", ...inWindow("radius"), { high: 40, step: 1, unit: " px" }),
        slider("Độ đậm", ...inWindow("opacity"), { low: 40 }),
        el("p", { class: "hint" }, "Windows chỉ bo góc cửa sổ tới 8 px, còn bìa thì bo đủ.")),
    ];
    sync();
    return { groups, sync };
  };

  // As the app writes it. The picture is left out: the app keeps those in its own folder.
  const toml = (draft) => {
    const value = (v) => (typeof v === "string" ? JSON.stringify(v) : v);
    const top = Object.entries(draft).filter(([, v]) => typeof v !== "object").map(([k, v]) => `${k} = ${value(v)}\n`).join("");
    return top + Object.entries(draft).filter(([, v]) => typeof v === "object")
      .map(([name, part]) => `\n[${name}]\n` + Object.entries(part).map(([k, v]) => `${k} = ${k === "picture" ? '""' : value(v)}\n`).join("")).join("");
  };

  Object.assign(YM, { buildPanel: build, toml, el });
}
