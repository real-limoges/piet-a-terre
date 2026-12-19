set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

pre-push: lint deny test smoke

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --locked -- -D warnings
    cargo clippy -p piet-wasm --target wasm32-unknown-unknown --locked -- -D warnings
    cargo machete

test profile="default":
    cargo nextest run --locked --profile {{ profile }}
    cargo test --doc --locked

deny:
    cargo deny check

# The browser module and its JavaScript glue, into web/pkg.
wasm:
    wasm-pack build crates/wasm --target web --release --out-dir ../../web/pkg --no-typescript

# Serve the page at http://127.0.0.1:8080.
serve: wasm
    miniserve --index index.html --interfaces 127.0.0.1 --port 8080 web

# The release module loaded in Node: the only run of the shipped profile.
smoke: wasm
    node web/smoke.mjs

# The cited papers, into docs/reference/external, each checked against its sha256.
papers:
    curl -fsSL -o docs/reference/external/roy-teh-2008-mondrian-process.pdf https://proceedings.neurips.cc/paper_files/paper/2008/file/fe8c15fed5f808006ce95eddb7366e35-Paper.pdf
    curl -fsSL -o docs/reference/external/lakshminarayanan-roy-teh-2014-mondrian-forests.pdf https://arxiv.org/pdf/1406.2673v2
    curl -fsSL -o docs/reference/external/balog-2016-mondrian-kernel.pdf https://arxiv.org/pdf/1606.05241v1
    shasum -a 256 -c docs/reference/external/papers.sha256
