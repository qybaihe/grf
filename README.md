# grf

Deterministic, zero-GPU, pure-Rust Mermaid flowchart layout, SVG/PNG rendering, and geometry lint engine — designed as a lightweight (`< 2 MB` stripped binary) alternative to `mermaid-cli` (Chromium) and Graphviz, with first-class `--lint` diagnostics for AI agents.

确定性、零 GPU、纯 Rust 的 Mermaid 流程图布局、SVG/PNG 渲染与几何 Lint 引擎。目标是替代重量级 Chromium（`mermaid-cli`）与 Graphviz，裁剪后发布二进制 `< 2 MB`，并为 AI Agent 提供结构化 `--lint` 几何检查与自动修复建议。

## Status: Phase 2B (Built-in Themes & Hand-Drawn Sketch Engine)

- **Tests**: 67 passing (`cargo test`, including a 20-repo real-world corpus regression suite, `--lint` accuracy regressions, and `tests/theme_tests.rs` covering presets, `%%{init}%%` theme variables, sketch determinism, SVG/PNG validity, and the `< 2 MB` binary guard), `cargo clippy --all-targets -- -D warnings` clean.
- **Stripped release binary (`arm64-apple-darwin`)**: **1,959,184 bytes (1.959 MB / 1.868 MiB)** with embedded Latin + CJK fonts, 8 theme presets, and the hand-drawn sketch renderer (`< 2 MB` budget).
- **Themes & Hand-Drawn Showcase**: 8 built-in themes (including pure-Rust deterministic Excalidraw-style `sketch` and Chinese ink `cjk-ink`) — see [`benches/themes_gallery.html`](benches/themes_gallery.html), [`benches/results/theme_overview.png`](benches/results/theme_overview.png), and `python3 benches/render_themes_gallery.py`.
- **Phase 1B Benchmark**: 20 complex real-world Mermaid flowcharts benchmarked side-by-side against `@mermaid-js/mermaid-cli` (Chromium) — see [`benches/RESULTS.md`](benches/RESULTS.md), [`benches/gallery.html`](benches/gallery.html), and `python3 benches/run_benchmark.py`.
- **Pure-Rust dependency tree**: `ttf-parser`, `tiny-skia`, `fdeflate` (direct PNG encoding), `serde`, `serde_json`. No C libraries, no GPU, no headless browser.
- **WASM-friendly library**: `grf` library uses zero OS/filesystem/network/wall-clock APIs; all file I/O lives in the CLI binary. Hand-drawn strokes use a pure-Rust SplitMix64 + FNV-1a seed hash, so native and `wasm32-unknown-unknown` outputs are byte-identical.

---

## Quickstart (English)

```sh
# Build optimized release binary
cargo build --release

# Render Mermaid flowchart to SVG (stdout if -o omitted) or PNG
./target/release/grf render examples/microservices.mmd -o arch.svg
./target/release/grf render examples/cjk_onboarding.mmd -o cjk.png --scale 2 --lint

# List built-in themes and render with a preset or deterministic hand-drawn style
./target/release/grf themes
./target/release/grf render examples/themes/cjk_approval_flow.mmd --theme cjk-editorial -o approval.svg
./target/release/grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 --scale 2 -o sketch.png

# Run geometry lint (human-readable text or agent-friendly JSON)
./target/release/grf lint examples/login_flow.mmd
./target/release/grf lint examples/login_flow.mmd --format json
./target/release/grf --lint examples/login_flow.mmd --format json   # alias

# Render many diagrams in a single process (amortizes startup & font loading)
./target/release/grf batch out_svgs/ benches/corpus/*.mmd --format svg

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

To render with a theme:

```rust
use grf::theme::get_theme;
use grf::{parse, layout_with_theme, render_svg_with_theme, render_png_with_theme, FontSet};

let diagram = parse("flowchart LR\n  A[开始 Start] --> B{OK?}\n  B -->|Yes| C([Done])")?;
let theme = get_theme("sketch").unwrap(); // or builtin_themes(), Theme::default()
let fonts = FontSet::embedded();
let laid_out = layout_with_theme(&diagram, &fonts, &theme);
let svg = render_svg_with_theme(&diagram, &laid_out, &theme);
let png = render_png_with_theme(&diagram, &laid_out, &theme, 2.0)?;
// Or statefully: Engine::new().with_theme(theme)
# Ok::<(), Box<dyn std::error::Error>>(())
```

---

## Themes & Hand-Drawn Sketch Engine (`--theme`)

`grf` ships 8 distinct built-in presets, including a deterministic pure-Rust hand-drawn (Excalidraw/roughjs-inspired) renderer and first-class Chinese (CJK) typography themes.

| Theme | Aliases | Style | Design highlights |
| --- | --- | --- | --- |
| `default` | `mermaid` | crisp | Mermaid-compatible lavender (`#ececff` / `#9370db`), byte-identical to previous `render_svg` / `render_png` output |
| `sketch` | `hand-drawn`, `excalidraw`, `rough` | hand-drawn | Warm white paper (`#fffdf8`), `#1e1e1e` ink, smooth quadratic double-pass strokes, subtle corner overshoot, pastel marker fills, open V arrows |
| `minimal` | `notion`, `linear`, `neutral`, `base` | crisp | Notion/Linear off-white (`#fafafa`), white cards with zinc borders, rounded corners, understated blue decisions |
| `dark` | `midnight`, `github-dark` | crisp | GitHub-dark canvas (`#0d1117`), high-contrast slate borders, muted indigo/teal/emerald role fills, bordered edge-label halos |
| `blueprint` | `engineering`, `schematic` | crisp | Deep blueprint navy (`#0f2a43`), subtle cyan minor/major drafting grid, dash-dot cluster frames, amber decision accents |
| `enterprise` | `colorful`, `semantic`, `forest` | crisp | Colorblind-safe semantic pastels per node role (process blue, decision amber, datastore green, start/end indigo, subroutine violet) |
| `cjk-editorial` | `zh-clean`, `feishu`, `lark` | crisp | Modern Chinese documentation look (飞书/Notion 风): warm white, slate ink, `1.52x` line height, generous `17px` node padding |
| `cjk-ink` | `shuimo`, `ink`, `rice-paper` | hand-drawn | Chinese ink & rice paper (`#faf6ee`), brush-like `#2b2a26` strokes, cinnabar seal-red (`#b83b2e`) terminals/decisions, `1.58x` line height |

Semantic roles (`default`, `terminal`, `decision`, `datastore`, `subroutine`) are inferred automatically from node shapes (`([stadium])`/`((circle))`, `{diamond}`, `[(cylinder)]`, `[[subroutine]]`) or explicit class names (`:::start`, `:::decision`, `:::db`, `:::subroutine`, `:::process`).

### Mermaid `%%{init}%%` & `grf`-Extended Variables

Standard Mermaid `themeVariables` (`background`, `primaryColor`, `primaryBorderColor`, `primaryTextColor`, `secondaryColor`, `tertiaryColor`, `lineColor`, `textColor`, `clusterBkg`, `clusterBorder`, `titleColor`, `edgeLabelBackground`, `fontFamily`, `fontSize`) work out of the box, alongside `grf` extensions (`style`, `roughness`, `bowing`, `overshoot`, `seed`, `fillStyle: solid|hachure|zigzag`, `doubleStroke`, `lineHeight`, `padding`, `cornerRadius`, `arrowhead: filled|open|sketch`):

```mermaid
%%{init: {"theme": "sketch", "themeVariables": {"primaryColor": "#e7f0fe", "roughness": 1.2, "fillStyle": "solid", "lineHeight": 1.45, "padding": 16}}}%%
flowchart LR
  A([开始]) --> B{审核通过?}
  B -->|是| C[(归档数据库)]
```

Precedence: `--seed` > `--theme` / `--theme-file` (CLI) > diagram `%%{init}%%` `themeVariables` / `grf` > diagram `%%{init}%%` `theme` > `default`.

### Custom Theme JSON (`--theme-file`) & Font Pairing (`--font`)

```json
{
  "extends": "sketch",
  "background": "#fdf8f2",
  "primaryColor": "#e0f2fe",
  "lineColor": "#334155",
  "roughness": 0.9,
  "fillStyle": "hachure",
  "lineHeight": 1.5,
  "padding": 16
}
```

```sh
./target/release/grf render diagram.mmd --theme-file my-theme.json -o out.svg

# Pair hand-drawn / ink themes with an OFL handwriting or Kai font, e.g. LXGW WenKai (霞鹜文楷):
# Download LXGWWenKai-Regular.ttf from https://github.com/lxgw/LxgwWenKai (SIL OFL 1.1)
./target/release/grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink \
  --font /path/to/LXGWWenKai-Regular.ttf --scale 2 -o ink_wenkai.png
./target/release/grf render examples/themes/shape_showcase.mmd --theme sketch \
  --font /path/to/LXGWWenKai-Regular.ttf -o sketch_wenkai.svg
```

No new fonts are embedded in the binary; all themes work with the bundled Liberation Sans + Noto Sans SC subset, and `--font` prepends any `.ttf` / `.otf` / `.ttc` at runtime.

### Visual Showcase & Ready-to-Use Templates

- **Self-contained HTML gallery (6 templates × 8 themes, inline SVG)**: [`benches/themes_gallery.html`](benches/themes_gallery.html)
- **Composite PNG cards**:
  - [`benches/results/theme_overview.png`](benches/results/theme_overview.png) — same mixed CJK/English shape showcase across all 8 themes
  - [`benches/results/theme_cjk_approval.png`](benches/results/theme_cjk_approval.png) — 中文报销审批流 across all 8 themes
  - [`benches/results/theme_architecture.png`](benches/results/theme_architecture.png) — 电商订单微服务架构 on `enterprise`, `dark`, `blueprint`, `cjk-editorial`
  - [`benches/results/theme_sketch_fills.png`](benches/results/theme_sketch_fills.png) — `solid` vs `hachure` vs `zigzag` fills + `cjk-ink`
  - [`benches/results/theme_templates.png`](benches/results/theme_templates.png) — all 6 templates in their signature themes
- **Templates in `examples/themes/`**: `shape_showcase.mmd`, `cjk_approval_flow.mmd` (报销审批流), `cjk_order_architecture.mmd` (电商订单微服务架构), `cicd_pipeline.mmd`, `user_auth_flow.mmd` (登录鉴权), `decision_tree.mmd` (故障应急决策树).
- Regenerate everything with `python3 benches/render_themes_gallery.py` (requires `Pillow`).

---

## 快速上手（中文）

```sh
cargo build --release

# 渲染 SVG / 高清 PNG（支持中英混排、子图、样式）
./target/release/grf render examples/login_flow.mmd -o login.svg
./target/release/grf render examples/login_flow.mmd -o login.png --scale 2 --lint

# 查看全部内置主题（中英文说明）并使用主题渲染
./target/release/grf themes
./target/release/grf render examples/themes/cjk_approval_flow.mmd --theme cjk-editorial -o approval.svg
./target/release/grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 --scale 2 -o sketch.png
./target/release/grf render examples/themes/user_auth_flow.mmd --theme cjk-ink \
  --font /path/to/LXGWWenKai-Regular.ttf -o ink.png   # 搭配开源霞鹜文楷效果更佳

# 几何检查（文本或 JSON，便于 Agent 自动修复循环）
./target/release/grf lint examples/login_flow.mmd --format json

# 运行全部测试与静态检查
cargo test
cargo clippy --all-targets -- -D warnings
```

### 内置主题与水墨手绘引擎简介

- **8 套精心调校主题**：`default`（Mermaid 兼容）、`sketch` / `hand-drawn`（Excalidraw 手绘风）、`minimal` / `notion`（极简中性）、`dark` / `midnight`（GitHub 深色）、`blueprint`（工程蓝图网格）、`enterprise` / `colorful`（色盲友好语义配色）、`cjk-editorial` / `zh-clean`（飞书/Notion 中文文档风，1.52 倍行高 + 宽裕内边距）、`cjk-ink` / `shuimo`（水墨宣纸 + 朱砂印章红）。
- **纯 Rust 确定性手绘**：基于 SplitMix64 + 元素 ID 稳定哈希生成平滑二次贝塞尔双笔触、轻微转角出头与可选 `hachure` / `zigzag` 排线填充；同一 `--seed` 在 Native 与 WASM 上输出逐字节一致，SVG 与 PNG 共用同一套几何路径。
- **Mermaid 配置兼容**：直接支持 `%%{init: {"theme": "cjk-ink", "themeVariables": {...}}}%%`，并扩展 `style: "hand-drawn"`、`roughness`、`fillStyle`、`lineHeight`、`padding` 等参数；也可通过 `--theme-file custom.json` 覆写任意主题。
- **视觉画廊与模板**：打开 [`benches/themes_gallery.html`](benches/themes_gallery.html) 查看 6 套中文/架构模板在全部 8 套主题下的内联 SVG 效果，或查看 [`benches/results/theme_overview.png`](benches/results/theme_overview.png) 等合成对比图。

---

## Supported Mermaid Syntax

- **Headers & directions**: `flowchart` / `graph` with `TB`, `TD`, `BT`, `LR`, `RL`.
- **Node shapes**: `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, bare IDs.
- **Labels**: quoted/unquoted (including multiline unquoted labels with indentation trimming), hyphenated bare IDs (`schema-view`, `oc-grpc`), Chinese + English mixed text, Unicode, HTML/Mermaid entities (`&amp;`, `&lt;`, `&#x2713;`, `#9829;`, `&hearts;`), `<br/>` / `<br>` / `</br>` and quoted `\n` line breaks, inline HTML formatting/link tag stripping (`<i>`, `<b>`, `<span>`, `<a href=...>`), automatic Latin word wrap + word-aware CJK compound/kinsoku line breaking.
- **Subgraphs**: `subgraph id [Title]`, `subgraph Title`, nested subgraphs, `direction` overrides, cross-cluster edges with cross-aware border ports and gap-corridor stitching, edges to/from subgraph IDs (including edges from a subgraph ID into its own children), forward-referenced subgraph IDs, and explicit-definition scope assignment.
- **Edges**: `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, inline labels (`-- text -->`, `--UART-->`, `<--"label"-->`, `-->|text|`, `-. text .->`, `-.retry.->`, `== text ==>`), chains (`A --> B --> C`), groups (`A & B --> C & D`), parallel/bidirectional lane separation, outer-ring cycle backedge routing, `;` / newline separators, `%%` comments, `%%{init: ...}%%` (`nodeSpacing`, `rankSpacing`, `curve`, `padding`, `diagramPadding`, `fontSize`, `theme`, `themeVariables`, and `grf` extended keys).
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
| `subgraph_overlap` | `error` | Child outside cluster, cluster title collision, or sibling cluster overlap | `fix_nesting` / `increase_title_clearance` |
| `aspect_ratio` | `info` | Symmetric extreme width/height ratio with in-memory simulated direction check (snake-layout hint when flipping would ping-pong) | `change_direction` / `snake_or_fold_layout` |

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
  cli.rs / main.rs  Native CLI (render, batch, themes, lint, --lint alias, stdin/stdout, --font, --theme)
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
  theme.rs          Built-in Theme presets, semantic NodeRoles, Mermaid themeVariables, custom JSON
  scene.rs          Shared Scene graph (shapes, paths, markers, positioned text, grid, sketch config)
  render/
    mod.rs          Diagram + LayoutResult + Theme -> Scene; rounded/smooth/step curve builder
    sketch.rs       Deterministic SplitMix64 hand-drawn strokes, overshoot, hachure/zigzag fills
    svg.rs          XML-escaped standalone SVG with styled markers, grids, sketch paths, label halos
    png.rs          tiny-skia anti-aliased rasterizer + ttf-parser glyph outlines + fdeflate PNG encoder
  lint/
    mod.rs          All 7 deterministic geometry rules
    report.rs       Stable JSON schema + human-readable text formatter
```

## Font Strategy & Native == WASM Determinism

- **Measurement**: `ttf-parser` reads real horizontal glyph advances and `kern` pairs from two bundled SIL OFL 1.1 fonts: Liberation Sans 2.1.5 (subset, ~73 KB) and Noto Sans SC Common-3000 (subset, ~971 KB including enclosed numerals `①–⑩` and benchmark-uncovered CJK glyphs; see `assets/fonts/README.md`).
- **CJK coverage & size trade-off**: a full CJK font is 7–16 MB, which alone would exceed the 2 MB budget. The embedded 3,000-character subset covers >99% of everyday Chinese labels plus CJK punctuation, kana, fullwidth forms, and symbols. Any uncovered codepoint deterministically falls back to East Asian Width (`1.0 em` for Wide/Fullwidth, `0.0 em` for zero-width marks, `0.6 em` otherwise) and renders a subtle fallback box in PNG unless an external font is supplied via `--font` / `FontSet::add_font_bytes`.
- **Native == WASM**: host OS font lookup is never performed implicitly, no randomness or `HashMap` iteration order affects output (`BTreeMap` everywhere), layout coordinates are rounded to 0.01 px, and SVG/PNG both consume the exact same `Scene` and `FontSet`. Compiling with `--no-default-features` drops the CJK subset for a **968 KB** binary while keeping identical fallback metrics.
- **PNG rasterization**: `tiny-skia` (BSD-3-Clause, pure Rust CPU anti-aliasing) rasterizes shared `Scene` paths (including hand-drawn sketch strokes) and `ttf-parser` glyph outlines, encoding RGBA8 PNG directly via `fdeflate` + a compact const CRC32 table (avoiding duplicate deflate/inflate backends to keep the binary `< 2 MB`).

## Known Gaps & Roadmap

1. ~~Benchmark vs `mermaid-cli`~~ **Done in Phase 1B**: see [`benches/RESULTS.md`](benches/RESULTS.md) for 20-repo corpus results, methodology, visual comparisons, and remaining layout gaps.
2. **Residual edge crossings on dense cyclic/compound graphs**: Mermaid's Dagre compound layout still produces fewer crossings on heavily cyclic multi-cluster graphs (e.g. `04_ragflow_syncer`, `12_riscv32i_core`); next step is full compound border-dummy crossing minimization and arbitrary-side port assignment.
3. **Blind-test `--lint` auto-fix loop**: run a sub-agent given only broken `.mmd` + `grf lint --format json` output to measure automated fix convergence.
4. **Extended Mermaid coverage**: `flowchart-elk`, markdown strings, interactive `click` links in SVG, and optional WOFF2-compressed CJK font feature. (Built-in themes + `themeVariables` + hand-drawn sketch engine landed in Phase 2B.)
5. **WASM packaging**: publish an npm/WASM wrapper (`wasm-bindgen`) and CI matrix checking `cargo check --target wasm32-unknown-unknown`.
