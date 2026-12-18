#!/usr/bin/env bash
# Linux x64: builds the release program and makes a relocatable tar.gz and a .deb, both with
# the cartoon pictures. Output: target/installers. Needs cargo, cmake, a C++ compiler, the X11
# development packages FLTK needs, and dpkg-deb for the .deb.
set -euo pipefail

VERSION="${1:-${VERSION:-0.1.0-alpha}}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build --release -p open-eqms-desktop

OUT="$ROOT/target/installers"
NAME="open-eqms-$VERSION-linux-x64"
mkdir -p "$OUT"
# The package is put together in a temporary folder: a source tree on a Windows drive (WSL)
# has no Unix permissions, and dpkg-deb refuses such folders.
STAGE="$(mktemp -d)"
trap 'rm -rf -- "$STAGE"' EXIT
chmod 0755 "$STAGE"
TREE="$STAGE/$NAME"
mkdir -p "$TREE/bin" "$TREE/share/open-eqms" "$TREE/share/doc/open-eqms" \
         "$TREE/share/applications" "$TREE/share/icons/hicolor/256x256/apps"

install -m 0755 "${CARGO_TARGET_DIR:-target}/release/open-eqms-desktop" "$TREE/bin/open-eqms-desktop"

# Launcher: works from the menu where the working folder is the home folder, and keeps the
# journal and settings out of the program folder.
cat > "$TREE/bin/open-eqms" <<'LAUNCHER'
#!/bin/sh
here="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
work="${HOME}/Documents/Open-EQMS"
mkdir -p "$work"
cd "$work"
exec "$here/open-eqms-desktop" "$@"
LAUNCHER
chmod 0755 "$TREE/bin/open-eqms"

install -m 0644 LICENSE THIRD_PARTY_NOTICES.md docs/USER_GUIDE.md "$TREE/share/doc/open-eqms/"
sed "s/@VERSION@/$VERSION/" packaging/README-install.txt > "$TREE/share/doc/open-eqms/README.txt"
install -m 0644 apps/open-eqms-demo/assets/open-eqms-logo-256.png \
  "$TREE/share/icons/hicolor/256x256/apps/open-eqms.png"
install -m 0644 packaging/linux/open-eqms.desktop "$TREE/share/applications/open-eqms.desktop"

if [ -n "${CARTOONS_DIR:-}" ] && [ -d "$CARTOONS_DIR" ]; then
  mkdir -p "$TREE/share/open-eqms/cartoons"
  install -m 0644 "$CARTOONS_DIR"/*.png "$TREE/share/open-eqms/cartoons/"
  echo "Pictures: $(ls "$TREE/share/open-eqms/cartoons" | wc -l)"
elif [ "${REQUIRE_CARTOONS:-0}" = "1" ]; then
  echo "REQUIRE_CARTOONS=1 but CARTOONS_DIR is missing" >&2
  exit 1
else
  echo "warning: no picture pack (CARTOONS_DIR): building without cartoons" >&2
fi

# tar.gz (unpack anywhere, run bin/open-eqms)
tar -C "$STAGE" --owner=0 --group=0 -czf "$OUT/$NAME.tar.gz" "$NAME"
echo "Archive: $OUT/$NAME.tar.gz"

# .deb (installs under /usr)
if command -v dpkg-deb >/dev/null 2>&1; then
  DEB="$STAGE/deb-root"
  mkdir -p "$DEB/usr" "$DEB/DEBIAN"
  cp -a "$TREE/bin" "$TREE/share" "$DEB/usr/"
  # the desktop entry and the launcher run from /usr/bin
  cat > "$DEB/DEBIAN/control" <<CONTROL
Package: open-eqms
Version: ${VERSION//-/\~}
Section: misc
Priority: optional
Architecture: amd64
Maintainer: Dromation <noreply@users.noreply.github.com>
Depends: libc6, libx11-6, libxext6, libxft2, libxinerama1, libxcursor1, libxrender1, libxfixes3, libpango-1.0-0, libpangoxft-1.0-0, libcairo2, libfontconfig1
Recommends: curl, xdg-utils
Homepage: https://github.com/dromation/open-eqms
Description: Open-EQMS pre-alpha demo
 Native desktop demo of the Open-EQMS quality management system (GPL-2.0-only).
 Pre-alpha: not production-ready, not certified or compliant.
CONTROL
  dpkg-deb --root-owner-group --build "$DEB" "$OUT/open-eqms_${VERSION//-/\~}_amd64.deb"
  echo "Package: $OUT/open-eqms_${VERSION//-/\~}_amd64.deb"
else
  echo "warning: dpkg-deb not found: no .deb made" >&2
fi

(cd "$OUT" && sha256sum ./*.tar.gz ./*.deb > SHA256-linux.txt 2>/dev/null || true)
