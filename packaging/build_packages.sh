#!/usr/bin/env bash
# Builds installers for Debian/Ubuntu (.deb), RHEL/Fedora/ALT Linux (.rpm), Windows (.exe) and portable archives.
set -euo pipefail
P="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$HOME/Загрузки/Lin Organizer"
WORK="$(mktemp -d /tmp/opencode/pkg.XXXXXX)"
VER="1.0.0"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT" "$WORK"
source "$HOME/.cargo/env" 2>/dev/null || true

echo "== Building Linux binary =="
"$P/build.sh"

echo "== Building Windows binary =="
mkdir -p "$P/target/windows"
rustc -O --target x86_64-pc-windows-gnu \
  -C linker=/tmp/opencode/tools/mingw/usr/bin/x86_64-w64-mingw32-gcc \
  "$P/src/main.rs" -o "$P/target/windows/lin-organizer.exe"

# Shared assets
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
Keywords=organizer;cleaner;autostart;optimi;система;очистка;автозагрузка;
EOF

cat > "$WORK/lin-organizer.svg" << 'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#4f8cff"/><stop offset="1" stop-color="#7c3aed"/></linearGradient></defs><rect width="64" height="64" rx="14" fill="url(#g)"/><path d="M32 9 12 17v15c0 12 8.5 21.5 20 23 11.5-1.5 20-11 20-23V17L32 9z" fill="none" stroke="#fff" stroke-width="3.5" stroke-linejoin="round"/><path d="m24 32 6 6 11-11" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>
EOF

# ---------- DEB (Debian / Ubuntu) ----------
echo "== Building .deb =="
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
 Автозагрузка, очистка кэша, управление пакетами и службами,
 настройки системы, иконки и описания программ из Wikipedia/Iconify.
 Графический интерфейс.
EOF
cat > "$D/DEBIAN/postinst" << 'EOF'
#!/bin/sh
set -e
if [ -x /usr/bin/update-desktop-database ]; then update-desktop-database /usr/share/applications || true; fi
if [ -x /usr/bin/gtk-update-icon-cache ]; then gtk-update-icon-cache -q /usr/share/icons/hicolor || true; fi
EOF
chmod 755 "$D/DEBIAN/postinst"
dpkg-deb --build --root-owner-group "$D" "$OUT/lin-organizer_${VER}_amd64.deb"

# ---------- RPM (RedHat / Fedora / ALT Linux) ----------
echo "== Building .rpm =="
R="$WORK/rpm"
mkdir -p "$R/BUILD" "$R/RPMS" "$R/SOURCES" "$R/SPECS" "$R/SRPMS" "$R/BUILDROOT" "$R/tmp"
cp "$P/target/release/lin-organizer" "$R/SOURCES/"
cp "$WORK/lin-organizer.desktop" "$R/SOURCES/"
cp "$WORK/lin-organizer.svg" "$R/SOURCES/"
cp "$P/README.md" "$R/SOURCES/"
cp "$P/packaging/lin-organizer.spec" "$R/SPECS/"
RPM_ROOT=/tmp/opencode/tools/rpm
if [ -x "$RPM_ROOT/usr/bin/rpmbuild" ]; then
  RPM_CONFIGDIR="$RPM_ROOT/usr/lib/rpm" \
  LD_LIBRARY_PATH="$RPM_ROOT/usr/lib/x86_64-linux-gnu" \
  "$RPM_ROOT/usr/bin/rpmbuild" --macros="$RPM_ROOT/usr/lib/rpm/macros" \
    --define "_topdir $R" --define "_dbpath $R/db" --define "_tmppath $R/tmp" \
    -bb "$R/SPECS/lin-organizer.spec"
  cp "$R"/RPMS/*/lin-organizer-*.rpm "$OUT/"
else
  RPM_CONFIGDIR="$RPM_ROOT/usr/lib/rpm" \
  LD_LIBRARY_PATH="$RPM_ROOT/usr/lib/x86_64-linux-gnu" \
  "$RPM_ROOT/usr/bin/rpmbuild" -bb "$R/SPECS/lin-organizer.spec"
  cp "$R"/RPMS/*/lin-organizer-*.rpm "$OUT/"
fi

# ---------- Windows ----------
echo "== Building Windows installers =="
cp "$P/target/windows/lin-organizer.exe" "$OUT/LinOrganizer-${VER}-win64-Setup.exe"
cp "$P/target/windows/lin-organizer.exe" "$OUT/LinOrganizer-${VER}-win64-portable.exe"
mkdir -p "$WORK/win"
cp "$P/target/windows/lin-organizer.exe" "$WORK/win/lin-organizer.exe"
cp "$P/README.md" "$WORK/win/README.txt"
cat > "$WORK/win/Install.bat" << 'EOF'
@echo off
lin-organizer.exe --install
EOF
python3 -c "import zipfile,sys; z=zipfile.ZipFile(sys.argv[2],'w',zipfile.ZIP_DEFLATED); [z.write(sys.argv[1]+'/'+f,f) for f in ['lin-organizer.exe','README.txt','Install.bat']]; z.close()" "$WORK/win" "$OUT/LinOrganizer-${VER}-win64.zip"

# ---------- Linux portable tarball ----------
tar -czf "$OUT/lin-organizer-${VER}-linux-x86_64.tar.gz" -C "$P/target/release" lin-organizer

echo "== Ready in $OUT =="
ls -lh "$OUT"
