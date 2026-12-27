// What ships with the app, copied from `themes`, `widgets` and `presets` and from the
// defaults in `crates/ytmr-core/src/theme.rs` and `widget.rs`. Keep them the same.
"use strict";
const YM = {};

YM.themeDefaults = {
  name: "Cover lớn",
  colors: { accent: "", second: "", background: "", text: "" },
  background: { kind: "glow", second: "", angle: 160, picture: "", blur: 60, dim: 55, everywhere: false },
  text: { font: "Segoe UI", size: 100 },
  player: {
    layout: "cover", controls: "center", cover_size: 100, cover_shape: "rounded", progress: "thin", button_size: 100,
    shuffle: true, repeat: true, like: true, timer: true, volume: true, queue: true,
  },
  wave: { player: false, bar: false, style: "flow", color: "accent", sensitivity: 100, height: 60, smooth: 40, opacity: 60 },
  window: { radius: 12, icons_only: false, compact_bar: false },
};

YM.widgetDefaults = {
  name: "Thanh gọn",
  layout: "cover",
  colors: { accent: "", second: "", background: "", text: "" },
  background: { kind: "glow", second: "", angle: 160, picture: "", blur: 60, dim: 55 },
  text: { font: "Segoe UI", size: 100 },
  player: { cover_shape: "rounded", progress: "thin", skip: true, like: true, time: true },
  wave: { show: false, style: "flow", color: "accent", sensitivity: 100, height: 60, smooth: 40, opacity: 60 },
  window: { width: 320, height: 64, radius: 12, opacity: 100 },
};

YM.filled = (defaults, own) => {
  const out = structuredClone(defaults);
  for (const [key, value] of Object.entries(own)) {
    if (typeof value === "object") Object.assign(out[key], value);
    else out[key] = value;
  }
  return out;
};

YM.themes = [
  { name: "Cover lớn" },
  {
    name: "Sóng",
    background: { kind: "cover", blur: 70, dim: 60, everywhere: true },
    player: { cover_size: 85, progress: "wavy" },
    wave: { player: true, bar: true, style: "flow" },
    window: { radius: 16 },
  },
  {
    name: "Cực quang",
    colors: { accent: "#5eead4", second: "#a78bfa", background: "#0b1220" },
    background: { kind: "gradient", second: "#2a1c4d", angle: 160, everywhere: true },
    player: { cover_size: 80 },
    wave: { player: true, bar: true, style: "mirror", color: "two" },
    window: { radius: 14 },
  },
  {
    name: "Hào quang",
    colors: { background: "#0a0a0c" },
    player: { cover_shape: "round" },
    wave: { player: true, bar: true, style: "ring", color: "two", opacity: 90 },
    window: { radius: 20 },
  },
  {
    name: "Đĩa than",
    colors: { accent: "#e0a458", background: "#1c1512" },
    text: { font: "Cambria" },
    player: { layout: "vinyl" },
    window: { radius: 6 },
  },
  {
    name: "Cassette",
    colors: { accent: "#ff6b4a", background: "#20262e" },
    text: { font: "Consolas" },
    player: { layout: "cassette", controls: "left" },
    window: { radius: 4 },
  },
  {
    name: "Tối giản",
    colors: { accent: "#f2f2f2", background: "#0e0e10" },
    player: { layout: "minimal" },
    window: { radius: 0 },
  },
  { name: "Lời bài hát", player: { layout: "lyrics" } },
  { name: "Neon", colors: { accent: "#ff5fd2", background: "#17102b" }, window: { radius: 20 } },
  {
    name: "Đêm",
    colors: { accent: "#8fa8ff", background: "#10131f" },
    player: { layout: "vinyl" },
    window: { radius: 20 },
  },
].map((own) => YM.filled(YM.themeDefaults, own));

YM.widgets = [
  { name: "Thanh gọn" },
  { name: "Thẻ", player: { progress: "thick" }, window: { width: 320, height: 136 } },
  { name: "Bìa lớn", background: { kind: "cover", blur: 70, dim: 60 }, window: { width: 220, height: 280, radius: 16 } },
  {
    name: "Đĩa than",
    layout: "vinyl",
    colors: { accent: "#e0a458", background: "#1c1512" },
    text: { font: "Cambria" },
    window: { width: 340, height: 144, radius: 6 },
  },
  {
    name: "Tối giản",
    layout: "minimal",
    colors: { accent: "#f2f2f2", background: "#0e0e10" },
    background: { kind: "plain" },
    player: { like: false },
    window: { width: 300, height: 60, radius: 0 },
  },
  {
    name: "Nền bìa",
    layout: "backdrop",
    background: { kind: "cover", blur: 0, dim: 80 },
    wave: { show: true, height: 45, opacity: 40 },
    window: { width: 240, height: 240, radius: 16 },
  },
].map((own) => YM.filled(YM.widgetDefaults, own));

// Name, what it does, and the ten bands from 31 Hz to 16 kHz in dB.
YM.presets = [
  ["Mặc định", "Giữ nguyên tiếng gốc", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["Ấm", "Chuyển bài mờ dần 1,2 giây", [1, 2, 2, 1, 0, 0, -0.5, -1, -2, -3]],
  ["Băng cũ", "Bớt hai đầu như băng từ", [-3, -1, 1, 2, 1, 0, 0, -1, -3, -5]],
  ["Bass mạnh", "Tăng bass 6 dB", [3, 3, 2, 0, -1, 0, 0, 0, 1, 1]],
  ["Giọng hát", "Đẩy tiếng hát, đều âm lượng", [-4, -3, -2, 0, 1, 2.5, 3, 2, 0, -1]],
  ["Đêm khuya", "Đều âm lượng, tắt sau 45 phút", [-3, -2, -1, 0, 0, 0, 0, -1, -2, -3]],
  ["Nightcore", "Nhanh 1,25 lần, cao độ lên theo", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["Slowed", "Chậm 0,85 lần, cao độ xuống theo", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
];

// Songs that do not exist, by people who do not either. `beat` is in turns a minute
// and moves the waves. The covers are drawn in art.js.
YM.tracks = [
  { title: "Đèn vàng cuối phố", artist: "Mây Tầng Ba", length: 214, beat: 92, cover: "street" },
  { title: "Cá ngủ dưới trăng", artist: "Hộp Diêm Ướt", length: 178, beat: 74, cover: "moon" },
  { title: "Gió qua ban công", artist: "Quạt Trần", length: 252, beat: 108, cover: "wind" },
  { title: "Chuyến phà lúc năm giờ", artist: "Dàn Nhạc Hiên Nhà", length: 306, beat: 84, cover: "ferry" },
  { title: "Điện thoại hết pin", artist: "Tổ Dân Phố Số 0", length: 201, beat: 124, cover: "phone" },
  { title: "Cây bàng tháng Chạp", artist: "Mây Tầng Ba", length: 233, beat: 96, cover: "leaves" },
];

YM.lists = [
  { title: "Chiều mưa ở nhà", tracks: [0, 2, 5, 3], cover: 5 },
  { title: "Lái xe đêm", tracks: [1, 4, 0, 3], cover: 1 },
  { title: "Dọn phòng", tracks: [4, 2, 5], cover: 4 },
];

YM.lyrics = `Đèn vàng cuối phố còn thức
Đợi ai chưa kịp về
Quán đóng, ghế úp lên bàn
Con mèo nằm giữa vỉa hè

Đi chậm thôi, đường còn dài
Chân quen từng viên gạch vỡ
Có ai hát sau rèm cửa
Một câu rồi lại bỏ dở

Đèn vàng cuối phố còn thức
Mình cũng còn thức đây mà`;

YM.fonts = {
  "Segoe UI": '"Segoe UI", "Segoe UI Variable", system-ui, -apple-system, Roboto, sans-serif',
  Cambria: "Cambria, Charter, Georgia, serif",
  Consolas: "Consolas, Menlo, ui-monospace, monospace",
  Bahnschrift: 'Bahnschrift, "DIN Alternate", "Roboto Condensed", sans-serif',
  Verdana: "Verdana, Geneva, sans-serif",
  Georgia: 'Georgia, "Times New Roman", serif',
};
YM.fontStack = (name) => YM.fonts[name] || `"${name.replace(/["\\;{}<>]/g, "")}", system-ui, sans-serif`;
