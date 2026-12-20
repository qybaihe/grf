<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · **繁體中文** · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf：純 Rust Mermaid 版面配置、渲染與幾何 Lint 引擎

`< 2 MB` 純 Rust、零 GPU 的 Mermaid 流程圖版面配置、SVG/PNG 渲染與幾何 + WCAG 對比度 Lint 引擎 —— 比 `mermaid-cli`（Chromium）**快 188×**、**體積小 192×–223×**，內建 **22 套設計師級主題**，並為 AI Agent 提供經過語意校驗的 **`--autofix`**。

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[官方網站](https://qybaihe.github.io/grf/) · [互動式主題預覽](https://qybaihe.github.io/grf/#themes) · [Agent 與 MCP 指南](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [基準測試報告](../../benches/RESULTS.md)**

[快速開始](#quick-start) · [主題藝廊](#theme-gallery) · [Lint 與自動修復](#lint-autofix) · [基準測試](#benchmark) · [架構](#architecture) · [CLI / WASM / MCP](#reference) · [路線圖](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="同一張 Mermaid 流程圖由 grf 依序以 editorial、sketch、tokyo-night、cjk-ink 主題確定性渲染，全程無需 Chromium。" width="960" />

</div>

<a name="quick-start"></a>
## 快速開始

將 `grf` 加入 `PATH` 後，在**儲存庫根目錄**渲染內建的[登入流程圖](../../examples/login_flow.mmd)或[中文報銷審批範本](../../examples/themes/cjk_approval_flow.mmd)：

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` 直接以 Rust 解析 Mermaid，根據真實字形寬度排版（支援按詞語智慧斷行），透過複合 Sugiyama 版面配置與全周邊連接埠路由計算座標，並從同一個共享場景圖輸出獨立 SVG 或抗鋸齒 PNG。**無需 Chromium、無需 Node.js、無 C 依賴、無需 GPU。**

結束碼：`0` = 成功 / 無 Lint 錯誤 · `1` = 存在幾何 Lint 錯誤或語意校驗不一致 · `2` = 解析 / IO / CLI 參數錯誤。

<a name="install"></a>
### 安裝

**給你的 AI Agent 的一句話指令**（直接貼到 Claude Code、Codex、Cursor、Kimi Code 或 Antigravity）：

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**一行終端機指令安裝與設定**（從 GitHub Releases 下載並強制校驗 SHA-256）：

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

也可以從 [Releases](https://github.com/qybaihe/grf/releases) 手動下載預編譯二進位檔、透過 crates.io 安裝，或使用穩定版 Rust 從原始碼建置：

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## 主題藝廊：4 大流派，22 套 WCAG AA 主題

每套預設主題均通過內建 **WCAG 2.x AA 對比度契約**（節點與連線標籤文字對比度 **≥ 4.5:1**，邊框與連線 **≥ 3.0:1**）。手繪筆觸採用純 Rust SplitMix64 + FNV-1a 種子雜湊，確保 **Native 與 `wasm32-unknown-unknown` 輸出逐位元組一致**。

<div align="center">
<img src="../assets/theme-grid.svg" alt="grf 四大主題流派（編輯部與極簡、開發者 IDE、材質與手繪、中文專屬）在真實流程圖範本上的渲染效果。" width="960" />
</div>

| 流派 | 預設主題（標準名稱） | 設計亮點 |
| --- | --- | --- |
| **編輯部與極簡** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | 經典 Mermaid 薰衣草配色；瑞士紙墨風搭配單一焦橙 `#bf4520` 強調色；Notion/Linear 中性灰；適合列印的純灰階；色盲友好的語意化粉彩配色 |
| **開發者 IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | 基於 `Theme::from_bg_fg(bg, fg, opts)` 雙色派生，結合 linear/sRGB 混色與自動 WCAG 對比度下限保護 |
| **材質與手繪** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | 暖紙手繪雙筆觸與 `solid`/`hachure`/`zigzag` 填充；黑板粉筆風；青色網格工程藍圖；D2 磷光終端機風 |
| **中文專屬** | `cjk-editorial`, `cjk-ink` | 中文分詞斷行與標點避頭尾，`1.52×–1.58×` 行高與寬裕內距，宣紙水墨筆觸與朱砂印章紅 |

所有舊名稱（`minimal`、`dark`、`notion`、`midnight`、`hand-drawn`、`excalidraw`、`shuimo`、`feishu` 等）均繼續作為別名相容。執行 `grf themes` 可檢視每套主題的流派、別名、明暗模式與實測對比度。

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

在 **[互動式主題預覽](https://qybaihe.github.io/grf/#themes)**、自包含的 [`benches/themes_gallery.html`](../../benches/themes_gallery.html) 或流派合成圖（[編輯部](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [材質與手繪](../../benches/results/theme_families_material.png) · [中文](../../benches/results/theme_families_cjk.png)）中瀏覽全部 22 套主題。

---

<a name="lint-autofix"></a>
## 幾何 + WCAG Lint 與可驗證 `--autofix`

AI 程式助手擅長產生 Mermaid 語法，卻看不見標籤重疊、菱形擠壓、極端長寬比與低對比度。`grf lint` 透過 **15 條確定性規則**、附帶具體 `fix.action` 修復建議的結構化 JSON 診斷，以及**保持語意不變的 `--autofix`** 補齊這一迴路。

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix 前後對比：4 個 text_overflow 錯誤與 0.23:1 的極端長寬比，修復後變為 0 問題、均衡的 1.28:1 版面，且語意完全一致。" width="960" />
</div>

| 規則 | 嚴重度 | 偵測內容 |
| --- | --- | --- |
| `node_overlap` | `error` | 節點凸多邊形之間發生碰撞重疊 |
| `text_overflow` | `error` | 文字邊界框溢出節點形狀內部區域 |
| `edge_node_collision` | `error` | 連線穿過無關節點的多邊形區域 |
| `edge_crossing` | `warning` | 真實的橫向邊與邊交叉（共享連接埠扇入扇出走廊豁免） |
| `edge_overlap` | `info` | 無關連線共用同一條共線路由通道 |
| `edge_label_overlap` | `warning` | 連線標籤與節點、子圖標題、連線或其他標籤重疊（給出精確像素間距目標） |
| `edge_cluster_title_collision` | `warning` | 連線穿過子圖標題區域 |
| `subgraph_overlap` | `error` / `info` | 子節點越出容器、兄弟子圖重疊或子圖標題過寬 |
| `aspect_ratio` | `info` | 極端長寬比，透過記憶體模擬翻轉方向驗證（或給出蛇形折行建議） |
| `awkward_line_break` | `info` | 自動斷行將 ASCII 單字、URL、數字或識別碼從中間截斷 |
| `disconnected_components` | `info` | 孤立不連通分量分佈失衡 |
| `canvas_void` | `info` | 主流程旁的小孤島留下大片畫布空白象限 |
| `excessive_spacing` | `warning` / `info` | `nodeSpacing` / `rankSpacing` 覆寫值過大導致版面臃腫 |
| `deep_chain_ranks` | `info` | 細長長鏈（≥ 8 層）應折疊為多階段正交版面 |
| `low_contrast` | `warning` | 目前主題及 `style`/`classDef`/`linkStyle` 下的 WCAG AA 對比度不達標（文字 `< 4.5:1`，描邊 `< 3.0:1`），並給出保持色相的 `suggested_color` |

### 語意守護（杜絕作弊修復）

每個 `--autofix` 候選變換都會在原始碼上套用、重新解析、重新配置版面並在記憶體中重新 Lint，**只有同時滿足以下條件**才會提交：
1. **嚴格保持語意等價**（`grf::semantics`）：節點 ID 完全一致；可見文字在空白/`<br/>` 正規化後逐字元一致（不向 URL/識別碼注入空格，中文斷行不插入空格）；有向邊多重集與標籤一致；**絕不使用 `~~~` 隱形邊作弊**。
2. 不引入**任何新的錯誤、警告或交叉**，且嚴格改善目標問題。

可隨時校驗手動或 Agent 修改後的圖是否保持語意：

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

完整的 **15 / 15** 獨立 `--autofix` 評測與 **6 / 6** 盲測子 Agent 實驗見 [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md)。

---

<a name="benchmark"></a>
## 對比 `mermaid-cli` 基準測試（20 個真實開源儲存庫）

基於**從 20 個寬鬆授權開源儲存庫逐字提取的 20 張複雜 Mermaid 流程圖**實測（OpenTelemetry、Apache Airflow、FluidFramework、RAGFlow、`rustc`、Apache Doris、Kubernetes、Argo Workflows、Nacos、RISC-V 等）。測試方法、逐圖數據與視覺稽核見 [`benches/RESULTS.md`](../../benches/RESULTS.md) 和 [`benches/gallery.html`](../../benches/gallery.html)。

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf 與 mermaid-cli 在冷啟動延遲、安裝體積、峰值記憶體、邊交叉數與自動修復成功率上的對比。" width="960" />
</div>

| 指標 | **grf v0.1.0 (純 Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | 對比差異 |
| --- | ---: | ---: | ---: |
| **裁剪後二進位檔 / 安裝體積** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, 內建拉丁 + CJK 字型) | **379.40 MB** (`node_modules` + Chrome launcher) | **體積小 192×–223×** |
| **冷啟動 SVG 中位耗時（20 張圖）** | **6.64 ms** | **1,283.12 ms** | **快 188.5×** |
| **峰值記憶體 RSS（中位 / 最大）** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **降低 48.4×** |
| **批次渲染：單一進程 20 張 SVG** | **109.1 ms** (5.5 ms/張) | **9,151.2 ms** (persistent Chrome) | **快 83.9×** |
| **SVG 總邊交叉數（20 張圖）** | **60** (`58` via `grf lint`, 較 Phase 1B 的 `298` 下降) | **54** | 與 Dagre 相差不到 11%；**12/20** 張圖 0 交叉 |
| **幾何 Lint 錯誤數（20 張圖）** | **0** | n/a (無 Lint 引擎) | 確定性幾何校驗 |
| **可驗證 `--autofix`（15 個內部試用案例）** | **15 / 15** 語意保持 (**14 / 15** 達到 0 問題) | n/a | 專為自主 Agent 設計 |
| **內建主題** | **4 大流派 22 套預設（全部 WCAG AA）+ 雙色派生** | 4 Mermaid themes | 開箱即用的設計師級配色 |

### 證據與適用邊界

- **誠實的交叉數對比：** 在高密度二部分圖扇出上 Dagre 仍略勝一籌（`08_argo_workflows_tracing`：39 對 36）；而 `grf` 的複合邊界虛擬節點排序與 N/S/E/W 周邊連接埠路由已將語料庫交叉數降低 **80%**（`04_ragflow_syncer` **102 → 1**，`12_riscv32i_core` **45 → 5**）。
- **CJK 子集取捨：** 完整中文字型通常有 7–16 MB。`grf` 內建 SIL OFL 授權的 Liberation Sans（~73 KB）與 Noto Sans SC 常用 2500 子集（~812 KB：2,525 個漢字 + 794 個假名/符號），以守住 `< 2 MB` 預算。罕見字碼會確定性地回退到東亞寬度（EAW）度量，也可透過 `--font /path/to/font.ttc` 載入外部字型。使用 `--no-default-features` 建置可獲得 **~1.02 MB** 的二進位檔。
- **耗時統計口徑：** 冷啟動數據來自 Apple M5 Pro 上每張圖 `grf` 7 次、`mmdc` 5 次交錯全新進程執行的中位數。不同硬體與圖結構會改變絕對毫秒數，但不會改變瀏覽器啟動帶來的兩個數量級差距。

本機重現：

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## 架構（由 `grf` 自己渲染）

下面這張流水線架構圖本身就是 Mermaid 原始碼（[`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)），由 **`grf --theme editorial`** 配置版面並渲染，**0 Lint 問題、0 邊交叉**：

<div align="center">
<img src="../assets/pipeline.svg" alt="grf 純 Rust 架構：Mermaid 原始碼 → 解析器與 AST → 字型與 CJK 度量 → 複合 Sugiyama 版面配置 → 共享場景圖 → SVG/PNG/手繪渲染器與幾何 + WCAG Lint 及可驗證自動修復。" width="820" />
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

- **純 Rust 依賴樹：** `ttf-parser`、`tiny-skia`、`fdeflate`（帶常數 CRC32 的直接 PNG 編碼）、`serde`、`serde_json`。零 C 依賴。
- **共享場景圖：** SVG（`src/render/svg.rs`）、CPU 抗鋸齒 PNG（`src/render/png.rs`）與手繪筆觸（`src/render/sketch.rs`）共用完全相同的 `Scene` 與 `FontSet`。
- **Native == WASM 確定性：** `grf` 函式庫**不使用任何 OS、檔案系統、網路或系統時鐘 API**，所有檔案 I/O 均位於 CLI 中。無 `HashMap` 隨機迭代順序，座標統一保留 `0.01 px` 精度。
- **複合版面配置引擎：** 同向子圖樹扁平化與邊界/佔位虛擬節點（`src/layout/compound.rs`）、鏈加權環篩選（`dag.rs`）、緊森林網路單體法壓縮（`rank.rs`）、分層重心/中位數掃描 + 樹狀陣列交叉統計（`order.rs`）以及平面間隙軌道周邊路由（`route.rs`）。

### 支援的 Mermaid 語法

- **圖頭與方向：** `flowchart` / `graph`，支援 `TB`、`TD`、`BT`、`LR`、`RL`。
- **14 種節點形狀：** `[rect]`、`(round)`、`([stadium])`、`[[subroutine]]`、`[(cylinder)]`、`((circle))`、`(((double circle)))`、`>flag]`、`{diamond}`、`{{hexagon}}`、`[/parallelogram/]`、`[\parallelogram_alt\]`、`[/trapezoid\]`、`[\trapezoid_alt/]` 以及裸 ID。
- **子圖：** 巢狀 `subgraph id [Title]`、`direction` 覆寫、前向參照、指向/來自子圖 ID 的連線、跨集群邊界連接埠。
- **連線與標籤：** `-->`、`---`、`-.->`、`-.-`、`==>`、`===`、`--o`、`--x`、`<-->`、`o--o`、`x--x`、`~~~`，內聯標籤（`-->|Yes|`、`-.retry.->`、`--UART-->`），鏈式寫法，`A & B --> C & D` 分組，`<br/>` 與 `\n`，HTML/Mermaid 實體，中英混排。
- **樣式與設定：** `classDef`、`class`、`:::class`、`style`、`linkStyle`、`%%{init: {"theme": ..., "themeVariables": {...}}}%%`，以及 `grf` 擴充參數（`roughness`、`fillStyle`、`seed`、`lineHeight`、`padding`、`arrowhead`）。

---

<a name="reference"></a>
## CLI / 函式庫 / WASM / MCP 參考

### CLI 指令

| 指令 | 用途 |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | 渲染獨立 SVG 或高 DPI PNG |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | 單一進程批次渲染多張圖（字型僅解析一次） |
| `grf lint <in.mmd> [--format text\|json]` | 執行全部 15 條幾何、可讀性與 WCAG 規則 |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | 預覽或套用經過驗證、保持語意的自動修復 |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | 證明候選圖嚴格保留原有節點、標籤與有向邊 |
| `grf themes` | 列出全部 22 套預設、別名、明暗模式與實測 WCAG 對比度 |
| `grf mcp` | 啟動零 `tokio` 的 stdio JSON-RPC 2.0 MCP 伺服器（4 個工具） |
| `grf doctor [--verify-handshake]` | 檢查二進位檔、字型、用戶端設定與即時 MCP 握手 |

### Rust 函式庫呼叫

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

### WebAssembly（`wasm32-unknown-unknown`）

`grf` crate 可乾淨地編譯到 `wasm32-unknown-unknown`（`cargo check --target wasm32-unknown-unknown --lib`）。由於字型位元組透過 `FontSet::with_font_bytes(...)` 顯式傳入，且手繪筆觸由確定性種子驅動，瀏覽器 WASM 產生的 SVG 與 PNG 輸出與原生 CLI **逐位元組完全一致**。

### MCP 與 Agent Skill

`grf mcp` 暴露 **4 個高內聚工具**（`grf_render`、`grf_lint`、`grf_autofix`、`grf_themes`），並內建 `initialize.instructions` 與 `grf://skill/SKILL.md` 資源，讓 Agent 無需猜測座標即可渲染、診斷並修復圖表：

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

完整的協定與用戶端設定指南請參閱 **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** 和 **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**。

---

<a name="roadmap"></a>
## 路線圖

- [x] **Phase 1 — 核心引擎與 20 儲存庫語料庫：** Mermaid 解析器、Sugiyama 版面配置、SVG/PNG 渲染器、內建拉丁 + CJK 字型、8 條幾何 Lint 規則（`< 2 MB` 二進位檔）。
- [x] **Phase 2 — 複合版面配置、22 套主題與可驗證 `--autofix`：** 扁平化複合排序 + 周邊連接埠（`298 → 60` 交叉）、含 WCAG `low_contrast` 在內的 15 條 Lint 規則、4 大流派 22 套預設、確定性手繪引擎、`15/15` 語意保持自動修復、MCP + Agent Skill。
- [ ] **Phase 3 — 更多 Mermaid 圖表類型：** 下一步支援循序圖（Sequence）與實體關係圖（ER），複用同一套字型度量、主題引擎、場景圖與 Lint 流水線。
- [ ] **擴充流程圖能力：** `flowchart-elk` 子集、Markdown 字串標籤、SVG 中可互動的 `click` 連結，以及可選的 WOFF2 壓縮擴充中文字型功能。
- [ ] **打包與生態：** 發佈 npm/WASM 封裝套件、進一步最佳化高密度二部分圖扇出路由（`08_argo`），並在階層間距計算階段預留連線標籤走廊。

---

<a name="languages"></a>
## 其他語言

[English](../../README.md) · [简体中文](README_zh.md) · **繁體中文** · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## 授權條款

採用 **MIT OR Apache-2.0** 雙重授權 —— 詳見 [`LICENSE-MIT`](../../LICENSE-MIT) 與 [`LICENSE-APACHE`](../../LICENSE-APACHE)。內建字型（Liberation Sans 與 Noto Sans SC 子集）遵循 SIL OFL 1.1 授權（[`assets/fonts/README.md`](../../assets/fonts/README.md)）。
