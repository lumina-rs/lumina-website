#!/bin/bash
# Build the Builder manual, WASM widget gallery, and full Lumina Builder web app,
# then optionally serve the site.
#
# Prerequisites:
#   rustup target add wasm32-unknown-unknown   # (for WASM targets)
#   cargo install trunk                        # (for WASM targets)
#
# Usage:
#   ./build.sh          # build docs + notices + demo + full builder WASM apps
#   ./build.sh docs     # build only the Markdown documentation (fast)
#   ./build.sh notices  # regenerate THIRD_PARTY_NOTICES.txt from WASM lockfiles
#   ./build.sh serve    # build everything, then start dev server on :8888

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$SCRIPT_DIR"

if [ "${1:-}" = "notices" ]; then
    echo "==> Generating THIRD_PARTY_NOTICES.txt from WASM app lockfiles..."
    cargo run --quiet --manifest-path docgen/Cargo.toml -- --root "$SCRIPT_DIR" --notices "$SCRIPT_DIR/THIRD_PARTY_NOTICES.txt"
    exit 0
fi

echo "==> Generating Builder manual HTML from docs-src/ and syncing site chrome..."
cargo run --quiet --manifest-path docgen/Cargo.toml -- --root "$SCRIPT_DIR"

if [ "${1:-}" = "docs" ]; then
    exit 0
fi

echo "==> Generating THIRD_PARTY_NOTICES.txt from WASM app lockfiles..."
cargo run --quiet --manifest-path docgen/Cargo.toml -- --root "$SCRIPT_DIR" --notices "$SCRIPT_DIR/THIRD_PARTY_NOTICES.txt"

echo "==> Building WASM widget gallery demo (release)..."
cd demo
trunk build --release
cd ..

echo "==> Demo built: demo/dist/"
echo "    WASM size: $(du -sh demo/dist/*.wasm 2>/dev/null | cut -f1 || echo 'N/A')"

echo "==> Building full Lumina UI Widget Gallery WASM app (release)..."
cd widgets-app
trunk build --release
cd ..

echo "==> Widgets gallery built: widgets-app/dist/"
echo "    WASM size: $(du -sh widgets-app/dist/*.wasm 2>/dev/null | cut -f1 || echo 'N/A')"

echo "==> Building full Lumina Builder WASM app (release)..."
cd builder-app
trunk build --release
cd ..

echo "==> Builder built: builder-app/dist/"
echo "    WASM size: $(du -sh builder-app/dist/*.wasm 2>/dev/null | cut -f1 || echo 'N/A')"

echo "==> Building Lumina Trace Scope WASM viewer (release)..."
cd trace-app
trunk build --release
cd ..

echo "==> Trace Scope built: trace-app/dist/"
echo "    WASM size: $(du -sh trace-app/dist/*.wasm 2>/dev/null | cut -f1 || echo 'N/A')"

if [ "${1:-}" = "serve" ]; then
    echo "==> Serving at http://localhost:8888"
    python3 -m http.server 8888
fi
