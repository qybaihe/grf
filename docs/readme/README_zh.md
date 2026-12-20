<div align="center">

[English](../../README.md) · **简体中文** · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf：纯 Rust Mermaid 布局、渲染与几何 Lint 引擎

`< 2 MB` 纯 Rust、零 GPU 的 Mermaid 流程图布局、SVG/PNG 渲染与几何 + WCAG 对比度 Lint 引擎 —— 比 `mermaid-cli`（Chromium）**快 188×**、**体积小 198×–223×**，内置 **22 套设计师级主题**，并为 AI Agent 提供经过语义校验的 **`--autofix`**。

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[官方网站](https://qybaihe.github.io/grf/) · [交互式主题预览](https://qybaihe.github.io/grf/#themes) · [Agent 与 MCP 指南](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [基准测试报告](../../benches/RESULTS.md)**

[快速开始](#quick-start) · [主题画廊](#theme-gallery) · [Lint 与自动修复](#lint-autofix) · [基准测试](#benchmark) · [架构](#architecture) · [CLI / WASM / MCP](#reference) · [路线图](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="同一张 Mermaid 流程图由 grf 依次以 editorial、sketch、tokyo-night、cjk-ink 主题确定性渲染，全程无需 Chromium。" width="960" />

</div>

<a name="quick-start"></a>
## 快速开始

将 `grf` 加入 `PATH` 后，在**仓库根目录**渲染内置的[登录流程图](../../examples/login_flow.mmd)或[中文报销审批模板](../../examples/themes/cjk_approval_flow.mmd)：

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` 直接以 Rust 解析 Mermaid，基于真实字形宽度排版（支持按中文词语智能换行），通过复合 Sugiyama 布局与全周边端口路由计算坐标，并从同一个共享场景图输出独立 SVG 或抗锯齿 PNG。**无需 Chromium、无需 Node.js、无 C 依赖、无需 GPU。**

退出码：`0` = 成功 / 无 Lint 错误 · `1` = 存在几何 Lint 错误或语义校验不一致 · `2` = 解析 / IO / CLI 参数错误。

<a name="install"></a>
### 安装

**给你的 AI Agent 的一句话指令**（直接粘贴到 Claude Code、Codex、Cursor、Kimi Code 或 Antigravity）：

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**一行终端命令安装与配置**（从 GitHub Releases 下载并强制校验 SHA-256）：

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

也可以从 [Releases](https://github.com/qybaihe/grf/releases) 手动下载预编译二进制，通过 crates.io 安装，或使用稳定版 Rust 从源码构建：

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## 主题画廊：4 大流派，22 套 WCAG AA 主题

每套预设主题均通过内置 **WCAG 2.x AA 对比度契约**（节点与边标签文字对比度 **≥ 4.5:1**，边框与连线 **≥ 3.0:1**）。手绘笔触采用纯 Rust SplitMix64 + FNV-1a 种子哈希，确保 **Native 与 `wasm32-unknown-unknown` 输出逐字节一致**。

<div align="center">
<img src="../assets/theme-grid.svg" alt="grf 四大主题流派（编辑部与极简、开发者 IDE、材质与手绘、中文专属）在真实流程图模板上的渲染效果。" width="960" />
</div>

| 流派 | 预设主题（规范名称） | 设计亮点 |
| --- | --- | --- |
| **编辑部与极简** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | 经典 Mermaid 薰衣草配色；瑞士纸墨风搭配单一焦橙 `#bf4520` 强调色；Notion/Linear 中性灰；适合打印的纯灰度；色盲友好的语义化 pastel 配色 |
| **开发者 IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | 基于 `Theme::from_bg_fg(bg, fg, opts)` 双色派生，结合 linear/sRGB 混色与自动 WCAG 对比度下限保护 |
| **材质与手绘** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | 暖纸手绘双笔触与 `solid`/`hachure`/`zigzag` 填充；黑板粉笔风；青色网格工程蓝图；D2 磷光终端风 |
| **中文专属** | `cjk-editorial`, `cjk-ink` | 中文分词换行与标点避头尾，`1.52×–1.58×` 行高与宽裕内边距，宣纸水墨笔触与朱砂印章红 |

所有旧名称（`minimal`、`dark`、`notion`、`midnight`、`hand-drawn`、`excalidraw`、`shuimo`、`feishu` 等）均继续作为别名兼容。运行 `grf themes` 可查看每套主题的流派、别名、明暗模式与实测对比度。

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

在 **[交互式主题预览](https://qybaihe.github.io/grf/#themes)**、自包含的 [`benches/themes_gallery.html`](../../benches/themes_gallery.html) 或流派合成图（[编辑部](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [材质与手绘](../../benches/results/theme_families_material.png) · [中文](../../benches/results/theme_families_cjk.png)）中浏览全部 22 套主题。

---

<a name="lint-autofix"></a>
## 几何 + WCAG Lint 与可验证 `--autofix`

AI 编程助手擅长生成 Mermaid 语法，却看不见标签重叠、菱形挤压、极端长宽比和低对比度。`grf lint` 通过 **15 条确定性规则**、带具体 `fix.action` 修复建议的结构化 JSON 诊断，以及**保持语义不变的 `--autofix`** 补齐这一闭环。

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix 前后对比：4 个 text_overflow 错误与 0.23:1 的极端长宽比，修复后变为 0 问题、均衡的 1.28:1 布局，且语义完全一致。" width="960" />
</div>

| 规则 | 级别 | 检测内容 |
| --- | --- | --- |
| `node_overlap` | `error` | 节点凸多边形之间发生碰撞重叠 |
| `text_overflow` | `error` | 文字包围盒溢出节点形状内部区域 |
| `edge_node_collision` | `error` | 连线穿过无关节点的多边形区域 |
| `edge_crossing` | `warning` | 真实的横向边与边交叉（共享端口扇入扇出走廊豁免） |
| `edge_overlap` | `info` | 无关连线共用同一条共线路由通道 |
| `edge_label_overlap` | `warning` | 边标签与节点、子图标题、连线或其他标签重叠（给出精确像素间距目标） |
| `edge_cluster_title_collision` | `warning` | 连线穿过子图标题区域 |
| `subgraph_overlap` | `error` / `info` | 子节点越出容器、兄弟子图重叠或子图标题过宽 |
| `aspect_ratio` | `info` | 极端长宽比，通过内存模拟翻转方向验证（或给出蛇形折行建议） |
| `awkward_line_break` | `info` | 自动换行将 ASCII 单词、URL、数字或标识符从中间截断 |
| `disconnected_components` | `info` | 孤立不连通分量分布失衡 |
| `canvas_void` | `info` | 主流程旁的小孤岛留下大片画布空白象限 |
| `excessive_spacing` | `warning` / `info` | `nodeSpacing` / `rankSpacing` 覆盖值过大导致布局臃肿 |
| `deep_chain_ranks` | `info` | 细长长链（≥ 8 层）应折叠为多阶段正交布局 |
| `low_contrast` | `warning` | 当前主题及 `style`/`classDef`/`linkStyle` 下的 WCAG AA 对比度不达标（文字 `< 4.5:1`，描边 `< 3.0:1`），并给出保持色相的 `suggested_color` |

### 语义守护（杜绝作弊修复）

每个 `--autofix` 候选变换都会在源码上应用、重新解析、重新布局并在内存中重新 Lint，**只有同时满足以下条件**才会提交：
1. **严格保持语义等价**（`grf::semantics`）：节点 ID 完全一致；可见文字在空白/`<br/>` 归一化后逐字符一致（不向 URL/标识符注入空格，中文换行不插入空格）；有向边多重集与标签一致；**绝不使用 `~~~` 隐形边作弊**。
2. 不引入**任何新的错误、警告或交叉**，且严格改善目标问题。

可随时校验手工或 Agent 修改后的图是否保持语义：

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

完整的 **15 / 15** 独立 `--autofix` 评测与 **6 / 6** 盲测子 Agent 实验见 [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md)。

---

<a name="benchmark"></a>
## 对比 `mermaid-cli` 基准测试（20 个真实开源仓库）

基于**从 20 个宽松许可开源仓库逐字提取的 20 张复杂 Mermaid 流程图**实测（OpenTelemetry、Apache Airflow、FluidFramework、RAGFlow、`rustc`、Apache Doris、Kubernetes、Argo Workflows、Nacos、RISC-V 等）。测试方法、逐图数据与视觉审计见 [`benches/RESULTS.md`](../../benches/RESULTS.md) 和 [`benches/gallery.html`](../../benches/gallery.html)。

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf 与 mermaid-cli 在冷启动延迟、安装体积、峰值内存、边交叉数与自动修复成功率上的对比。" width="960" />
</div>

| 指标 | **grf v0.1.0 (纯 Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | 对比差异 |
| --- | ---: | ---: | ---: |
| **裁剪后二进制 / 安装体积** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, 内置拉丁 + CJK 字体) | **379.40 MB** (`node_modules` + Chrome launcher) | **体积小 198×–223×** |
| **冷启动 SVG 中位耗时（20 张图）** | **6.64 ms** | **1,283.12 ms** | **快 188.5×** |
| **峰值内存 RSS（中位 / 最大）** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **降低 48.4×** |
| **批量渲染：单进程 20 张 SVG** | **109.1 ms** (5.5 ms/张) | **9,151.2 ms** (persistent Chrome) | **快 83.9×** |
| **SVG 总边交叉数（20 张图）** | **60** (`58` via `grf lint`, 较 Phase 1B 的 `298` 下降) | **54** | 与 Dagre 相差不到 11%；**12/20** 张图 0 交叉 |
| **几何 Lint 错误数（20 张图）** | **0** | n/a (无 Lint 引擎) | 确定性几何校验 |
| **可验证 `--autofix`（15 个内部试用案例）** | **15 / 15** 语义保持 (**14 / 15** 达到 0 问题) | n/a | 专为自主 Agent 设计 |
| **内置主题** | **4 大流派 22 套预设（全部 WCAG AA）+ 双色派生** | 4 Mermaid themes | 开箱即用的设计师级配色 |

### 证据与适用边界

- **诚实的交叉数对比：** 在高密度二部分图扇出上 Dagre 仍略胜一筹（`08_argo_workflows_tracing`：39 对 36）；而 `grf` 的复合边界虚拟节点排序与 N/S/E/W 周边端口路由已将语料库交叉数降低 **80%**（`04_ragflow_syncer` **102 → 1**，`12_riscv32i_core` **45 → 5**）。
- **CJK 字体子集权衡：** 完整中文字体通常有 7–16 MB。`grf` 内置 SIL OFL 许可的 Liberation Sans（~73 KB）与 Noto Sans SC 常用 2500 字子集（~812 KB：2,525 个汉字 + 794 个假名/符号），以守住 `< 2 MB` 预算。生僻字会确定性地回退到东亚宽度（EAW）度量，也可通过 `--font /path/to/font.ttc` 加载外部字体。使用 `--no-default-features` 构建可获得 **~1.02 MB** 的二进制。
- **耗时统计口径：** 冷启动数据来自 Apple M5 Pro 上每张图 `grf` 7 次、`mmdc` 5 次交错全新进程运行的中位数。不同硬件与图结构会改变绝对毫秒数，但不会改变浏览器启动带来的两个数量级差距。

本地复现：

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## 架构（由 `grf` 自己渲染）

下面这张流水线架构图本身就是 Mermaid 源码（[`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)），由 **`grf --theme editorial`** 布局并渲染，**0 Lint 问题、0 边交叉**：

<div align="center">
<img src="../assets/pipeline.svg" alt="grf 纯 Rust 架构：Mermaid 源码 → 解析器与 AST → 字体与 CJK 度量 → 复合 Sugiyama 布局 → 共享场景图 → SVG/PNG/手绘渲染器与几何 + WCAG Lint 及可验证自动修复。" width="820" />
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

- **纯 Rust 依赖树：** `ttf-parser`、`tiny-skia`、`fdeflate`（带常量 CRC32 的直接 PNG 编码）、`serde`、`serde_json`。零 C 依赖。
- **共享场景图：** SVG（`src/render/svg.rs`）、CPU 抗锯齿 PNG（`src/render/png.rs`）与手绘笔触（`src/render/sketch.rs`）共用完全相同的 `Scene` 与 `FontSet`。
- **Native == WASM 确定性：** `grf` 库**不使用任何 OS、文件系统、网络或系统时钟 API**，所有文件 I/O 均位于 CLI 中。无 `HashMap` 随机迭代顺序，坐标统一保留 `0.01 px` 精度。
- **复合布局引擎：** 同向子图树扁平化与边界/占位虚拟节点（`src/layout/compound.rs`）、链加权环筛选（`dag.rs`）、紧森林网络单纯形压缩（`rank.rs`）、分层重心/中位数扫描 + 树状数组交叉统计（`order.rs`）以及平面间隙轨道周边路由（`route.rs`）。

### 支持的 Mermaid 语法

- **图头与方向：** `flowchart` / `graph`，支持 `TB`、`TD`、`BT`、`LR`、`RL`。
- **14 种节点形状：** `[rect]`、`(round)`、`([stadium])`、`[[subroutine]]`、`[(cylinder)]`、`((circle))`、`(((double circle)))`、`>flag]`、`{diamond}`、`{{hexagon}}`、`[/parallelogram/]`、`[\parallelogram_alt\]`、`[/trapezoid\]`、`[\trapezoid_alt/]` 以及裸 ID。
- **子图：** 嵌套 `subgraph id [Title]`、`direction` 覆盖、前向引用、指向/来自子图 ID 的连线、跨集群边界端口。
- **连线与标签：** `-->`、`---`、`-.->`、`-.-`、`==>`、`===`、`--o`、`--x`、`<-->`、`o--o`、`x--x`、`~~~`，内联标签（`-->|Yes|`、`-.retry.->`、`--UART-->`），链式写法，`A & B --> C & D` 分组，`<br/>` 与 `\n`，HTML/Mermaid 实体，中英混排。
- **样式与配置：** `classDef`、`class`、`:::class`、`style`、`linkStyle`、`%%{init: {"theme": ..., "themeVariables": {...}}}%%`，以及 `grf` 扩展参数（`roughness`、`fillStyle`、`seed`、`lineHeight`、`padding`、`arrowhead`）。

---

<a name="reference"></a>
## CLI / 库 / WASM / MCP 参考

### CLI 命令

| 命令 | 用途 |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | 渲染独立 SVG 或高分屏 PNG |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | 单进程批量渲染多张图（字体仅解析一次） |
| `grf lint <in.mmd> [--format text\|json]` | 运行全部 15 条几何、可读性与 WCAG 规则 |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | 预览或应用经过验证、保持语义的自动修复 |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | 证明候选图严格保留原有节点、标签与有向边 |
| `grf themes` | 列出全部 22 套预设、别名、明暗模式与实测 WCAG 对比度 |
| `grf mcp` | 启动零 `tokio` 的 stdio JSON-RPC 2.0 MCP 服务器（4 个工具） |
| `grf doctor [--verify-handshake]` | 检查二进制、字体、客户端配置与实时 MCP 握手 |

### Rust 库调用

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

`grf` crate 可干净地编译到 `wasm32-unknown-unknown`（`cargo check --target wasm32-unknown-unknown --lib`）。由于字体字节通过 `FontSet::with_font_bytes(...)` 显式传入，且手绘笔触由确定性种子驱动，浏览器 WASM 生成的 SVG 与 PNG 输出与原生 CLI **逐字节完全一致**。

### MCP 与 Agent Skill

`grf mcp` 暴露 **4 个高内聚工具**（`grf_render`、`grf_lint`、`grf_autofix`、`grf_themes`），并内置 `initialize.instructions` 与 `grf://skill/SKILL.md` 资源，让 Agent 无需猜测坐标即可渲染、诊断并修复图表：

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

完整的协议与客户端配置指南请参阅 **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** 和 **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**。

---

<a name="roadmap"></a>
## 路线图

- [x] **Phase 1 — 核心引擎与 20 仓库语料库：** Mermaid 解析器、Sugiyama 布局、SVG/PNG 渲染器、内置拉丁 + CJK 字体、8 条几何 Lint 规则（`< 2 MB` 二进制）。
- [x] **Phase 2 — 复合布局、22 套主题与可验证 `--autofix`：** 扁平化复合排序 + 周边端口（`298 → 60` 交叉）、含 WCAG `low_contrast` 在内的 15 条 Lint 规则、4 大流派 22 套预设、确定性手绘引擎、`15/15` 语义保持自动修复、MCP + Agent Skill。
- [ ] **Phase 3 — 更多 Mermaid 图表类型：** 下一步支持时序图（Sequence）与实体关系图（ER），复用同一套字体度量、主题引擎、场景图与 Lint 流水线。
- [ ] **扩展流程图能力：** `flowchart-elk` 子集、Markdown 字符串标签、SVG 中可交互的 `click` 链接，以及可选的 WOFF2 压缩扩展中文字体特性。
- [ ] **打包与生态：** 发布 npm/WASM 封装包、进一步优化高密度二部分图扇出路由（`08_argo`），并在层间距计算阶段预留边标签走廊。

---

<a name="languages"></a>
## 其他语言

[English](../../README.md) · **简体中文** · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## 许可证

采用 **MIT OR Apache-2.0** 双重许可 —— 详见 [`LICENSE-MIT`](../../LICENSE-MIT) 与 [`LICENSE-APACHE`](../../LICENSE-APACHE)。内置字体（Liberation Sans 与 Noto Sans SC 子集）遵循 SIL OFL 1.1 许可（[`assets/fonts/README.md`](../../assets/fonts/README.md)）。
