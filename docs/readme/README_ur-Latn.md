<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Pure Rust mein Mermaid Layout, Rendering aur Lint Engine

`< 2 MB` ka pure-Rust, zero-GPU Mermaid flowchart layout, SVG/PNG renderer aur geometry+WCAG lint engine — `mermaid-cli` (Chromium) ke muqable mein **188× tez** aur **192×–223× chhota**, **22 designer-grade themes** aur AI agents ke liye verified **`--autofix`** ke saath.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Official Website](https://qybaihe.github.io/grf/) · [Interactive Theme Explorer](https://qybaihe.github.io/grf/#themes) · [Agent & MCP Guide](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Benchmark Report](../../benches/RESULTS.md)**

[Quick Start](#quick-start) · [Theme Gallery](#theme-gallery) · [Lint aur Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architecture](#architecture) · [CLI / WASM / MCP](#reference) · [Roadmap](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Wahi Mermaid flowchart jo grf editorial, sketch, tokyo-night aur cjk-ink themes mein baari baari render karta hai — mukammal taur par deterministic, pure Rust mein aur baghair Chromium ke." width="960" />

</div>

<a name="quick-start"></a>
## Quick Start

Jab `grf` aap ke `PATH` mein maujood ho, to **repository root** se shamil [login flow](../../examples/login_flow.mmd) ya [Chinese approval template](../../examples/themes/cjk_approval_flow.mmd) ko render karein:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` Mermaid ko seedha Rust mein parse karta hai, asal glyph widths naapta hai (word-aware CJK line breaking samet), perimeter-port routing ke saath compound Sugiyama layout chalata hai, aur ek hi shared scene graph se standalone SVG ya anti-aliased PNG banata hai. **Na Chromium, na Node.js, na C libraries, na GPU.**

Exit codes: `0` = kamyabi / koi lint error nahi · `1` = geometry lint errors ya semantics mismatch · `2` = parse / IO / CLI usage error.

<a name="install"></a>
### Install

**Aap ke AI Agent ke liye 1-Sentence Prompt** (Claude Code, Codex, Cursor, Kimi Code ya Antigravity mein paste karein):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**1-Line Terminal Setup** (GitHub Releases se lazmi SHA-256 verification):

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

Ya [Releases](https://github.com/qybaihe/grf/releases) se prebuilt binary download karein, crates.io se install karein, ya stable Rust se source build karein:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Theme Gallery: 4 Families, 22 WCAG AA Presets

Har preset built-in **WCAG 2.x AA contrast contract** pass karta hai (node aur edge-label text **≥ 4.5:1**, borders aur connectors **≥ 3.0:1**). Hand-drawn strokes pure-Rust SplitMix64 + FNV-1a seed hash use karte hain, is liye **Native aur `wasm32-unknown-unknown` outputs byte-for-byte identical** hote hain.

<div align="center">
<img src="../assets/theme-grid.svg" alt="grf ki chaar theme families — Editorial & Minimal, Developer IDE, Material & Sketch, aur CJK / Chinese — asal flowchart templates par render ki gayi." width="960" />
</div>

| Family | Presets (canonical names) | Design khoobiyan |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Classic Mermaid lavender; sirf ek burnt-tangerine `#bf4520` accent ke saath Swiss paper & ink; Notion/Linear neutral tones; print-friendly grayscale; colorblind-safe semantic pastels |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | `Theme::from_bg_fg(bg, fg, opts)` ke zariye do rangon se derivation, linear/sRGB color mixing aur automatic WCAG contrast floor ke saath |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Garam paper par hand-drawn double strokes aur `solid`/`hachure`/`zigzag` fills; chalkboard; cyan-grid engineering blueprint; D2 phosphor terminal |
| **CJK / Chinese** | `cjk-editorial`, `cjk-ink` | Word-aware Chinese wrapping aur kinsoku punctuation, `1.52×–1.58×` line height, kushada padding, rice-paper brush ink aur cinnabar seal red |

Tamam purane naam (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) aliases ki tarah kaam karte rehte hain. Har theme ki family, aliases, light/dark mode aur measured contrast ratios dekhne ke liye `grf themes` chalayein.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Tamam 22 presets **[Interactive Theme Explorer](https://qybaihe.github.io/grf/#themes)**, self-contained [`benches/themes_gallery.html`](../../benches/themes_gallery.html), ya family composites ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)) mein dekhein.

---

<a name="lint-autofix"></a>
## Geometry + WCAG Lint aur Verified `--autofix`

AI coding agents Mermaid syntax likhne mein maahir hote hain, lekin overlapping labels, dabay hue diamonds, extreme aspect ratios aur kam contrast nahi dekh paate. `grf lint` **15 deterministic rules**, concrete `fix.action` hints wali structured JSON diagnostics, aur **semantics-preserving `--autofix`** ke saath yeh masla hal karta hai.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix se pehle aur baad: 4 text_overflow errors aur 0.23:1 aspect ratio badal kar 0 issues aur balanced 1.28:1 layout ho jata hai, jabke exact semantics mehfooz rehte hain." width="960" />
</div>

| Rule | Severity | Kya detect karta hai |
| --- | --- | --- |
| `node_overlap` | `error` | Nodes ke darmiyan convex shape-polygon collision |
| `text_overflow` | `error` | Label bounding box ka shape ke andaruni hisse se bahar nikalna |
| `edge_node_collision` | `error` | Routed edge segment ka kisi ghair-mutaliqa node ko kaat kar guzarna |
| `edge_crossing` | `warning` | Asal transverse edge-edge intersections (shared-port fan corridors mustasna) |
| `edge_overlap` | `info` | Ghair-mutaliqa edges ka ek hi collinear routed channel share karna |
| `edge_label_overlap` | `warning` | Edge label ka shapes, cluster titles, edges ya doosre labels se takrana (exact px spacing targets deta hai) |
| `edge_cluster_title_collision` | `warning` | Routed edge ka subgraph title ke through guzarna |
| `subgraph_overlap` | `error` / `info` | Cluster se bahar child, sibling clusters ka overlap, ya bohot chaura cluster title |
| `aspect_ratio` | `info` | Extreme width/height ratio, memory mein simulated direction flip (ya snake-fold hint) se verified |
| `awkward_line_break` | `info` | Automatic wrap ka ASCII word, URL, number ya identifier ko beech token se todna |
| `disconnected_components` | `info` | Ghair-mutawazan disconnected island components |
| `canvas_void` | `info` | Gehray main flow ke paas chhota island jo canvas ke khaali quadrants chhor deta hai |
| `excessive_spacing` | `warning` / `info` | Zaroorat se zyada phooli hui `nodeSpacing` / `rankSpacing` overrides |
| `deep_chain_ranks` | `info` | Lambi patli chain (≥ 8 ranks) jise orthogonal stages mein fold karna chahiye |
| `low_contrast` | `warning` | Active theme aur `style`/`classDef`/`linkStyle` mein WCAG AA failures (text `< 4.5:1`, strokes `< 3.0:1`), hue-preserving `suggested_color` ke saath |

### Semantic Guard (Koi Chori Wali Fixes Nahi)

Har `--autofix` candidate transform source par apply hota hai, dobara parse, layout aur memory mein lint hota hai, aur **sirf tab commit hota hai jab** woh:
1. **Exact semantics mehfooz rakhe** (`grf::semantics`): bilkul wahi node IDs, whitespace/`<br/>` normalization ke baad character-exact visible labels (URLs/identifiers mein spaces inject nahi hote, CJK wraps space-free hote hain), wahi directed-edge multiset aur labels, **`~~~` invisible-edge gaming bilkul zero**.
2. **Koi naya error, warning ya crossing introduce na kare**, aur target issue ko sakhti se behtar banaye.

Haath se ya agent se edit kiye gaye diagrams ko kabhi bhi verify karein:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Mukammal **15 / 15** standalone `--autofix` evaluation aur **6 / 6** blind sub-agent study ke liye [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md) dekhein.

---

<a name="benchmark"></a>
## `mermaid-cli` ke Muqable Benchmark (20 Asal Open-Source Repos)

**20 permissively licensed open-source repositories se verbatim nikale gaye 20 complex Mermaid flowcharts** par measure kiya gaya (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V aur mazeed). Methodology, har chart ke numbers aur visual audits: [`benches/RESULTS.md`](../../benches/RESULTS.md) aur [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Cold-start latency, install size, peak RSS, edge crossings aur verified autofix success rate mein grf aur mermaid-cli ka muqabla." width="960" />
</div>

| Metric | **grf v0.1.0 (Pure Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Farq |
| --- | ---: | ---: | ---: |
| **Stripped binary / install footprint** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, Latin + CJK fonts) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× chhota** |
| **Median cold-start SVG (20 charts)** | **6.64 ms** | **1,283.12 ms** | **188.5× tez** |
| **Peak RSS (median / max)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× kam** |
| **Batch: ek warm process mein 20 SVGs** | **109.1 ms** (5.5 ms/chart) | **9,151.2 ms** (persistent Chrome) | **83.9× tez** |
| **Kul SVG edge crossings (20 charts)** | **60** (`58` via `grf lint`, Phase 1B ke `298` se kam) | **54** | Dagre ke 11% andar; **12/20** charts mein 0 crossings |
| **Geometry lint errors (20 charts)** | **0** | n/a (koi lint engine nahi) | Deterministic verification |
| **Verified `--autofix` (15 dogfood cases)** | **15 / 15** semantics mehfooz (**14 / 15** 0 issues tak pohanche) | n/a | Autonomous agents ke liye banaya gaya |
| **Built-in themes** | **4 families mein 22 presets (sab WCAG AA) + two-color derivation** | 4 Mermaid themes | Out of the box designer-grade quality |

### Evidence aur Limits

- **Crossings ka imaandaar muqabla:** Dense bipartite fan-outs (`08_argo_workflows_tracing`: 39 vs 36) mein Dagre abhi bhi thora aage hai, jabke `grf` ke compound border-dummy ordering aur N/S/E/W perimeter-port router ne corpus crossings **80%** kam kiye (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **CJK subset trade-off:** Poora CJK font 7–16 MB ka hota hai. `< 2 MB` ke andar rehne ke liye `grf` SIL OFL Liberation Sans (~73 KB) aur Noto Sans SC Common-2500 subset (~812 KB: 2,525 Han ideographs + 794 kana/symbols) embed karta hai. Rare codepoints deterministically East Asian Width (EAW) metrics par wapas jate hain, ya aap `--font /path/to/font.ttc` de sakte hain. `--no-default-features` se build karne par **~1.02 MB** binary milti hai.
- **Timings ka daira-e-kar:** Cold-starts Apple M5 Pro par har chart ke liye 7 (`grf`) aur 5 (`mmdc`) interleaved fresh-process runs ke medians hain. Aap ka hardware aur diagram mix absolute milliseconds badal sakta hai, lekin browser startup ki wajah se do orders of magnitude ka farq nahi badalta.

Locally dobara chalayein:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architecture (Khud `grf` se Render Kiya Gaya)

Yeh pipeline diagram Mermaid source hai ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) jise **`grf --theme editorial`** ne layout aur render kiya hai, **0 lint issues aur 0 edge crossings** ke saath:

<div align="center">
<img src="../assets/pipeline.svg" alt="grf pure-Rust architecture: Mermaid source → Parser & AST → Font & CJK metrics → Compound Sugiyama layout → Shared Scene Graph → SVG, PNG, Sketch renderers aur Geometry + WCAG Lint ke saath verified autofix." width="820" />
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

- **Pure-Rust dependency tree:** `ttf-parser`, `tiny-skia`, `fdeflate` (const-CRC32 ke saath direct PNG encoding), `serde`, `serde_json`. Zero C dependencies.
- **Shared Scene Graph:** SVG (`src/render/svg.rs`), CPU anti-aliased PNG (`src/render/png.rs`), aur hand-drawn sketch strokes (`src/render/sketch.rs`) sab bilkul wahi `Scene` aur `FontSet` use karte hain.
- **Native == WASM determinism:** `grf` library **zero OS, filesystem, network ya wall-clock APIs** use karti hai — saari file I/O CLI mein hai. `HashMap` iteration randomness nahi hai; coordinates `0.01 px` par round hote hain.
- **Compound layout engine:** Border/spacer dummies ke saath same-direction subgraph trees ka flattening (`src/layout/compound.rs`), chain-weighted cycle sifting (`dag.rs`), tight-forest network-simplex compaction (`rank.rs`), laminar barycenter/median sweeps + Fenwick crossings (`order.rs`), aur planar gap-track perimeter routing (`route.rs`).

### Supported Mermaid Syntax

- **Headers aur directions:** `TB`, `TD`, `BT`, `LR`, `RL` ke saath `flowchart` / `graph`.
- **14 node shapes:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, aur bare IDs.
- **Subgraphs:** Nested `subgraph id [Title]`, `direction` overrides, forward references, cluster IDs se/par edges, cross-aware border ports.
- **Edges aur labels:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, inline labels (`-->|Yes|`, `-.retry.->`, `--UART-->`), chains, `A & B --> C & D` groups, `<br/>` aur `\n`, HTML/Mermaid entities, CJK + Latin mixed typography.
- **Styling aur config:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` aur `grf` extensions (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI / Library / WASM / MCP Reference

### CLI Commands

| Command | Maqsad |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Standalone SVG ya high-DPI PNG render karein |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Ek hi process mein kai diagrams render karein (fonts sirf ek baar parse hote hain) |
| `grf lint <in.mmd> [--format text\|json]` | Tamam 15 geometry, readability aur WCAG rules chalayein |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Verified, semantics-preserving fixes preview ya apply karein |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Saboot dein ke candidate exact nodes, labels aur edges mehfooz rakhta hai |
| `grf themes` | Tamam 22 presets, aliases, modes aur measured WCAG contrast ratios list karein |
| `grf mcp` | Zero-`tokio` stdio JSON-RPC 2.0 MCP server start karein (4 tools) |
| `grf doctor [--verify-handshake]` | Binary, fonts, client config aur live MCP handshake check karein |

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

`grf` crate `wasm32-unknown-unknown` par saaf compile hoti hai (`cargo check --target wasm32-unknown-unknown --lib`). Kiyunke font bytes `FontSet::with_font_bytes(...)` ke zariye explicitly diye jate hain aur sketch strokes deterministically seed hote hain, browser WASM native CLI ke **byte-for-byte identical SVG aur PNG output** deta hai.

### MCP aur Agent Skill

`grf mcp` **4 focused tools** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), built-in `initialize.instructions` aur `grf://skill/SKILL.md` resource deta hai — taake agents coordinates andaze lagaye baghair diagrams render, diagnose aur repair kar sakein:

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

Protocol aur client setup ki mukammal guide **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** aur **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)** mein parhein.

---

<a name="roadmap"></a>
## Roadmap

- [x] **Phase 1 — Core engine aur 20-repo corpus:** Mermaid parser, Sugiyama layout, SVG/PNG renderers, embedded Latin + CJK fonts, 8 geometry lint rules (`< 2 MB` binary).
- [x] **Phase 2 — Compound layout, 22 themes aur verified `--autofix`:** Flattened compound ordering + perimeter ports (`298 → 60` crossings), WCAG `low_contrast` samet 15 lint rules, 4 families mein 22 presets, deterministic sketch engine, `15/15` semantics-preserving autofix, MCP + Agent Skill.
- [ ] **Phase 3 — Mazeed Mermaid diagram types:** Agle number par Sequence aur Entity-Relationship (ER) diagrams hain, jo wahi font metrics, theme engine, scene graph aur lint pipeline dobara use karenge.
- [ ] **Extended flowchart coverage:** `flowchart-elk` subset, markdown string labels, SVG output mein interactive `click` links, aur optional WOFF2-compressed extended CJK font feature.
- [ ] **Packaging aur ecosystem:** Published npm/WASM wrapper, dense bipartite fan-out routing (`08_argo`) ki mazeed behtari, aur rank-gap sizing ke dauran label-corridor reservation.

---

<a name="languages"></a>
## Zabanein

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md)

<a name="license"></a>
## License

**MIT OR Apache-2.0** dual license ke tehet — [`LICENSE-MIT`](../../LICENSE-MIT) aur [`LICENSE-APACHE`](../../LICENSE-APACHE) dekhein. Shamil fonts (Liberation Sans aur Noto Sans SC subset) SIL OFL 1.1 ke tehet hain ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
