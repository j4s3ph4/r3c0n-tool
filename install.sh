#!/usr/bin/env bash
set -Eeuo pipefail
REPO="https://github.com/j4s3ph4/r3c0n-tool.git"
DIR="${R3C0N_DIR:-$HOME/r3c0n-tool}"
if [[ -n "${PREFIX:-}" && "$PREFIX" == *"com.termux"* ]]; then
  pkg update -y
  pkg install -y git rust curl whois
else
  command -v cargo >/dev/null 2>&1 || { echo "Rust/Cargo is required. Install Rust, then rerun." >&2; exit 1; }
  command -v git >/dev/null 2>&1 || { echo "Git is required." >&2; exit 1; }
  command -v curl >/dev/null 2>&1 || { echo "curl is required." >&2; exit 1; }
fi
if [[ -d "$DIR/.git" ]]; then git -C "$DIR" pull --ff-only; else git clone "$REPO" "$DIR"; fi
cd "$DIR"
cargo build --release
mkdir -p "$HOME/.local/bin"
install -m 0755 target/release/r3c0n "$HOME/.local/bin/r3c0n"
echo "[+] Installed. Run: r3c0n"
echo "    Add $HOME/.local/bin to PATH if needed."
