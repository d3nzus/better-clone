#!/usr/bin/env bash
set -euo pipefail

REPO="d3nzus/postclone"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

fail() {
    echo "error: $1" >&2
    exit 1
}

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
    Linux)
        case "$arch" in
            x86_64 | amd64) asset="postclone-linux-x86_64" ;;
            *) fail "unsupported Linux architecture: $arch" ;;
        esac
        ;;
    Darwin)
        fail "macOS binaries are not published yet"
        ;;
    MINGW* | MSYS* | CYGWIN*)
        fail "on Windows, run 'irm https://d3nzus.github.io/postclone/install.ps1 | iex' in PowerShell"
        ;;
    *)
        fail "unsupported operating system: $os"
        ;;
esac

url="https://github.com/$REPO/releases/latest/download/$asset"

mkdir -p "$INSTALL_DIR"
curl -fsSL "$url" -o "$INSTALL_DIR/postclone" ||
    fail "failed to download $url"
chmod +x "$INSTALL_DIR/postclone"

# Add INSTALL_DIR to PATH in the user's shell config if not already present.
path_line="export PATH=\"$INSTALL_DIR:\$PATH\""
for rc in "$HOME/.bashrc" "$HOME/.zshrc" "$HOME/.profile"; do
    if [ -f "$rc" ] && ! grep -Fq "$path_line" "$rc" 2>/dev/null; then
        printf '\n%s\n' "$path_line" >> "$rc"
    fi
done

# Create .bashrc if none of the common rc files exist (e.g. fresh account).
if [ ! -f "$HOME/.bashrc" ] && [ ! -f "$HOME/.zshrc" ] && [ ! -f "$HOME/.profile" ]; then
    printf '%s\n' "$path_line" > "$HOME/.profile"
fi

echo "postclone installed. Please restart your terminal."
