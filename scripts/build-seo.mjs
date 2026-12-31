// Generates crawlable, localized guides. Run with Node.js before deploying site/.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const site = fileURLToPath(new URL('../site/', import.meta.url));
const origin = 'https://ymwrap.likecactus.com';
const windows = 'https://github.com/nvtin1104/ytmr/releases/latest/download/YM-Wrap-Windows-x64.zip';
const linux = 'https://github.com/nvtin1104/ytmr/releases/latest/download/YM-Wrap-Linux-amd64.deb';
const repo = 'https://github.com/nvtin1104/ytmr';
const guides = [
  {
    slug: 'youtube-music-windows', image: 'vinyl', width: 680, height: 288,
    vi: {
      title: 'Tải YouTube Music cho Windows 11 (64-bit) | YM Wrap',
      description: 'Tải YM Wrap cho Windows 11 x64: ứng dụng YouTube Music mã nguồn mở với phát nhạc nền, widget nổi, EQ 10 băng tần và 10 giao diện.',
      label: 'YouTube Music cho Windows', headline: 'Tải YouTube Music cho Windows 11',
      intro: 'YM Wrap là ứng dụng desktop mã nguồn mở dành cho người nghe YouTube Music trên Windows 11. Đóng cửa sổ chính, tiếp tục phát nhạc và điều khiển ngay từ widget hoặc khay hệ thống.',
      alt: 'Widget đĩa than của YM Wrap với nút phát nhạc và sóng âm',
      caption: 'Widget đĩa than có thể nổi trên màn hình làm việc.',
      action: ['Tải bản Windows x64 (.zip)', windows],
      sections: [
        ['Yêu cầu hệ thống', 'Windows 11 64-bit (Intel hoặc AMD) và Microsoft WebView2 Runtime. Bản ZIP portable không cần trình cài đặt riêng.'],
        ['Cách cài đặt YM Wrap trên Windows', 'Tải tệp ZIP từ bản phát hành GitHub mới nhất, sau đó thực hiện các bước sau:', ['Giải nén toàn bộ tệp ZIP vào một thư mục.', 'Mở ytmr.exe. Giữ ytmr-host.exe trong cùng thư mục để trình phát nền hoạt động.', 'Chọn ngôn ngữ và đăng nhập trên trang Google nếu muốn sử dụng thư viện cá nhân.']],
        ['Nghe nhạc mà không cần mở tab trình duyệt', 'Tìm bài hát, mở thư viện, chuyển bài hoặc quản lý hàng đợi từ ứng dụng. Khi đóng cửa sổ, trình phát nền vẫn có thể hoạt động. YM Wrap hỗ trợ phím điều khiển nhạc và bảng điều khiển đa phương tiện của Windows.'],
        ['Cá nhân hóa trình phát', 'Chọn từ 10 giao diện, 6 kiểu widget nổi và điều chỉnh âm thanh bằng EQ 10 băng tần. Với widget nổi, bạn có thể điều khiển nhạc ngay cả khi đang làm việc trong ứng dụng khác.'],
      ],
      questions: [
        ['YM Wrap có phải ứng dụng chính thức của YouTube không?', 'Không. Đây là dự án độc lập, sử dụng YouTube Music phiên bản web để phát nhạc và không liên kết với Google hay YouTube.'],
        ['Có cần YouTube Music Premium không?', 'Quảng cáo và quyền lợi Premium tương tự khi dùng YouTube Music trên web. YM Wrap không chặn quảng cáo hay tải nhạc về máy.'],
        ['Làm sao tắt hẳn ứng dụng?', 'Nhấp chuột phải vào biểu tượng YM Wrap ở khay hệ thống rồi chọn Thoát hoàn toàn.'],
      ],
    },
    en: {
      title: 'YouTube Music Desktop App for Windows 11 | YM Wrap',
      description: 'Download YM Wrap for Windows 11 x64, an open-source YouTube Music desktop app with background playback, floating widgets and a 10-band equalizer.',
      label: 'YouTube Music for Windows', headline: 'YouTube Music desktop app for Windows 11',
      intro: 'YM Wrap is an open-source desktop app for listening to YouTube Music on Windows 11. Close the main window, keep the music playing, and use the floating widget or system tray to control playback.',
      alt: 'YM Wrap vinyl floating widget with playback controls and an audio visualizer',
      caption: 'Keep the vinyl widget visible while working in another app.',
      action: ['Download Windows x64 (.zip)', windows],
      sections: [
        ['System requirements', 'You need 64-bit Windows 11 on an Intel or AMD processor and Microsoft WebView2 Runtime. The portable ZIP does not require a separate installer.'],
        ['How to install YM Wrap on Windows', 'Download the latest ZIP from GitHub Releases, then follow these steps:', ['Extract the entire ZIP to a folder of your choice.', 'Open ytmr.exe. Keep ytmr-host.exe in the same folder so the background player can run.', 'Choose your language and sign in on Google’s page if you want to access your personal library.']],
        ['Listen without keeping a browser tab open', 'Search for songs, open your library, skip tracks and manage the queue from the app. Playback can continue after the main window is closed. YM Wrap also supports media keys and Windows media controls.'],
        ['Make the player your own', 'Choose from 10 themes and 6 floating widget styles, or adjust the sound with the 10-band equalizer. The widget keeps essential playback controls within reach while you use other apps.'],
      ],
      questions: [
        ['Is YM Wrap an official YouTube app?', 'No. It is an independent project that plays music through the YouTube Music website and is not affiliated with Google or YouTube.'],
        ['Do I need YouTube Music Premium?', 'Ads and Premium benefits behave as they do on the YouTube Music website. YM Wrap does not block ads or download songs.'],
        ['How do I exit completely?', 'Right-click the YM Wrap icon in the system tray and choose the option to exit completely.'],
      ],
    },
  },
  {
    slug: 'youtube-music-linux', image: 'card', width: 640, height: 272,
    vi: {
      title: 'Tải YouTube Music cho Linux (Ubuntu, Debian) | YM Wrap',
      description: 'Cài YM Wrap trên Ubuntu 24.04 hoặc Debian 12 x64 bằng gói DEB. Nghe YouTube Music nền, dùng widget nổi và tùy chỉnh âm thanh.',
      label: 'YouTube Music cho Linux', headline: 'YouTube Music cho Ubuntu và Debian',
      intro: 'YM Wrap mang trải nghiệm YouTube Music lên desktop Linux với trình phát nền, widget nổi và bộ chỉnh âm thanh. Tải gói DEB 64-bit để sử dụng trên Debian 12 hoặc Ubuntu 24.04.',
      alt: 'Widget dạng thẻ YM Wrap với ảnh bìa và điều khiển phát nhạc',
      caption: 'Kiểu thẻ hiển thị ảnh bìa, tên bài hát và các nút điều khiển.',
      action: ['Tải bản Linux x64 (.deb)', linux],
      sections: [
        ['Hỗ trợ hệ điều hành nào?', 'Gói YM-Wrap-Linux-amd64.deb dành cho Debian 12 và Ubuntu 24.04 trên CPU Intel hoặc AMD 64-bit. Phiên bản này chưa dành cho Linux ARM.'],
        ['Cách cài đặt YouTube Music trên Linux', 'Mở terminal trong thư mục chứa tệp DEB vừa tải và chạy lệnh dưới đây. apt sẽ cài các thư viện cần thiết.', { code: 'sudo apt install ./YM-Wrap-Linux-amd64.deb' }, 'Sau khi cài đặt, mở YM Wrap từ menu ứng dụng hoặc chạy lệnh ytmr. Đăng nhập Google nếu muốn mở thư viện cá nhân.'],
        ['Phát nền và widget nổi', 'Dùng widget riêng để chuyển bài, tạm dừng hoặc chỉnh âm lượng. Bạn có thể chạy ytmr --widget để mở widget và ytmr --quit để thoát cả trình phát nền. Trên Wayland, vị trí và độ trong suốt của widget phụ thuộc vào trình quản lý cửa sổ.'],
        ['Tùy chỉnh trải nghiệm nghe nhạc', 'YM Wrap hỗ trợ giao diện tùy chỉnh, EQ 10 băng tần, chỉnh âm trầm, tốc độ phát và hẹn giờ tắt nhạc. Các tính năng bảng Widgets Win+W và bảng điều khiển đa phương tiện Windows chỉ có trên Windows.'],
      ],
      questions: [
        ['YM Wrap có phải trình tải nhạc YouTube không?', 'Không. Ứng dụng phát nhạc trực tuyến qua YouTube Music sử dụng Qt WebEngine trên Linux; không tải bài hát về máy hay chặn quảng cáo.'],
        ['Có thể dùng tài khoản Google không?', 'Có. Đăng nhập trên trang Google để truy cập thư viện và trải nghiệm YouTube Music của tài khoản.'],
      ],
    },
    en: {
      title: 'YouTube Music Desktop App for Linux (Ubuntu & Debian) | YM Wrap',
      description: 'Download the YM Wrap DEB for Ubuntu 24.04 or Debian 12 x64. Listen to YouTube Music in the background with floating widgets and audio controls.',
      label: 'YouTube Music for Linux', headline: 'YouTube Music desktop app for Linux',
      intro: 'YM Wrap brings YouTube Music to your Linux desktop with background playback, floating widgets and sound controls. The downloadable 64-bit DEB package targets Debian 12 and Ubuntu 24.04.',
      alt: 'YM Wrap card widget showing album art and playback controls',
      caption: 'The card widget displays album art, track information and playback controls.',
      action: ['Download Linux x64 (.deb)', linux],
      sections: [
        ['Supported Linux distributions', 'YM-Wrap-Linux-amd64.deb is intended for Debian 12 and Ubuntu 24.04 on 64-bit Intel or AMD computers. This package is not for ARM devices.'],
        ['How to install YouTube Music on Linux', 'Open a terminal in the folder containing the downloaded DEB file and run the following command. apt will install the required dependencies.', { code: 'sudo apt install ./YM-Wrap-Linux-amd64.deb' }, 'Launch YM Wrap from your application menu or run ytmr. Sign in with Google if you want to access your personal library.'],
        ['Background playback and floating controls', 'Use the floating widget to skip tracks, pause playback or change the volume. Run ytmr --widget to open it and ytmr --quit to exit the background player. Widget positioning and transparency on Wayland depend on the window manager.'],
        ['Customize your listening experience', 'YM Wrap offers multiple themes, a 10-band equalizer, bass and playback speed controls, and a sleep timer. Win+W board widgets and Windows media controls are Windows-only features.'],
      ],
      questions: [
        ['Is YM Wrap a YouTube music downloader?', 'No. It streams from YouTube Music using Qt WebEngine on Linux. It does not download songs or block ads.'],
        ['Can I use my Google account?', 'Yes. Sign in on Google’s page to access your personal YouTube Music library and account features.'],
      ],
    },
  },
  {
    slug: 'youtube-music-widget', image: 'vinyl', width: 680, height: 288,
    gallery: ['card', 'cover', 'backdrop', 'compact', 'minimal'],
    vi: {
      title: 'Widget YouTube Music nổi trên desktop | YM Wrap',
      description: 'Khám phá 6 kiểu widget YouTube Music cho Windows và Linux: đĩa than, thẻ, bìa lớn, nền bìa, thanh gọn và tối giản với sóng nhạc trực quan.',
      label: 'Widget YouTube Music', headline: 'Widget YouTube Music nổi trên desktop',
      intro: 'Điều khiển nhạc ngay trên màn hình làm việc với widget nổi của YM Wrap. Chuyển bài, tạm dừng hoặc chỉnh âm lượng mà không cần quay về cửa sổ chính.',
      alt: 'Kiểu widget đĩa than của YM Wrap', caption: 'Đĩa than với ảnh bìa, sóng nhạc và các nút điều khiển.',
      galleryLabels: ['Thẻ', 'Bìa lớn', 'Nền bìa', 'Thanh gọn', 'Tối giản'],
      action: ['Thử widget tương tác', '/#widgets'],
      sections: [
        ['6 kiểu widget để chọn', 'Dùng đĩa than khi muốn nhìn hiệu ứng trực quan, thẻ hoặc bìa lớn để ưu tiên ảnh bìa, nền bìa để tạo không gian nghe nhạc, hay thanh gọn và tối giản khi cần tiết kiệm diện tích màn hình.'],
        ['Cách bật và sử dụng widget', 'Trong YM Wrap, chọn Widget nổi ở thanh bên rồi chọn kiểu yêu thích. Bấm biểu tượng con mắt để hiện hoặc ẩn widget.', ['Kéo phần giữa để di chuyển; kéo cạnh hoặc góc để đổi kích thước.', 'Lăn chuột trên widget để điều chỉnh âm lượng, bấm ảnh bìa để mở cửa sổ chính.', 'Chọn hiệu ứng sóng nhạc, chẳng hạn cột âm thanh, vòng sóng hoặc dạng sóng âm.']],
        ['Widget nổi và bảng Widgets của Windows 11 khác nhau thế nào?', 'Widget nổi có sẵn trong bản ZIP. Thẻ trong bảng Widgets (Win + W) của Windows 11 cần đăng ký ứng dụng hoặc cài gói MSIX. Trên Linux, YM Wrap cung cấp widget nổi, không phải thẻ Win + W.'],
      ],
      questions: [
        ['Có thể đổi kích thước widget không?', 'Có. Widget hỗ trợ kích thước từ 200 × 56 đến 640 × 480 pixel; bấm đúp để trở về kích thước gốc.'],
        ['Sóng nhạc có sử dụng micro không?', 'Không. Trên Windows, YM Wrap lấy âm thanh từ WebView2 của ứng dụng khi phát nhạc và không lưu bản ghi.'],
      ],
    },
    en: {
      title: 'YouTube Music Floating Desktop Widget | YM Wrap',
      description: 'Explore six YouTube Music widget styles for Windows and Linux, including vinyl, card, cover art, backdrop, compact and minimal layouts with visualizers.',
      label: 'YouTube Music widget', headline: 'A floating YouTube Music desktop widget',
      intro: 'Keep music controls on your desktop with YM Wrap’s floating widget. Skip tracks, pause playback and adjust the volume without returning to the main player window.',
      alt: 'YM Wrap vinyl widget style', caption: 'The vinyl layout combines cover art, an audio visualizer and playback controls.',
      galleryLabels: ['Card', 'Large cover', 'Backdrop', 'Compact', 'Minimal'],
      action: ['Try the interactive widget demo', '/#widgets'],
      sections: [
        ['Six widget styles to choose from', 'Pick vinyl for a record-inspired view, card or large cover to highlight album art, backdrop for a more immersive view, or compact and minimal layouts to save desktop space.'],
        ['How to enable and use the widget', 'Open YM Wrap, choose Floating widgets in the sidebar and select a style. Use the eye icon to show or hide the widget.', ['Drag the middle to move it, or drag an edge or corner to resize it.', 'Scroll over the widget to change the volume; click cover art to open the main window.', 'Choose an audio visualizer, such as bars, a spinning spectrum or a waveform.']],
        ['Floating widget vs. the Windows 11 Widgets board', 'The portable ZIP includes the floating widget. The tile in the Windows 11 Widgets board (Win + W) requires app registration or an MSIX package. Linux supports the floating widget, not the Win + W board tile.'],
      ],
      questions: [
        ['Can I resize the widget?', 'Yes. Sizes range from 200 × 56 to 640 × 480 pixels; double-click to return to its original size.'],
        ['Does the visualizer use a microphone?', 'No. On Windows, YM Wrap captures audio from its own WebView2 player while music is playing and does not save recordings.'],
      ],
    },
  },
  {
    slug: 'youtube-music-equalizer',
    vi: {
      title: 'Equalizer cho YouTube Music trên máy tính | YM Wrap',
      description: 'Tùy chỉnh âm thanh YouTube Music trên Windows và Linux với EQ 10 băng tần, âm trầm, tốc độ phát và hẹn giờ tắt nhạc của YM Wrap.',
      label: 'Equalizer YouTube Music', headline: 'Equalizer 10 băng tần cho YouTube Music',
      intro: 'YM Wrap bổ sung các tùy chọn âm thanh cho YouTube Music trên máy tính. Dùng EQ 10 băng tần để tinh chỉnh âm trầm, giọng hát và dải cao phù hợp với tai nghe hoặc loa bạn sử dụng.',
      sections: [
        ['Điều chỉnh âm sắc theo cách nghe của bạn', 'Bộ EQ cho phép thay đổi từng vùng tần số riêng biệt. Hãy bắt đầu ở thiết lập mặc định và điều chỉnh nhẹ từng dải khi nghe một bài nhạc quen thuộc. Thay vì tăng tất cả các dải, chỉ chỉnh phần âm thanh bạn muốn thay đổi.'],
        ['Các tùy chọn âm thanh khác', 'Ngoài equalizer, YM Wrap có điều chỉnh âm trầm và tốc độ phát. Hẹn giờ tắt nhạc hữu ích khi nghe trước khi đi ngủ hoặc trong một phiên làm việc.'],
        ['Cách sử dụng equalizer', 'Tải ứng dụng cho hệ điều hành tương thích, mở mục cài đặt âm thanh của YM Wrap và phát một bài hát. Điều chỉnh các băng tần theo sở thích của bạn rồi so sánh với âm thanh gốc.'],
        ['Thiết lập giao diện để phù hợp với âm nhạc', 'Chọn một trong 10 giao diện và các hiệu ứng sóng nhạc của widget. Bạn có thể giữ widget nổi trên desktop trong khi sử dụng ứng dụng khác.'],
      ],
      questions: [
        ['Equalizer có áp dụng cho toàn bộ máy tính không?', 'Không. Đây là các thiết lập âm thanh trong YM Wrap, dành cho trình phát YouTube Music của ứng dụng.'],
        ['Tôi có thể tải nhạc bằng YM Wrap không?', 'Không. Ứng dụng phát nhạc trực tuyến, không cung cấp tính năng tải bài hát hay bỏ qua quảng cáo.'],
      ],
    },
    en: {
      title: 'YouTube Music Equalizer for Windows and Linux | YM Wrap',
      description: 'Fine-tune YouTube Music on Windows and Linux with YM Wrap’s 10-band equalizer, bass control, playback speed settings and sleep timer.',
      label: 'YouTube Music equalizer', headline: 'A 10-band equalizer for YouTube Music',
      intro: 'YM Wrap adds sound customization to YouTube Music on desktop. Use the 10-band equalizer to adjust bass, vocals and treble to suit your headphones or speakers.',
      sections: [
        ['Tune the sound to your listening preferences', 'The equalizer lets you adjust frequency ranges individually. Start with the default settings and make small adjustments while listening to a familiar track. Rather than boosting every band, change only the part of the sound you want to adjust.'],
        ['More audio controls', 'Along with the equalizer, YM Wrap offers bass and playback speed controls. A sleep timer can stop playback when you are listening before bed or during a timed work session.'],
        ['How to use the equalizer', 'Download YM Wrap for a supported operating system, open the app’s audio settings and play a track. Adjust the frequency bands to your taste and compare the result against the original sound.'],
        ['Pair the sound with a visualizer', 'Select one of 10 themes and use the widget’s visualizer effects for a personalized experience. Leave the floating widget visible while working in another app.'],
      ],
      questions: [
        ['Does the equalizer change all computer audio?', 'No. These sound settings apply within YM Wrap, to its YouTube Music player.'],
        ['Can I download songs with YM Wrap?', 'No. It streams music and does not provide song downloads or ad blocking.'],
      ],
    },
  },
];

const copy = {
  vi: { home: 'Trang chủ', other: 'English', faq: 'Câu hỏi thường gặp', related: 'Khám phá thêm về YM Wrap', start: 'Tải YM Wrap', windows: 'Windows 11 x64', linux: 'Linux x64 (.deb)', source: 'Mã nguồn GitHub', independent: 'YM Wrap là dự án độc lập, không liên kết với Google hay YouTube.' },
  en: { home: 'Home', other: 'Tiếng Việt', faq: 'Frequently asked questions', related: 'Explore more of YM Wrap', start: 'Download YM Wrap', windows: 'Windows 11 x64', linux: 'Linux x64 (.deb)', source: 'Source code on GitHub', independent: 'YM Wrap is an independent project unaffiliated with Google or YouTube.' },
};

const escape = value => String(value).replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]);
const pathFor = (guide, lang) => `${lang === 'en' ? '/en' : ''}/${guide.slug}/`;
const absolute = path => origin + path;
const imageFor = image => `/assets/widgets/${image || 'vinyl'}.webp`;

function section([heading, ...parts]) {
  return `<section class="guide-section"><h2>${escape(heading)}</h2>\n${parts.map(part => Array.isArray(part)
    ? `    <ol>${part.map(item => `<li>${escape(item)}</li>`).join('')}</ol>`
    : typeof part === 'object' ? `    <pre><code>${escape(part.code)}</code></pre>` : `    <p>${escape(part)}</p>`).join('\n')}\n  </section>`;
}

function render(guide, lang) {
  const page = guide[lang], ui = copy[lang], other = lang === 'en' ? 'vi' : 'en';
  const url = absolute(pathFor(guide, lang));
  const image = absolute('/assets/og-image.png');
  const shareAlt = lang === 'en' ? 'YM Wrap for Windows 11 and Linux with a vinyl widget' : 'YM Wrap cho Windows 11 và Linux cùng widget đĩa than';
  const schema = {
    '@context': 'https://schema.org', '@graph': [
      { '@type': 'WebPage', '@id': `${url}#page`, url, name: page.headline, description: page.description, inLanguage: lang, isPartOf: { '@id': `${origin}/#website` }, about: { '@id': `${origin}/#app` }, breadcrumb: { '@id': `${url}#breadcrumb` } },
      { '@type': 'BreadcrumbList', '@id': `${url}#breadcrumb`, itemListElement: [
        { '@type': 'ListItem', position: 1, name: ui.home, item: `${origin}/` },
        { '@type': 'ListItem', position: 2, name: page.label, item: url },
      ] },
    ],
  };
  const picture = guide.image ? `<figure class="guide-figure"><img src="${imageFor(guide.image)}" width="${guide.width}" height="${guide.height}" alt="${escape(page.alt)}" fetchpriority="high"><figcaption>${escape(page.caption)}</figcaption></figure>` : '';
  const gallery = guide.gallery ? `<div class="guide-gallery">${guide.gallery.map((img, i) => `<figure><img src="${imageFor(img)}" alt="${escape(page.galleryLabels[i])}" loading="lazy"><figcaption>${escape(page.galleryLabels[i])}</figcaption></figure>`).join('')}</div>` : '';
  return `<!DOCTYPE html>
<html lang="${lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escape(page.title)}</title>
  <meta name="description" content="${escape(page.description)}">
  <meta name="robots" content="index, follow, max-image-preview:large">
  <meta name="theme-color" content="#faf9f5">
  <link rel="canonical" href="${url}">
  <link rel="alternate" hreflang="vi" href="${absolute(pathFor(guide, 'vi'))}">
  <link rel="alternate" hreflang="en" href="${absolute(pathFor(guide, 'en'))}">
  <link rel="alternate" hreflang="x-default" href="${absolute(pathFor(guide, 'vi'))}">
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="YM Wrap">
  <meta property="og:locale" content="${lang === 'en' ? 'en_US' : 'vi_VN'}">
  <meta property="og:title" content="${escape(page.title)}">
  <meta property="og:description" content="${escape(page.description)}">
  <meta property="og:url" content="${url}">
  <meta property="og:image" content="${image}">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="${escape(shareAlt)}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="${escape(page.title)}">
  <meta name="twitter:description" content="${escape(page.description)}">
  <meta name="twitter:image" content="${image}">
  <meta name="twitter:image:alt" content="${escape(shareAlt)}">
  <link rel="icon" href="/icon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="/landing.css?v=seo1">
  <link rel="stylesheet" href="/guide.css?v=1">
  <script type="application/ld+json">${JSON.stringify(schema).replace(/</g, '\\u003c')}</script>
</head>
<body class="guide-page">
  <header class="wrap guide-header">
    <a class="brand" href="/"><img src="/icon.svg" width="36" height="36" alt="">YM Wrap</a>
    <nav class="guide-nav" aria-label="${escape(ui.home)}"><a href="/">${escape(ui.home)}</a><a hreflang="${other}" lang="${other}" href="${pathFor(guide, other)}">${escape(ui.other)}</a></nav>
  </header>
  <main class="wrap guide-main">
    <nav class="breadcrumb" aria-label="${lang === 'en' ? 'Breadcrumb' : 'Đường dẫn'}"><a href="/">${escape(ui.home)}</a><span aria-hidden="true">/</span><span aria-current="page">${escape(page.label)}</span></nav>
    <article class="guide-article">
      <div class="guide-intro${picture ? ' has-picture' : ''}">
        <div><h1>${escape(page.headline)}</h1><p class="guide-lead">${escape(page.intro)}</p>
        ${page.action ? `<a class="button primary" href="${escape(page.action[1])}">${escape(page.action[0])}</a>` : `<a class="button primary" href="${pathFor(guides[0], lang)}">${escape(ui.windows)}</a> <a class="button" href="${pathFor(guides[1], lang)}">${escape(ui.linux)}</a>`}</div>
        ${picture}
      </div>
      <div class="guide-content">
        ${section(page.sections[0])}${gallery ? `\n        ${gallery}` : ''}
        ${page.sections.slice(1).map(section).join('\n        ')}
        <section class="guide-section guide-faq"><h2>${escape(ui.faq)}</h2>
          ${page.questions.map(([q, a]) => `<div><h3>${escape(q)}</h3><p>${escape(a)}</p></div>`).join('\n          ')}
        </section>
      </div>
    </article>
    <section class="guide-related"><h2>${escape(ui.related)}</h2><ul>${guides.filter(g => g !== guide).map(g => `<li><a href="${pathFor(g, lang)}">${escape(g[lang].label)} <span aria-hidden="true">↗</span></a></li>`).join('')}</ul></section>
  </main>
  <footer class="wrap guide-footer"><span>${escape(ui.independent)}</span><a href="${repo}">${escape(ui.source)}</a></footer>
</body>
</html>
`;
}

let mismatch = false;
function emit(path, content) {
  const file = join(site, path);
  if (process.argv.includes('--check')) {
    try { if (readFileSync(file, 'utf8').replace(/\r\n/g, '\n') === content) return; } catch { /* Missing output. */ }
    mismatch = true;
    console.error(`Out of date: ${path}`);
  } else {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
    console.log(`Generated ${path}`);
  }
}

for (const guide of guides) {
  for (const lang of ['vi', 'en']) emit(`${pathFor(guide, lang).slice(1)}index.html`, render(guide, lang));
}
const urls = ['/', ...guides.flatMap(guide => ['vi', 'en'].map(lang => pathFor(guide, lang)))];
emit('sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.map(url => `  <url><loc>${absolute(url)}</loc></url>`).join('\n')}\n</urlset>\n`);
emit('robots.txt', `User-agent: *\nAllow: /\n\nSitemap: ${origin}/sitemap.xml\n`);
if (mismatch) process.exitCode = 1;
