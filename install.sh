#!/usr/bin/env bash
set -Eeuo pipefail
umask 077

REPO="https://github.com/j4s3ph4/r3c0n-tool.git"
REF="${R3C0N_REF:-feat/rust-termux-engine}"
if [[ ! "$REF" =~ ^[A-Za-z0-9._/-]+$ || "$REF" == -* ]]; then
  printf "Invalid R3C0N_REF.\n" >&2
  exit 1
fi

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
if [[ -f "$SCRIPT_DIR/Cargo.toml" && -d "$SCRIPT_DIR/.git" ]]; then
  DIR="$SCRIPT_DIR"
else
  DIR="${R3C0N_DIR:-$HOME/.local/src/r3c0n-tool}"
fi

if [[ -n "${PREFIX:-}" && "${PREFIX}" == *"com.termux"* ]]; then
  pkg update -y
  pkg install -y git rust curl
  BIN_DIR="$PREFIX/bin"
else
  for tool in git cargo curl; do
    command -v "$tool" >/dev/null 2>&1 || {
      printf 'Missing required tool: %s. Install Git, Rust/Cargo, and curl first.\n' "$tool" >&2
      exit 1
    }
  done
  BIN_DIR="${R3C0N_BIN_DIR:-$HOME/.local/bin}"
fi

if [[ -e "$DIR" && ! -d "$DIR/.git" ]]; then
  printf 'Refusing to use non-Git install directory: %s\n' "$DIR" >&2
  exit 1
fi

if [[ -d "$DIR/.git" ]]; then
  if [[ -n "$(git -C "$DIR" status --porcelain)" ]]; then
    printf 'Install checkout has local changes; refusing to overwrite them: %s\n' "$DIR" >&2
    exit 1
  fi
  git -C "$DIR" fetch --depth 1 origin "$REF"
  git -C "$DIR" checkout --detach FETCH_HEAD
else
  mkdir -p "$(dirname "$DIR")"
  git clone --depth 1 --single-branch --branch "$REF" "$REPO" "$DIR"
fi

cd "$DIR"
cargo build --release --locked
mkdir -p "$BIN_DIR"
cp target/release/r3c0n "$BIN_DIR/r3c0n"
chmod 0755 "$BIN_DIR/r3c0n"

printf '\nR3C0N-TOOL installed to: %s/r3c0n\n' "$BIN_DIR"
printf 'Build ref: %s\n' "$REF"
if [[ "$BIN_DIR" != "${PREFIX:-}/bin" && ":$PATH:" != *":$BIN_DIR:"* ]]; then
  printf 'Add this directory to PATH: %s\n' "$BIN_DIR"
fi
printf 'No background service, telemetry, or automatic update task is installed.\n'
