#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source "$HOME/.cargo/env" 2>/dev/null || true
mkdir -p target/release lib
# ensure libgcc_s.so symlink exists for linking on systems missing the dev symlink
if [ ! -e lib/libgcc_s.so ] && [ -e /usr/lib/x86_64-linux-gnu/libgcc_s.so.1 ]; then
  ln -sf /usr/lib/x86_64-linux-gnu/libgcc_s.so.1 lib/libgcc_s.so
fi
rustc -O \
  -C linker=/usr/bin/ld \
  -C link-arg=-dynamic-linker=/lib64/ld-linux-x86-64.so.2 \
  -C link-arg=/usr/lib/x86_64-linux-gnu/Scrt1.o \
  -C link-arg=/usr/lib/x86_64-linux-gnu/crti.o \
  -C link-arg=-L/usr/lib/x86_64-linux-gnu \
  -C link-arg=-L/lib/x86_64-linux-gnu \
  -C link-arg=-L"$(pwd)/lib" \
  -C link-arg=-lc \
  -C link-arg=-lgtk-3 \
  -C link-arg=-lgdk-3 \
  -C link-arg=-lgdk_pixbuf-2.0 \
  -C link-arg=-lgobject-2.0 \
  -C link-arg=-lglib-2.0 \
  -C link-arg=/usr/lib/x86_64-linux-gnu/crtn.o \
  -L native=/usr/lib/x86_64-linux-gnu \
  -L native="$(pwd)/lib" \
  src/main.rs -o target/release/lin-organizer
echo "Built: target/release/lin-organizer"
