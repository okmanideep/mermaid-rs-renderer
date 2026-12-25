#!/usr/bin/env bash
# Build release artifacts locally, tag the release, push it, and publish a
# GitHub release with the built archives attached.
set -euo pipefail

usage() {
  cat <<'USAGE_EOF'
Build release binaries locally and publish a tagged GitHub release.

Usage:
  scripts/release.sh [options]

Options:
  --version <x.y.z>  Release version (default: version from Cargo.toml)
  --targets <list>   Space-separated targets to build
                     (default: x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu
                               x86_64-apple-darwin aarch64-apple-darwin)
  --skip-checks      Skip format, lint, test, and publish dry-run gates
  --skip-build       Reuse existing binaries/archives in target/ and dist/
  --dry-run          Build and package, then print release commands without
                     modifying git or GitHub
  --yes              Do not ask for confirmation before tagging/publishing
  -h, --help         Show this help

Environment:
  DIST_DIR           Output directory for release archives (default: <repo>/dist)
  PROFILE            Cargo profile to build (default: release)

Prerequisites:
  - cargo and rustup
  - Zig and cargo-zigbuild for cross-compiled targets (macOS and aarch64 Linux)
  - git and the GitHub CLI (`gh`), authenticated for the target repository,
    when not using --dry-run
USAGE_EOF
}

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="${DIST_DIR:-${ROOT_DIR}/dist}"
PROFILE="${PROFILE:-release}"
VERSION=""
TARGETS_SPEC="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-apple-darwin aarch64-apple-darwin"
SKIP_CHECKS=0
SKIP_BUILD=0
DRY_RUN=0
ASSUME_YES=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      [[ $# -ge 2 ]] || { echo "error: --version requires a value" >&2; exit 2; }
      VERSION="$2"
      shift 2
      ;;
    --targets)
      [[ $# -ge 2 ]] || { echo "error: --targets requires a value" >&2; exit 2; }
      TARGETS_SPEC="$2"
      shift 2
      ;;
    --skip-checks)
      SKIP_CHECKS=1
      shift
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --yes|-y)
      ASSUME_YES=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ -z "$VERSION" ]]; then
  VERSION="$(awk -F'"' '/^version = "/ { print $2; exit }' "$ROOT_DIR/Cargo.toml")"
fi
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  echo "error: invalid release version: $VERSION" >&2
  exit 2
fi

read -r -a TARGETS <<< "$TARGETS_SPEC"
if [[ ${#TARGETS[@]} -eq 0 ]]; then
  echo "error: at least one target is required" >&2
  exit 2
fi

SUPPORTED_TARGETS=(x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-apple-darwin aarch64-apple-darwin)
for target in "${TARGETS[@]}"; do
  supported=0
  for known in "${SUPPORTED_TARGETS[@]}"; do
    if [[ "$target" == "$known" ]]; then
      supported=1
      break
    fi
  done
  if [[ "$supported" -ne 1 ]]; then
    echo "error: unsupported release target: $target" >&2
    echo "supported targets: ${SUPPORTED_TARGETS[*]}" >&2
    exit 2
  fi
done

if [[ "$SKIP_CHECKS" -eq 0 ]]; then
  for tool in cargo rustup python3; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "error: required tool not found: $tool" >&2
      exit 2
    fi
  done
fi
if [[ "$DRY_RUN" -eq 0 ]]; then
  for tool in git gh; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "error: required tool not found: $tool; install it or use --dry-run" >&2
      exit 2
    fi
  done
  if ! gh auth status >/dev/null 2>&1; then
    echo "error: gh is not authenticated; run 'gh auth login' or use --dry-run" >&2
    exit 2
  fi
fi

case "$PROFILE" in
  dev|test) PROFILE_DIR="debug" ;;
  *) PROFILE_DIR="$PROFILE" ;;
esac

tag="v${VERSION}"
cd "$ROOT_DIR"

if [[ "$DRY_RUN" -eq 0 ]]; then
  if [[ -n "$(git status --porcelain)" ]]; then
    echo "error: working tree is dirty; commit or stash changes before releasing" >&2
    exit 1
  fi
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null 2>&1; then
    echo "error: tag $tag already exists" >&2
    exit 1
  fi
fi

if [[ "$SKIP_CHECKS" -eq 0 ]]; then
  echo "Running release checks"
  python3 scripts/check_repo.py
  cargo fmt -- --check
  cargo clippy --all-targets --all-features -- -D warnings
  cargo test --locked --all-features --lib --bins --tests --examples
  cargo test --locked --no-default-features --lib
  cargo test --locked --doc --all-features
  cargo build --locked --release --features cli
  python3 scripts/hard_gate.py
  cargo publish --dry-run --locked
fi

needs_darwin=0
needs_zig=0
for target in "${TARGETS[@]}"; do
  case "$target" in
    *-apple-darwin)
      needs_darwin=1
      needs_zig=1
      ;;
    aarch64-unknown-linux-gnu)
      needs_zig=1
      ;;
  esac
done

if [[ "$SKIP_BUILD" -eq 0 ]] && [[ "$needs_zig" -eq 1 ]]; then
  for tool in zig cargo-zigbuild; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "error: required cross-compile tool not found: $tool" >&2
      exit 2
    fi
  done
fi

if [[ "$SKIP_BUILD" -eq 0 ]] && command -v rustup >/dev/null 2>&1; then
  for target in "${TARGETS[@]}"; do
    if ! rustup target list --installed | grep -qx "$target"; then
      echo "Adding Rust target $target"
      rustup target add "$target"
    fi
  done
fi

mkdir -p "$DIST_DIR"

if [[ "$SKIP_BUILD" -eq 0 ]] && [[ "$needs_darwin" -eq 1 ]]; then
  darwin_targets=()
  for target in "${TARGETS[@]}"; do
    case "$target" in
      *-apple-darwin) darwin_targets+=("$target") ;;
    esac
  done
  DIST_DIR="$DIST_DIR" PROFILE="$PROFILE" ./scripts/build-darwin.sh "${darwin_targets[@]}"
fi

package_archive() {
  local target="$1"
  local binary="$2"
  local archive="$3"
  local staging_dir
  staging_dir="$(mktemp -d)"
  cp "$binary" "$staging_dir/mmdr"
  tar -czf "$archive" -C "$staging_dir" mmdr
  rm -rf "$staging_dir"
}

for target in "${TARGETS[@]}"; do
  case "$target" in
    *-apple-darwin) ;;
    *)
      binary="target/${target}/${PROFILE_DIR}/mmdr"
      if [[ "$SKIP_BUILD" -eq 0 ]]; then
        echo "Building mmdr for $target (profile: $PROFILE)"
        if [[ "$target" == "x86_64-unknown-linux-gnu" && "$(uname -s)" == "Linux" && "$(uname -m)" == "x86_64" ]]; then
          cargo build --locked --profile "$PROFILE" --target "$target" --bin mmdr
        else
          cargo zigbuild --locked --profile "$PROFILE" --target "$target" --bin mmdr
        fi
      fi
      if [[ ! -f "$binary" ]]; then
        echo "error: expected binary not found at $binary; run without --skip-build" >&2
        exit 1
      fi
      echo "Built $binary"
      package_archive "$target" "$binary" "${DIST_DIR}/mmdr-${target}.tar.gz"
      echo "Packaged ${DIST_DIR}/mmdr-${target}.tar.gz"
      ;;
  esac
done

assets=()
for target in "${TARGETS[@]}"; do
  archive="${DIST_DIR}/mmdr-${target}.tar.gz"
  if [[ ! -f "$archive" ]]; then
    echo "error: expected release archive not found: $archive; run without --skip-build" >&2
    exit 1
  fi
  if [[ "$target" == *-apple-darwin ]]; then
    case "$target" in
      x86_64-apple-darwin) expected="Mach-O 64-bit x86_64" ;;
      aarch64-apple-darwin) expected="Mach-O 64-bit arm64" ;;
    esac
    binary="target/${target}/${PROFILE_DIR}/mmdr"
    if [[ -f "$binary" ]] && ! file "$binary" | grep -q "$expected"; then
      echo "error: $binary is not $expected" >&2
      exit 1
    fi
  fi
  assets+=("$archive")
done

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "Dry run complete for $tag"
  echo "Artifacts:"
  printf '  %s\n' "${assets[@]}"
  echo "Would run:"
  echo "  git tag -a $tag -m \"Release $tag\""
  echo "  git push origin HEAD"
  echo "  git push origin $tag"
  echo "  gh release create $tag ${assets[*]} --title $tag --generate-notes"
  exit 0
fi

if [[ "$ASSUME_YES" -ne 1 ]]; then
  if [[ ! -t 0 ]]; then
    echo "error: confirmation required; pass --yes for non-interactive releases" >&2
    exit 1
  fi
  read -r -p "Tag and publish $tag with ${#assets[@]} artifacts to GitHub? [y/N] " reply
  case "$reply" in
    y|Y|yes|YES) ;;
    *) echo "Aborted"; exit 1 ;;
  esac
fi

git tag -a "$tag" -m "Release $tag"
git push origin HEAD
git push origin "$tag"
gh release create "$tag" "${assets[@]}" --title "$tag" --generate-notes

echo "Published $tag with ${#assets[@]} artifacts"
