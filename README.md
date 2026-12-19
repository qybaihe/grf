# grf

Deterministic, zero-GPU, pure-Rust Mermaid flowchart layout, SVG/PNG rendering, and geometry lint engine — designed as a lightweight (`< 2 MB` stripped binary) alternative to `mermaid-cli` (Chromium) and Graphviz, with first-class `--lint` diagnostics for AI agents.

确定性、零 GPU、纯 Rust 的 Mermaid 流程图布局、SVG/PNG 渲染与几何 Lint 引擎。目标是替代重量级 Chromium（`mermaid-cli`）与 Graphviz，裁剪后发布二进制 `< 2 MB`，并为 AI Agent 提供结构化 `--lint` 几何检查与自动修复建议。

## Status: Phase 2A (Compound Crossing Minimization & Verified `--autofix`)

- **Tests**: 71 passing (`cargo test`, including the 20-repo real-world corpus suite, compound-ordering / perimeter-port regressions, `--autofix` transforms, semantic-guard anti-cheating checks, and lint blind-spot rules), `cargo clippy --all-targets -- -D warnings` clean.
- **Stripped release binary (`arm64-apple-darwin`)**: **1,827,456 bytes (1.827 MB / 1.743 MiB)** with embedded Latin + CJK fonts (`< 2,000,000` bytes budget).
- **Phase 2A Benchmark**: 20 complex real-world Mermaid flowcharts vs `@mermaid-js/mermaid-cli` (Chromium): **58 lint / 60 SVG edge crossings** (down from **302 / 298** in Phase 1B, **−80%**, vs Dagre's **54**), **0 geometry lint errors**, **7.08 ms** median cold-start SVG render (**183.3×** faster than Chromium) — see [`benches/RESULTS.md`](benches/RESULTS.md) and [`benches/gallery.html`](benches/gallery.html).
- **Verified `grf lint --autofix`**: in-memory re-layout + re-lint + semantic-equivalence guard on every candidate transform; **15 / 15** dogfood cases preserve exact semantics (`14 / 15` reach **0 issues** natively or after `--autofix`, and non-planar `K3,3` drops from **10 → 2** crossings).
- **Pure-Rust dependency tree**: `ttf-parser`, `tiny-skia`, `fdeflate` (built-in PNG encoder with const-CRC32), `serde`, `serde_json`. No C libraries, no GPU, no headless browser.
- **Dual-licensed**: `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`).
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

# Preview verified, semantics-preserving auto-fixes (writes nothing)
./target/release/grf lint diagram.mmd --autofix --dry-run

# Apply verified auto-fixes (default output: <input>.fixed.mmd; use -o - for stdout)
./target/release/grf lint diagram.mmd --autofix -o fixed.mmd --format json

# Render with in-memory auto-fix applied on the fly
./target/release/grf render diagram.mmd --autofix -o fixed.png --scale 2

# Verify hand-edited or agent-edited fixes preserve exact semantics (nodes, labels,
# directed edges, no `~~~` invisible-edge gaming; add --preserve-subgraphs if strict)
./target/release/grf lint fixed.mmd --check-semantics diagram.mmd

# Render many diagrams in a single process (amortizes startup & font loading)
./target/release/grf batch out_svgs/ benches/corpus/*.mmd --format svg
./target/release/grf batch out_both/ benches/corpus/*.mmd --format both --scale 2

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

# 预览安全自动修复（仅打印计划修复项与前后指标，不写文件）
./target/release/grf lint diagram.mmd --autofix --dry-run

# 应用经过内存重布局 + 语义等价校验的自动修复（默认输出 <input>.fixed.mmd）
./target/release/grf lint diagram.mmd --autofix -o fixed.mmd --format json

# 渲染时直接在内存中自动修复
./target/release/grf render diagram.mmd --autofix -o fixed.png --scale 2

# 校验手工/Agent 修改后的图是否严格保持语义等价（防止删边、`~~~` 隐形边作弊、标签篡改）
./target/release/grf lint fixed.mmd --check-semantics diagram.mmd

# 单进程批量渲染（复用字体解析，20 张 SVG 约 115 ms）
./target/release/grf batch out_svgs/ benches/corpus/*.mmd --format svg

# 运行全部测试与静态检查
cargo test
cargo clippy --all-targets -- -D warnings
```

---

## Supported Mermaid Syntax

- **Headers & directions**: `flowchart` / `graph` with `TB`, `TD`, `BT`, `LR`, `RL`.
- **Node shapes**: `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, bare IDs.
- **Labels**: quoted/unquoted (including multiline unquoted labels with indentation trimming), hyphenated bare IDs (`schema-view`, `oc-grpc`), Chinese + English mixed text, Unicode, HTML/Mermaid entities (`&amp;`, `&lt;`, `&#x2713;`, `#9829;`, `&hearts;`), `<br/>` / `<br>` / `</br>` and quoted `\n` line breaks, inline HTML formatting/link tag stripping (`<i>`, `<b>`, `<span>`, `<a href=...>`), automatic Latin word wrap + word-aware CJK compound/kinsoku line breaking.
- **Subgraphs**: `subgraph id [Title]`, `subgraph Title`, nested subgraphs, `direction` overrides, cross-cluster edges with cross-aware border ports and gap-corridor stitching, edges to/from subgraph IDs (including edges from a subgraph ID into its own children), forward-referenced subgraph IDs, and explicit-definition scope assignment.
- **Edges**: `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, inline labels (`-- text -->`, `--UART-->`, `<--"label"-->`, `-->|text|`, `-. text .->`, `-.retry.->`, `== text ==>`), chains (`A --> B --> C`), groups (`A & B --> C & D`), parallel/bidirectional lane separation, outer-ring cycle backedge routing, `;` / newline separators, `%%` comments, `%%{init: ...}%%` (`nodeSpacing`, `rankSpacing`, `curve`, `padding`, `diagramPadding`, `fontSize`).
- **Styling**: `classDef` (including `default`), `class`, inline `:::class` shorthand, `style`, `linkStyle` (`fill`, `stroke`, `stroke-width`, `stroke-dasharray`, `color`), `click` links (safely ignored).

## Geometry Lint Rules (`--lint`)

| Rule | Severity | What it detects | Fix hint (`fix.action`) |
| --- | --- | --- | --- |
| `node_overlap` | `error` | Convex shape-polygon collision between nodes | `increase_node_spacing` / `increase_rank_spacing` |
| `text_overflow` | `error` | Label bounding box outside shape interior | `shorten_label_or_wrap` |
| `edge_node_collision` | `error` | Edge segment crossing an unrelated node polygon | `reroute_or_reorder` |
| `edge_crossing` | `warning` | True transverse edge-edge intersections (excluding shared-port fan corridors & collinear overlaps) | `reorder_or_reverse_edge` |
| `edge_overlap` | `info` | Unrelated edges sharing a collinear routed channel segment | `increase_node_spacing` |
| `edge_label_overlap` | `warning` | Edge label colliding with convex node shapes, cluster titles, edges, or other labels (with numeric axis/pixel spacing targets) | `shorten_edge_label_or_increase_spacing` / `separate_parallel_edges` |
| `edge_cluster_title_collision` | `warning` | Routed edge passing through a subgraph title | `reroute_around_cluster_title` |
| `subgraph_overlap` | `error` / `info` | Child outside cluster, cluster title collision, sibling overlap, or excessively wide single-line subgraph title | `fix_nesting` / `increase_title_clearance` / `shorten_subgraph_title` |
| `aspect_ratio` | `info` | Symmetric extreme width/height ratio with in-memory simulated direction check (snake-layout hint when flipping would ping-pong) | `change_direction` / `snake_or_fold_layout` |
| `awkward_line_break` | `info` | Automatic line wrap splitting an unbroken ASCII word, number, URL, or identifier mid-token | `wrap_at_token_boundary` |
| `disconnected_components` | `info` | Unbalanced disconnected island components with poor bounding-box / node fill | `group_or_connect_islands` |
| `canvas_void` | `info` | Small disconnected island beside a deep main flow leaving dead canvas quadrants | `compact_island_alignment` |
| `excessive_spacing` | `warning` / `info` | Bloated `%%{init}%%` `nodeSpacing` / `rankSpacing` beyond label-corridor needs | `reset_excessive_spacing` |
| `deep_chain_ranks` | `info` | Long skinny unfolded chain (≥ 8 ranks, ≤ 2 nodes/rank, aspect extremity > 2.2) | `fold_deep_chain` |

### `grf lint --autofix` & Semantic Guard

Every `--autofix` candidate transform is applied to the Mermaid source, re-parsed, re-laid-out, and re-linted in memory, and is committed **only if** it:
1. Preserves exact semantics via `grf::semantics` (exact node ID set, character-exact visible labels under whitespace/`<br/>` normalization with no injected spaces in URLs/identifiers and space-free CJK wraps, exact directed edge multiset and labels, zero `~~~` invisible-edge gaming, and preserved subgraphs except explicit chain snake/fold stages).
2. Introduces no new errors, warnings, or crossings, and strictly improves the target issue.

Verified transforms: header direction change, 2–3 stage orthogonal subgraph snake/fold for linear chains, safe `<br/>` wrapping at word/URL (`/`, `-`, `_`)/CJK boundaries for nodes, edge labels, and subgraph titles, `padding: 1` reset, numeric `nodeSpacing`/`rankSpacing` targets, bloated `%%{init}%%` spacing clamp, and bounded rank-aware edge-declaration reordering.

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
  lib.rs            Public API: parse, layout, lint, autofix, render_svg, render_png, Engine
  cli.rs / main.rs  Native CLI (render, batch, lint, --autofix, --check-semantics, --font)
  ast.rs            Diagram, NodeShape, Direction, Edge, Subgraph, StyleProps, Config
  autofix.rs        In-memory verified semantics-preserving source transforms (--autofix)
  semantics.rs      Exact node/label/edge/visibility/subgraph equivalence guard
  geom.rs           Point/Rect, intersections, SAT overlap, parse_decimal, compact_sort
  sorted_map.rs     Deterministic Vec-backed ordered map (avoids B-tree code bloat)
  font.rs           ttf-parser metrics, kerning, EAW fallback, Latin + CJK wrapping
  shape.rs          Shape-aware sizing (compact rhombus diamonds), boundary ports, text fit
  parser/
    mod.rs          Statement dispatcher, subgraph scopes, styles, compact %%{init}%% reader
    text.rs         Quote/comment/entity-aware splitter, all shape delimiters, entities
    edges.rs        Link scanner (solid/thick/dotted/circle/cross/bidi, inline labels)
  layout/
    mod.rs          Recursive scopes + flattened compound dispatch + top-down placement
    compound.rs     Flattened same-direction compound layout with border/spacer dummies,
                    laminar ordering, and exact sibling-cluster disjointness solver
    dag.rs          DFS + greedy FAS + chain-weighted vertex-insertion cycle sifting
    rank.rs         Longest-path + tight-forest network-simplex compaction + slack tightening
    order.rs        Laminar barycenter/median sweeps, Fenwick crossings, block/dummy-chain sifting
    coord.rs        Size-aware rank/cross coordinates with cluster/title-aware separations
    route.rs        Planar gap tracks + N/S/E/W perimeter-port candidate scorer, self-loops, titles
  scene.rs          Shared Scene graph (shapes, paths, markers, positioned text, theme)
  render/
    mod.rs          Diagram + LayoutResult -> Scene; rounded/smooth/step curve builder
    svg.rs          XML-escaped standalone SVG with styled markers and label halos
    png.rs          tiny-skia rasterizer + built-in fdeflate + const-CRC32 PNG encoder
  lint/
    mod.rs          13 deterministic geometry & readability rules
    report.rs       Stable JSON schema + lightweight deterministic JSON/text formatters
```

## Font Strategy & Native == WASM Determinism

- **Measurement**: `ttf-parser` reads real horizontal glyph advances and `kern` pairs from two bundled SIL OFL 1.1 fonts: Liberation Sans 2.1.5 (subset, ~73 KB) and Noto Sans SC Common-2500 (subset, ~812 KB: 2,525 Han ideographs + 794 symbols/kana/punctuation, including enclosed numerals `①–⑩` and every glyph used across `benches/`, `examples/`, and `tests/`; see `assets/fonts/README.md`).
- **CJK coverage & size trade-off**: a full CJK font is 7–16 MB, which alone would exceed the 2 MB budget. The embedded top-2,500 Simplified Chinese + benchmark-coverage subset covers >98% of everyday Chinese labels plus CJK punctuation, kana, fullwidth forms, and symbols. Any uncovered codepoint deterministically falls back to East Asian Width (`1.0 em` for Wide/Fullwidth, `0.0 em` for zero-width marks, `0.6 em` otherwise) and renders a subtle fallback box in PNG unless an external font is supplied via `--font` / `FontSet::add_font_bytes`.
- **Native == WASM**: host OS font lookup is never performed implicitly, no randomness or `HashMap` iteration order affects output (`BTreeMap` / deterministic `SortedMap`), layout coordinates are rounded to 0.01 px, and SVG/PNG both consume the exact same `Scene` and `FontSet`. Compiling with `--no-default-features` drops the CJK subset for a **1,018,368-byte (~1.02 MB)** binary while keeping identical fallback metrics.
- **PNG rasterization**: `tiny-skia` (BSD-3-Clause, pure Rust CPU anti-aliasing) rasterizes shared `Scene` paths and `ttf-parser` glyph outlines, encoding RGBA8 PNG via `fdeflate` + a const-CRC32 chunk writer.

## Known Gaps & Roadmap

1. ~~Benchmark vs `mermaid-cli`~~ **Done in Phase 1B & refreshed in Phase 2A**: see [`benches/RESULTS.md`](benches/RESULTS.md) for 20-repo corpus results, methodology, visual comparisons, and remaining gaps.
2. ~~Compound crossing minimization & perimeter ports~~ **Done in Phase 2A**: flattened compound border-dummy ordering + N/S/E/W perimeter-port candidate scoring cut corpus SVG crossings from **298 → 60** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
3. ~~Verified `grf lint --autofix` & semantic guard~~ **Done in Phase 2A**: standalone `--autofix` + `--check-semantics` + 4 blind-spot rules (`15 / 15` dogfood semantics preserved).
4. **Residual dense bipartite / label-corridor tuning**: `08_argo_workflows_tracing` (39 vs Dagre 36) and dense 30 px CJK edge-label corridors (`18_scanseq2_pipeline`) can still be tightened further.
5. **Extended Mermaid coverage**: `flowchart-elk`, markdown strings, interactive `click` links in SVG, full theme variables, and optional WOFF2-compressed CJK font feature.
6. **WASM packaging**: publish an npm/WASM wrapper (`wasm-bindgen`) and CI matrix checking `cargo check --target wasm32-unknown-unknown`.
