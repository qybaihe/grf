# grf-wasm

Deterministic pure-Rust Mermaid flowchart engine (`grf`) compiled to WebAssembly for browsers and Node.js — SVG/PNG rendering, WCAG 2.x + geometry lint, and verified semantics-preserving autofix.

> **Package name choice:** As of 2026-12-20, `grf`, `@qybaihe/grf`, and `grf-wasm` were all unclaimed on `registry.npmjs.org` (HTTP 404 via `npm view <name> --registry=https://registry.npmjs.org`). This package uses **`grf-wasm`** to match the `grf-wasm` Rust crate and make its WebAssembly purpose explicit; `@qybaihe/grf` remains available as a scoped alias if desired.

## Install

```sh
npm install grf-wasm
```

## Usage (Browser + Node.js)

```js
import { initWasm, renderSvg, renderPng, lintJson, autofix, listThemesJson } from "grf-wasm";

await initWasm(); // optional explicit init; auto-initializes on first call when pkg/ is present

const mmd = `flowchart LR
  A([Start]) --> B{Valid?}
  B -->|Yes| C[Render]
  B -->|No| D[Autofix]
  D --> B`;

const svg = await renderSvg(mmd, "editorial");
const pngBytes = await renderPng(mmd, "cjk-ink", 2); // Uint8Array
const report = JSON.parse(await lintJson(mmd, "editorial"));
const fixed = await autofix(mmd, "editorial");
const themes = JSON.parse(await listThemesJson()); // 22 canonical themes in 4 families
```

## Node CLI Fallback

If `pkg/` WASM artifacts have not been generated yet (e.g. working from a source checkout), `renderSvg`, `renderPng`, `lintJson`, and `autofix` automatically fall back to the native `grf` CLI (`GRF_BIN` env var or `grf` on `PATH`) on Node.js >= 18.

Install the native binary + MCP + Agent Skill in one shot:

```sh
curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup
```

## Building WASM from Source

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd npm && npm run build:wasm
```

## License

MIT OR Apache-2.0
