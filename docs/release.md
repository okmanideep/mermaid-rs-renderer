# Release and crates.io Publish

This repository builds and publishes releases from a developer machine. It
does not rely on GitHub Actions workflows.

## One-time setup

1. Authenticate the GitHub CLI for the repository you publish to:
   ```bash
   gh auth login
   ```
2. Install the local build prerequisites:
   - Rust targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
     `x86_64-apple-darwin`, `aarch64-apple-darwin`
   - Zig and `cargo-zigbuild` for cross-compiled targets
3. For the crate and package-manager steps, configure:
   - `CARGO_REGISTRY_TOKEN`: a crates.io API token with publish permission.
   - `HOMEBREW_TAP_TOKEN`: a GitHub token that can push to
     `1jehuang/homebrew-mmdr`.
   - `AUR_SSH_KEY`: the private SSH key registered for the `mmdr-bin` AUR
     package.

## Release checklist

1. Update version in `Cargo.toml`.
2. Update `CHANGELOG.md`.
3. Run local checks:
   ```bash
   python3 scripts/check_repo.py
   cargo fmt -- --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --locked --all-features --lib --bins --tests --examples
   cargo test --locked --no-default-features --lib
   cargo test --locked --doc --all-features
   cargo package --locked
   cargo build --locked --release --features cli
   python3 scripts/hard_gate.py
   cargo publish --dry-run --locked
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
   `x86_64-apple-darwin`, `aarch64-apple-darwin`), verifies the macOS Mach-O
   architectures, writes `dist/mmdr-<target>.tar.gz`, pushes `HEAD` and the
   annotated `v<version>` tag, and runs `gh release create` with the archives.
   Use `--targets`, `--skip-checks`, `--skip-build`, or `--yes` to adjust the
   flow.
6. Publish the crate:
   ```bash
   read -rsp "crates.io token: " CARGO_REGISTRY_TOKEN && echo
   export CARGO_REGISTRY_TOKEN
   cargo publish --dry-run --locked
   cargo publish --locked
   unset CARGO_REGISTRY_TOKEN
   ```
7. Update the Homebrew formula and `mmdr-bin` AUR package from the published
   release assets using `.github/scripts/update-homebrew.sh` and
   `.github/scripts/update-aur.sh` (supply `VERSION` and the `SHA_*`
   variables for the downloaded assets).

## Verify publish

```bash
cargo search mermaid-rs-renderer --limit 1
cargo info mermaid-rs-renderer
gh release view "v$(awk -F'"' '/^version = "/ { print $2; exit }' Cargo.toml)"
```
