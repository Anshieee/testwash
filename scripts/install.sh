#!/usr/bin/env sh
# Minimal, zero-telemetry installer for testwash (Linux x86_64/arm64 & macOS arm64).
# Verifies SHA256SUMS.txt before placing the binary.
# Uninstall: rm -f "${INSTALL_DIR:-$HOME/.local/bin}/testwash"
set -eu

REPO="Echolonius/testwash"
VERSION="${TESTWASH_VERSION:-latest}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS-$ARCH" in
  Linux-x86_64)                ASSET="testwash-linux-x86_64.tar.gz" ;;
  Linux-aarch64|Linux-arm64)   ASSET="testwash-linux-aarch64.tar.gz" ;;
  Darwin-arm64)                ASSET="testwash-macos-arm64.tar.gz" ;;
  *)
    echo "testwash installer: unsupported platform $OS/$ARCH (install via 'cargo install testwash' instead)." >&2
    exit 1
    ;;
esac

if [ "$VERSION" = "latest" ]; then
  BASE_URL="https://github.com/$REPO/releases/latest/download"
else
  BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
fi

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT INT TERM

echo "Downloading $ASSET..."
curl --proto '=https' --tlsv1.2 -fsSL "$BASE_URL/$ASSET" -o "$TMPDIR/$ASSET"
curl --proto '=https' --tlsv1.2 -fsSL "$BASE_URL/SHA256SUMS.txt" -o "$TMPDIR/SHA256SUMS.txt"

echo "Verifying SHA256 checksum..."
EXPECTED="$(awk -v f="$ASSET" '$2 == f {print $1}' "$TMPDIR/SHA256SUMS.txt")"
if [ -z "$EXPECTED" ]; then
  echo "testwash installer: could not find checksum for $ASSET in SHA256SUMS.txt" >&2
  exit 1
fi
if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL="$(sha256sum "$TMPDIR/$ASSET" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL="$(shasum -a 256 "$TMPDIR/$ASSET" | awk '{print $1}')"
else
  echo "testwash installer: sha256sum/shasum not found; aborting unverified install." >&2
  exit 1
fi
if [ "$EXPECTED" != "$ACTUAL" ]; then
  echo "testwash installer: checksum mismatch! Expected $EXPECTED, got $ACTUAL" >&2
  exit 1
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMPDIR/$ASSET" -C "$TMPDIR" testwash
mv "$TMPDIR/testwash" "$INSTALL_DIR/testwash"
chmod +x "$INSTALL_DIR/testwash"

echo "Installed testwash to $INSTALL_DIR/testwash"
echo "Verify:    $INSTALL_DIR/testwash --demo"
echo "Uninstall: rm -f $INSTALL_DIR/testwash"
