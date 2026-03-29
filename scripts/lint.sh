#!/usr/bin/env bash
set -euo pipefail

cargo build --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
cargo doc --no-deps --all-features
