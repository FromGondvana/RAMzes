#!/bin/sh
set -eu
cd "$(dirname "$0")"
(cd frontend && npm run build)
target=x86_64-pc-windows-gnu
cargo build --locked --release --target "$target" --bins
out="${CARGO_TARGET_DIR:-target}/$target/release"
loader=$(find "$out/build" -path '*/out/x64/WebView2Loader.dll' -print -quit)
test -n "$loader" || { echo 'Missing WebView2Loader.dll' >&2; exit 1; }
mkdir -p dist
cp "$out/RAMzes.exe" "$out/ramzes-cli.exe" "$loader" dist/
