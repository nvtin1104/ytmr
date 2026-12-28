# YM Wrap

Nghe YouTube Music trên Windows 11 và Linux ngay cả khi đóng cửa sổ. Dùng widget nổi để chuyển bài, tạm dừng và chỉnh âm lượng.

**[Windows 11 x64 (ZIP)](https://github.com/nvtin1104/ytmr/releases/latest/download/YM-Wrap-Windows-x64.zip)** · **[Linux x64 (DEB)](https://github.com/nvtin1104/ytmr/releases/latest/download/YM-Wrap-Linux-amd64.deb)**

<p>
  <img src="site/assets/widgets/vinyl.webp" width="47%" alt="Widget đĩa than">
  <img src="site/assets/widgets/card.webp" width="47%" alt="Widget dạng thẻ với ảnh bìa">
</p>

## Tính năng

- Tìm bài hát, mở thư viện, xem lời bài hát và quản lý hàng đợi.
- Tùy chỉnh 10 giao diện và 6 kiểu widget với sóng nhạc chuyển động theo bài đang phát.
- Chỉnh EQ 10 băng tần, âm trầm, tốc độ phát và hẹn giờ tắt nhạc.

## Bắt đầu

- **Windows 11 x64** cần WebView2 Runtime. Giải nén toàn bộ ZIP rồi mở `ytmr.exe`, giữ `ytmr-host.exe` trong cùng thư mục.
- **Debian 12 / Ubuntu 24.04 x64** dùng gói DEB. Trong thư mục vừa tải, chạy `sudo apt install ./YM-Wrap-Linux-amd64.deb` rồi mở **YM Wrap** từ menu ứng dụng.

Chọn ngôn ngữ và đăng nhập trên trang của Google để mở thư viện cá nhân.

Để dừng cả nhạc nền, nhấp chuột phải vào biểu tượng YM Wrap ở khay hệ thống và chọn **Thoát hoàn toàn**. Trên Linux có thể chạy `ytmr --quit`.

YM Wrap là dự án độc lập, không liên kết với Google hay YouTube. Quảng cáo và quyền lợi Premium giống như trên YouTube Music phiên bản web.

[Hướng dẫn sử dụng](docs/README.md) · [Biên dịch từ mã nguồn](docs/README.md#biên-dịch-và-đóng-gói) · [GPL-3.0-only](LICENSE)
