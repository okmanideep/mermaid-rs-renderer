# Release

Releases are built and published locally from a developer machine (Linux or
macOS). This repository does not rely on GitHub Actions workflows.

Crates.io publishing, Homebrew formula updates, and AUR package updates are not
part of this repository's release flow right now.

## One-time setup

1. Authenticate the GitHub CLI for the repository you publish to:
   ```bash
   gh auth login
   ```
2. Install the local build prerequisites:
   - Rust targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
     `x86_64-apple-darwin`, `aarch64-apple-darwin`
   - Zig and `cargo-zigbuild`; the release script builds every target with
     `cargo zigbuild` on both Linux and macOS
   - `python3` for `scripts/hard_gate.py`

## Release checklist

1. Update version in `Cargo.toml`.
2. Update `CHANGELOG.md`.
3. Run local checks:
   ```bash
   cargo fmt -- --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --locked --all-features --lib --bins --tests --examples
   cargo test --locked --no-default-features --lib
   cargo test --locked --doc --all-features
   cargo build --locked --release --features cli
   python3 scripts/hard_gate.py
   ```
4. Commit and push to `master`.
5. Build the release artifacts locally, tag the release, push the tag, and
   create the GitHub release with the archives attached:
   ```bash
   ./scripts/release.sh --dry-run   # build/package and inspect without publishing
   ./scripts/release.sh
   ```
   The script derives the version from `Cargo.toml`, builds the four desktop
   targets (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
   `x86_64-apple-darwin`, `aarch64-apple-darwin`) with `cargo zigbuild`,
   verifies the macOS Mach-O architectures, writes
   `dist/mmdr-<target>.tar.gz`, pushes `HEAD` and the annotated `v<version>`
   tag, and runs `gh release create` with the archives.
   Use `--targets`, `--skip-checks`, `--skip-build`, or `--yes` to adjust the
   flow. The same commands work on Linux and macOS.

## Verify release

```bash
gh release view "v$(awk -F'"' '/^version = "/ { print $2; exit }' Cargo.toml)"
```
