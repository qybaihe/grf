<div align="center">

**English** · [简体中文](docs/readme/README_zh.md) · [繁體中文](docs/readme/README_zh-TW.md) · [日本語](docs/readme/README_ja.md) · [한국어](docs/readme/README_ko.md) · [Türkçe](docs/readme/README_tr.md) · [Русский](docs/readme/README_ru.md) · [Tiếng Việt](docs/readme/README_vi.md) · [ไทย](docs/readme/README_th.md) · [Deutsch](docs/readme/README_de.md) · [Español](docs/readme/README_es.md) · [Français](docs/readme/README_fr.md) · [Українська](docs/readme/README_uk.md) · [Polski](docs/readme/README_pl.md) · [Português (Brasil)](docs/readme/README_pt-BR.md) · [العربية](docs/readme/README_ar.md) · [فارسی](docs/readme/README_fa.md) · [Bahasa Indonesia](docs/readme/README_id.md) · [Italiano](docs/readme/README_it.md) · [Ελληνικά](docs/readme/README_el.md) · [മലയാളം](docs/readme/README_ml.md) · [Roman Urdu](docs/readme/README_ur-Latn.md) · [Română](docs/readme/README_ro.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
  <img src="docs/assets/logo.svg" alt="grf" width="96" />
</picture>

# grf: Pure-Rust Mermaid Layout, Rendering & Lint

`< 2 MB` pure-Rust, zero-GPU Mermaid flowchart layout, SVG/PNG renderer & geometry+WCAG lint engine — **188× faster** and **192×–223× smaller** than `mermaid-cli` (Chromium), with **22 designer-grade themes** and verified **`--autofix`** for AI agents.

[![Release v0.1.0](docs/assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](docs/assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](docs/assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](docs/assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](docs/assets/badge-license.svg)](#license)

**[Official Website](https://qybaihe.github.io/grf/) · [Interactive Theme Explorer](https://qybaihe.github.io/grf/#themes) · [Agent & MCP Guide](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Benchmark Report](benches/RESULTS.md)**

[Quick Start](#quick-start) · [Theme Gallery](#theme-gallery) · [Lint & Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architecture](#architecture) · [CLI / WASM / MCP](#reference) · [Roadmap](#roadmap)

<a name="hero-showcase"></a>
<img src="docs/assets/grf-hero-showcase.svg" alt="The same Mermaid flowchart rendered by grf cycling through editorial, sketch, tokyo-night, and cjk-ink presets — all generated deterministically in pure Rust without Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Quick Start

With `grf` on your `PATH`, render the bundled [login flow](examples/login_flow.mmd) or [Chinese approval template](examples/themes/cjk_approval_flow.mmd) from the **repository root**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` parses Mermaid directly in Rust, measures real glyph advances (including word-aware CJK line breaking), runs a compound Sugiyama layout with perimeter-port routing, and emits standalone SVG or anti-aliased PNG from a single shared scene graph. **No Chromium, no Node.js, no C libraries, no GPU.**

Exit codes: `0` = success / no lint errors · `1` = geometry lint errors or semantics mismatch · `2` = parse / IO / CLI usage error.

<a name="install"></a>
### Install

**1-Sentence Prompt for Your AI Agent** (paste into Claude Code, Codex, Cursor, Kimi Code, or Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**1-Line Terminal Setup** (SHA-256 fail-closed from GitHub Releases):

```sh
# macOS / Linux — binary + MCP + Skill + live handshake verify (default)
curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup

# Skill-only (0 MCP schema tokens) or MCP-only
curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --skill
curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --mcp
npx skills add qybaihe/grf

# Windows (PowerShell)
$env:GRF_SETUP_ARGS="--setup"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex
```

Or download a prebuilt binary from [Releases](https://github.com/qybaihe/grf/releases), install from crates.io, or build from source with stable Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Theme Gallery: 4 Families, 22 WCAG AA Presets

Every preset clears a built-in **WCAG 2.x AA contrast contract** (node & edge-label text **≥ 4.5:1**, borders & connectors **≥ 3.0:1**). Hand-drawn strokes use a pure-Rust SplitMix64 + FNV-1a seed hash, so **Native and `wasm32-unknown-unknown` outputs are byte-identical**.

<div align="center">
<img src="docs/assets/theme-grid.svg" alt="Four grf theme families — Editorial & Minimal, Developer IDE, Material & Sketch, and CJK / Chinese — rendered on real flowchart templates." width="960" />
</div>

| Family | Presets (canonical names) | Design highlights |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Classic Mermaid lavender; Swiss paper & ink with a single burnt-tangerine `#bf4520` accent; Notion/Linear neutrals; print-safe grayscale; colorblind-safe semantic pastels |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Derived from two colors via `Theme::from_bg_fg(bg, fg, opts)` with linear/sRGB mixing and an automatic WCAG contrast floor |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Warm-paper hand-drawn double strokes & `solid`/`hachure`/`zigzag` fills; chalkboard; cyan-grid engineering blueprint; D2 phosphor terminal |
| **CJK / Chinese** | `cjk-editorial`, `cjk-ink` | Word-aware Chinese wrapping + kinsoku punctuation, `1.52×–1.58×` line height, generous padding, rice-paper brush ink & cinnabar seal red |

All legacy names (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) continue to work as aliases. Run `grf themes` to inspect every preset's family, aliases, light/dark mode, and measured contrast ratios.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Explore all 22 presets in the **[Interactive Theme Explorer](https://qybaihe.github.io/grf/#themes)**, the self-contained [`benches/themes_gallery.html`](benches/themes_gallery.html), or the family composites ([Editorial](benches/results/theme_families_editorial.png) · [IDE](benches/results/theme_families_ide.png) · [Material & Sketch](benches/results/theme_families_material.png) · [CJK](benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Geometry + WCAG Lint & Verified `--autofix`

AI coding agents are great at writing Mermaid syntax, but blind to overlapping labels, crushed diamonds, extreme aspect ratios, and unreadable contrast. `grf lint` closes that loop with **15 deterministic rules**, structured JSON diagnostics with concrete `fix.action` hints, and a **semantics-preserving `--autofix`**.

<div align="center">
<img src="docs/assets/lint-autofix.svg" alt="Before and after grf lint --autofix: 4 text_overflow errors and a 0.23:1 aspect ratio become 0 issues and a balanced 1.28:1 layout with exact semantics preserved." width="960" />
</div>

| Rule | Severity | What it detects |
| --- | --- | --- |
| `node_overlap` | `error` | Convex shape-polygon collision between nodes |
| `text_overflow` | `error` | Label bounding box spilling outside shape interior |
| `edge_node_collision` | `error` | Routed edge segment cutting through an unrelated node |
| `edge_crossing` | `warning` | True transverse edge-edge intersections (shared-port fan corridors exempt) |
| `edge_overlap` | `info` | Unrelated edges sharing a collinear routed channel |
| `edge_label_overlap` | `warning` | Edge label colliding with shapes, cluster titles, edges, or other labels (emits exact px spacing targets) |
| `edge_cluster_title_collision` | `warning` | Routed edge passing through a subgraph title |
| `subgraph_overlap` | `error` / `info` | Child outside cluster, sibling overlap, or oversized cluster title |
| `aspect_ratio` | `info` | Extreme width/height ratio, validated by an in-memory simulated direction flip (or snake-fold hint) |
| `awkward_line_break` | `info` | Automatic wrap splitting an ASCII word, URL, number, or identifier mid-token |
| `disconnected_components` | `info` | Unbalanced disconnected islands |
| `canvas_void` | `info` | Small island beside a deep main flow leaving dead canvas quadrants |
| `excessive_spacing` | `warning` / `info` | Bloated `nodeSpacing` / `rankSpacing` overrides |
| `deep_chain_ranks` | `info` | Long skinny chain (≥ 8 ranks) that should fold into orthogonal stages |
| `low_contrast` | `warning` | WCAG AA failures across active theme + `style`/`classDef`/`linkStyle` (text `< 4.5:1`, strokes `< 3.0:1`), with a hue-preserving `suggested_color` |

### Semantic Guard (No Cheating Fixes)

Every `--autofix` candidate is applied to the source, re-parsed, re-laid-out, and re-linted in memory, and is committed **only if** it:
1. **Preserves exact semantics** (`grf::semantics`): identical node IDs, character-exact visible labels under whitespace/`<br/>` normalization (no injected spaces in URLs/identifiers, space-free CJK wraps), identical directed-edge multiset & labels, **zero `~~~` invisible-edge gaming**.
2. Introduces **no new errors, warnings, or crossings**, and strictly improves the target issue.

Verify hand-edited or agent-edited diagrams at any time:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

See [`benches/dogfood/RESULTS.md`](benches/dogfood/RESULTS.md) for the full **15 / 15** standalone `--autofix` evaluation and **6 / 6** blind sub-agent study.

---

<a name="benchmark"></a>
## Benchmark vs `mermaid-cli` (20 Real Open-Source Repos)

Measured on **20 complex Mermaid flowcharts extracted verbatim from 20 permissively licensed open-source repositories** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V, and more). Methodology, per-chart numbers, and visual audits: [`benches/RESULTS.md`](benches/RESULTS.md) and [`benches/gallery.html`](benches/gallery.html).

<div align="center">
<img src="docs/assets/benchmark-vs-mmdc.svg" alt="grf vs mermaid-cli across cold-start latency, install size, peak RSS, edge crossings, and verified autofix success rate." width="960" />
</div>

| Metric | **grf v0.1.0 (Pure Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Delta |
| --- | ---: | ---: | ---: |
| **Stripped binary / install footprint** | **< 2 MB** (`1.70 MB` / `1,698,816 B` / `1.62 MiB` macOS arm64; `1.98 MB` / `1,979,976 B` / `1.89 MiB` Linux x86_64, Latin + CJK fonts) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× smaller** |
| **Median cold-start SVG (20 charts)** | **6.64 ms** | **1,283.12 ms** | **188.5× faster** |
| **Peak RSS (median / max)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× lower** |
| **Batch: 20 SVGs in one warm process** | **109.1 ms** (5.5 ms/chart) | **9,151.2 ms** (persistent Chrome) | **83.9× faster** |
| **Total SVG edge crossings (20 charts)** | **60** (`58` via `grf lint`, down from `298` in Phase 1B) | **54** | Within 11% of Dagre; **12/20** charts have 0 crossings |
| **Geometry lint errors (20 charts)** | **0** | n/a (no lint engine) | Deterministic verification |
| **Verified `--autofix` (15 dogfood cases)** | **15 / 15** semantics preserved (**14 / 15** reach 0 issues) | n/a | Built for autonomous agents |
| **Built-in themes** | **22 presets** in 4 families (all WCAG AA) + two-color derivation | 4 Mermaid themes | Designer-grade out of the box |

### Evidence and Limits

- **Honest crossing parity:** Dagre still edges out `grf` on dense bipartite fan-outs (`08_argo_workflows_tracing`: 39 vs 36), while `grf`'s compound border-dummy ordering and N/S/E/W perimeter-port router cut corpus crossings by **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **CJK subset trade-off:** A full CJK font is 7–16 MB. `grf` embeds SIL OFL Liberation Sans (~73 KB) + Noto Sans SC Common-2500 (~812 KB: 2,525 Han ideographs + 794 kana/symbols) to stay `< 2 MB`. Rare codepoints fall back deterministically to East Asian Width metrics, or supply `--font /path/to/font.ttc`. Build with `--no-default-features` for an **~1.02 MB** binary.
- **Scope of timings:** Cold-starts are medians of 7 (`grf`) and 5 (`mmdc`) interleaved fresh-process runs per chart on an Apple M5 Pro. Your hardware and diagram mix will shift absolute milliseconds, not the two-order-of-magnitude browser-startup gap.

Reproduce locally:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architecture (Rendered by `grf` Itself)

This pipeline diagram is Mermaid source ([`docs/assets/pipeline.mmd`](docs/assets/pipeline.mmd)) laid out and rendered by **`grf --theme editorial`**, with **0 lint issues and 0 edge crossings**:

<div align="center">
<img src="docs/assets/pipeline.svg" alt="grf pure-Rust architecture: Mermaid source -> Parser & AST -> Font & CJK metrics -> Compound Sugiyama layout -> Shared Scene Graph -> SVG, PNG, Sketch renderers and Geometry + WCAG Lint with verified autofix." width="820" />
</div>

```mermaid
flowchart TB
    Src([Mermaid Source · .mmd / flowchart]) --> Parse[Parser & AST<br/>subgraphs · shapes · styles]
    Parse --> Metrics[Font & CJK Metrics<br/>ttf-parser · word-aware wrap]
    Metrics --> Layout[Compound Sugiyama Layout<br/>rank · laminar order · perimeter ports]
    Layout --> Scene[(Shared Scene Graph<br/>paths · markers · positioned glyphs)]
    Scene --> SVG[[SVG Renderer<br/>standalone vector]]
    Scene --> PNG[[PNG Rasterizer<br/>tiny-skia + fdeflate]]
    Scene --> Sketch[[Sketch Engine<br/>SplitMix64 strokes]]
    Scene --> Lint{Geometry + WCAG Lint<br/>15 rules}
    SVG --> Out([SVG · PNG · JSON<br/>6.64 ms median])
    PNG --> Out
    Sketch --> Out
    Lint -->|clean| Out
    Lint -.->|issues| Fix[Verified Autofix<br/>+ Semantics Guard]
    Fix -.->|re-layout| Layout
```

- **Pure-Rust dependency tree:** `ttf-parser`, `tiny-skia`, `fdeflate` (direct PNG encoding with const-CRC32), `serde`, `serde_json`. Zero C dependencies.
- **Shared Scene Graph:** SVG (`src/render/svg.rs`), CPU anti-aliased PNG (`src/render/png.rs`), and hand-drawn sketch strokes (`src/render/sketch.rs`) all consume the exact same `Scene` and `FontSet`.
- **Native == WASM determinism:** The `grf` library uses **zero OS, filesystem, network, or wall-clock APIs** — all file I/O lives in the CLI. No `HashMap` iteration randomness; coordinates round to `0.01 px`.
- **Compound layout engine:** Flattened same-direction subgraph trees with border/spacer dummies (`src/layout/compound.rs`), chain-weighted cycle sifting (`dag.rs`), tight-forest network-simplex compaction (`rank.rs`), laminar barycenter/median + Fenwick crossings (`order.rs`), and planar gap-track perimeter routing (`route.rs`).

### Supported Mermaid Syntax

- **Headers & directions:** `flowchart` / `graph` with `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 node shapes:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, plus bare IDs.
- **Subgraphs:** Nested `subgraph id [Title]`, `direction` overrides, forward references, edges to/from cluster IDs, cross-aware border ports.
- **Edges & labels:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, inline labels (`-->|Yes|`, `-.retry.->`, `--UART-->`), chains, `A & B --> C & D` groups, `<br/>` & `\n`, HTML/Mermaid entities, CJK + Latin mixed typography.
- **Styling & config:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` plus `grf` extensions (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI / Library / WASM / MCP Reference

### CLI Commands

| Command | Purpose |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Render standalone SVG or high-DPI PNG |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Render many diagrams in one process (parses fonts once) |
| `grf lint <in.mmd> [--format text\|json]` | Run all 15 geometry, readability & WCAG rules |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Preview or apply verified, semantics-preserving fixes |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Prove a candidate preserves exact nodes, labels & edges |
| `grf themes` | List all 22 presets, aliases, modes & measured WCAG contrast ratios |
| `grf mcp` | Start the zero-`tokio` stdio JSON-RPC 2.0 MCP server (4 tools) |
| `grf doctor [--verify-handshake]` | Check binary, fonts, client config & live MCP handshake |

### Rust Library

```rust
use grf::theme::get_theme;
use grf::{parse, layout_with_theme, lint, render_svg_with_theme, render_png_with_theme, FontSet};

let diagram = parse("flowchart LR\n  A([开始 Start]) --> B{OK?}\n  B -->|Yes| C[(Done)])")?;
let theme = get_theme("editorial").unwrap();
let fonts = FontSet::embedded();
let laid_out = layout_with_theme(&diagram, &fonts, &theme);
let report = lint(&diagram, &laid_out);
assert!(report.clean);

let svg = render_svg_with_theme(&diagram, &laid_out, &theme);
let png_bytes = render_png_with_theme(&diagram, &laid_out, &theme, 2.0)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

### WebAssembly (`wasm32-unknown-unknown`)

The `grf` crate compiles cleanly to `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Because font bytes are passed explicitly via `FontSet::with_font_bytes(...)` and sketch strokes are seeded deterministically, browser WASM produces **byte-for-byte identical SVG and PNG output** to the native CLI.

### MCP & Agent Skill

`grf mcp` exposes **4 focused tools** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`) plus built-in `initialize.instructions` and the `grf://skill/SKILL.md` resource — so agents render, diagnose, and repair diagrams without guessing coordinates:

```json
{
  "mcpServers": {
    "grf": {
      "command": "grf",
      "args": ["mcp"]
    }
  }
}
```

Read the full protocol & client setup guide in **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** and **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Roadmap

- [x] **Phase 1 — Core engine & 20-repo corpus:** Mermaid parser, Sugiyama layout, SVG/PNG renderers, embedded Latin + CJK fonts, 8 geometry lint rules (`< 2 MB` binary).
- [x] **Phase 2 — Compound layout, 22 themes & verified `--autofix`:** Flattened compound ordering + perimeter ports (`298 → 60` crossings), 15 lint rules incl. WCAG `low_contrast`, 22 presets across 4 families, deterministic sketch engine, `15/15` semantics-preserving autofix, MCP + Agent Skill.
- [ ] **Phase 3 — Broader Mermaid diagram types:** Sequence diagrams and Entity-Relationship (ER) diagrams are next, reusing the same font metrics, theme engine, scene graph, and lint pipeline.
- [ ] **Extended flowchart coverage:** `flowchart-elk` subset, markdown string labels, interactive `click` links in SVG output, and optional WOFF2-compressed extended CJK font feature.
- [ ] **Packaging & ecosystem:** Published npm/WASM wrapper, tighter dense-bipartite fan-out routing (`08_argo`), and label-corridor reservation during rank-gap sizing.

---

<a name="languages"></a>
## Languages

**English** · [简体中文](docs/readme/README_zh.md) · [繁體中文](docs/readme/README_zh-TW.md) · [日本語](docs/readme/README_ja.md) · [한국어](docs/readme/README_ko.md) · [Türkçe](docs/readme/README_tr.md) · [Русский](docs/readme/README_ru.md) · [Tiếng Việt](docs/readme/README_vi.md) · [ไทย](docs/readme/README_th.md) · [Deutsch](docs/readme/README_de.md) · [Español](docs/readme/README_es.md) · [Français](docs/readme/README_fr.md) · [Українська](docs/readme/README_uk.md) · [Polski](docs/readme/README_pl.md) · [Português (Brasil)](docs/readme/README_pt-BR.md) · [العربية](docs/readme/README_ar.md) · [فارسی](docs/readme/README_fa.md) · [Bahasa Indonesia](docs/readme/README_id.md) · [Italiano](docs/readme/README_it.md) · [Ελληνικά](docs/readme/README_el.md) · [മലയാളം](docs/readme/README_ml.md) · [Roman Urdu](docs/readme/README_ur-Latn.md) · [Română](docs/readme/README_ro.md)

<a name="license"></a>
## License

Dual-licensed under **MIT OR Apache-2.0** — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE). Bundled fonts (Liberation Sans & Noto Sans SC subset) are licensed under SIL OFL 1.1 ([`assets/fonts/README.md`](assets/fonts/README.md)).
