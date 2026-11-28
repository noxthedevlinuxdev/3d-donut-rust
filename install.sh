#!/usr/bin/env sh
# Install the `donut` CLI from the latest GitHub release.
#
# Environment overrides:
#   DONUT_REPO        owner/repo        (default: noxthedevlinuxdev/3d-donut-rust)
#   DONUT_VERSION     release tag       (default: latest)
#   DONUT_INSTALL_DIR install directory (default: $HOME/.local/bin)

set -eu

REPO="${DONUT_REPO:-noxthedevlinuxdev/3d-donut-rust}"
VERSION="${DONUT_VERSION:-latest}"
INSTALL_DIR="${DONUT_INSTALL_DIR:-$HOME/.local/bin}"
TMP_DIR=""

info() {
    printf '%s\n' "$*" >&2
}

die() {
    info "error: $*"
    exit 1
}

cleanup() {
    if [ -n "$TMP_DIR" ] && [ -d "$TMP_DIR" ]; then
        rm -rf "$TMP_DIR"
    fi
}
trap cleanup EXIT INT TERM

if command -v curl >/dev/null 2>&1; then
    download() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
    download() { wget -q "$1" -O "$2"; }
else
    die "curl or wget is required"
fi

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
    Linux)
        case "$arch" in
            x86_64 | amd64) target="x86_64-unknown-linux-musl" ;;
            aarch64 | arm64) target="aarch64-unknown-linux-gnu" ;;
            *) die "unsupported Linux architecture: $arch" ;;
        esac
        ;;
    Darwin)
        case "$arch" in
            x86_64) target="x86_64-apple-darwin" ;;
            arm64 | aarch64) target="aarch64-apple-darwin" ;;
            *) die "unsupported macOS architecture: $arch" ;;
        esac
        ;;
    *)
        die "unsupported operating system: $os"
        ;;
esac

asset="donut-${target}.tar.gz"
if [ "$VERSION" = "latest" ]; then
    base="https://github.com/$REPO/releases/latest/download"
else
    base="https://github.com/$REPO/releases/download/$VERSION"
fi
url="$base/$asset"

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/donut-install.XXXXXX")"

info "Downloading $asset..."
download "$url" "$TMP_DIR/$asset"

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$asset" -C "$TMP_DIR"

for bin in donut donut-no-math; do
    if [ -f "$TMP_DIR/$bin" ]; then
        install -m 0755 "$TMP_DIR/$bin" "$INSTALL_DIR/$bin"
    fi
done

info "Installed donut to $INSTALL_DIR/donut"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *) info "Add $INSTALL_DIR to your PATH, then run: donut" ;;
esac
