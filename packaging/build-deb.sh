#!/bin/sh
# Build the switchyard-server Debian package with dpkg-deb.
# Usage: packaging/build-deb.sh <version>
set -eu

VERSION=${1:?usage: build-deb.sh <version>}
ARCH=amd64
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
DIST="$ROOT/dist"
PKGROOT="$DIST/pkgroot"

rm -rf "$PKGROOT"
mkdir -p "$PKGROOT/DEBIAN" "$PKGROOT/usr/bin" "$PKGROOT/usr/lib/systemd/system" \
    "$PKGROOT/etc/switchyard" "$DIST"

cargo build --manifest-path "$ROOT/Cargo.toml" --release --locked -p switchyard-server
install -m 0755 "$ROOT/target/release/switchyard-server" "$PKGROOT/usr/bin/switchyard-server"
install -m 0644 "$ROOT/packaging/switchyard-server.service" \
    "$PKGROOT/usr/lib/systemd/system/switchyard-server.service"
install -m 0640 "$ROOT/packaging/routes.toml" "$PKGROOT/etc/switchyard/routes.toml"

cat > "$PKGROOT/DEBIAN/control" <<EOF
Package: switchyard-server
Version: $VERSION
Architecture: $ARCH
Maintainer: Sub-Net e.U. <florian.berthold@sub-net.at>
Section: net
Priority: optional
Installed-Size: $(du -sk "$PKGROOT/usr" | cut -f1)
Homepage: https://git.exil.es/Sub-Net-Public/switchyard
Description: Rust LLM routing proxy (NVIDIA NeMo Switchyard fork)
 Routes requests across providers, translates between OpenAI Chat,
 OpenAI Responses and Anthropic Messages APIs, and records Prometheus
 metrics. No listener auth — bind to trusted networks only.
EOF

printf '%s\n' "/etc/switchyard/routes.toml" > "$PKGROOT/DEBIAN/conffiles"

cat > "$PKGROOT/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if ! getent passwd switchyard >/dev/null; then
    useradd --system --home-dir /var/lib/switchyard --shell /usr/sbin/nologin switchyard
fi
systemctl daemon-reload || true
EOF
chmod 0755 "$PKGROOT/DEBIAN/postinst"

DEB="$DIST/switchyard-server_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$PKGROOT" "$DEB"
rm -rf "$PKGROOT"
echo "$DEB"
