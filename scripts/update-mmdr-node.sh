#!/usr/bin/env bash
# Rebuild mmdr from this repository and install the fresh binary into the
# matching platform package in ../mmdr-node.
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd -- "$script_dir/.." && pwd)"
node_repo="${MMDR_NODE_DIR:-$repo_root/../mmdr-node}"
profile="${PROFILE:-release}"
skip_build=0

usage() {
  cat <<'EOF'
Usage: scripts/update-mmdr-node.sh [options]

Build mmdr from this repository and copy the release binary into the matching
platform package of ../mmdr-node (for example packages/mmdr-node-linux-x64-gnu/bin/mmdr).

Options:
  --node-dir PATH   Path to the mmdr-node checkout (default: ../mmdr-node)
  --profile NAME    Cargo profile to build (default: release)
  --skip-build      Copy the existing binary without running cargo build
  -h, --help        Show this help

Environment:
  MMDR_NODE_DIR     Same as --node-dir
  PROFILE           Same as --profile
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --node-dir)
      [[ $# -ge 2 ]] || { echo "error: --node-dir requires a path" >&2; exit 2; }
      node_repo="$2"
      shift 2
      ;;
    --profile)
      [[ $# -ge 2 ]] || { echo "error: --profile requires a name" >&2; exit 2; }
      profile="$2"
      shift 2
      ;;
    --skip-build)
      skip_build=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

detect_platform() {
  local os arch libc
  os="$(uname -s)"
  arch="$(uname -m)"
  case "$os" in
    Darwin)
      case "$arch" in
        arm64|aarch64) echo "darwin-arm64"; return 0 ;;
      esac
      ;;
    Linux)
      case "$arch" in
        x86_64|amd64) ;;
        *) return 1 ;;
      esac
      libc="$(getconf GNU_LIBC_VERSION 2>/dev/null || true)"
      if [[ -n "$libc" ]]; then
        echo "linux-x64-gnu"
        return 0
      fi
      ;;
  esac
  return 1
}

platform="$(detect_platform || true)"
if [[ -z "$platform" ]]; then
  echo "error: unsupported host platform $(uname -s)/$(uname -m)" >&2
  echo "mmdr-node ships linux-x64-gnu (glibc) and darwin-arm64 packages." >&2
  exit 1
fi

node_repo="$(cd -- "$node_repo" 2>/dev/null && pwd)" || {
  echo "error: mmdr-node checkout not found: ${MMDR_NODE_DIR:-$repo_root/../mmdr-node}" >&2
  exit 1
}
if [[ ! -f "$node_repo/scripts/copy-binary.mjs" ]]; then
  echo "error: $node_repo does not look like an mmdr-node checkout" >&2
  exit 1
fi
package_dir="$node_repo/packages/$platform"
if [[ ! -f "$package_dir/package.json" && -f "$node_repo/packages/mmdr-node-$platform/package.json" ]]; then
  package_dir="$node_repo/packages/mmdr-node-$platform"
fi
if [[ ! -f "$package_dir/package.json" ]]; then
  echo "error: mmdr-node has no platform package for $platform" >&2
  exit 1
fi

case "$profile" in
  dev) bin_dir="debug" ;;
  *) bin_dir="$profile" ;;
esac
target_dir="${CARGO_TARGET_DIR:-$repo_root/target}"
case "$target_dir" in
  /*) ;;
  *) target_dir="$repo_root/$target_dir" ;;
esac
binary="$target_dir/$bin_dir/mmdr"

tmp_linker_dir=""
cleanup() {
  if [[ -n "$tmp_linker_dir" ]]; then
    rm -rf "$tmp_linker_dir"
  fi
}
trap cleanup EXIT

cd "$repo_root"
if [[ "$skip_build" -eq 1 ]]; then
  echo "Skipping cargo build; using existing binary at $binary"
else
  if ! command -v cc >/dev/null 2>&1; then
    if command -v zig >/dev/null 2>&1; then
      tmp_linker_dir="$(mktemp -d)"
      cat > "$tmp_linker_dir/cc" <<'EOF'
#!/usr/bin/env sh
exec zig cc "$@"
EOF
      chmod +x "$tmp_linker_dir/cc"
      host_triple="$(rustc -vV | awk '/^host:/ { print $2 }')"
      linker_env="CARGO_TARGET_$(printf '%s' "$host_triple" | tr 'a-z-' 'A-Z_')_LINKER"
      export CC="$tmp_linker_dir/cc"
      export "$linker_env=$tmp_linker_dir/cc"
      echo "cc not found; using zig cc as the C linker"
    else
      echo "error: no C compiler (cc) or zig found; install a C compiler to build mmdr" >&2
      exit 1
    fi
  fi
  echo "Building mmdr ($profile profile) from $repo_root"
  cargo build --locked --profile "$profile" --bin mmdr
fi

if [[ ! -x "$binary" ]]; then
  echo "error: expected executable binary not found: $binary" >&2
  exit 1
fi

cd "$node_repo"
node scripts/copy-binary.mjs "$platform" "$binary"

renderer_commit="$(git -C "$repo_root" rev-parse HEAD 2>/dev/null || true)"
renderer_version="$(awk -F'"' '/^version = "/ { print $2; exit }' "$repo_root/Cargo.toml")"
pinned_commit="$(node -e 'const fs=require("node:fs"); const p=JSON.parse(fs.readFileSync(process.argv[1],"utf8")); process.stdout.write(p.mmdrRendererCommit ?? "")' "$package_dir/package.json")"
echo "Renderer build: version $renderer_version, commit ${renderer_commit:-unknown}"
if [[ -n "$renderer_commit" && -n "$pinned_commit" && "$renderer_commit" != "$pinned_commit" ]]; then
  echo "warning: mmdr-node metadata is pinned to commit $pinned_commit" >&2
  echo "         update mmdrRendererCommit/mmdrRendererVersion and the release metadata before publishing" >&2
fi
