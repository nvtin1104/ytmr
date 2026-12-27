# YM Wrap

Ứng dụng YouTube Music cho Windows, viết bằng Rust. Nhạc phát tiếp khi đóng cửa
sổ, âm thanh và giao diện tùy chỉnh riêng, có sóng nhạc và widget nổi.

Nhạc do trang `music.youtube.com` chính thức phát trong một WebView2 ẩn, bằng tài
khoản của bạn. YM Wrap không phải sản phẩm của Google hay YouTube, không chặn
quảng cáo và không tải nhạc về. Quyền lợi Premium giống như khi nghe trên web.

Tên cũ là ytmr, Otoha Music rồi Youtube MWrap. Tên file, thư mục dữ liệu và mã nguồn
vẫn dùng ytmr để bản cài sẵn được cập nhật tại chỗ, không mất đăng nhập và cài đặt.

## Có gì

- Trang chủ, tìm kiếm, thư viện, lịch sử, hàng đợi, lời bài hát, thích bài hát.
- 8 playstyle có sẵn và trình chỉnh sửa: EQ 10 băng, bass, cân bằng âm lượng, tốc
  độ, chuyển bài mờ dần, hẹn giờ tắt.
- 10 giao diện có sẵn, thẻ nào cũng có hình xem trước, và trình chỉnh sửa: 5 bố cục (Bìa lớn, Đĩa than,
  Cassette, Tối giản, Lời bài hát), màu bất kỳ, mọi font trên máy, nền từ bìa hoặc
  ảnh của bạn, hình bìa, thanh tiến trình, nút nào được hiện.
- Sóng nhạc theo âm thanh thật, 5 kiểu, ở trang Đang phát, thanh phát và widget nổi.
- Đóng cửa sổ thì giao diện thoát hẳn, nhạc vẫn chạy. Mở lại hoặc thoát hoàn toàn
  từ biểu tượng ở khay hệ thống.
- Widget nổi luôn nằm trên cùng, kéo mép để đổi cỡ, có tab riêng với 6 kiểu có sẵn.
  Mỗi kiểu giữ cài đặt và cỡ của riêng nó, không phụ thuộc giao diện của app.
- Thẻ trên bảng Widgets của Windows 11 (Win+W), bảng media của Windows và phím media.
- Giao diện tiếng Việt, Anh, Nhật, Hàn và Tây Ban Nha.

## Cài đặt

Cần Windows 11 (chưa thử trên Windows 10), WebView2 Runtime và
[Rust](https://rustup.rs) 1.95+ với bộ công cụ MSVC. Đóng gói cần thêm Windows SDK.

### Chạy thẳng

```powershell
cargo build --release
```

```powershell
.\target\release\ytmr.exe
```

Hai file `ytmr.exe` và `ytmr-host.exe` phải nằm cùng thư mục. Cách này có đủ mọi thứ
trừ thẻ Win+W.

### Cài thành ứng dụng, có thẻ Win+W

Bật Developer Mode trong Settings, rồi:

```powershell
pwsh packaging\build.ps1 -Register
```

YM Wrap sẽ có trong Start và chạy từ `target\msix\layout`, nên đừng xóa thư mục đó khi
còn dùng. Để ghim thẻ: Win+W, dấu +, chọn YM Wrap. Máy cần có Windows App Runtime 1.8.

Để đưa cho máy khác, ký gói bằng một chứng chỉ. `new-certificate.ps1` tạo chứng chỉ
tự ký và in ra mã của nó; khóa riêng nằm trong kho chứng chỉ của bạn.

```powershell
pwsh packaging\new-certificate.ps1
pwsh packaging\build.ps1 -Thumbprint <mã chứng chỉ>
```

Máy nhận cần cả `ytmr.msix` và `ytmr.cer` trong `target\msix`. Trước lần cài đầu, chạy
lệnh này bằng quyền quản trị rồi mới mở `ytmr.msix`. Từ đó máy sẽ chấp nhận mọi gói ký
bằng chứng chỉ này, nên chỉ làm khi tin người gửi:

```powershell
Import-Certificate ytmr.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
```

### Ngôn ngữ

Lần đầu mở, app hỏi bạn muốn dùng ngôn ngữ nào và chọn sẵn ngôn ngữ của Windows nếu
có. Muốn đổi thì bấm "Ngôn ngữ" ở thanh bên. Tiêu đề và mô tả lấy từ YouTube Music
cũng theo ngôn ngữ này. Riêng tên và mô tả widget trong bảng chọn của Win+W theo ngôn
ngữ của Windows.

### Đăng nhập

Bấm "Đăng nhập" ở thanh bên để mở trang Tài khoản, rồi đăng nhập trên trang của Google.
YM Wrap không thấy mật khẩu; cookie nằm trong hồ sơ WebView2 và không rời khỏi đó.

Cũng ở trang Tài khoản, bạn có thể đổi sang tài khoản hoặc kênh khác, và đăng xuất.
Đăng xuất xóa cookie trên máy này; muốn thu hồi hẳn phiên đăng nhập thì làm ở trang
quản lý thiết bị của Google.

## Dùng

| Phím | Tác dụng |
|---|---|
| Space | Phát / tạm dừng |
| Ctrl+← / Ctrl+→ | Bài trước / bài tiếp |
| Ctrl+F | Tìm kiếm |
| Esc | Quay lại |

Trên widget nổi: kéo ở giữa để di chuyển, kéo mép hoặc góc để đổi cỡ (từ 200x56 đến
640x480), bấm đúp để về cỡ gốc của kiểu đang dùng, lăn chuột để chỉnh âm lượng, bấm vào
bìa để mở cửa sổ chính. Nút nhỏ ở góc phải để ẩn. Bố cục tự đổi theo chỗ: thấp thì một
hàng, rộng thì bìa bên trái, cao thì bìa ở trên; khi chật, thời gian ẩn trước, rồi tới
nút thích, rồi nút bài trước và bài tiếp.

Bấm "Widget nổi" ở thanh bên để chọn và sửa kiểu; nút con mắt cạnh đó bật tắt widget.

### Playstyle, Giao diện và kiểu widget

Playstyle và Giao diện độc lập và ghép với nhau tùy ý. **Playstyle** là cách nhạc nghe và phát:
tốc độ, EQ, bass, chuyển bài. **Giao diện** là cách app trông: màu, nền, bố cục, sóng
nhạc. **Kiểu widget** chỉ dành cho widget nổi. Sửa trong app hoặc bằng tay; phần nào bỏ trống sẽ lấy giá trị mặc định.

Mỗi playstyle là một file TOML trong `%APPDATA%\ytmr\presets`:

```toml
name = "Thư giãn"

[mode]
shuffle = false       # bỏ dòng này để giữ nguyên lựa chọn hiện tại
repeat = "ALL"        # NONE, ALL, ONE; bỏ dòng này để giữ nguyên
radio = true          # hết hàng đợi thì phát bài tương tự
speed = 0.9
fade_ms = 1200        # mờ dần khi chuyển bài
sleep_minutes = 45    # 0 là không hẹn giờ

[sound]
eq = [2, 2, 1, 0, 0, 0, 0, -1, -2, -3]   # dB, từ 31 Hz đến 16 kHz
bass = 2
normalize = true      # làm đều đoạn to và đoạn nhỏ
keep_pitch = false    # false: đổi tốc độ thì đổi cả cao độ
```

Mỗi giao diện là một file trong `%APPDATA%\ytmr\themes`. Màu viết dạng `"#rrggbb"`, số
không ghi đơn vị là phần trăm:

```toml
name = "Của tôi"

[colors]
accent = ""           # để trống thì lấy từ bìa
second = "#4dabf7"    # đi cùng màu nhấn trong sóng hai màu
background = "#101014"
text = ""             # để trống thì tự chọn cho dễ đọc

[background]
kind = "cover"        # glow, plain, gradient, cover, picture
second = ""           # màu cuối của gradient
angle = 160           # hướng của gradient, theo độ
picture = ""          # tên file trong %LOCALAPPDATA%\ytmr\backgrounds
blur = 60
dim = 55              # phủ màu nền lên ảnh để chữ dễ đọc
everywhere = true     # false: chỉ trang Đang phát

[text]
font = "Segoe UI"
size = 100            # 85 đến 120

[player]
layout = "vinyl"      # cover, vinyl, cassette, minimal, lyrics
controls = "center"   # left, center, right
cover_size = 90
cover_shape = "rounded"   # rounded, square, round
progress = "wavy"     # thin, thick, wavy
button_size = 100     # 80 đến 130
shuffle = true        # các dòng này ẩn hoặc hiện từng nút
repeat = true
like = true
timer = true
volume = true
queue = true

[wave]
player = true         # hiện ở trang Đang phát và thanh phát
bar = true
style = "mirror"      # flow, bars, mirror, line, ring
color = "two"         # accent, two, cover
sensitivity = 100
height = 60
smooth = 40
opacity = 60

[window]
radius = 12           # góc bo, theo pixel
icons_only = false    # thanh bên chỉ có biểu tượng
compact_bar = false   # thanh phát gọn
```

Mỗi kiểu widget là một file trong `%APPDATA%\ytmr\widgets`:

```toml
name = "Góc bàn"
layout = "vinyl"      # cover, vinyl, minimal, backdrop

[colors]              # như trong giao diện
accent = "#e0a458"
second = ""
background = ""
text = ""

[background]
kind = "gradient"     # glow, plain, gradient, cover, picture
second = "#2a1c4d"
angle = 160
picture = ""
blur = 60
dim = 55

[text]
font = "Segoe UI"
size = 100            # 85 đến 120

[player]
cover_shape = "rounded"   # rounded, square, round
progress = "wavy"     # thin, thick, wavy
skip = true           # nút bài trước và bài tiếp, khi đủ chỗ
like = true
time = true

[wave]
show = true
style = "flow"        # flow, bars, mirror, line
color = "two"         # accent, two, cover
sensitivity = 100
height = 60
smooth = 40
opacity = 60

[window]
width = 340           # cỡ gốc, 200 đến 640
height = 144          # 56 đến 480
radius = 12           # Windows chỉ bo góc cửa sổ tới 8 pixel, bìa thì bo đủ
opacity = 100         # 40 đến 100
```

Vị trí của widget và cỡ bạn đã kéo cho từng kiểu nằm trong `%APPDATA%\ytmr\widget.toml`.

Lần đầu chạy bản 0.3, playstyle của bản cũ được tách làm đôi: phần giao diện thành một
giao diện cùng tên, phần âm thanh ở lại. Lần đầu chạy bản 0.5, vẻ ngoài của widget đang
dùng được giữ thành một kiểu tên "Của tôi". File cũ không bị sửa.

Sóng nhạc chuyển động theo âm thanh thật. Cửa sổ nhờ Windows đưa tiếng của riêng
WebView2 trong app này, chỉ khi có sóng đang hiện và nhạc đang phát; không nghe micro
hay app khác, không ghi và không gửi đi đâu.

## Bộ nhớ

Private working set trên một máy Windows 11, chưa đăng nhập, gồm mọi tiến trình
WebView2. Số thật dao động khoảng ±30 MB theo bài và theo máy.

| Trạng thái | RAM |
|---|---|
| Phát nền 10 phút | khoảng 200 MB |
| Phát nền 25 phút, chuyển bài khoảng 20 lần | khoảng 230 MB |
| Đỉnh lúc tải trang | khoảng 340 MB |
| Tạm dừng quá 10 phút (trang tự đóng, phát lại đúng chỗ) | 3–5 MB |
| Cửa sổ chính, thêm | 15–24 MB |
| Cửa sổ chính có sóng nhạc, thêm | 26–36 MB |
| Widget nổi, thêm | 4–9 MB, tới 15 MB khi kéo hết cỡ |

Sóng nhạc được vẽ bằng CPU, 25 hình mỗi giây ở cửa sổ chính và 20 ở widget. Trên một
Ryzen 7 H 255, cửa sổ chính dùng 8–10% của một nhân khi sóng hiện và dưới 1% khi không
hiện, tạm dừng hoặc thu nhỏ. Widget dùng 3–5% khi có sóng và gần như không gì ở các kiểu
khác. Đĩa than quay 60 hình mỗi giây: khoảng 4% ở widget và 15% ở trang Đang phát.

Gần hết RAM là Chromium. Những gì app làm để giữ nó nhỏ:

- không tải hình và font của trang, chọn hình video 144p (âm thanh vẫn là Opus 251);
- không dùng GPU cho trang ẩn;
- sau mỗi bài, cho trang vẽ vài khung hình để nó tự dọn hàng đợi cũ. Trang bị ẩn
  không bao giờ vẽ, nên nếu không làm vậy nó giữ thêm khoảng 5 MB mỗi bài;
- đóng hẳn trang khi tạm dừng lâu;
- giao diện vẽ bằng CPU, vì driver GPU chiếm hơn 100 MB cho mỗi cửa sổ.

Đo lại bằng `scripts\measure-ram.ps1`.

## Cấu trúc

```
ytmr-host.exe  (luôn chạy)            ytmr.exe  (chạy khi cần)
 ├ WebView2 ẩn + bridge.js             ├ cửa sổ chính (Slint)
 ├ khay, bảng media, hẹn giờ           └ --widget: widget nổi
 ├ thẻ Win+W                                  │
 └ named pipe  ◄──── mỗi dòng một JSON ───────┘
```

| Đường dẫn | Nội dung |
|---|---|
| `crates/ytmr-core` | Kiểu dữ liệu, giao thức pipe, playstyle, giao diện, kiểu widget, đọc dữ liệu trang |
| `crates/ytmr-host` | Tiến trình nền; `src/board` là thẻ Win+W |
| `crates/ytmr-host/js/bridge.js` | Mọi thứ phụ thuộc vào bên trong trang YouTube Music |
| `crates/ytmr-ui` | Cửa sổ chính và widget nổi |
| `crates/ytmr-ui/lang` | Bản dịch chữ trong các file `.slint` |
| `crates/ytmr-core/src/language.rs` | Danh sách ngôn ngữ và mọi chữ còn lại |
| `presets`, `themes`, `widgets` | Playstyle, giao diện và kiểu widget có sẵn |
| `packaging` | Manifest, hình và script tạo gói MSIX |

Host là nơi duy nhất giữ trạng thái; các cửa sổ chỉ gửi lệnh và hiển thị. Hàng đợi do
trang giữ, nên radio, gợi ý và lịch sử nghe đúng với tài khoản.

### Phát triển

```powershell
cargo test
```

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

- `YTMR_DATA_DIR`: đặt thành một thư mục trống để chạy một bản hoàn toàn riêng, không
  đụng tới đăng nhập và cài đặt thật.
- `YTMR_IDLE_SECS`: số giây tạm dừng trước khi host đóng trang (mặc định 600).
- Vẽ mọi trang ra ảnh mà không mở cửa sổ nào: đặt `YTMR_SNAPSHOTS` thành một thư mục
  có sẵn rồi chạy `cargo test -p ytmr-ui take_all -- --ignored`.
- `scripts/measure-ram.ps1`: RAM của host và mọi tiến trình nó mở.
- `crates/ytmr-host/src/board/bindings.rs` do `windows-bindgen` sinh ra từ
  `Microsoft.Windows.Widgets.winmd` của Windows App Runtime 1.8; đừng sửa tay.

### Thêm ngôn ngữ

1. Thêm ngôn ngữ và bảng chữ của nó vào `language.rs`; thiếu câu nào thì không biên
   dịch được.
2. Chép một file `crates/ytmr-ui/lang/<mã>/LC_MESSAGES/ytmr-ui.po` sang thư mục có mã
   mới rồi dịch. `cargo test` báo nếu còn thiếu câu.
3. Thêm `packaging/Strings/<mã>/Resources.resw` và một dòng `Resource` trong
   `AppxManifest.xml`.

## Giới hạn

- YouTube Music không có API công khai. Khi trang thay đổi, một số mục có thể ngừng
  chạy cho tới khi `bridge.js` hoặc `innertube.rs` được cập nhật.
- Không có crossfade chồng hai bài, vì trang chỉ có một trình phát.
- Thoát hoàn toàn rồi mở lại thì hàng đợi không được khôi phục.
- Thẻ Win+W không hoạt động khi đang chạy bản không cài từ gói.

## Giấy phép

Copyright (C) 2026 Tin

YM Wrap là phần mềm tự do, phát hành theo [GNU GPL phiên bản 3](LICENSE)
(`GPL-3.0-only`) và không kèm bất kỳ bảo đảm nào. Ai phân phối app, kể cả bản đã
sửa, phải giữ giấy phép này và cung cấp mã nguồn tương ứng.

Giao diện dùng [Slint](https://slint.dev) theo GPLv3. Các thư viện khác giữ giấy
phép riêng của chúng; `packaging\notices.ps1` gom các thông báo đó vào gói MSIX
(`THIRD-PARTY.txt` và `RUST-LIBRARY.html`).

YM Wrap không liên kết với Google hay YouTube.
