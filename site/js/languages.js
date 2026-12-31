"use strict";

const languages = {
  vi: {
    title: "Tải YouTube Music cho Windows và Linux",
    description: "Tải YM Wrap, ứng dụng YouTube Music mã nguồn mở cho Windows 11 và Linux. Nghe nhạc nền, dùng widget nổi, EQ 10 băng tần và 10 giao diện.",
    name: "Tiếng Việt", region: "Việt Nam", country: "VN",
    language: "Ngôn ngữ và khu vực", auto: "Theo trình duyệt",
    platform: "Windows 11 x64 · Linux x64",
    windowsPlatform: "Dành cho Windows 11 x64",
    linuxPlatform: "Debian 12 · Ubuntu 24.04 · x64",
    linuxDownload: "Tải cho Linux (.deb)",
    headline: "theo gu của bạn.",
    lead: "Nghe nhạc nền, tùy chỉnh âm thanh và chọn từ 10 giao diện có sẵn.",
    download: "Tải cho Windows",
    unavailable: os => os ? `Chưa hỗ trợ ${os}` : "Windows / Linux x64",
    widgets: "Widget nổi",
    hint: "Nhấn phát để xem hiệu ứng theo nhạc.",
    playingHint: "Đổi widget và sóng nhạc khi đang phát.",
    styleLabel: "Kiểu widget", effectLabel: "Sóng nhạc",
    previousEffect: "Hiệu ứng trước", nextEffect: "Hiệu ứng tiếp theo",
    previousStyle: "Kiểu trước", nextStyle: "Kiểu tiếp theo",
    ring: "Vòng sóng xoay", mirror: "Sóng đối xứng", bars: "Cột âm thanh",
    flow: "Sóng chuyển màu", line: "Sóng kép", scope: "Dạng sóng âm",
    rewind: "Lùi 10 giây", forward: "Tua tới 10 giây",
    compact: "Thanh gọn", card: "Thẻ", cover: "Bìa lớn",
    vinyl: "Đĩa than", minimal: "Tối giản", backdrop: "Nền bìa",
    play: "Phát", pause: "Tạm dừng", seek: "Vị trí phát", error: "Không thể phát nhạc",
    disclaimer: "YM Wrap là dự án độc lập, không liên kết với Google hay YouTube.",
    guidesNav: "Hướng dẫn", guides: "Tải và sử dụng YM Wrap", guidesIntro: "Tìm hiểu cách cài đặt ứng dụng YouTube Music mã nguồn mở và tùy chỉnh trải nghiệm nghe nhạc trên máy tính.", guidesLanguageNote: "",
    windowsGuide: "YouTube Music cho Windows 11", windowsGuideDesc: "Tải bản ZIP x64 và hướng dẫn cài đặt.",
    linuxGuide: "YouTube Music cho Linux", linuxGuideDesc: "Cài trên Ubuntu 24.04 hoặc Debian 12.",
    widgetGuide: "Widget nổi YouTube Music", widgetGuideDesc: "6 kiểu widget và cách điều khiển nhạc.",
    equalizerGuide: "Equalizer YouTube Music", equalizerGuideDesc: "EQ 10 băng tần và tùy chỉnh âm thanh.",
  },
  en: {
    title: "YouTube Music Desktop App for Windows and Linux",
    description: "Download YM Wrap, an open-source YouTube Music desktop app for Windows 11 and Linux with background playback, floating widgets, 10-band EQ and 10 themes.",
    name: "English", region: "United States", country: "US",
    language: "Language and region", auto: "Use browser language",
    platform: "Windows 11 x64 · Linux x64",
    windowsPlatform: "For Windows 11 x64",
    linuxPlatform: "Debian 12 · Ubuntu 24.04 · x64",
    linuxDownload: "Download for Linux (.deb)",
    headline: "your way.",
    lead: "Play music in the background, fine-tune the sound and choose from 10 themes.",
    download: "Download for Windows",
    unavailable: os => os ? `${os} not yet supported` : "Windows / Linux x64",
    widgets: "Floating widgets",
    hint: "Press play to see each style react to the music.",
    playingHint: "Change widgets or waves as the music plays.",
    styleLabel: "Widget style", effectLabel: "Visualizer",
    previousEffect: "Previous effect", nextEffect: "Next effect",
    previousStyle: "Previous style", nextStyle: "Next style",
    ring: "Spinning spectrum", mirror: "Mirrored bars", bars: "Equalizer",
    flow: "Flowing gradients", line: "Twin waves", scope: "Waveform",
    rewind: "Back 10 seconds", forward: "Forward 10 seconds",
    compact: "Compact", card: "Card", cover: "Large cover",
    vinyl: "Vinyl", minimal: "Minimal", backdrop: "Backdrop",
    play: "Play", pause: "Pause", seek: "Playback position", error: "Playback failed",
    disclaimer: "YM Wrap is an independent project unaffiliated with Google or YouTube.",
    guidesNav: "Guides", guides: "Download and use YM Wrap", guidesIntro: "Learn how to install the open-source YouTube Music desktop app and customize your listening experience.", guidesLanguageNote: "",
    windowsGuide: "YouTube Music for Windows 11", windowsGuideDesc: "Download the x64 ZIP and follow the setup guide.",
    linuxGuide: "YouTube Music for Linux", linuxGuideDesc: "Install on Ubuntu 24.04 or Debian 12.",
    widgetGuide: "YouTube Music floating widget", widgetGuideDesc: "Six widget styles and playback controls.",
    equalizerGuide: "YouTube Music equalizer", equalizerGuideDesc: "10-band EQ and sound customization.",
  },
  ja: {
    title: "Windows・Linux 向け YouTube Music アプリ",
    description: "Windows 11・Linux 向けオープンソースの YouTube Music アプリ。バックグラウンド再生、ウィジェット、10バンドEQ、10種類のテーマを搭載。",
    name: "日本語", region: "日本", country: "JP",
    language: "言語と地域", auto: "ブラウザの言語を使う",
    platform: "Windows 11 x64 · Linux x64",
    windowsPlatform: "Windows 11 x64 対応",
    linuxPlatform: "Debian 12 · Ubuntu 24.04 · x64",
    linuxDownload: "Linux 版をダウンロード (.deb)",
    headline: "を自分好みに。",
    lead: "バックグラウンドで再生しながら、音質を調整。テーマは10種類から選べます。",
    download: "Windows 版をダウンロード",
    unavailable: os => os ? `${os} は現在未対応です` : "Windows / Linux x64",
    widgets: "フローティングウィジェット",
    hint: "再生すると音楽に合わせてエフェクトが動きます。",
    playingHint: "再生したままスタイルやエフェクトを選べます。",
    styleLabel: "スタイル", effectLabel: "波形",
    previousEffect: "前のエフェクト", nextEffect: "次のエフェクト",
    previousStyle: "前のスタイル", nextStyle: "次のスタイル",
    ring: "回転スペクトラム", mirror: "ミラーバー", bars: "イコライザー",
    flow: "波のグラデーション", line: "二重の波", scope: "音声波形",
    rewind: "10秒戻る", forward: "10秒進む",
    compact: "コンパクト", card: "カード", cover: "大きなカバー",
    vinyl: "レコード", minimal: "ミニマル", backdrop: "カバー背景",
    play: "再生", pause: "一時停止", seek: "再生位置", error: "再生できません",
    disclaimer: "YM Wrap は Google や YouTube とは関係のない独立したプロジェクトです。",
    guidesNav: "使い方", guides: "ダウンロードと使い方", guidesIntro: "オープンソースの YouTube Music デスクトップアプリのインストール方法とカスタマイズ機能。", guidesLanguageNote: "ガイドは英語で表示されます。",
    windowsGuide: "Windows 11 向け YouTube Music", windowsGuideDesc: "x64 ZIP とインストール手順。",
    linuxGuide: "Linux 向け YouTube Music", linuxGuideDesc: "Ubuntu 24.04・Debian 12 へのインストール。",
    widgetGuide: "YouTube Music ウィジェット", widgetGuideDesc: "6種類のスタイルと再生操作。",
    equalizerGuide: "YouTube Music イコライザー", equalizerGuideDesc: "10バンドEQ と音質調整。",
  },
  ko: {
    title: "Windows 및 Linux용 YouTube Music 앱",
    description: "Windows 11 및 Linux용 오픈소스 YouTube Music 데스크톱 앱. 백그라운드 재생, 플로팅 위젯, 10밴드 EQ, 10가지 테마를 지원합니다.",
    name: "한국어", region: "대한민국", country: "KR",
    language: "언어 및 지역", auto: "브라우저 언어 사용",
    platform: "Windows 11 x64 · Linux x64",
    windowsPlatform: "Windows 11 x64용",
    linuxPlatform: "Debian 12 · Ubuntu 24.04 · x64",
    linuxDownload: "Linux용 다운로드 (.deb)",
    headline: "내 취향대로.",
    lead: "백그라운드에서 음악을 재생하고, 음향을 조절하고, 10가지 테마 중에서 골라 보세요.",
    download: "Windows용 다운로드",
    unavailable: os => os ? `${os} 미지원` : "Windows / Linux x64",
    widgets: "플로팅 위젯",
    hint: "재생을 눌러 음악에 맞춰 움직이는 효과를 확인하세요.",
    playingHint: "음악을 들으면서 위젯과 효과를 바꿔 보세요.",
    styleLabel: "위젯 스타일", effectLabel: "시각 효과",
    previousEffect: "이전 효과", nextEffect: "다음 효과",
    previousStyle: "이전 스타일", nextStyle: "다음 스타일",
    ring: "회전 스펙트럼", mirror: "대칭 막대", bars: "이퀄라이저",
    flow: "그라데이션 물결", line: "이중 파동", scope: "오디오 파형",
    rewind: "10초 뒤로", forward: "10초 앞으로",
    compact: "간결한 바", card: "카드", cover: "큰 커버",
    vinyl: "레코드", minimal: "미니멀", backdrop: "커버 배경",
    play: "재생", pause: "일시 정지", seek: "재생 위치", error: "재생할 수 없습니다",
    disclaimer: "YM Wrap은 Google 또는 YouTube와 제휴 관계가 없는 독립 프로젝트입니다.",
    guidesNav: "사용법", guides: "YM Wrap 다운로드 및 사용법", guidesIntro: "오픈소스 YouTube Music 데스크톱 앱 설치 방법과 음악 감상 환경을 설정하는 방법을 알아보세요.", guidesLanguageNote: "사용 가이드는 영어로 제공됩니다.",
    windowsGuide: "Windows 11용 YouTube Music", windowsGuideDesc: "x64 ZIP 다운로드 및 설치 방법.",
    linuxGuide: "Linux용 YouTube Music", linuxGuideDesc: "Ubuntu 24.04 또는 Debian 12에 설치.",
    widgetGuide: "YouTube Music 플로팅 위젯", widgetGuideDesc: "6가지 위젯 스타일과 재생 제어.",
    equalizerGuide: "YouTube Music 이퀄라이저", equalizerGuideDesc: "10밴드 EQ 및 음향 설정.",
  },
  es: {
    title: "App de YouTube Music para Windows y Linux",
    description: "Descarga YM Wrap, una app de código abierto de YouTube Music para Windows 11 y Linux con reproducción en segundo plano, widgets, EQ de 10 bandas y 10 temas.",
    name: "Español", region: "España", country: "ES",
    language: "Idioma y región", auto: "Idioma del navegador",
    platform: "Windows 11 x64 · Linux x64",
    windowsPlatform: "Para Windows 11 x64",
    linuxPlatform: "Debian 12 · Ubuntu 24.04 · x64",
    linuxDownload: "Descargar para Linux (.deb)",
    headline: "a tu manera.",
    lead: "Escucha música en segundo plano, ajusta el sonido y elige entre 10 temas.",
    download: "Descargar para Windows",
    unavailable: os => os ? `Aún sin versión para ${os}` : "Windows / Linux x64",
    widgets: "Widgets flotantes",
    hint: "Pulsa reproducir para ver los efectos al ritmo de la música.",
    playingHint: "Cambia el widget o el efecto sin interrumpir la música.",
    styleLabel: "Widget", effectLabel: "Efecto",
    previousEffect: "Efecto anterior", nextEffect: "Efecto siguiente",
    previousStyle: "Estilo anterior", nextStyle: "Estilo siguiente",
    ring: "Espectro giratorio", mirror: "Barras en espejo", bars: "Ecualizador",
    flow: "Ondas de color", line: "Ondas dobles", scope: "Forma de onda",
    rewind: "Retroceder 10 segundos", forward: "Avanzar 10 segundos",
    compact: "Compacto", card: "Tarjeta", cover: "Carátula",
    vinyl: "Vinilo", minimal: "Minimalista", backdrop: "Fondo",
    play: "Reproducir", pause: "Pausar", seek: "Posición de reproducción", error: "No se pudo reproducir",
    disclaimer: "YM Wrap es un proyecto independiente sin afiliación con Google ni YouTube.",
    guidesNav: "Guías", guides: "Descarga y uso de YM Wrap", guidesIntro: "Aprende a instalar la app de escritorio de YouTube Music de código abierto y a personalizar tu experiencia.", guidesLanguageNote: "Las guías están disponibles en inglés.",
    windowsGuide: "YouTube Music para Windows 11", windowsGuideDesc: "Descarga ZIP x64 y guía de instalación.",
    linuxGuide: "YouTube Music para Linux", linuxGuideDesc: "Instalación en Ubuntu 24.04 o Debian 12.",
    widgetGuide: "Widget flotante de YouTube Music", widgetGuideDesc: "Seis estilos y controles de reproducción.",
    equalizerGuide: "Ecualizador de YouTube Music", equalizerGuideDesc: "EQ de 10 bandas y ajustes de sonido.",
  },
};

function browserLanguage() {
  const locales = navigator.languages.length ? navigator.languages : [navigator.language];
  for (const locale of locales) {
    const code = locale.split("-")[0].toLowerCase();
    if (Object.hasOwn(languages, code)) return code;
  }
  for (const locale of locales) {
    const region = locale.split("-").slice(1).find(part => part.length === 2);
    const match = Object.keys(languages).find(code => languages[code].country === region?.toUpperCase());
    if (match) return match;
  }
  return "vi";
}

function setupLanguagePicker(onChange) {
  const picker = document.querySelector(".language");
  const trigger = picker.querySelector("#language");
  const menu = picker.querySelector(".language-menu");
  const list = picker.querySelector("#locales");
  const auto = picker.querySelector("#auto-language");
  const template = picker.querySelector("#locale-option");
  const storageKey = "ymwrap.lang";
  let saved;
  try { saved = localStorage.getItem(storageKey); } catch { /* Storage is optional. */ }
  let automatic = !Object.hasOwn(languages, saved);

  function render(code) {
    const text = languages[code];
    document.documentElement.lang = code;
    document.title = "YM Wrap – " + text.title;
    document.querySelector('meta[name="description"]').content = text.description;
    for (const node of document.querySelectorAll("[data-t]")) node.textContent = text[node.dataset.t];
    for (const node of document.querySelectorAll("[data-label]")) node.setAttribute("aria-label", text[node.dataset.label]);
    const guideLanguage = code === "vi" ? "vi" : "en";
    for (const link of document.querySelectorAll("[data-guide]")) {
      link.href = (guideLanguage === "en" ? "/en/" : "/") + link.dataset.guide + "/";
      link.hreflang = guideLanguage;
    }
    document.querySelector(".guide-language-note").hidden = !text.guidesLanguageNote;
    for (const option of list.children) {
      option.setAttribute("aria-selected", option.dataset.code === code);
    }
    trigger.querySelector("span").textContent = text.name;
    trigger.querySelector("img").src = list.querySelector('[aria-selected="true"] img').src;
    trigger.setAttribute("aria-label", [text.language, text.name, text.region].join(", "));
    auto.setAttribute("aria-checked", automatic);
    onChange(text);
  }

  function toggle(open) {
    menu.hidden = !open;
    trigger.setAttribute("aria-expanded", open);
    if (open) list.querySelector('[aria-selected="true"]').focus();
  }

  function choose(code) {
    automatic = !code;
    try {
      if (automatic) localStorage.removeItem(storageKey);
      else localStorage.setItem(storageKey, code);
    } catch { /* The selection still works for this page. */ }
    render(code || browserLanguage());
    toggle(false);
    trigger.focus({ preventScroll: true });
  }

  for (const [code, text] of Object.entries(languages)) {
    const option = template.content.firstElementChild.cloneNode(true);
    option.dataset.code = code;
    option.lang = code;
    option.querySelector("img").src = "assets/flags/" + text.country.toLowerCase() + ".svg";
    option.querySelector("strong").textContent = text.name;
    option.querySelector("small").textContent = text.region;
    option.querySelector(".locale-code").textContent = code + "-" + text.country;
    option.addEventListener("click", () => choose(code));
    list.append(option);
  }
  trigger.addEventListener("click", () => toggle(menu.hidden));
  auto.addEventListener("click", () => choose(automatic ? document.documentElement.lang : null));
  picker.addEventListener("keydown", event => {
    if (event.key === "Escape" && !menu.hidden) {
      toggle(false);
      trigger.focus();
      return;
    }
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    if (menu.hidden) return toggle(true);
    const options = Array.from(list.children);
    const index = options.indexOf(event.target);
    const next = {
      ArrowDown: (index + 1) % options.length,
      ArrowUp: index <= 0 ? options.length - 1 : index - 1,
      Home: 0, End: options.length - 1,
    };
    options[next[event.key]].focus();
  });
  document.addEventListener("pointerdown", event => {
    if (!menu.hidden && !picker.contains(event.target)) toggle(false);
  });
  picker.addEventListener("focusout", event => {
    if (event.relatedTarget && !picker.contains(event.relatedTarget)) toggle(false);
  });
  window.addEventListener("languagechange", () => {
    if (automatic) render(browserLanguage());
  });
  render(automatic ? browserLanguage() : saved);
}
