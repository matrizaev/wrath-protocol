#!/usr/bin/env bash
# Run from any directory. Subcommands split CI jobs; only "all" is the full gate.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

quality() {
    cargo +nightly fmt --all --check
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
}

msrv() {
    local version
    version=$(python3 -c 'import pathlib, tomllib; print(tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["rust-version"])')
    RUSTUP_AUTO_INSTALL=0 cargo "+${version}" check --all-targets --all-features --locked
}

case "${1:-all}" in
    all) quality; msrv ;;
    quality) quality ;;
    msrv) msrv ;;
    *) printf 'usage: bash scripts/check.sh [all|quality|msrv]\n' >&2; exit 2 ;;
esac
