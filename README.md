# grf

Deterministic, zero-GPU, pure-Rust Mermaid flowchart layout, SVG/PNG rendering, and geometry lint engine — designed as a lightweight (`< 2 MB` stripped binary) alternative to `mermaid-cli` (Chromium) and Graphviz, with first-class `--lint` diagnostics for AI agents.

确定性、零 GPU、纯 Rust 的 Mermaid 流程图布局、SVG/PNG 渲染与几何 Lint 引擎。目标是替代重量级 Chromium（`mermaid-cli`）与 Graphviz，裁剪后发布二进制 `< 2 MB`，并为 AI Agent 提供结构化 `--lint` 几何检查与自动修复建议。

## Status: Phase 1A

- **Tests**: 38 passing (`cargo test`), `cargo clippy --all-targets -- -D warnings` clean.
- **Stripped release binary (`arm64-apple-darwin`)**: **1,958,816 bytes (1.959 MB / 1.868 MiB)** with embedded Latin + CJK fonts; **968,112 bytes (0.923 MiB)** with `--no-default-features`.
- **Pure-Rust dependency tree**: `ttf-parser`, `tiny-skia` (+ `png`), `serde`, `serde_json`. No C libraries, no GPU, no headless browser.
- **WASM-friendly library**: `grf` library uses zero OS/filesystem/network/wall-clock APIs; all file I/O lives in the CLI binary.

---

## Quickstart (English)

```sh
# Build optimized release binary
cargo build --release

# Render Mermaid flowchart to SVG (stdout if -o omitted) or PNG
./target/release/grf render examples/microservices.mmd -o arch.svg
./target/release/grf render examples/cjk_onboarding.mmd -o cjk.png --scale 2 --lint

# Run geometry lint (human-readable text or agent-friendly JSON)
./target/release/grf lint examples/login_flow.mmd
./target/release/grf lint examples/login_flow.mmd --format json
./target/release/grf --lint examples/login_flow.mmd --format json   # alias

# Load an external font (.ttf / .otf / .ttc) for rare CJK characters
./target/release/grf render diagram.mmd -o out.png --font /path/to/NotoSansCJK.ttc
```

Exit codes: `0` = success / no lint errors, `1` = lint reported geometry errors, `2` = parse / IO / CLI usage error.

### Library Usage

```rust
use grf::{parse, layout, lint, render_svg, render_png};

let src = "flowchart LR\n  A[开始 Start] --> B{OK?}\n  B -->|Yes| C([Done])";
let diagram = parse(src)?;
let laid_out = layout(&diagram);
let report = lint(&diagram, &laid_out);
assert!(report.clean);

let svg = render_svg(&diagram, &laid_out);
let png_bytes = render_png(&diagram, &laid_out, 2.0)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

For custom fonts (native or `wasm32-unknown-unknown`), use `Engine::with_fonts(FontSet::embedded().with_font_bytes(ttf_bytes)?)`.

---

## 快速上手（中文）

```sh
cargo build --release

# 渲染 SVG / 高清 PNG（支持中英混排、子图、样式）
./target/release/grf render examples/login_flow.mmd -o login.svg
./target/release/grf render examples/login_flow.mmd -o login.png --scale 2 --lint

# 几何检查（文本或 JSON，便于 Agent 自动修复循环）
./target/release/grf lint examples/login_flow.mmd --format json

# 运行全部测试与静态检查
cargo test
cargo clippy --all-targets -- -D warnings
```

---

## Supported Mermaid Syntax

- **Headers & directions**: `flowchart` / `graph` with `TB`, `TD`, `BT`, `LR`, `RL`.
- **Node shapes**: `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, bare IDs.
- **Labels**: quoted/unquoted, Chinese + English mixed text, Unicode, HTML/Mermaid entities (`&amp;`, `&lt;`, `&#x2713;`, `#9829;`, `&hearts;`), `<br/>` / `<br>` line breaks, automatic Latin word wrap + CJK kinsoku line breaking.
- **Subgraphs**: `subgraph id [Title]`, `subgraph Title`, nested subgraphs, `direction` overrides, cross-cluster edges, and edges to/from subgraph IDs.
- **Edges**: `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, inline labels (`-- text -->`, `-->|text|`, `-. text .->`, `== text ==>`), chains (`A --> B --> C`), groups (`A & B --> C & D`), `;` / newline separators, `%%` comments, `%%{init: ...}%%` (`nodeSpacing`, `rankSpacing`, `curve`, `padding`, `diagramPadding`, `fontSize`).
- **Styling**: `classDef` (including `default`), `class`, `style`, `linkStyle` (`fill`, `stroke`, `stroke-width`, `stroke-dasharray`, `color`).

## Geometry Lint Rules (`--lint`)

| Rule | Severity | What it detects | Fix hint (`fix.action`) |
| --- | --- | --- | --- |
| `node_overlap` | `error` | Convex shape-polygon collision between nodes | `increase_node_spacing` / `increase_rank_spacing` |
| `text_overflow` | `error` | Label bounding box outside shape interior | `shorten_label_or_wrap` |
| `edge_node_collision` | `error` | Edge segment crossing an unrelated node polygon | `reroute_or_reorder` |
| `edge_crossing` | `warning` | Transverse edge-edge intersections + exact points & total count | `reorder_or_reverse_edge` |
| `edge_label_overlap` | `warning` | Edge label colliding with nodes, cluster titles, edges, or other labels | `disambiguate_edge_labels` |
| `subgraph_overlap` | `error` | Child outside cluster, cluster title collision, or sibling cluster overlap | `fix_nesting` / `increase_title_clearance` |
| `aspect_ratio` | `info` | Extreme width/height ratio with concrete direction switch | `change_direction` |

### Sample `grf lint --format json`

```json
{
  "version": "1.0",
  "clean": false,
  "summary": {
    "errors": 0,
    "warnings": 0,
    "infos": 1,
    "total_issues": 1,
    "total_edge_crossings": 0,
    "nodes": 8,
    "edges": 7,
    "clusters": 0,
    "bounds": { "width": 1049.0, "height": 74.0, "aspect_ratio": 24.21 }
  },
  "issues": [
    {
      "rule": "aspect_ratio",
      "severity": "info",
      "message": "Extreme aspect ratio 24.21:1 (1017x42) under `flowchart LR`.",
      "elements": [],
      "location": { "x": 0.0, "y": 0.0, "width": 1017.0, "height": 42.0 },
      "fix": {
        "action": "change_direction",
        "suggestion": "Change header to `flowchart TB` for a more balanced diagram aspect ratio.",
        "params": {
          "aspect_ratio": 24.21,
          "current_direction": "LR",
          "recommended_direction": "TB"
        }
      }
    }
  ]
}
```

## Architecture

```
src/
  lib.rs            Public API: parse, layout, lint, render_svg, render_png, Engine
  cli.rs / main.rs  Native CLI (render, lint, --lint alias, stdin/stdout, --font)
  ast.rs            Diagram, NodeShape, Direction, Edge, Subgraph, StyleProps, Config
  geom.rs           Point/Rect, segment intersections, SAT convex polygon overlap, rays
  font.rs           ttf-parser metrics, kerning, EAW fallback, Latin + CJK wrapping
  shape.rs          Shape-aware sizing, convex outline polygons, boundary ports, text fit
  parser/
    mod.rs          Statement dispatcher, subgraph scopes, styles, %%{init}%% config
    text.rs         Quote/comment/entity-aware splitter, all shape delimiters, entities
    edges.rs        Link scanner (solid/thick/dotted/circle/cross/bidi, inline labels)
  layout/
    mod.rs          Bottom-up recursive compound scopes + top-down placement
    dag.rs          DFS back-edge + greedy FAS deterministic cycle breaking
    rank.rs         Longest-path + tight-forest network-simplex compaction + slack tightening
    order.rs        Dummy-node expansion, barycenter/median sweeps, adjacent transpose
    coord.rs        Size-aware rank/cross coordinates with neighbor-median relaxation
    route.rs        Planar port spreading, gap track channel routing, cluster ring stitching, labels
  scene.rs          Shared Scene graph (shapes, paths, markers, positioned text, theme)
  render/
    mod.rs          Diagram + LayoutResult -> Scene; rounded/smooth/step curve builder
    svg.rs          XML-escaped standalone SVG with styled markers and label halos
    png.rs          tiny-skia anti-aliased rasterizer + ttf-parser glyph outlines
  lint/
    mod.rs          All 7 deterministic geometry rules
    report.rs       Stable JSON schema + human-readable text formatter
```

## Font Strategy & Native == WASM Determinism

- **Measurement**: `ttf-parser` reads real horizontal glyph advances and `kern` pairs from two bundled SIL OFL 1.1 fonts: Liberation Sans 2.1.5 (subset, ~73 KB) and Noto Sans SC Common-3000 (subset, ~968 KB; see `assets/fonts/README.md`).
- **CJK coverage & size trade-off**: a full CJK font is 7–16 MB, which alone would exceed the 2 MB budget. The embedded 3,000-character subset covers >99% of everyday Chinese labels plus CJK punctuation, kana, fullwidth forms, and symbols. Any uncovered codepoint deterministically falls back to East Asian Width (`1.0 em` for Wide/Fullwidth, `0.0 em` for zero-width marks, `0.6 em` otherwise) and renders a subtle fallback box in PNG unless an external font is supplied via `--font` / `FontSet::add_font_bytes`.
- **Native == WASM**: host OS font lookup is never performed implicitly, no randomness or `HashMap` iteration order affects output (`BTreeMap` everywhere), layout coordinates are rounded to 0.01 px, and SVG/PNG both consume the exact same `Scene` and `FontSet`. Compiling with `--no-default-features` drops the CJK subset for a **968 KB** binary while keeping identical fallback metrics.
- **PNG rasterization**: `tiny-skia` (BSD-3-Clause, pure Rust CPU anti-aliasing) rasterizes shared `Scene` paths and `ttf-parser` glyph outlines, encoding PNG via `tiny-skia`'s pure-Rust `png` backend.

## Known Gaps & Phase 1B Roadmap

1. **Benchmark vs `mermaid-cli`**: evaluate layout quality, SVG size, render latency, and lint precision/recall on 20+ real open-source Mermaid flowcharts; tune spacing/curve defaults against Mermaid's dagre output.
2. **Blind-test `--lint` auto-fix loop**: run a sub-agent given only broken `.mmd` + `grf lint --format json` output to measure automated fix convergence (e.g. `aspect_ratio` direction switch, spacing increases, label wrapping, edge reordering).
3. **Residual edge crossings on cyclic/non-planar graphs**: dense cyclic graphs (e.g. `07_cycles_state_machine.mmd`, `10_microservices.mmd`) can still retain a few edge-edge crossings; next step is hyperedge/port-side assignment and backedge outer-ring routing.
4. **Extended Mermaid coverage**: `flowchart-elk` style edges, markdown strings, `click` links, full theme variables, and optional WOFF2-compressed CJK font feature.
5. **WASM packaging**: publish an npm/WASM wrapper (`wasm-bindgen`) and CI matrix checking `cargo check --target wasm32-unknown-unknown`.
