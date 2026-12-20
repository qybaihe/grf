<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · **한국어** · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: 순수 Rust Mermaid 레이아웃, 렌더링 및 Lint 엔진

`< 2 MB` 순수 Rust, 무GPU Mermaid 순서도 레이아웃, SVG/PNG 렌더러 및 기하+WCAG 린트 엔진 — `mermaid-cli`(Chromium) 대비 **188배 빠르고** **192–223배 작으며**, **22가지 디자이너급 테마**와 AI 에이전트를 위한 검증된 **`--autofix`**를 제공합니다.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[공식 웹사이트](https://qybaihe.github.io/grf/) · [인터랙티브 테마 탐색기](https://qybaihe.github.io/grf/#themes) · [에이전트 및 MCP 가이드](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [벤치마크 리포트](../../benches/RESULTS.md)**

[빠른 시작](#quick-start) · [테마 갤러리](#theme-gallery) · [린트 및 자동 수정](#lint-autofix) · [벤치마크](#benchmark) · [아키텍처](#architecture) · [CLI / WASM / MCP](#reference) · [로드맵](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="동일한 Mermaid 순서도를 grf가 editorial, sketch, tokyo-night, cjk-ink 프리셋으로 순환 렌더링 — Chromium 없이 순수 Rust로 결정론적 출력을 생성합니다." width="960" />

</div>

<a name="quick-start"></a>
## 빠른 시작

`grf`가 `PATH`에 등록되어 있다면 **저장소 루트**에서 번들로 제공되는 [로그인 흐름](../../examples/login_flow.mmd)이나 [중국어 승인 템플릿](../../examples/themes/cjk_approval_flow.mmd)을 렌더링해 보세요:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf`는 Mermaid를 Rust로 직접 파싱하고, 실제 글리프 폭(단어 단위 CJK 줄바꿈 포함)을 측정하며, 주변 포트 라우팅을 갖춘 복합 Sugiyama 레이아웃을 실행한 뒤 단일 공유 씬 그래프에서 독립형 SVG 또는 안티앨리어싱 PNG를 출력합니다. **Chromium도, Node.js도, C 라이브러리도, GPU도 필요 없습니다.**

종료 코드: `0` = 성공 / 린트 오류 없음 · `1` = 기하 린트 오류 또는 의미 불일치 · `2` = 파싱 / IO / CLI 사용법 오류.

<a name="install"></a>
### 설치

**AI 에이전트용 한 문장 프롬프트** (Claude Code, Codex, Cursor, Kimi Code 또는 Antigravity에 그대로 붙여넣기):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**한 줄 터미널 설정** (GitHub Releases에서 SHA-256 검증 실패 시 차단):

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

또는 [Releases](https://github.com/qybaihe/grf/releases)에서 미리 빌드된 바이너리를 다운로드하거나, crates.io에서 설치하거나, 안정화 Rust로 소스에서 직접 빌드할 수 있습니다:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## 테마 갤러리: 4개 패밀리, 22개 WCAG AA 프리셋

모든 프리셋은 내장된 **WCAG 2.x AA 대비 계약**(노드 및 엣지 레이블 텍스트 **≥ 4.5:1**, 테두리 및 연결선 **≥ 3.0:1**)을 통과합니다. 손그림 스트로크는 순수 Rust SplitMix64 + FNV-1a 시드 해시를 사용하므로 **네이티브와 `wasm32-unknown-unknown` 출력이 바이트 단위로 동일**합니다.

<div align="center">
<img src="../assets/theme-grid.svg" alt="실제 순서도 템플릿에 적용한 grf의 4가지 테마 패밀리 — Editorial & Minimal, Developer IDE, Material & Sketch, CJK / Chinese." width="960" />
</div>

| 패밀리 | 프리셋 (정식 이름) | 디자인 특징 |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | 클식 Mermaid 라벤더, 단일 번트 탠저린 `#bf4520` 강조색을 쓴 스위스 종이·잉크 스타일, Notion/Linear 중립 톤, 인쇄용 그레이스케일, 색각 이상자 친화적 의미론적 파스텔 |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | `Theme::from_bg_fg(bg, fg, opts)`를 통한 2색 파생과 linear/sRGB 혼합 및 자동 WCAG 대비 하한 보장 |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | 따뜻한 종이 질감의 손그림 이중 스트로크와 `solid`/`hachure`/`zigzag` 채우기, 칠판 초크 스타일, 시안 그리드 엔지니어링 청사진, D2 형광 터미널 |
| **CJK / 중국어** | `cjk-editorial`, `cjk-ink` | 단어 단위 중국어 줄바꿈과 금칙 처리, `1.52×–1.58×` 줄 간격, 넉넉한 여백, 화선지 붓터치와 주사(朱砂) 도장 빨강 |

기존 이름(`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` 등)도 계속 별칭으로 동작합니다. `grf themes`를 실행하면 각 프리셋의 패밀리, 별칭, 라이트/다크 모드, 실측 대비율을 확인할 수 있습니다.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

**[인터랙티브 테마 탐색기](https://qybaihe.github.io/grf/#themes)**, 자체 완결형 [`benches/themes_gallery.html`](../../benches/themes_gallery.html) 또는 패밀리별 합성 이미지([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png))에서 22개 프리셋을 모두 살펴보세요.

---

<a name="lint-autofix"></a>
## 기하 + WCAG 린트 및 검증된 `--autofix`

AI 코딩 에이전트는 Mermaid 문법은 잘 작성하지만 레이블 겹침, 눌린 마름모, 극단적인 종횡비, 읽기 어려운 대비는 놓치기 쉽습니다. `grf lint`는 **15개의 결정론적 규칙**, 구체적인 `fix.action` 힌트가 담긴 구조화 JSON 진단, 그리고 **의미를 보존하는 `--autofix`**로 이 간극을 메웁니다.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix 전후 비교: 4건의 text_overflow 오류와 0.23:1 종횡비가 0건의 문제와 균형 잡힌 1.28:1 레이아웃으로 개선되며 의미가 정확히 보존됩니다." width="960" />
</div>

| 규칙 | 심각도 | 감지 내용 |
| --- | --- | --- |
| `node_overlap` | `error` | 노드 볼록 다각형 간의 충돌 |
| `text_overflow` | `error` | 레이블 경계 상자가 도형 안쪽 영역을 벗어나 넘침 |
| `edge_node_collision` | `error` | 라우팅된 엣지 선분이 무관한 노드를 관통함 |
| `edge_crossing` | `warning` | 실제 횡단 엣지 교차(공유 포트 팬 구역은 제외) |
| `edge_overlap` | `info` | 무관한 엣지가 동일 직선 라우팅 채널을 공유함 |
| `edge_label_overlap` | `warning` | 엣지 레이블이 도형, 클러스터 제목, 엣지 또는 다른 레이블과 충돌(정확한 px 간격 목표 출력) |
| `edge_cluster_title_collision` | `warning` | 라우팅된 엣지가 서브그래프 제목을 통과함 |
| `subgraph_overlap` | `error` / `info` | 자식이 클러스터를 벗어남, 형제 클러스터 겹침 또는 지나치게 긴 클러스터 제목 |
| `aspect_ratio` | `info` | 극단적인 가로/세로 비율(메모리 내 시뮬레이션 방향 전환 또는 스네이크 접기 힌트로 검증) |
| `awkward_line_break` | `info` | 자동 줄바꿈이 ASCII 단어, URL, 숫자, 식별자를 토큰 중간에서 끊음 |
| `disconnected_components` | `info` | 균형이 맞지 않는 비연결 고립 컴포넌트 |
| `canvas_void` | `info` | 깊은 메인 흐름 옆 작은 섬이 캔버스 사분면을 비워 둠 |
| `excessive_spacing` | `warning` / `info` | 지나치게 부풀려진 `nodeSpacing` / `rankSpacing` 재정의 |
| `deep_chain_ranks` | `info` | 직교 단계로 접어야 하는 길고 가는 체인(8랭크 이상) |
| `low_contrast` | `warning` | 활성 테마 및 `style`/`classDef`/`linkStyle` 전반의 WCAG AA 위반(텍스트 `< 4.5:1`, 스트로크 `< 3.0:1`) 및 색상을 유지하는 `suggested_color` 제안 |

### 의미 보호 장치 (편법 수정 방지)

모든 `--autofix` 후보 변환은 소스에 적용된 뒤 다시 파싱, 레이아웃, 메모리 내 린트를 거치며, **다음 조건을 모두 충족할 때만** 커밋됩니다:
1. **정확한 의미 보존** (`grf::semantics`): 동일한 노드 ID 집합, 공백/`<br/>` 정규화 후 문자 단위로 일치하는 가시 레이블(URL/식별자에 공백 삽입 금지, CJK 줄바꿈에 공백 없음), 동일한 방향 엣지 멀티셋 및 레이블, **`~~~` 보이지 않는 엣지 편법 사용 금지**.
2. **새로운 오류, 경고, 교차를 전혀 추가하지 않고** 대상 문제를 엄격히 개선해야 함.

수동 또는 에이전트가 편집한 다이어그램은 언제든 다음 명령으로 검증할 수 있습니다:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

전체 **15 / 15** 독립형 `--autofix` 평가 및 **6 / 6** 블라인드 서브 에이전트 연구는 [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md)를 참조하세요.

---

<a name="benchmark"></a>
## `mermaid-cli`와의 벤치마크 비교 (실제 오픈소스 저장소 20곳)

**퍼미시브 라이선스 오픈소스 저장소 20곳에서 원문 그대로 추출한 20개의 복잡한 Mermaid 순서도**(OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V 등)로 측정했습니다. 측정 방법론, 차트별 수치, 시각 감사는 [`benches/RESULTS.md`](../../benches/RESULTS.md)와 [`benches/gallery.html`](../../benches/gallery.html)에서 확인하세요.

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="콜드 스타트 지연, 설치 크기, 최대 RSS, 엣지 교차 수, 검증된 자동 수정 성공률에서의 grf와 mermaid-cli 비교." width="960" />
</div>

| 지표 | **grf v0.1.0 (순수 Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | 차이 |
| --- | ---: | ---: | ---: |
| **스트립된 바이너리 / 설치 용량** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, 라틴 + CJK 폰트 내장) | **379.40 MB** (`node_modules` + Chrome launcher) | **192–223배 작음** |
| **콜드 스타트 SVG 중앙값 (20개 차트)** | **6.64 ms** | **1,283.12 ms** | **188.5배 빠름** |
| **최대 RSS (중앙값 / 최대)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4배 낮음** |
| **배치: 단일 웜 프로세스에서 SVG 20개** | **109.1 ms** (5.5 ms/차트) | **9,151.2 ms** (persistent Chrome) | **83.9배 빠름** |
| **총 SVG 엣지 교차 수 (20개 차트)** | **60** (`58` via `grf lint`, Phase 1B `298`에서 감소) | **54** | Dagre와 11% 이내, **12/20**개 차트 교차 0건 |
| **기하 린트 오류 (20개 차트)** | **0** | n/a (린트 엔진 없음) | 결정론적 검증 |
| **검증된 `--autofix` (15개 도그푸딩 케이스)** | **15 / 15** 의미 보존 (**14 / 15** 문제 0건 달성) | n/a | 자율 에이전트를 위해 설계 |
| **내장 테마** | **4개 패밀리 22개 프리셋(모두 WCAG AA) + 2색 파생** | 4 Mermaid themes | 기본 제공되는 디자이너급 품질 |

### 근거와 한계

- **정직한 교차 수 비교:** 밀집 이분 그래프 팬아웃(`08_argo_workflows_tracing`: 39 대 36)에서는 Dagre가 여전히 약간 앞섭니다. 반면 `grf`의 복합 볼더 더미 정렬과 N/S/E/W 주변 포트 라우터는 코퍼스 교차 수를 **80%** 줄였습니다(`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **CJK 서브셋 트레이드오프:** 전체 CJK 폰트는 7–16 MB입니다. `grf`는 `< 2 MB` 예산을 지키기 위해 SIL OFL Liberation Sans(~73 KB)와 Noto Sans SC Common-2500 서브셋(~812 KB: 한자 2,525자 + 가나/기호 794자)을 내장합니다. 드문 코드포인트는 동아시아 문자 폭(EAW) 메트릭으로 결정론적 폴백하며, `--font /path/to/font.ttc`로 외부 폰트를 지정할 수 있습니다. `--no-default-features`로 빌드하면 **약 1.02 MB** 바이너리가 됩니다.
- **측정 범위:** 콜드 스타트는 Apple M5 Pro에서 차트당 `grf` 7회, `mmdc` 5회의 신규 프로세스 실행을 교차한 중앙값입니다. 하드웨어와 다이어그램 구성에 따라 절대 밀리초는 달라지지만, 브라우저 시작 비용에서 비롯되는 두 자릿수 배율 차이는 바뀌지 않습니다.

로컬 재현 방법:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## 아키텍처 (`grf` 자체로 렌더링)

이 파이프라인 다이어그램은 Mermaid 소스([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd))를 **`grf --theme editorial`**로 레이아웃·렌더링한 것으로, **린트 문제 0건, 엣지 교차 0건**입니다:

<div align="center">
<img src="../assets/pipeline.svg" alt="grf 순수 Rust 아키텍처: Mermaid 소스 → 파서 및 AST → 폰트 및 CJK 메트릭 → 복합 Sugiyama 레이아웃 → 공유 씬 그래프 → SVG, PNG, 스케치 렌더러 및 기하+WCAG 린트와 검증된 자동 수정." width="820" />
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

- **순수 Rust 의존성 트리:** `ttf-parser`, `tiny-skia`, `fdeflate`(상수 CRC32 직접 PNG 인코딩), `serde`, `serde_json`. C 의존성이 전혀 없습니다.
- **공유 씬 그래프:** SVG(`src/render/svg.rs`), CPU 안티앨리어싱 PNG(`src/render/png.rs`), 손그림 스케치 스트로크(`src/render/sketch.rs`)가 모두 동일한 `Scene`과 `FontSet`을 사용합니다.
- **네이티브 == WASM 결정론성:** `grf` 라이브러리는 **OS, 파일 시스템, 네트워크, 시스템 시계 API를 전혀 사용하지 않으며**, 모든 파일 I/O는 CLI에만 존재합니다. `HashMap` 반복 순서의 무작위성이 없고 좌표는 `0.01 px` 단위로 반올림됩니다.
- **복합 레이아웃 엔진:** 동일 방향 서브그래프 트리 평탄화 및 볼더/스페이서 더미(`src/layout/compound.rs`), 체인 가중 사이클 시프팅(`dag.rs`), 타이트 포레스트 네트워크 심플렉스 압축(`rank.rs`), 라미나 바리센터/중앙값 스윕 + 펜윅 트리 교차 계산(`order.rs`), 평면 갭 트랙 주변 라우팅(`route.rs`).

### 지원하는 Mermaid 문법

- **헤더 및 방향:** `flowchart` / `graph`와 `TB`, `TD`, `BT`, `LR`, `RL`.
- **14가지 노드 도형:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]` 및 단독 ID.
- **서브그래프:** 중첩 `subgraph id [Title]`, `direction` 재정의, 전방 참조, 클러스터 ID로의/부터의 엣지, 클러스터 인지 볼더 포트.
- **엣지 및 레이블:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, 인라인 레이블(`-->|Yes|`, `-.retry.->`, `--UART-->`), 체인, `A & B --> C & D` 그룹, `<br/>` 및 `\n`, HTML/Mermaid 엔티티, CJK + 라틴 혼합 타이포그래피.
- **스타일 및 설정:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` 및 `grf` 확장(`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI / 라이브러리 / WASM / MCP 레퍼런스

### CLI 명령어

| 명령어 | 용도 |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | 독립형 SVG 또는 고해상도 PNG 렌더링 |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | 단일 프로세스로 여러 다이어그램 일괄 렌더링(폰트는 한 번만 파싱) |
| `grf lint <in.mmd> [--format text\|json]` | 15개 기하, 가독성, WCAG 규칙 전체 실행 |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | 검증되고 의미를 보존하는 수정 미리보기 또는 적용 |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | 후보가 정확한 노드, 레이블, 엣지를 보존함을 증명 |
| `grf themes` | 22개 프리셋, 별칭, 모드, 실측 WCAG 대비율 목록 출력 |
| `grf mcp` | `tokio` 없는 stdio JSON-RPC 2.0 MCP 서버 시작(도구 4개) |
| `grf doctor [--verify-handshake]` | 바이너리, 폰트, 클라이언트 설정 및 라이브 MCP 핸드셰이크 확인 |

### Rust 라이브러리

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

`grf` 크레이트는 `wasm32-unknown-unknown`으로 깔끔하게 컴파일됩니다(`cargo check --target wasm32-unknown-unknown --lib`). 폰트 바이트를 `FontSet::with_font_bytes(...)`로 명시적으로 전달하고 스케치 스트로크가 결정론적으로 시드되므로, 브라우저 WASM은 네이티브 CLI와 **바이트 단위로 완전히 동일한 SVG 및 PNG 출력**을 생성합니다.

### MCP 및 에이전트 스킬

`grf mcp`는 **4개의 핵심 도구**(`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`)와 내장 `initialize.instructions` 및 `grf://skill/SKILL.md` 리소스를 제공하여, 에이전트가 좌표를 추측하지 않고 다이어그램을 렌더링·진단·수정할 수 있게 합니다:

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

전체 프로토콜 및 클라이언트 설정 가이드는 **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)**와 **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**에서 확인하세요.

---

<a name="roadmap"></a>
## 로드맵

- [x] **Phase 1 — 핵심 엔진 및 20개 저장소 코퍼스:** Mermaid 파서, Sugiyama 레이아웃, SVG/PNG 렌더러, 내장 라틴+CJK 폰트, 8개 기하 린트 규칙(`< 2 MB` 바이너리).
- [x] **Phase 2 — 복합 레이아웃, 22개 테마 및 검증된 `--autofix`:** 평탄화 복합 정렬 + 주변 포트(교차 `298 → 60`), WCAG `low_contrast` 포함 15개 린트 규칙, 4개 패밀리 22개 프리셋, 결정론적 스케치 엔진, `15/15` 의미 보존 자동 수정, MCP + 에이전트 스킬.
- [ ] **Phase 3 — 더 넓은 Mermaid 다이어그램 유형:** 다음 단계로 시퀀스 다이어그램과 ER(개체-관계) 다이어그램을 지원하며, 동일한 폰트 메트릭, 테마 엔진, 씬 그래프, 린트 파이프라인을 재사용합니다.
- [ ] **확장된 순서도 지원:** `flowchart-elk` 서브셋, 마크다운 문자열 레이블, SVG 출력의 인터랙티브 `click` 링크, 선택적 WOFF2 압축 확장 CJK 폰트 기능.
- [ ] **패키징 및 생태계:** npm/WASM 래퍼 배포, 밀집 이분 팬아웃 라우팅(`08_argo`) 개선, 랭크 간격 산정 시 레이블 통로 예약.

---

<a name="languages"></a>
## 언어

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · **한국어** · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## 라이선스

**MIT OR Apache-2.0** 이중 라이선스로 제공됩니다 — [`LICENSE-MIT`](../../LICENSE-MIT) 및 [`LICENSE-APACHE`](../../LICENSE-APACHE)를 참조하세요. 번들 폰트(Liberation Sans 및 Noto Sans SC 서브셋)는 SIL OFL 1.1 라이선스를 따릅니다([`assets/fonts/README.md`](../../assets/fonts/README.md)).
