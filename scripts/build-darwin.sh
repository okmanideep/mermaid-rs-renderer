#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Cross-compile the mmdr CLI for macOS targets with cargo-zigbuild.

Works on Linux and macOS.

Usage:
  scripts/build-darwin.sh [options] [target...]

Targets (default: x86_64-apple-darwin aarch64-apple-darwin):
  x86_64-apple-darwin      Intel macOS
  aarch64-apple-darwin     Apple Silicon macOS

Options:
  --profile <name>   Cargo profile to build (default: $PROFILE or release)
  --no-package       Only build binaries; skip dist/mmdr-<target>.tar.gz archives
  -h, --help         Show this help

Environment:
  PROFILE            Default Cargo profile (default: release)
  DIST_DIR           Output directory for archives (default: <repo>/dist)

Prerequisites:
  - Zig on PATH
  - cargo-zigbuild (`cargo install cargo-zigbuild --locked`)
  - Rust targets added with `rustup target add` (this script adds missing ones)
EOF
}

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${PROFILE:-release}"
DIST_DIR="${DIST_DIR:-${ROOT_DIR}/dist}"
PACKAGE=1
TARGETS_SPEC=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --profile)
      if [[ $# -lt 2 ]]; then
        echo "error: --profile requires a value" >&2
        exit 2
      fi
      PROFILE="$2"
      shift 2
      ;;
    --no-package)
      PACKAGE=0
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    -*)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
    *)
      if [[ -z "$TARGETS_SPEC" ]]; then
        TARGETS_SPEC="$1"
      else
        TARGETS_SPEC="${TARGETS_SPEC} $1"
      fi
      shift
      ;;
  esac
done

if [[ -z "$TARGETS_SPEC" ]]; then
  TARGETS_SPEC="x86_64-apple-darwin aarch64-apple-darwin"
fi
read -r -a TARGETS <<< "$TARGETS_SPEC"

for target in "${TARGETS[@]}"; do
  case "$target" in
    x86_64-apple-darwin|aarch64-apple-darwin) ;;
    *)
      echo "error: unsupported Darwin target: $target" >&2
      echo "supported targets: x86_64-apple-darwin aarch64-apple-darwin" >&2
      exit 2
      ;;
  esac
done

for tool in cargo zig; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    if [[ "$tool" == "zig" ]]; then
      echo "error: zig not found on PATH; install Zig to cross-compile macOS binaries" >&2
    else
      echo "error: cargo not found on PATH" >&2
    fi
    exit 2
  fi
done

if ! command -v cargo-zigbuild >/dev/null 2>&1; then
  echo "error: cargo-zigbuild not found; install with 'cargo install cargo-zigbuild --locked'" >&2
  exit 2
fi

case "$PROFILE" in
  dev|test) PROFILE_DIR="debug" ;;
  *) PROFILE_DIR="$PROFILE" ;;
esac

cd "$ROOT_DIR"

for target in "${TARGETS[@]}"; do
  if command -v rustup >/dev/null 2>&1; then
    if ! rustup target list --installed | grep -qx "$target"; then
      echo "Adding Rust target $target"
      rustup target add "$target"
    fi
  fi

  echo "Building mmdr for $target (profile: $PROFILE)"
  cargo zigbuild --locked --profile "$PROFILE" --target "$target" --bin mmdr

  binary="target/${target}/${PROFILE_DIR}/mmdr"
  if [[ ! -f "$binary" ]]; then
    echo "error: expected binary not found at $binary" >&2
    exit 1
  fi
  echo "Built $binary"

  if [[ "$PACKAGE" -eq 1 ]]; then
    mkdir -p "$DIST_DIR"
    staging_dir="$(mktemp -d)"
    cp "$binary" "$staging_dir/mmdr"
    archive="${DIST_DIR}/mmdr-${target}.tar.gz"
    tar -czf "$archive" -C "$staging_dir" mmdr
    rm -rf "$staging_dir"
    echo "Packaged $archive"
  fi
done
