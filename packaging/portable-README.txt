YM Wrap @VERSION@ — Windows 11 x64 · WebView2 Runtime

Tiếng Việt
Giải nén toàn bộ tệp ZIP và mở ytmr.exe. Giữ ytmr-host.exe trong cùng thư mục.
Bản này có widget nổi. Thẻ trong bảng Widgets của Windows (Win+W) cần gói MSIX.

English
Extract the entire ZIP and run ytmr.exe. Keep ytmr-host.exe in the same folder.
Floating widgets are included. The Windows Widgets board (Win+W) requires the MSIX package.

日本語
ZIP ファイルをすべて展開し、ytmr.exe を起動してください。ytmr-host.exe は同じフォルダーに置いてください。
フローティングウィジェットは使えます。Windows のウィジェットボード（Win+W）には MSIX が必要です。

한국어
ZIP 파일의 압축을 모두 푼 후 ytmr.exe를 실행하세요. ytmr-host.exe와 같은 폴더에 두세요.
플로팅 위젯을 사용할 수 있습니다. Windows 위젯 보드(Win+W)에는 MSIX 패키지가 필요합니다.

Español
Extrae todo el ZIP y ejecuta ytmr.exe. Mantén ytmr-host.exe en la misma carpeta.
Los widgets flotantes están incluidos. El panel de widgets de Windows (Win+W) requiere el paquete MSIX.

GPL-3.0-only · LICENSE.txt
Source · source.zip
https://github.com/nvtin1104/ytmr/tree/@COMMIT@

Build (PowerShell, extracted source directory)
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --locked
