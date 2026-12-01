#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release -p wt-server
printf '%s\n' 'Build complete: target/release/wt-tracker'
