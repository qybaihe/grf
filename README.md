# grf

Deterministic, zero-GPU, pure-Rust Mermaid flowchart layout, SVG/PNG rendering, and geometry lint engine — designed as a lightweight (`< 2 MB` stripped binary) alternative to `mermaid-cli` (Chromium) and Graphviz, with first-class `--lint` diagnostics for AI agents.

确定性、零 GPU、纯 Rust 的 Mermaid 流程图布局、SVG/PNG 渲染与几何 Lint 引擎。目标是替代重量级 Chromium（`mermaid-cli`）与 Graphviz，裁剪后发布二进制 `< 2 MB`，并为 AI Agent 提供结构化 `--lint` 几何检查与自动修复建议。

## Status: Phase 2 (Compound Layout, Verified `--autofix`, 22 Themes & WCAG Contrast Lint)

- **Tests**: **90 passing** (`cargo test`, covering the 20-repo real-world corpus suite, compound-ordering / perimeter-port regressions, `--autofix` transforms, semantic-guard anti-cheating checks, lint blind-spot rules, WCAG `low_contrast` checks, compact-reader two-color `%%{init}%%` parsing, and all 22 theme presets + hand-drawn sketch determinism); `cargo clippy --all-targets -- -D warnings` clean.
- **Stripped release binary (`arm64-apple-darwin`)**: **1,894,032 bytes (1.894 MB / 1.806 MiB)** with embedded Latin + CJK fonts, 22 canonical theme presets, two-color derivation, hand-drawn sketch renderer, verified `--autofix`, and geometry + WCAG contrast lint (`< 2,000,000` bytes budget).
- **Phase 2 Benchmark**: 20 complex real-world Mermaid flowcharts vs `@mermaid-js/mermaid-cli` (Chromium): **58 lint / 60 SVG edge crossings** (down from **302 / 298** in Phase 1B, **−80%**, vs Dagre's **54**), **0 geometry lint errors**, **6.64 ms** median cold-start SVG render (**188.5×** faster than Chromium) — see [`benches/RESULTS.md`](benches/RESULTS.md) and [`benches/gallery.html`](benches/gallery.html).
- **Verified `grf lint --autofix`**: in-memory re-layout + re-lint + semantic-equivalence guard on every candidate transform; **15 / 15** dogfood cases preserve exact semantics (`14 / 15` reach **0 issues** natively or after `--autofix`, and non-planar `K3,3` drops from **10 → 2** crossings).
- **Themes & Hand-Drawn Showcase**: 22 canonical presets across 4 families (Editorial & Minimal, Developer IDE, Material & Sketch, CJK / Chinese), all clearing WCAG AA — see [`benches/themes_gallery.html`](benches/themes_gallery.html), [`benches/results/theme_families_editorial.png`](benches/results/theme_families_editorial.png), [`benches/results/theme_families_ide.png`](benches/results/theme_families_ide.png), [`benches/results/theme_families_material.png`](benches/results/theme_families_material.png), [`benches/results/theme_families_cjk.png`](benches/results/theme_families_cjk.png), and `python3 benches/render_themes_gallery.py`.
- **Pure-Rust dependency tree**: `ttf-parser`, `tiny-skia`, `fdeflate` (direct PNG encoding with const-CRC32), `serde`, `serde_json`. No C libraries, no GPU, no headless browser.
- **Dual-licensed**: `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`).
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

`grf` ships **22 canonical presets across 4 families**, inspired by `diagram-design`, `beautiful-mermaid`, `D2`, `Archify`, and Mermaid 13 `redux`. Every preset passes a built-in **WCAG 2.x contrast contract** (primary node text & edge-label text **≥ 4.5:1**, node borders & connectors **≥ 3.0:1**); run `grf themes` to see each theme's family, aliases, `light`/`dark` badge, and exact contrast ratios. All previous names (`minimal`, `dark`, `notion`, `midnight`, etc.) continue to work as aliases.

### Editorial & Minimal (`编辑部与极简`)

| Theme | Aliases | Mode | Design highlights |
| --- | --- | --- | --- |
| `default` | `mermaid`, `classic` | light · crisp | Classic Mermaid lavender (`#ececff` / `#9370db`), byte-identical legacy `render_svg` / `render_png` output |
| `editorial` | `swiss` | light · crisp | Swiss paper `#f5f5f5` + ink `#2d3142`, secondary paper `#ececec`, muted `#4f5d75`, hairline borders, zero shadows, **1-accent rule** with burnt tangerine `#bf4520` on focal/decision nodes only |
| `zinc-light` | `minimal`, `notion`, `linear`, `base` | light · crisp | Notion/Linear neutral off-white (`#fafafa`), white cards with WCAG-tuned zinc borders, understated blue decisions |
| `zinc-dark` | `notion-dark`, `linear-dark` | dark · crisp | Matching neutral zinc dark (`#18181b` bg, `#fafafa` ink) |
| `graphite` | `mono-print`, `neutral` | light · crisp | Pure grayscale monochrome, zero chromatic hues, print/paper friendly |
| `enterprise` | `colorful`, `redux-color`, `semantic`, `forest` | light · crisp | Colorblind-safe semantic pastels per node role (process blue, decision amber, datastore green, start/end indigo, subroutine violet) |

### Developer IDE (`开发者 IDE 双色派生` — `Theme::from_bg_fg`)

All IDE presets are derived via `Theme::from_bg_fg(bg, fg, opts)` using sRGB/linear color mixing with an automatic WCAG contrast floor:

| Theme | Aliases | Mode | Base colors (`bg` / `fg` / `accent`) |
| --- | --- | --- | --- |
| `github-light` | `gh-light` | light · crisp | `#ffffff` / `#1f2328` / `#0969da` |
| `github-dark` | `dark`, `midnight`, `gh-dark` | dark · crisp | `#0d1117` / `#e6edf3` / `#4493f8` |
| `tokyo-night` | `tokyonight`, `tn` | dark · crisp | `#1a1b26` / `#a9b1d6` / `#7aa2f7` (line `#3d59a1`, surface `#24283b`) |
| `tokyo-night-storm` | `tokyo-storm`, `tn-storm` | dark · crisp | `#24283b` / `#a9b1d6` / `#7aa2f7` |
| `catppuccin-mocha` | `catppuccin`, `mocha`, `ctp-mocha` | dark · crisp | `#1e1e2e` / `#cdd6f4` / `#cba6f7` (surface `#313244`) |
| `catppuccin-latte` | `latte`, `ctp-latte` | light · crisp | `#eff1f5` / `#4c4f69` / `#8839ef` (surface `#ffffff`) |
| `nord` | `nordic` | dark · crisp | `#2e3440` / `#d8dee9` / `#88c0d0` (surface `#3b4252`) |
| `dracula` | — | dark · crisp | `#282a36` / `#f8f8f2` / `#bd93f9` (surface `#343746`) |
| `solarized-light` | `solarized` | light · crisp | `#fdf6e3` / `#586e75` / `#268bd2` (surface `#eee8d5`) |
| `solarized-dark` | — | dark · crisp | `#002b36` / `#93a1a1` / `#268bd2` (surface `#073642`) |

### Material & Sketch (`材质与手绘`)

| Theme | Aliases | Mode | Design highlights |
| --- | --- | --- | --- |
| `sketch` | `hand-drawn`, `excalidraw`, `rough` | light · hand-drawn | Warm paper (`#fffdf8`), `#1e1e1e` ink, smooth quadratic double-pass strokes, corner overshoot, pastel marker fills |
| `sketch-dark` | `chalkboard`, `blackboard` | dark · hand-drawn | Dark slate (`#1e2028`) chalkboard with hand-drawn chalk-white strokes & soft pastel chalk accents |
| `blueprint` | `engineering`, `schematic` | dark · crisp | Deep blueprint navy (`#0f2a43`), cyan minor/major drafting grid, dash-dot cluster frames, amber decisions |
| `terminal` | `cli`, `tty`, `d2-terminal` | dark · crisp | D2/CLI skin: `#0a0a0a` bg, `#141414` nodes, zero corner radius, dotted cluster fill, double-border outer frame, monospace hint, single phosphor accent `#ff5a36` |

### CJK / Chinese (`中文专属`)

| Theme | Aliases | Mode | Design highlights |
| --- | --- | --- | --- |
| `cjk-editorial` | `zh-clean`, `chinese-editorial`, `feishu`, `lark` | light · crisp | Modern Chinese doc look: warm white, slate ink, `1.52x` line height, generous `17px` node padding |
| `cjk-ink` | `shuimo`, `ink-wash`, `ink`, `rice-paper` | light · hand-drawn | Rice paper (`#faf6ee`), brush-like `#2b2a26` strokes, cinnabar seal-red (`#b83b2e`) accents, `1.58x` line height |

Semantic roles (`default`, `terminal`, `decision`, `datastore`, `subroutine`) are inferred automatically from node shapes (`([stadium])`/`((circle))`, `{diamond}`, `[(cylinder)]`, `[[subroutine]]`) or explicit class names (`:::start`, `:::decision`, `:::db`, `:::subroutine`, `:::process`).

### Two-Color Derivation (`Theme::from_bg_fg`) & WCAG Contract

`grf::theme::{relative_luminance, contrast_ratio, mix_srgb, mix_linear, ThemeDerivation, ContrastReport}` expose the pure-Rust color engine. Given `bg` + `fg` (+ optional `accent`, `line`, `muted`, `surface`, `border`), `Theme::from_bg_fg` derives:
- Primary text `fg` 100%, muted text `fg` 60% into `bg`, edge-label text `fg` 45% into `bg`
- Connectors `line` or `fg` 50% into `bg`, arrowheads `accent` or `fg` 85% into `bg`
- Node fill `surface` or `fg` 4% into `bg`, cluster fill `fg` 5% into `bg`
- Subtle strokes `fg` 12% into `bg`, node border `border` or `fg` 24% into `bg`

If a mix would fall below WCAG AA (4.5:1 text / 3.0:1 strokes), the mix weight is minimally adjusted along the same `fg ↔ bg` hue line so even arbitrary custom palettes stay legible (`theme.contrast_report().passes_wcag()`).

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
  "bg": "#1a1b26",
  "fg": "#a9b1d6",
  "accent": "#7aa2f7",
  "surface": "#24283b",
  "lineHeight": 1.45,
  "padding": 15
}
```

Or extend any preset (`"extends": "sketch", "roughness": 0.9, "fillStyle": "hachure"`).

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

- **Self-contained HTML gallery (4 families, 22 presets + 6 templates, inline SVG)**: [`benches/themes_gallery.html`](benches/themes_gallery.html)
- **Family composite PNG cards**:
  - [`benches/results/theme_families_editorial.png`](benches/results/theme_families_editorial.png) — `default` vs `editorial` vs `zinc-light` vs `graphite`
  - [`benches/results/theme_families_ide.png`](benches/results/theme_families_ide.png) — `tokyo-night`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `github-dark`, `solarized-light`, `zinc-dark`
  - [`benches/results/theme_families_material.png`](benches/results/theme_families_material.png) — `sketch`, `sketch-dark`, `blueprint`, `terminal`
  - [`benches/results/theme_families_cjk.png`](benches/results/theme_families_cjk.png) — `cjk-editorial`, `cjk-ink`, `editorial`, `sketch` on 中文报销审批流
- **Additional showcase cards**: [`theme_overview.png`](benches/results/theme_overview.png), [`theme_cjk_approval.png`](benches/results/theme_cjk_approval.png), [`theme_architecture.png`](benches/results/theme_architecture.png), [`theme_sketch_fills.png`](benches/results/theme_sketch_fills.png), [`theme_templates.png`](benches/results/theme_templates.png)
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

# 预览安全自动修复（仅打印计划修复项与前后指标，不写文件）
./target/release/grf lint diagram.mmd --autofix --dry-run

# 应用经过内存重布局 + 语义等价校验的自动修复（默认输出 <input>.fixed.mmd）
./target/release/grf lint diagram.mmd --autofix -o fixed.mmd --format json

# 渲染时直接在内存中自动修复
./target/release/grf render diagram.mmd --autofix -o fixed.png --scale 2

# 校验手工/Agent 修改后的图是否严格保持语义等价（防止删边、`~~~` 隐形边作弊、标签篡改）
./target/release/grf lint fixed.mmd --check-semantics diagram.mmd

# 单进程批量渲染（复用字体解析，20 张 SVG 约 109 ms）
./target/release/grf batch out_svgs/ benches/corpus/*.mmd --format svg

# 运行全部测试与静态检查
cargo test
cargo clippy --all-targets -- -D warnings
```

### 内置主题与水墨手绘引擎简介

- **4 大流派 22 套规范命名主题（旧名称全部保留为别名）**：
  - **编辑部与极简**：`default`（`mermaid`/`classic`）、`editorial`（`swiss`，瑞士纸墨 + 焦橙 `#bf4520` 单强调法则）、`zinc-light`（`minimal`/`notion`）、`zinc-dark`、`graphite`（`mono-print`/`neutral`，纯灰度打印友好）、`enterprise`（`colorful`/`redux-color` 色盲友好语义配色）。
  - **开发者 IDE 双色派生**：`github-light`、`github-dark`（`dark`/`midnight`）、`tokyo-night`、`tokyo-night-storm`、`catppuccin-mocha`（`catppuccin`/`mocha`）、`catppuccin-latte`（`latte`）、`nord`、`dracula`、`solarized-light`、`solarized-dark`。
  - **材质与手绘**：`sketch`（`hand-drawn`/`excalidraw`）、`sketch-dark`（`chalkboard` 黑板粉笔手绘）、`blueprint`（工程蓝图网格）、`terminal`（D2 终端风：零圆角 + 点阵容器 + 双线外框 + 磷光橙单强调）。
  - **中文专属**：`cjk-editorial`（`zh-clean`/`chinese-editorial`，1.52 倍行高 + 宽裕内边距）、`cjk-ink`（`shuimo`/`ink-wash`，水墨宣纸 + 朱砂印章红）。
- **双色派生与 WCAG 对比度契约**：`Theme::from_bg_fg(bg, fg, opts)` 仅需背景色与前景墨色（可选 `accent`/`line`/`surface`/`border`）即可自动混色派生全图配色，并沿同一色相自动保证文字 **≥ 4.5:1**、描边与连线 **≥ 3.0:1**；`grf themes` 按流派分组展示明暗标签与实测对比度。
- **纯 Rust 确定性手绘**：基于 SplitMix64 + 元素 ID 稳定哈希生成平滑二次贝塞尔双笔触、轻微转角出头与可选 `hachure` / `zigzag` 排线填充；同一 `--seed` 在 Native 与 WASM 上输出逐字节一致，SVG 与 PNG 共用同一套几何路径。
- **Mermaid 配置兼容**：直接支持 `%%{init: {"theme": "tokyo-night", "themeVariables": {...}}}%%`，并扩展 `bg`/`fg`/`accent`、`style: "hand-drawn"`、`roughness`、`fillStyle`、`lineHeight`、`padding` 等参数；也可通过 `--theme-file custom.json` 自定义双色主题。
- **视觉画廊与模板**：打开 [`benches/themes_gallery.html`](benches/themes_gallery.html) 查看 4 大流派全部 22 套主题的内联 SVG 效果，或查看 [`theme_families_editorial.png`](benches/results/theme_families_editorial.png)、[`theme_families_ide.png`](benches/results/theme_families_ide.png)、[`theme_families_material.png`](benches/results/theme_families_material.png)、[`theme_families_cjk.png`](benches/results/theme_families_cjk.png) 合成对比图。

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
| `subgraph_overlap` | `error` / `info` | Child outside cluster, cluster title collision, sibling overlap, or excessively wide single-line subgraph title | `fix_nesting` / `increase_title_clearance` / `shorten_subgraph_title` |
| `aspect_ratio` | `info` | Symmetric extreme width/height ratio with in-memory simulated direction check (snake-layout hint when flipping would ping-pong) | `change_direction` / `snake_or_fold_layout` |
| `awkward_line_break` | `info` | Automatic line wrap splitting an unbroken ASCII word, number, URL, or identifier mid-token | `wrap_at_token_boundary` |
| `disconnected_components` | `info` | Unbalanced disconnected island components with poor bounding-box / node fill | `group_or_connect_islands` |
| `canvas_void` | `info` | Small disconnected island beside a deep main flow leaving dead canvas quadrants | `compact_island_alignment` |
| `excessive_spacing` | `warning` / `info` | Bloated `%%{init}%%` `nodeSpacing` / `rankSpacing` beyond label-corridor needs | `reset_excessive_spacing` |
| `deep_chain_ranks` | `info` | Long skinny unfolded chain (≥ 8 ranks, ≤ 2 nodes/rank, aspect extremity > 2.2) | `fold_deep_chain` |
| `low_contrast` | `warning` | WCAG 2.x AA contrast on the active theme + inline `style`/`classDef`/`linkStyle`: node/edge/cluster text `< 4.5:1`, node borders & connectors `< 3.0:1` | `adjust_theme_contrast` |

### WCAG Contrast Lint (`low_contrast`)

`grf lint` (and `render --lint`) resolves the active theme (`--theme` / `--theme-file` > `%%{init}%%` > `default`) plus semantic `NodeRole`s and inline `style` / `classDef` / `linkStyle` overrides, alpha-composites fills/halos over the canvas, and flags:
- Node label text vs effective node fill `< 4.5:1`
- Edge label text vs effective label background / canvas `< 4.5:1`
- Subgraph title text vs effective cluster fill (or title halo) `< 4.5:1`
- Node borders (against canvas or fill) and connectors vs canvas `< 3.0:1`

Each warning emits `fix.action: "adjust_theme_contrast"` with `actual_ratio`, `required_ratio`, `element`, `property`, `foreground`, `background`, a hue-preserving `suggested_color` verified to clear the threshold, and a `recommended_theme` (`editorial` for light canvases, `zinc-dark` for dark). Invisible `~~~` edges and explicit `stroke:none` are exempt. All 22 built-in presets pass with **0 `low_contrast` warnings** across every `examples/themes/*.mmd` template.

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
  cli.rs / main.rs  Native CLI (render, batch, themes, lint, --autofix, --check-semantics, --theme, --font)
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
  theme.rs          22 canonical Theme presets in 4 families, Theme::from_bg_fg, WCAG contrast, NodeRoles, themeVariables
  scene.rs          Shared Scene graph (shapes, paths, markers, positioned text, grid, sketch config)
  render/
    mod.rs          Diagram + LayoutResult + Theme -> Scene; rounded/smooth/step curve builder
    sketch.rs       Deterministic SplitMix64 hand-drawn strokes, overshoot, hachure/zigzag fills
    svg.rs          XML-escaped standalone SVG with styled markers, grids, sketch paths, label halos
    png.rs          tiny-skia anti-aliased rasterizer + ttf-parser glyph outlines + fdeflate PNG encoder
  lint/
    mod.rs          14 deterministic geometry, readability & WCAG contrast rules
    report.rs       Stable JSON schema + lightweight deterministic JSON/text formatters
```

## Font Strategy & Native == WASM Determinism

- **Measurement**: `ttf-parser` reads real horizontal glyph advances and `kern` pairs from two bundled SIL OFL 1.1 fonts: Liberation Sans 2.1.5 (subset, ~73 KB) and Noto Sans SC Common-2500 (subset, ~812 KB: 2,525 Han ideographs + 794 symbols/kana/punctuation, including enclosed numerals `①–⑩` and every glyph used across `benches/`, `examples/`, and `tests/`; see `assets/fonts/README.md`).
- **CJK coverage & size trade-off**: a full CJK font is 7–16 MB, which alone would exceed the 2 MB budget. The embedded top-2,500 Simplified Chinese + benchmark/theme-coverage subset covers >98% of everyday Chinese labels plus CJK punctuation, kana, fullwidth forms, and symbols. Any uncovered codepoint deterministically falls back to East Asian Width (`1.0 em` for Wide/Fullwidth, `0.0 em` for zero-width marks, `0.6 em` otherwise) and renders a subtle fallback box in PNG unless an external font is supplied via `--font` / `FontSet::add_font_bytes`.
- **Native == WASM**: host OS font lookup is never performed implicitly, no randomness or `HashMap` iteration order affects output (`BTreeMap` / deterministic `SortedMap`), layout coordinates are rounded to 0.01 px, and SVG/PNG both consume the exact same `Scene` and `FontSet`. Compiling with `--no-default-features` drops the CJK subset for an **~1.02 MB** binary while keeping identical fallback metrics.
- **PNG rasterization**: `tiny-skia` (BSD-3-Clause, pure Rust CPU anti-aliasing) rasterizes shared `Scene` paths (including hand-drawn sketch strokes) and `ttf-parser` glyph outlines, encoding RGBA8 PNG directly via `fdeflate` + a compact const CRC32 table (avoiding duplicate deflate/inflate backends to keep the binary `< 2 MB`).

## Known Gaps & Roadmap

1. ~~Benchmark vs `mermaid-cli`~~ **Done in Phase 1B & refreshed in Phase 2**: see [`benches/RESULTS.md`](benches/RESULTS.md) for 20-repo corpus results, methodology, visual comparisons, and remaining gaps.
2. ~~Compound crossing minimization & perimeter ports~~ **Done in Phase 2A**: flattened compound border-dummy ordering + N/S/E/W perimeter-port candidate scoring cut corpus SVG crossings from **298 → 60** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
3. ~~Verified `grf lint --autofix` & semantic guard~~ **Done in Phase 2A**: standalone `--autofix` + `--check-semantics` + 4 blind-spot rules (`15 / 15` dogfood semantics preserved).
4. ~~Built-in themes, hand-drawn sketch & WCAG contrast lint~~ **Done in Phase 2B + integration**: 22 presets, `Theme::from_bg_fg`, `themeVariables`, and deterministic `low_contrast` linting across active themes + inline styles.
5. **Residual dense bipartite / label-corridor tuning**: `08_argo_workflows_tracing` (39 vs Dagre 36) and dense 30 px CJK edge-label corridors (`18_scanseq2_pipeline`) can still be tightened further.
6. **Extended Mermaid coverage**: `flowchart-elk`, markdown strings, interactive `click` links in SVG, and optional WOFF2-compressed CJK font feature.
7. **WASM packaging**: publish an npm/WASM wrapper (`wasm-bindgen`) and CI matrix checking `cargo check --target wasm32-unknown-unknown`.
