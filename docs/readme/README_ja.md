<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf：Pure Rust 製 Mermaid レイアウト・レンダリング・Lint エンジン

`< 2 MB` の Pure Rust・GPU 不要な Mermaid フローチャートのレイアウト、SVG/PNG レンダラー、ジオメトリ＋WCAG Lint エンジン —— `mermaid-cli`（Chromium）比で **188× 高速**・**198×–223× 小型**。**22 種類のデザイナーグレードのテーマ**と、AI エージェント向けの検証済み **`--autofix`** を搭載。

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[公式サイト](https://qybaihe.github.io/grf/) · [インタラクティブ・テーマエクスプローラー](https://qybaihe.github.io/grf/#themes) · [Agent & MCP ガイド](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [ベンチマークレポート](../../benches/RESULTS.md)**

[クイックスタート](#quick-start) · [テーマギャラリー](#theme-gallery) · [Lint と自動修正](#lint-autofix) · [ベンチマーク](#benchmark) · [アーキテクチャ](#architecture) · [CLI / WASM / MCP](#reference) · [ロードマップ](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="同じ Mermaid フローチャートを grf が editorial、sketch、tokyo-night、cjk-ink の各プリセットで決定的にレンダリング。Chromium は一切不要です。" width="960" />

</div>

<a name="quick-start"></a>
## クイックスタート

`grf` に `PATH` を通したら、**リポジトリのルート**で同梱の[ログインフロー](../../examples/login_flow.mmd)や[中国語の承認フローテンプレート](../../examples/themes/cjk_approval_flow.mmd)をレンダリングしてみましょう：

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` は Mermaid を Rust で直接解析し、実際のグリフ幅（単語単位の CJK 折り返しを含む）を計測して、ペリメーターポートルーティング付きの複合 Sugiyama レイアウトを実行し、単一の共有シーングラフからスタンドアロン SVG またはアンチエイリアス付き PNG を出力します。**Chromium、Node.js、C ライブラリ、GPU は一切不要です。**

終了コード：`0` = 成功 / Lint エラーなし · `1` = ジオメトリ Lint エラーまたは意味不一致 · `2` = 解析 / IO / CLI 引数エラー。

<a name="install"></a>
### インストール

**AI エージェントへの一文プロンプト**（Claude Code、Codex、Cursor、Kimi Code、Antigravity にそのまま貼り付け）：

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**1 行のターミナルセットアップ**（GitHub Releases から SHA-256 を必須検証してインストール）：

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

または [Releases](https://github.com/qybaihe/grf/releases) からビルド済みバイナリをダウンロードするか、crates.io からインストール、あるいは安定版 Rust でソースからビルドできます：

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## テーマギャラリー：4 ファミリー・22 の WCAG AA プリセット

すべてのプリセットが組み込みの **WCAG 2.x AA コントラスト契約**（ノードと辺ラベルの文字 **≥ 4.5:1**、枠線とコネクタ **≥ 3.0:1**）を満たしています。手描きストロークは Pure Rust の SplitMix64 + FNV-1a シードハッシュを使用するため、**ネイティブと `wasm32-unknown-unknown` の出力はバイト単位で完全一致**します。

<div align="center">
<img src="../assets/theme-grid.svg" alt="grf の 4 つのテーマファミリー（Editorial & Minimal、Developer IDE、Material & Sketch、CJK / Chinese）を実際のフローチャートで描画。" width="960" />
</div>

| ファミリー | プリセット（正規名） | デザインの特徴 |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | 定番 Mermaid ラベンダー、 burnt-tangerine `#bf4520` を単一アクセントにしたスイス紙＆インク調、Notion/Linear 風ニュートラル、印刷向けグレースケール、色覚多様性に配慮したセマンティックパステル |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | `Theme::from_bg_fg(bg, fg, opts)` による 2 色派生。linear/sRGB 混合と自動 WCAG コントラスト下限保証を備えています |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | 温かみのある紙の手描き二重ストロークと `solid`/`hachure`/`zigzag` 塗り、黒板チョーク風、シアングリッドの設計図（ブループリント）、D2 蛍光ターミナル風 |
| **CJK / 中国語** | `cjk-editorial`, `cjk-ink` | 単語単位の中国語折り返しと禁則処理、`1.52×–1.58×` の行間とゆとりある余白、画仙紙の毛筆インクと朱印レッド |

従来の名前（`minimal`、`dark`、`notion`、`midnight`、`hand-drawn`、`excalidraw`、`shuimo`、`feishu` など）もすべてエイリアスとして引き続き利用できます。`grf themes` を実行すると、各プリセットのファミリー、エイリアス、ライト/ダークモード、実測コントラスト比を確認できます。

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

**[インタラクティブ・テーマエクスプローラー](https://qybaihe.github.io/grf/#themes)**、自己完結型の [`benches/themes_gallery.html`](../../benches/themes_gallery.html)、またはファミリー別合成画像（[Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)）で 22 種類すべてを確認できます。

---

<a name="lint-autofix"></a>
## ジオメトリ＋WCAG Lint と検証済み `--autofix`

AI コーディングエージェントは Mermaid 構文を書くのは得意ですが、ラベルの重なり、潰れた菱形、極端なアスペクト比、読みにくいコントラストを見落とします。`grf lint` は **15 の決定的ルール**、具体的な `fix.action` ヒントを含む構造化 JSON 診断、そして**意味を保持する `--autofix`** によってこのギャップを解消します。

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix の前後比較：4 件の text_overflow エラーと 0.23:1 のアスペクト比が、0 問題・バランスの取れた 1.28:1 のレイアウトに改善され、意味も完全に保持されます。" width="960" />
</div>

| ルール | 重要度 | 検出内容 |
| --- | --- | --- |
| `node_overlap` | `error` | ノード同士の凸多角形の衝突・重なり |
| `text_overflow` | `error` | ラベルのバウンディングボックスが図形内部からはみ出している |
| `edge_node_collision` | `error` | ルーティングされた辺が無関係なノードを横切っている |
| `edge_crossing` | `warning` | 真の辺同士の交差（共有ポートの扇形 corridor は除外） |
| `edge_overlap` | `info` | 無関係な辺が同一直線上のルーティングチャネルを共有している |
| `edge_label_overlap` | `warning` | 辺ラベルが図形・クラスタタイトル・辺・他のラベルと衝突（正確な px 間隔ターゲットを出力） |
| `edge_cluster_title_collision` | `warning` | 辺がサブグラフのタイトルを通過している |
| `subgraph_overlap` | `error` / `info` | 子要素がクラスタ外にはみ出す、兄弟クラスタの重なり、または長すぎるクラスタタイトル |
| `aspect_ratio` | `info` | 極端な縦横比（メモリ内で方向反転をシミュレーションして検証、または蛇行折り返しを提案） |
| `awkward_line_break` | `info` | 自動折り返しが ASCII 単語・URL・数値・識別子をトークン途中で分割している |
| `disconnected_components` | `info` | バランスの悪い非連結の孤立コンポーネント |
| `canvas_void` | `info` | 深いメインフローの横に小さな島があり、キャンバスにデッドスペースが残る |
| `excessive_spacing` | `warning` / `info` | `nodeSpacing` / `rankSpacing` の過剰な指定による肥大化 |
| `deep_chain_ranks` | `info` | 直交ステージに折りたたむべき細長いチェーン（8 ランク以上） |
| `low_contrast` | `warning` | 有効なテーマと `style`/`classDef`/`linkStyle` における WCAG AA 違反（文字 `< 4.5:1`、ストローク `< 3.0:1`）。色相を保った `suggested_color` を提示 |

### セマンティックガード（不正な修正の防止）

`--autofix` の各候補変換はソースに適用され、再解析・再レイアウト・メモリ内での再 Lint が行われ、**以下の条件をすべて満たす場合のみ**確定されます：
1. **厳密な意味保持**（`grf::semantics`）：同一のノード ID 集合、空白/`<br/>` 正規化後に文字単位で完全一致する可視ラベル（URL や識別子への空白挿入なし、CJK 折り返しに空白を挟まない）、同一の有向辺マルチセットとラベル、**`~~~` 不可視辺によるごまかしを完全排除**。
2. **新たなエラー・警告・交差を一切発生させず**、対象の問題を厳密に改善すること。

手動またはエージェントが編集したダイアグラムはいつでも検証できます：

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

**15 / 15** のスタンドアロン `--autofix` 評価と **6 / 6** のブラインド・サブエージェント調査の全文は [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md) を参照してください。

---

<a name="benchmark"></a>
## `mermaid-cli` とのベンチマーク比較（実在の 20 オープンソースリポジトリ）

**寛容なライセンスの 20 の OSS リポジトリから逐語的に抽出した 20 の複雑な Mermaid フローチャート**（OpenTelemetry、Apache Airflow、FluidFramework、RAGFlow、`rustc`、Apache Doris、Kubernetes、Argo Workflows、Nacos、RISC-V ほか）で計測。手法、チャート別の数値、視覚監査は [`benches/RESULTS.md`](../../benches/RESULTS.md) と [`benches/gallery.html`](../../benches/gallery.html) を参照してください。

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="コールドスタート遅延、インストールサイズ、ピーク RSS、辺の交差数、検証済み自動修正の成功率における grf と mermaid-cli の比較。" width="960" />
</div>

| 指標 | **grf v0.1.0 (Pure Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | 差分 |
| --- | ---: | ---: | ---: |
| **strip 済みバイナリ / インストール容量** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, ラテン＋CJK フォント内蔵) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× 小型** |
| **コールドスタート SVG 中央値（20 チャート）** | **6.64 ms** | **1,283.12 ms** | **188.5× 高速** |
| **ピーク RSS（中央値 / 最大）** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× 低減** |
| **バッチ：単一ウォームプロセスで 20 SVG** | **109.1 ms** (5.5 ms/チャート) | **9,151.2 ms** (persistent Chrome) | **83.9× 高速** |
| **SVG 辺交差の総数（20 チャート）** | **60** (`58` via `grf lint`, Phase 1B の `298` から削減) | **54** | Dagre との差は 11% 以内。**12/20** チャートで交差ゼロ |
| **ジオメトリ Lint エラー（20 チャート）** | **0** | n/a (Lint エンジンなし) | 決定的な検証 |
| **検証済み `--autofix`（15 の dogfood ケース）** | **15 / 15** 意味保持 (**14 / 15** が 0 問題に到達) | n/a | 自律エージェント向けに設計 |
| **内蔵テーマ** | **4 ファミリー 22 プリセット（すべて WCAG AA）＋ 2 色派生** | 4 Mermaid themes | すぐに使えるデザイナーグレード |

### エビデンスと限界

- **交差数の正直な比較：** 高密度な二部グラフの扇出（`08_argo_workflows_tracing`：39 対 36）では Dagre が依然わずかに優位です。一方、`grf` の複合ボーダーダミー順序付けと N/S/E/W ペリメーターポートルーターはコーパス全体の交差数を **80%** 削減しました（`04_ragflow_syncer` **102 → 1**、`12_riscv32i_core` **45 → 5**）。
- **CJK サブセットのトレードオフ：** 完全な CJK フォントは 7〜16 MB あります。`grf` は `< 2 MB` を維持するため、SIL OFL の Liberation Sans（約 73 KB）と Noto Sans SC Common-2500 サブセット（約 812 KB：漢字 2,525 字＋仮名・記号 794 字）を内蔵しています。未収録の文字は東アジア文字幅（EAW）メトリクスに決定的にフォールバックするか、`--font /path/to/font.ttc` で外部フォントを指定できます。`--no-default-features` でビルドすると **約 1.02 MB** のバイナリになります。
- **計測の範囲：** コールドスタートは Apple M5 Pro 上でチャートごとに `grf` 7 回、`mmdc` 5 回の新規プロセス実行をインターリーブした中央値です。ハードウェアや図の構成で絶対的なミリ秒は変わりますが、ブラウザ起動に起因する 2 桁の差は変わりません。

ローカルでの再現方法：

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## アーキテクチャ（`grf` 自身でレンダリング）

このパイプライン図は Mermaid ソース（[`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)）を **`grf --theme editorial`** でレイアウト・レンダリングしたもので、**Lint 問題 0 件・辺交差 0 件**です：

<div align="center">
<img src="../assets/pipeline.svg" alt="grf の Pure Rust アーキテクチャ：Mermaid ソース → パーサー＆AST → フォント＆CJK メトリクス → 複合 Sugiyama レイアウト → 共有シーングラフ → SVG/PNG/スケッチレンダラーとジオメトリ＋WCAG Lint・検証済み自動修正。" width="820" />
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

- **Pure Rust の依存ツリー：** `ttf-parser`、`tiny-skia`、`fdeflate`（定数 CRC32 による直接 PNG エンコード）、`serde`、`serde_json`。C 依存はゼロです。
- **共有シーングラフ：** SVG（`src/render/svg.rs`）、CPU アンチエイリアス PNG（`src/render/png.rs`）、手描きスケッチストローク（`src/render/sketch.rs`）はすべて同一の `Scene` と `FontSet` を使用します。
- **ネイティブ == WASM の決定性：** `grf` ライブラリは **OS・ファイルシステム・ネットワーク・システム時計の API を一切使用せず**、すべてのファイル I/O は CLI に隔離されています。`HashMap` の反復順序による非決定性もなく、座標は `0.01 px` に丸められます。
- **複合レイアウトエンジン：** 同一方向のサブグラフ木の平坦化とボーダー/スペーサーダミー（`src/layout/compound.rs`）、チェーン重み付きサイクルシフティング（`dag.rs`）、タイトフォレスト・ネットワークシンプレックス圧縮（`rank.rs`）、ラミナー重心/中央値スイープ＋Fenwick 交差カウント（`order.rs`）、平面ギャップトラック・ペリメータールーティング（`route.rs`）。

### 対応している Mermaid 構文

- **ヘッダーと方向：** `flowchart` / `graph`（`TB`、`TD`、`BT`、`LR`、`RL`）。
- **14 種類のノード形状：** `[rect]`、`(round)`、`([stadium])`、`[[subroutine]]`、`[(cylinder)]`、`((circle))`、`(((double circle)))`、`>flag]`、`{diamond}`、`{{hexagon}}`、`[/parallelogram/]`、`[\parallelogram_alt\]`、`[/trapezoid\]`、`[\trapezoid_alt/]`、および裸の ID。
- **サブグラフ：** ネストした `subgraph id [Title]`、`direction` の上書き、前方参照、クラスタ ID 間の辺、クラスタ対応のボーダーポート。
- **辺とラベル：** `-->`、`---`、`-.->`、`-.-`、`==>`、`===`、`--o`、`--x`、`<-->`、`o--o`、`x--x`、`~~~`、インラインラベル（`-->|Yes|`、`-.retry.->`、`--UART-->`）、チェーン、`A & B --> C & D` グループ、`<br/>` と `\n`、HTML/Mermaid エンティティ、CJK＋ラテン混植。
- **スタイルと設定：** `classDef`、`class`、`:::class`、`style`、`linkStyle`、`%%{init: {"theme": ..., "themeVariables": {...}}}%%`、および `grf` 拡張（`roughness`、`fillStyle`、`seed`、`lineHeight`、`padding`、`arrowhead`）。

---

<a name="reference"></a>
## CLI / ライブラリ / WASM / MCP リファレンス

### CLI コマンド

| コマンド | 用途 |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | スタンドアロン SVG または高 DPI PNG をレンダリング |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | 単一プロセスで複数ダイアグラムを一括レンダリング（フォント解析は 1 回のみ） |
| `grf lint <in.mmd> [--format text\|json]` | 15 のジオメトリ・可読性・WCAG ルールをすべて実行 |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | 検証済みで意味を保持する修正をプレビューまたは適用 |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | 候補がノード・ラベル・辺を厳密に保持していることを証明 |
| `grf themes` | 22 のプリセット、エイリアス、モード、実測 WCAG コントラスト比を一覧表示 |
| `grf mcp` | `tokio` 不要の stdio JSON-RPC 2.0 MCP サーバーを起動（4 ツール） |
| `grf doctor [--verify-handshake]` | バイナリ・フォント・クライアント設定・ライブ MCP ハンドシェイクを検証 |

### Rust ライブラリ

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

`grf` クレートは `wasm32-unknown-unknown` にクリーンにコンパイルできます（`cargo check --target wasm32-unknown-unknown --lib`）。フォントバイトは `FontSet::with_font_bytes(...)` で明示的に渡し、スケッチストロークは決定的にシードされるため、ブラウザ上の WASM はネイティブ CLI と**バイト単位で完全に同一の SVG・PNG 出力**を生成します。

### MCP と Agent Skill

`grf mcp` は **4 つの焦点を絞ったツール**（`grf_render`、`grf_lint`、`grf_autofix`、`grf_themes`）に加え、組み込みの `initialize.instructions` と `grf://skill/SKILL.md` リソースを公開します。エージェントは座標を推測することなく図をレンダリング・診断・修復できます：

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

プロトコルとクライアント設定の完全なガイドは **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** と **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)** をご覧ください。

---

<a name="roadmap"></a>
## ロードマップ

- [x] **Phase 1 — コアエンジンと 20 リポジトリコーパス：** Mermaid パーサー、Sugiyama レイアウト、SVG/PNG レンダラー、内蔵ラテン＋CJK フォント、8 つのジオメトリ Lint ルール（`< 2 MB` バイナリ）。
- [x] **Phase 2 — 複合レイアウト、22 テーマ、検証済み `--autofix`：** 平坦化複合順序付け＋ペリメーターポート（交差 `298 → 60`）、WCAG `low_contrast` を含む 15 の Lint ルール、4 ファミリー 22 プリセット、決定的スケッチエンジン、`15/15` の意味保持自動修正、MCP＋Agent Skill。
- [ ] **Phase 3 — より多くの Mermaid 図種：** 次はシーケンス図と ER（実体関連）図に対応予定。同じフォントメトリクス・テーマエンジン・シーングラフ・Lint パイプラインを再利用します。
- [ ] **フローチャート機能の拡張：** `flowchart-elk` サブセット、Markdown 文字列ラベル、SVG 出力でのインタラクティブな `click` リンク、オプションの WOFF2 圧縮拡張 CJK フォント機能。
- [ ] **パッケージングとエコシステム：** npm/WASM ラッパーの公開、高密度二部グラフ扇出ルーティング（`08_argo`）のさらなる改善、ランク間隔算出時のラベル corridor 予約。

---

<a name="languages"></a>
## 言語

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## ライセンス

**MIT OR Apache-2.0** のデュアルライセンス —— [`LICENSE-MIT`](../../LICENSE-MIT) と [`LICENSE-APACHE`](../../LICENSE-APACHE) を参照してください。同梱フォント（Liberation Sans と Noto Sans SC サブセット）は SIL OFL 1.1 に基づきます（[`assets/fonts/README.md`](../../assets/fonts/README.md)）。
