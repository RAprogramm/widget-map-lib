#!/bin/bash
cd "$(dirname "$0")"

if [ ! -d "pkg" ]; then
    echo "Building WASM package..."
    cd ../..
    wasm-pack build crates/core --target web --out-dir ../../examples/vanilla/pkg
    cd examples/vanilla
fi

echo "Starting server on http://localhost:8000"
python3 -m http.server 8000
