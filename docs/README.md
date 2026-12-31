# Hướng dẫn YM Wrap

[Trang dự án](../README.md) · [Cấu hình](#cấu-hình) · [Biên dịch và đóng gói](#biên-dịch-và-đóng-gói) · [Phát triển](#phát-triển)

## Sử dụng

Lần đầu mở, YM Wrap gợi ý ngôn ngữ của hệ điều hành nếu có bản dịch. Bạn có thể đổi trong mục **Ngôn ngữ** ở thanh bên. Ứng dụng hỗ trợ tiếng Việt, Anh, Nhật, Hàn và Tây Ban Nha.

### Tài khoản

Chọn **Đăng nhập** ở thanh bên, sau đó đăng nhập trên trang của Google. YM Wrap phát nhạc qua `music.youtube.com` trong WebView2 trên Windows hoặc Qt WebEngine trên Linux. Cookie đăng nhập được lưu trong hồ sơ trình duyệt riêng trên máy.

Bạn có thể đổi tài khoản, chuyển kênh hoặc đăng xuất trong mục **Tài khoản**. Đăng xuất xóa cookie trên máy này. Để thu hồi phiên đăng nhập trên các thiết bị khác, hãy dùng trang quản lý thiết bị của Google.

### Phím tắt

| Phím | Thao tác |
|---|---|
| `Space` | Phát hoặc tạm dừng |
| `Ctrl` + `←` / `→` | Bài trước hoặc bài tiếp theo |
| `Ctrl` + `F` | Tìm kiếm |
| `Esc` | Quay lại |

YM Wrap cũng hỗ trợ phím điều khiển nhạc và bảng điều khiển đa phương tiện của Windows.

### Widget nổi

Chọn **Widget nổi** ở thanh bên để chỉnh kiểu. Bấm biểu tượng con mắt bên cạnh để hiện hoặc ẩn widget.

- Kéo ở giữa để di chuyển. Kéo cạnh hoặc góc để đổi kích thước từ 200 × 56 đến 640 × 480 pixel. Bấm đúp để trở về kích thước gốc.
- Lăn chuột để chỉnh âm lượng. Bấm ảnh bìa để mở cửa sổ chính.
- Khi thu nhỏ widget, thời gian phát sẽ ẩn trước, tiếp theo là nút thích và hai nút chuyển bài.

Bản ZIP có sẵn widget nổi. Thẻ trong bảng Widgets của Windows 11 (`Win` + `W`) cần [đăng ký ứng dụng hoặc cài gói MSIX](#biên-dịch-và-đóng-gói).

## Cấu hình

Trên Linux, thư mục tương ứng với `%APPDATA%\ytmr` là `~/.config/ytmr`, còn `%LOCALAPPDATA%\ytmr` là `~/.local/share/ytmr`. YM Wrap tôn trọng `XDG_CONFIG_HOME` và `XDG_DATA_HOME`.

Bạn có thể chỉnh âm thanh, giao diện và widget riêng biệt trong ứng dụng hoặc sửa các file TOML bên dưới. Các mục bỏ trống sẽ dùng giá trị mặc định. Tên file và thư mục vẫn là `ytmr` để giữ dữ liệu của các bản cũ.

### Playstyle

Mỗi file trong `%APPDATA%\ytmr\presets` lưu một nhóm cài đặt phát nhạc. Ứng dụng có sẵn 8 nhóm.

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

### Giao diện

Các file trong `%APPDATA%\ytmr\themes` quy định màu sắc, ảnh nền, bố cục và sóng nhạc. Viết mã màu theo dạng `"#rrggbb"`. Các thông số về kích thước và hiệu ứng dùng phần trăm trừ khi có ghi chú khác.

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

### Kiểu widget

Mỗi kiểu có một file riêng trong `%APPDATA%\ytmr\widgets`.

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

Vị trí và kích thước đã chỉnh của từng kiểu được lưu trong `%APPDATA%\ytmr\widget.toml`.

Bản 0.3 tách giao diện khỏi playstyle cũ. Bản 0.5 lưu kiểu widget đang dùng thành **Của tôi**. Cả hai lần chuyển đổi đều giữ nguyên file cũ.

Để vẽ sóng nhạc, YM Wrap lấy âm thanh của riêng WebView2 trong ứng dụng khi nhạc đang phát và sóng đang hiển thị. Tính năng này không dùng micro và không lưu bản ghi.

## Biên dịch và đóng gói

### Linux x64

Gói `YM-Wrap-Linux-amd64.deb` dành cho Debian 12 và Ubuntu 24.04 trên máy Intel hoặc AMD 64 bit. Mở terminal trong thư mục tải về và chạy các lệnh sau.

```sh
sudo apt install ./YM-Wrap-Linux-amd64.deb
ytmr
```

Dùng `ytmr --widget` để mở widget và `ytmr --quit` để thoát cả trình phát nền. Trên Wayland, trình quản lý cửa sổ quyết định vị trí và độ trong suốt của widget. Các tính năng Win+W và bảng điều khiển đa phương tiện Windows chỉ có trên Windows.

Để tạo gói từ mã nguồn, dùng bản sao Git sạch trên Debian 12 với Rust stable, `rust-docs`, `build-essential`, `cmake`, `pkg-config`, `libfontconfig1-dev`, `python3` và `dpkg`. Chạy `bash packaging/linux/build.sh` ở thư mục gốc. Script kiểm thử, biên dịch và tạo gói trong `target/linux/` kèm mã nguồn và giấy phép. Cài bằng `apt` để lấy cả Qt WebEngine và các phông chữ cần thiết.

### Windows

Dùng Windows 11, WebView2 Runtime và [Rust](https://rustup.rs) 1.95 trở lên với bộ công cụ MSVC. Chạy các lệnh PowerShell sau từ thư mục gốc của dự án.

```powershell
cargo build --release --locked
.\target\release\ytmr.exe
```

Giữ `ytmr.exe` và `ytmr-host.exe` trong cùng thư mục.

### Tự động phát hành Windows và Linux

Mỗi lần đẩy lên `main`, [GitHub Actions](https://github.com/nvtin1104/ytmr/actions/workflows/windows.yml) kiểm thử và đóng gói Windows và Linux. Khi cả hai thành công và commit vẫn là đầu nhánh, GitHub phát hành ZIP và DEB cùng nhau. Nếu build lỗi, nút tải trên web và README vẫn trỏ đến [bản phát hành thành công gần nhất](https://github.com/nvtin1104/ytmr/releases/latest).

Để chạy lại, mở workflow và chọn **Run workflow** trên `main`. Để tự đóng gói trên Windows x64, dùng PowerShell 7.3 trở lên trong bản sao Git sạch có cài thành phần `rust-docs`.

```powershell
pwsh packaging\portable.ps1
```

Gói tải nằm ở `target\portable\YM-Wrap-Windows-x64.zip`. Không cần đưa ZIP vào Git. Khi sửa nội dung website, chạy `npx wrangler deploy` từ thư mục gốc để cập nhật Cloudflare.

### Trang SEO của website

Landing page nằm trong `site/index.html`. Các trang hướng dẫn Windows, Linux, widget và equalizer có bản tiếng Việt và tiếng Anh, được tạo thành HTML tĩnh để đọc được cả khi tắt JavaScript. Sửa nội dung trong `scripts/build-seo.mjs`, sau đó chạy:

```sh
node scripts/build-seo.mjs
node scripts/build-seo.mjs --check
npx wrangler deploy
```

Script cũng cập nhật `site/sitemap.xml` và `site/robots.txt`. Giữ canonical theo tên miền `https://ymwrap.likecactus.com/`; gửi sitemap này trong Google Search Console sau khi triển khai. Không sửa trực tiếp các trang hướng dẫn đã sinh.

### Đăng ký ứng dụng trên máy phát triển

Cài Windows SDK và Windows App Runtime 1.8, sau đó bật Developer Mode trong Settings.

```powershell
pwsh packaging\build.ps1 -Register
```

Mở YM Wrap từ Start. Windows chạy trực tiếp từ `target\msix\layout`, vì vậy hãy giữ thư mục này trong suốt thời gian sử dụng. Để ghim thẻ, nhấn `Win` + `W`, bấm **+** và chọn **YM Wrap**.

### Tạo gói MSIX cho máy khác

Script đầu tiên tạo chứng chỉ tự ký và in ra mã nhận diện. Khóa riêng nằm trong kho chứng chỉ của bạn. Thay `<mã chứng chỉ>` trong lệnh thứ hai bằng mã vừa nhận.

```powershell
pwsh packaging\new-certificate.ps1
pwsh packaging\build.ps1 -Thumbprint <mã chứng chỉ>
```

Chép `ytmr.msix` và `ytmr.cer` từ `target\msix` sang máy nhận. Chỉ nhập chứng chỉ khi bạn tin tưởng người gửi vì Windows sẽ chấp nhận cả những gói khác ký bằng chứng chỉ đó. Trước lần cài đầu, mở PowerShell với quyền quản trị tại thư mục chứa hai file và chạy lệnh sau, rồi mở `ytmr.msix`.

```powershell
Import-Certificate ytmr.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
```

## Phát triển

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
| `crates/ytmr-host` | Tiến trình nền và thẻ Win+W trong `src/board` |
| `crates/ytmr-host/js/bridge.js` | Mọi thứ phụ thuộc vào bên trong trang YouTube Music |
| `crates/ytmr-ui` | Cửa sổ chính và widget nổi |
| `crates/ytmr-ui/lang` | Bản dịch chữ trong các file `.slint` |
| `crates/ytmr-core/src/language.rs` | Danh sách ngôn ngữ và mọi chữ còn lại |
| `presets`, `themes`, `widgets` | Playstyle, giao diện và kiểu widget có sẵn |
| `packaging` | Các script đóng gói ZIP, MSIX và DEB |

Tiến trình nền quản lý trạng thái phát. Các cửa sổ gửi lệnh và hiển thị kết quả. YouTube Music quản lý hàng đợi, gợi ý và lịch sử nghe.

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

- Đặt `YTMR_DATA_DIR` thành một thư mục trống để chạy thử mà không ảnh hưởng đến tài khoản và cài đặt hiện tại.
- Đặt `YTMR_IDLE_SECS` để đổi thời gian chờ trước khi đóng trang lúc tạm dừng. Mặc định là 600 giây.
- Đặt `YTMR_SNAPSHOTS` thành một thư mục có sẵn rồi chạy `cargo test -p ytmr-ui take_all -- --ignored` để xuất ảnh giao diện.
- Dùng `windows-bindgen` với `Microsoft.Windows.Widgets.winmd` của Windows App Runtime 1.8 để tạo lại `crates/ytmr-host/src/board/bindings.rs` khi cần.

### Thêm ngôn ngữ

1. Thêm ngôn ngữ và bảng dịch vào `crates/ytmr-core/src/language.rs`.
2. Sao chép một bản dịch vào `crates/ytmr-ui/lang/<mã>/LC_MESSAGES/ytmr-ui.po` rồi dịch các chuỗi. Chạy `cargo test` để kiểm tra.
3. Thêm `packaging/Strings/<mã>/Resources.resw` và khai báo `Resource` trong `packaging/AppxManifest.xml`.

### Bộ nhớ và hiệu năng

Số đo dưới đây là bộ nhớ riêng đang dùng trên một máy Windows 11 khi chưa đăng nhập, tính cả WebView2. Kết quả có thể dao động khoảng 30 MB tùy bài hát và máy. Dùng `scripts\measure-ram.ps1` để đo lại.

| Trạng thái | RAM |
|---|---|
| Phát nền 10 phút | khoảng 200 MB |
| Phát nền 25 phút, chuyển bài khoảng 20 lần | khoảng 230 MB |
| Đỉnh lúc tải trang | khoảng 340 MB |
| Tạm dừng quá 10 phút (trang tự đóng, phát lại đúng chỗ) | 3–5 MB |
| Cửa sổ chính, thêm | 15–24 MB |
| Cửa sổ chính có sóng nhạc, thêm | 26–36 MB |
| Widget nổi, thêm | 4–9 MB, tới 15 MB khi kéo hết cỡ |

Trên máy Ryzen 7 H 255 đã thử nghiệm, sóng nhạc chạy ở 25 khung hình/giây trong cửa sổ chính và 20 khung hình/giây trên widget. Mức dùng CPU tương ứng là 8–10% và 3–5% của một nhân. Đĩa than quay ở 60 khung hình/giây, dùng khoảng 15% của một nhân trên trang Đang phát và 4% trên widget.

Trang ẩn bỏ qua hình ảnh và phông chữ, chọn video 144p và tắt tăng tốc GPU. Sau mỗi bài, trang vẽ vài khung hình để giải phóng hàng đợi cũ. Giao diện dùng trình kết xuất phần mềm. Khi tạm dừng đủ lâu, tiến trình nền đóng trang để tiết kiệm bộ nhớ.

## Giới hạn

- Các thay đổi trên YouTube Music có thể khiến một số tính năng tạm ngừng hoạt động cho đến khi cập nhật `bridge.js` hoặc `innertube.rs`.
- Ứng dụng không chặn quảng cáo, không tải nhạc về và không phát chồng hai bài khi chuyển bài.
- Hàng đợi không được khôi phục sau khi thoát hẳn ứng dụng.

## Giấy phép

Copyright (C) 2026 Tin. YM Wrap phát hành theo [GNU GPL phiên bản 3](../LICENSE) (`GPL-3.0-only`), không kèm bảo đảm. Khi phân phối lại, hãy cung cấp giấy phép và mã nguồn tương ứng.

Giao diện dùng [Slint](https://slint.dev) theo GPLv3. Các thư viện khác giữ giấy phép riêng. Script `packaging\notices.ps1` gom thông báo vào `THIRD-PARTY.txt` và `RUST-LIBRARY.html` trong gói MSIX.
