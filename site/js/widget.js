// The floating widget, laid out as in `crates/ytmr-ui/ui/widget-view.slint`: the same
// numbers decide what fits. Always in the size of the style; pictures of it are scaled.
"use strict";
{
  const { css, mix, brighter, clamp, icon, act, clock } = YM;

  // `card` is a style, `p` its colors. `live` ones can be used and move.
  const widgetView = (card, p, s, { width, height, live }) => {
    const kind = card.layout, back = card.background, track = YM.tracks[s.track], player = card.player;
    const px = (v) => `${+v.toFixed(2)}px`;
    const box = (x, y, w, h) => `left:${px(x)};top:${px(y)};width:${px(w)};height:${px(h)};`;

    // In a row, with the cover on the left, or with the cover on top.
    const form = height < 100 ? 0 : width < height * 1.2 ? 2 : 1;
    const u = form === 2 ? clamp(Math.min(width / 220, height / 280), 0.85, 1.8)
      : clamp(Math.min(width / 320, height / (form === 0 ? 64 : 136)), 0.85, 1.5);
    const wordy = card.text.size / 100;
    const pictured = kind === "cover" || kind === "vinyl";
    const pad = (form === 0 ? 8 : 12) * u, inner = width - 2 * pad, reach = kind === "vinyl" ? 1.07 : 1;

    const titleSize = form === 0 || pictured ? 13 : kind === "minimal" ? 20 : 16;
    const texts = (titleSize + 11) * 1.42 * wordy * u, below = texts + 56 * u;
    const side = Math.round(!pictured ? 0
      : form === 0 ? Math.min(height - 2 * pad, width * 0.28)
      : form === 1 ? Math.min(height - 2 * pad, Math.max(inner - 184 * u, inner * 0.37) / reach)
      : Math.min(inner / reach, height - 2 * pad - 10 * u - below));
    const sideX = Math.round(form === 2 ? (width - side * reach) / 2 : pad);
    const sideY = Math.round(form === 2 ? (height - side - 10 * u - below) / 2 : (height - side) / 2);

    const colX = form === 2 ? pad : pictured ? sideX + side * reach + (form === 0 ? 10 : 12) * u : 12 * u;
    const colW = width - colX - pad;
    const colH = form === 2 && pictured ? below
      : pictured ? Math.min(height - 2 * pad, Math.max(side, 112 * u)) : Math.min(height - 2 * pad, below);
    const colY = form === 2 && pictured ? sideY + side + 10 * u : kind === "backdrop" ? height - pad - colH : (height - colH) / 2;
    const belowCorner = colY >= (pictured ? 26 : 48) * u;

    // What fits. The first to go is the time, then the heart, then the other songs.
    const main = (form === 0 ? 34 : 36) * u, other = 30 * u, gap = 2 * u, heart = (form === 0 ? 30 : 34) * u;
    const clockW = (form === 0 ? 74 * wordy : 34 * Math.min(wordy, 1.1)) * u;
    const spare = form === 0 ? colW - 30 * u - main - 110 * u : colW - main;
    const skipRoom = 2 * (other + gap), skip = player.skip && spare >= skipRoom;
    const likeRoom = (player.skip ? skipRoom : 0) + heart + (form === 0 ? gap : 0), like = player.like && spare >= likeRoom;
    const timeRoom = (player.skip ? skipRoom : 0) + (player.like ? heart + (form === 0 ? gap : 0) : 0) + clockW;
    const time = player.time && spare >= timeRoom;

    const playX = form === 0 ? width - 28 * u - (like ? heart + gap : 0) - (skip ? other + gap : 0) - main
      : colX + ((time ? clockW : 0) + colW - (like ? heart : 0) - main) / 2;
    const playY = form === 0 ? (height - main) / 2 : colY + colH - main;
    const firstX = playX - (skip ? other + gap : 0);
    const over = form !== 0 && (kind === "backdrop" || sideX + side > width - 26 * u);

    const key = (name, label, what, x, y, size, { part = 0.45, className = "" } = {}) => live
      ? `<button type="button" class="key ${className}" ${act(what)} aria-label="${label}" title="${label}" style="${box(x, y, size, size)}">${icon(name, size * part)}</button>`
      : `<span class="key ${className}" style="${box(x, y, size, size)}">${icon(name, size * part)}</span>`;

    // Behind everything. This layout always has a picture there.
    const ground = kind === "backdrop" && back.kind !== "picture" ? "cover" : back.kind;
    const shaded = kind === "backdrop" && form !== 0, dim = back.dim / 100;
    const shade = shaded
      ? `linear-gradient(180deg, ${css(p.background, dim * 0.1)}, ${css(p.background, dim * 0.25)} 40%, ${css(p.background, dim)})` : css(p.background, dim);
    const glow = css(mix(p.background, p.accent, 0.72));
    const plain = ground === "glow" ? (form !== 2 ? `linear-gradient(100deg, ${glow}, var(--bg) 80%)` : `linear-gradient(180deg, ${glow}, var(--bg) 75%)`)
      : ground === "gradient" ? `linear-gradient(${back.angle}deg, var(--bg), var(--fade))` : "var(--bg)";
    const middle = card.wave.style === "mirror" || card.wave.style === "line", tall = Math.round((height * card.wave.height) / 100);

    const shape = player.cover_shape;
    const round = shape === "round" ? "50%" : shape === "square" ? "0" : px(Math.min(card.window.radius, side / 8));
    const centered = form === 2 && pictured ? "center" : "left";
    const wavy = player.progress === "wavy";
    const strip = Math.max(1, (player.progress === "thick" ? 4 : 2) * u);

    const vars = Object.entries({
      "--accent": css(p.accent), "--accent-hot": css(brighter(p.accent, 0.12)), "--on-accent": css(p.onAccent), "--bg": css(p.background),
      "--fade": css(p.fade), "--text": css(p.text), "--hover": css(p.text, 0.11), "--line": css(p.text, 0.14), "--dim": css(p.text, 0.62),
      "--font": YM.fontStack(card.text.font).replaceAll('"', "'"), "--thick": px((player.progress === "thick" ? 9 : 4) * u),
      "--corner": over ? css(p.background, 0.5) : "transparent", "--corner-hot": over ? css(p.background) : css(p.text, 0.11), "--u": px(u),
    }).map(([k, v]) => `${k}:${v}`).join(";");

    // Windows rounds windows by 0, 4 or 8 pixels only.
    const corners = card.window.radius < 2 ? 0 : card.window.radius < 6 ? 4 : 8;
    return `<div class="widget${live ? " live" : ""}" style="${vars};width:${width}px;height:${height}px;border-radius:${corners}px;opacity:${card.window.opacity / 100};background:${plain}">
      ${["cover", "picture"].includes(ground) ? `<canvas class="ground" data-draw="scene" data-kind="${ground}"></canvas><i class="ground" style="background:${shade}"></i>` : ""}
      ${card.wave.show ? `<canvas data-wave="widget" style="left:0;width:100%;height:${tall}px;top:${Math.round(middle ? (height - tall) / 2 : height - tall)}px"></canvas>` : ""}
      ${kind === "cover" ? `<span class="cover" style="${box(sideX, sideY, side, side)}border-radius:${round}">${YM.picture(track)}</span>` : ""}
      ${kind === "vinyl" ? `<div style="${box(sideX, sideY, side, side)}">${YM.disc(track, side, s.playing || !live)}</div>` : ""}
      ${live && pictured ? `<button type="button" class="open" ${act("elsewhere", "look")} aria-label="Mở YM Wrap" title="Mở YM Wrap" style="${box(sideX, sideY, side, side)}"></button>` : ""}
      <div class="lines" style="text-align:${centered};${box(colX, form === 0 ? 0 : colY,
        form !== 0 ? colW - (belowCorner ? 0 : 20 * u) : firstX - 10 * u - (time ? clockW : 0) - colX, form === 0 ? height : colH - 56 * u)}">
        <b style="font-size:${px(titleSize * u * wordy)};font-weight:${titleSize > 13 ? 700 : 600}">${track.title}</b><span style="font-size:${px(11 * u * wordy)}">${track.artist}</span></div>
      ${form === 0 ? `<i class="strip" style="height:${px(wavy ? 9 * u : strip)};${wavy ? "background:none" : ""}">${wavy ? `<canvas data-draw="squiggle" data-thick="${2 * u}" style="width:${width}px"></canvas>` : ""}</i>`
        : `<div class="wbar" style="${box(colX, playY - 20 * u, colW, 20 * u)}">${live ? YM.bar("position", player.progress, "Vị trí phát", track.length)
          : `<div class="bar ${player.progress}"><i class="rest"></i><i class="played">${wavy ? '<canvas data-draw="squiggle"></canvas>' : ""}</i></div>`}</div>`}
      ${time ? `<time style="${box(form === 0 ? firstX - 6 * u - clockW : colX, playY, clockW, main)}line-height:${px(main)};font-size:${px(11 * u * wordy)};text-align:${form === 0 ? "right" : "left"}">${
        live ? "<span data-time></span>" : "1:23"}${form === 0 ? ` / ${clock(track.length)}` : ""}</time>` : ""}
      ${skip ? key("previous", "Bài trước", "previous", firstX, playY + (main - other) / 2, other) : ""}
      ${key(s.playing && live ? "pause" : "play", s.playing ? "Tạm dừng" : "Phát", "toggle", playX, playY, main, { className: "main" })}
      ${skip ? key("next", "Bài tiếp", "next", playX + main + gap, playY + (main - other) / 2, other) : ""}
      ${like ? key(s.liked.has(s.track) ? "heart-full" : "heart", s.liked.has(s.track) ? "Bỏ thích" : "Thích", "like",
        form === 0 ? width - 28 * u - heart : colX + colW - heart, playY + (main - heart) / 2, heart, { className: s.liked.has(s.track) ? "active" : "" }) : ""}
      ${key("close", "Ẩn widget", "hide", width - 24 * u, 4 * u, 20 * u, { className: "corner" })}
      ${pictured ? "" : key("widget", "Mở YM Wrap", "open-app", width - 24 * u, 26 * u, 20 * u, { className: "corner" })}
    </div>`;
  };

  YM.widgetView = widgetView;
}
