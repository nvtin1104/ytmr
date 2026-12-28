#!/usr/bin/env bash
# Build on Debian 12 to keep the glibc baseline usable on Ubuntu 24.04 too.
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(dpkg --print-architecture)" = amd64
if [[ -n $(git status --porcelain) ]]; then
    echo "Commit changes first so the bundled source matches the binaries." >&2
    exit 1
fi
commit=$(git rev-parse HEAD)
export SOURCE_DATE_EPOCH=$(git show -s --format=%ct HEAD)
version=$(python3 -c 'import tomllib;print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')
# Share the release dependency build between tests and the two executables.
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_PANIC=unwind
cargo test --workspace --release --locked
cargo build --workspace --release --locked

mkdir -p target/linux
root=$(mktemp -d target/linux/pkg.XXXXXXXX)
trap 'rm -rf -- "$root"' EXIT
chmod 755 "$root"
doc=$root/usr/share/doc/ym-wrap
install -d "$root"/{DEBIAN,usr/bin,usr/lib/ym-wrap} "$doc"
install -m755 target/release/ytmr target/release/ytmr-host "$root/usr/lib/ym-wrap/"
ln -s ../lib/ym-wrap/ytmr "$root/usr/bin/ytmr"
install -Dm644 crates/ytmr-ui/ui/icons/ytmr.png "$root/usr/share/icons/hicolor/64x64/apps/ym-wrap.png"
install -Dm644 packaging/linux/ym-wrap.desktop "$root/usr/share/applications/ym-wrap.desktop"
install -m644 LICENSE "$doc/copyright"
printf '%s\n' "$commit" > "$doc/commit"
python3 packaging/linux/notices.py "$doc"
git archive --format=tar.gz --prefix=ym-wrap/ --output="$doc/source.tar.gz" "$commit" -- \
    Cargo.toml Cargo.lock README.md LICENSE crates docs packaging presets scripts themes widgets \
    site/assets/widgets/card.webp site/assets/widgets/vinyl.webp

cat > "$root/DEBIAN/control" <<EOF
Package: ym-wrap
Version: $version+git$SOURCE_DATE_EPOCH.${commit:0:8}
Architecture: amd64
Maintainer: YM Wrap <nvtin1104@users.noreply.github.com>
Section: sound
Priority: optional
Homepage: https://ymwrap.likecactus.com/
Depends: libc6 (>= 2.36), libgcc-s1, python3, python3-pyqt6, python3-pyqt6.qtwebengine (>= 6.4), fontconfig, fonts-dejavu-core, fonts-font-awesome, fonts-noto-cjk, ca-certificates, libpulse0, libxkbcommon-x11-0, libxcb-cursor0, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libwayland-client0, libegl1, libgl1
Recommends: qt6-wayland
Description: YouTube Music desktop player with a floating widget
 YM Wrap runs a background player with custom themes, a queue and an equalizer.
EOF
deb=target/linux/YM-Wrap-Linux-amd64.deb
dpkg-deb --root-owner-group -Zxz -z6 --build "$root" "$deb"
sha256sum "$deb"
