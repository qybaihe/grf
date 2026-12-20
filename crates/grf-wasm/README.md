# grf-wasm

`wasm-bindgen` bindings for [`grf`](https://github.com/qybaihe/grf): deterministic, zero-OS/FS/time pure-Rust Mermaid flowchart layout, SVG/PNG rendering, WCAG 2.x + geometry lint, and semantics-preserving autofix.

Because all layout, font measurement, and rendering run on embedded font bytes with zero OS/FS/time calls, `wasm32-unknown-unknown` produces **byte-identical SVG/PNG** to the native CLI.

## Build for WebAssembly

```sh
rustup target add wasm32-unknown-unknown
wasm-pack build crates/grf-wasm --target web --release --out-dir ../../npm/pkg
```

## Native Wrapper Test

```sh
cargo test -p grf-wasm
```

## Exported Functions

- `render_svg(mmd: string, theme?: string): string`
- `render_png(mmd: string, theme?: string, scale?: number): Uint8Array`
- `lint_json(mmd: string, theme?: string): string` — JSON lint report
- `autofix(mmd: string, theme?: string): string` — JSON `{ changed, semantics_preserved, mermaid, applied, before, after }`
- `list_themes_json(): string` — JSON catalog of all 22 canonical themes grouped by family
