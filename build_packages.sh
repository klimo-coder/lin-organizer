#!/usr/bin/env bash
# Сборка установщиков Lin Organizer 2.0.0 (чистый Rust, без Python и браузера).
set -euo pipefail
P="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$HOME/Загрузки/Lin Organizer"
WORK="$(mktemp -d /tmp/opencode/pkg.XXXXXX)"
VER="2.1.0"
MINGW="/tmp/opencode/tools/cross/usr/bin"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT" "$WORK"
source "$HOME/.cargo/env" 2>/dev/null || true

echo "== Linux (GTK3, dlopen) =="
"$P/build.sh"

echo "== Windows x64 / x86 =="
mkdir -p "$P/target/windows"
rustc -O --target x86_64-pc-windows-gnu -C linker="$MINGW/x86_64-w64-mingw32-gcc" \
  "$P/src/main.rs" -o "$P/target/windows/lin-organizer.exe"
rustc -O --target i686-pc-windows-gnu -C linker="$MINGW/i686-w64-mingw32-gcc" \
  "$P/src/main.rs" -o "$P/target/windows/lin-organizer-x86.exe"
rustc -O "$P/packaging/pack.rs" -o "$WORK/pack"

cat > "$WORK/lin-organizer.desktop" << 'EOF'
[Desktop Entry]
Type=Application
Name=Lin Organizer
GenericName=System Organizer
Comment=Бесплатный аналог Reg Organizer
Exec=lin-organizer
Icon=lin-organizer
Terminal=false
Categories=System;Monitor;Utility;
EOF
cat > "$WORK/lin-organizer.svg" << 'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#4f8cff"/><stop offset="1" stop-color="#7c3aed"/></linearGradient></defs><rect width="64" height="64" rx="14" fill="url(#g)"/><path d="M32 9 12 17v15c0 12 8.5 21.5 20 23 11.5-1.5 20-11 20-23V17L32 9z" fill="none" stroke="#fff" stroke-width="3.5" stroke-linejoin="round"/><path d="m24 32 6 6 11-11" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>
EOF

echo "== .deb =="
D="$WORK/deb"
mkdir -p "$D/DEBIAN" "$D/usr/bin" "$D/usr/share/applications" "$D/usr/share/icons/hicolor/scalable/apps" "$D/usr/share/doc/lin-organizer"
cp "$P/target/release/lin-organizer" "$D/usr/bin/"
chmod 755 "$D/usr/bin/lin-organizer"
cp "$WORK/lin-organizer.desktop" "$D/usr/share/applications/"
cp "$WORK/lin-organizer.svg" "$D/usr/share/icons/hicolor/scalable/apps/lin-organizer.svg"
cp "$P/README.md" "$D/usr/share/doc/lin-organizer/"
cat > "$D/DEBIAN/control" << EOF
Package: lin-organizer
Version: $VER
Section: utils
Priority: optional
Architecture: amd64
Depends: curl | wget
Maintainer: Lin Organizer <lin-organizer@local>
Description: Бесплатный аналог Reg Organizer
 Нативное графическое приложение: автозагрузка, полное удаление пакетов
 (apt purge + autoremove, snap --purge, flatpak), очистка, службы,
 настройки и проверка антивирусом без рекламы.
EOF
dpkg-deb --build --root-owner-group "$D" "$OUT/lin-organizer_${VER}_amd64.deb" >/dev/null

echo "== Windows installers =="
for pair in "x64:lin-organizer.exe" "x86:lin-organizer-x86.exe"; do
  arch=${pair%%:*}; bin=${pair##*:}
  cp "$P/target/windows/$bin" "$OUT/LinOrganizer-${VER}-win${arch}-Setup.exe"
  cp "$P/target/windows/$bin" "$OUT/LinOrganizer-${VER}-win${arch}-portable.exe"
  W="$WORK/win-$arch"; mkdir -p "$W"
  cp "$P/target/windows/$bin" "$W/lin-organizer.exe"
  cp "$P/README.md" "$W/README.txt"
  printf '@echo off\r\nlin-organizer.exe --install\r\n' > "$W/Install.bat"
  "$WORK/pack" "$OUT/LinOrganizer-${VER}-win${arch}.zip" "$W" lin-organizer.exe README.txt Install.bat
done

tar -czf "$OUT/lin-organizer-${VER}-linux-x86_64.tar.gz" -C "$P/target/release" lin-organizer
echo "== Ready in $OUT =="
ls -lh "$OUT"
