<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · **Tiếng Việt** · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Bố cục, Kết xuất & Lint Mermaid bằng Rust thuần

Công cụ bố cục lưu đồ Mermaid, kết xuất SVG/PNG và lint hình học + WCAG bằng Rust thuần, không cần GPU, dung lượng `< 2 MB` — **nhanh hơn 188×** và **nhỏ hơn 198×–223×** so với `mermaid-cli` (Chromium), đi kèm **22 chủ đề chuẩn thiết kế** và **`--autofix`** đã kiểm chứng dành cho AI agent.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Trang web chính thức](https://qybaihe.github.io/grf/) · [Trình khám phá chủ đề tương tác](https://qybaihe.github.io/grf/#themes) · [Hướng dẫn Agent & MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Báo cáo hiệu năng](../../benches/RESULTS.md)**

[Bắt đầu nhanh](#quick-start) · [Bộ sưu tập chủ đề](#theme-gallery) · [Lint & Tự động sửa](#lint-autofix) · [Hiệu năng](#benchmark) · [Kiến trúc](#architecture) · [CLI / WASM / MCP](#reference) · [Lộ trình](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Cùng một lưu đồ Mermaid được grf kết xuất lần lượt với các chủ đề editorial, sketch, tokyo-night và cjk-ink — hoàn toàn tất định bằng Rust thuần, không cần Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Bắt đầu nhanh

Khi đã có `grf` trong `PATH`, hãy kết xuất [luồng đăng nhập](../../examples/login_flow.mmd) hoặc [mẫu phê duyệt tiếng Trung](../../examples/themes/cjk_approval_flow.mmd) đi kèm từ **thư mục gốc của kho mã nguồn**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` phân tích cú pháp Mermaid trực tiếp bằng Rust, đo độ rộng glyph thực tế (bao gồm ngắt dòng CJK theo từ), chạy bố cục Sugiyama phức hợp với định tuyến cổng chu vi, rồi xuất SVG độc lập hoặc PNG khử răng cưa từ một đồ thị cảnh dùng chung duy nhất. **Không cần Chromium, không cần Node.js, không thư viện C, không cần GPU.**

Mã thoát: `0` = thành công / không có lỗi lint · `1` = có lỗi lint hình học hoặc sai khác ngữ nghĩa · `2` = lỗi phân tích cú pháp / IO / tham số CLI.

<a name="install"></a>
### Cài đặt

**Lệnh 1 câu dành cho AI Agent của bạn** (dán vào Claude Code, Codex, Cursor, Kimi Code hoặc Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Cài đặt bằng 1 dòng lệnh Terminal** (bắt buộc kiểm tra SHA-256 từ GitHub Releases):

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

Hoặc tải tệp nhị phân dựng sẵn từ [Releases](https://github.com/qybaihe/grf/releases), cài từ crates.io, hoặc biên dịch từ mã nguồn bằng Rust bản ổn định:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Bộ sưu tập chủ đề: 4 nhóm, 22 mẫu đạt WCAG AA

Mọi mẫu chủ đề đều vượt qua **tiêu chuẩn tương phản WCAG 2.x AA** tích hợp sẵn (văn bản nút và nhãn cạnh **≥ 4.5:1**, viền và đường nối **≥ 3.0:1**). Nét vẽ tay dùng hàm băm hạt giống SplitMix64 + FNV-1a bằng Rust thuần, nhờ đó **kết quả trên Native và `wasm32-unknown-unknown` giống nhau từng byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Bốn nhóm chủ đề của grf — Editorial & Minimal, Developer IDE, Material & Sketch và CJK / Chinese — được kết xuất trên các mẫu lưu đồ thực tế." width="960" />
</div>

| Nhóm | Mẫu chủ đề (tên chuẩn) | Điểm nổi bật thiết kế |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Tông hoa oải hương Mermaid kinh điển; phong cách giấy & mực Thụy Sĩ với điểm nhấn cam cháy `#bf4520` duy nhất; màu trung tính kiểu Notion/Linear; thang xám thân thiện khi in; màu pastel ngữ nghĩa an toàn cho người mù màu |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Suy ra từ hai màu qua `Theme::from_bg_fg(bg, fg, opts)` với trộn màu linear/sRGB và tự động đảm bảo ngưỡng tương phản WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Nét vẽ tay kép trên giấy ấm với kiểu tô `solid`/`hachure`/`zigzag`; bảng đen phấn trắng; bản vẽ kỹ thuật lưới xanh cyan; giao diện terminal D2 ánh photpho |
| **CJK / Tiếng Trung** | `cjk-editorial`, `cjk-ink` | Ngắt dòng tiếng Trung theo từ kèm quy tắc dấu câu kinsoku, chiều cao dòng `1.52×–1.58×`, lề rộng rãi, nét thư pháp trên giấy tuyên và sắc đỏ son |

Mọi tên cũ (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) vẫn hoạt động như bí danh (alias). Chạy `grf themes` để xem nhóm, bí danh, chế độ sáng/tối và tỷ lệ tương phản thực đo của từng chủ đề.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Khám phá cả 22 mẫu trong **[Trình khám phá chủ đề tương tác](https://qybaihe.github.io/grf/#themes)**, trang độc lập [`benches/themes_gallery.html`](../../benches/themes_gallery.html), hoặc các ảnh tổng hợp theo nhóm ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint hình học + WCAG & `--autofix` đã kiểm chứng

AI agent viết cú pháp Mermaid rất giỏi nhưng không nhìn thấy nhãn chồng lấn, hình thoi bị bóp méo, tỷ lệ khung hình cực đoan hay độ tương phản khó đọc. `grf lint` giải quyết vấn đề này với **15 quy tắc tất định**, chẩn đoán JSON có cấu trúc kèm gợi ý `fix.action` cụ thể, và **`--autofix` bảo toàn ngữ nghĩa**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Trước và sau khi chạy grf lint --autofix: 4 lỗi text_overflow và tỷ lệ 0.23:1 trở thành 0 vấn đề với bố cục cân đối 1.28:1 trong khi giữ nguyên hoàn toàn ngữ nghĩa." width="960" />
</div>

| Quy tắc | Mức độ | Phát hiện điều gì |
| --- | --- | --- |
| `node_overlap` | `error` | Va chạm đa giác lồi giữa các nút |
| `text_overflow` | `error` | Hộp bao nhãn văn bản tràn ra ngoài phần bên trong hình khối |
| `edge_node_collision` | `error` | Đoạn cạnh đã định tuyến cắt xuyên qua một nút không liên quan |
| `edge_crossing` | `warning` | Giao cắt ngang thực sự giữa các cạnh (miễn trừ hành lang tách/nhập từ cổng dùng chung) |
| `edge_overlap` | `info` | Các cạnh không liên quan dùng chung một đoạn kênh thẳng hàng |
| `edge_label_overlap` | `warning` | Nhãn cạnh va chạm với hình khối, tiêu đề cụm, cạnh hoặc nhãn khác (xuất mục tiêu khoảng cách px chính xác) |
| `edge_cluster_title_collision` | `warning` | Cạnh đi xuyên qua tiêu đề đồ thị con (subgraph) |
| `subgraph_overlap` | `error` / `info` | Nút con nằm ngoài cụm, các cụm anh em chồng lấn hoặc tiêu đề cụm quá rộng |
| `aspect_ratio` | `info` | Tỷ lệ khung hình cực đoan, được kiểm chứng bằng mô phỏng đảo hướng trong bộ nhớ (hoặc gợi ý gấp khúc hình rắn) |
| `awkward_line_break` | `info` | Ngắt dòng tự động cắt ngang từ ASCII, URL, số hoặc định danh |
| `disconnected_components` | `info` | Các thành phần rồi rạc không liên kết mất cân đối |
| `canvas_void` | `info` | Cụm nhỏ nằm cạnh luồng chính sâu để lại góc phần tư canvas trống |
| `excessive_spacing` | `warning` / `info` | Giá trị ghi đè `nodeSpacing` / `rankSpacing` quá lớn gây cồng kềnh |
| `deep_chain_ranks` | `info` | Chuỗi dài và hẹp (≥ 8 tầng) nên được gấp thành các giai đoạn trực giao |
| `low_contrast` | `warning` | Vi phạm WCAG AA trên chủ đề đang dùng và `style`/`classDef`/`linkStyle` (chữ `< 4.5:1`, nét vẽ `< 3.0:1`), kèm `suggested_color` giữ nguyên sắc thái màu |

### Bảo vệ ngữ nghĩa (Chống sửa lỗi gian lận)

Mọi phép biến đổi ứng viên của `--autofix` đều được áp dụng lên mã nguồn, phân tích lại, bố cục lại và lint lại trong bộ nhớ, và **chỉ được chấp nhận nếu** nó:
1. **Bảo toàn chính xác ngữ nghĩa** (`grf::semantics`): giữ nguyên tập ID nút, nhãn hiển thị khớp từng ký tự sau khi chuẩn hóa khoảng trắng/`<br/>` (không chèn dấu cách vào URL/định danh, ngắt dòng CJK không thêm dấu cách), giữ nguyên đa tập cạnh có hướng và nhãn, **tuyệt đối không dùng cạnh vô hình `~~~` để gian lận**.
2. Không tạo thêm **lỗi, cảnh báo hay giao cắt mới**, đồng thời cải thiện rõ rệt vấn đề mục tiêu.

Kiểm chứng các lưu đồ đã chỉnh sửa thủ công hoặc bởi agent bất cứ lúc nào:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Xem đánh giá đầy đủ **15 / 15** cho `--autofix` độc lập và nghiên cứu mù **6 / 6** sub-agent tại [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## So sánh hiệu năng với `mermaid-cli` (20 kho mã nguồn mở thực tế)

Đo trên **20 lưu đồ Mermaid phức tạp được trích xuất nguyên văn từ 20 kho mã nguồn mở có giấy phép tự do** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V và nhiều kho khác). Phương pháp đo, số liệu từng biểu đồ và đánh giá trực quan: [`benches/RESULTS.md`](../../benches/RESULTS.md) và [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="So sánh grf với mermaid-cli về độ trễ khởi động nguội, dung lượng cài đặt, bộ nhớ RSS đỉnh, số giao điểm cạnh và tỷ lệ tự động sửa thành công." width="960" />
</div>

| Chỉ số | **grf v0.1.0 (Rust thuần)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Chênh lệch |
| --- | ---: | ---: | ---: |
| **Tệp nhị phân đã strip / dung lượng cài đặt** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, phông chữ Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **Nhỏ hơn 198×–223×** |
| **Trung vị khởi động nguội SVG (20 biểu đồ)** | **6.64 ms** | **1,283.12 ms** | **Nhanh hơn 188.5×** |
| **RSS đỉnh (trung vị / tối đa)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **Thấp hơn 48.4×** |
| **Hàng loạt: 20 SVG trong một tiến trình ấm** | **109.1 ms** (5.5 ms/biểu đồ) | **9,151.2 ms** (persistent Chrome) | **Nhanh hơn 83.9×** |
| **Tổng số giao điểm cạnh SVG (20 biểu đồ)** | **60** (`58` via `grf lint`, giảm từ `298` ở Phase 1B) | **54** | Chỉ chênh Dagre dưới 11%; **12/20** biểu đồ có 0 giao điểm |
| **Lỗi lint hình học (20 biểu đồ)** | **0** | n/a (không có bộ lint) | Kiểm chứng tất định |
| **`--autofix` kiểm chứng (15 ca dogfood)** | **15 / 15** bảo toàn ngữ nghĩa (**14 / 15** đạt 0 vấn đề) | n/a | Thiết kế cho agent tự chủ |
| **Chủ đề tích hợp sẵn** | **22 mẫu trong 4 nhóm (đều đạt WCAG AA) + suy ra từ 2 màu** | 4 Mermaid themes | Chuẩn thiết kế chuyên nghiệp ngay khi cài đặt |

### Bằng chứng và Giới hạn

- **So sánh giao điểm trung thực:** Dagre vẫn nhỉnh hơn `grf` ở các đồ thị hai phía phân nhánh dày đặc (`08_argo_workflows_tracing`: 39 so với 36), trong khi cơ chế sắp xếp nút giả biên cụm và định tuyến cổng chu vi N/S/E/W của `grf` đã giảm **80%** giao điểm trên toàn bộ tập dữ liệu (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Đánh đổi tập con phông CJK:** Một phông CJK đầy đủ nặng 7–16 MB. Để giữ dung lượng `< 2 MB`, `grf` nhúng Liberation Sans (~73 KB) và tập con Noto Sans SC Common-2500 (~812 KB: 2.525 chữ Hán + 794 kana/ký hiệu) theo giấy phép SIL OFL. Các ký tự hiếm sẽ chuyển về đo theo chiều rộng Đông Á (EAW) một cách tất định, hoặc bạn có thể truyền `--font /path/to/font.ttc`. Biên dịch với `--no-default-features` sẽ cho tệp nhị phân **~1.02 MB**.
- **Phạm vi số liệu thời gian:** Khởi động nguội là trung vị của 7 (`grf`) và 5 (`mmdc`) lần chạy tiến trình mới xen kẽ trên mỗi biểu đồ với máy Apple M5 Pro. Phần cứng và loại sơ đồ của bạn sẽ làm thay đổi số mili-giây tuyệt đối, nhưng không thay đổi khoảng cách hai bậc độ lớn do chi phí khởi động trình duyệt.

Tái lập phép đo trên máy của bạn:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Kiến trúc (Được kết xuất bởi chính `grf`)

Sơ đồ quy trình này là mã nguồn Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) được bố cục và kết xuất bằng **`grf --theme editorial`**, đạt **0 vấn đề lint và 0 giao điểm cạnh**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Kiến trúc Rust thuần của grf: Mã nguồn Mermaid → Bộ phân tích & AST → Chỉ số phông & CJK → Bố cục Sugiyama phức hợp → Đồ thị cảnh dùng chung → Bộ kết xuất SVG, PNG, Sketch cùng Lint hình học + WCAG và tự động sửa kiểm chứng." width="820" />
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

- **Cây phụ thuộc Rust thuần:** `ttf-parser`, `tiny-skia`, `fdeflate` (mã hóa PNG trực tiếp với bảng CRC32 hằng số), `serde`, `serde_json`. Không phụ thuộc C.
- **Đồ thị cảnh dùng chung:** SVG (`src/render/svg.rs`), PNG khử răng cưa trên CPU (`src/render/png.rs`) và nét vẽ tay sketch (`src/render/sketch.rs`) đều sử dụng cùng một `Scene` và `FontSet`.
- **Tính tất định Native == WASM:** Thư viện `grf` **không gọi bất kỳ API hệ điều hành, hệ thống tệp, mạng hay đồng hồ hệ thống nào** — mọi I/O tệp đều nằm ở CLI. Không có tính ngẫu nhiên từ thứ tự duyệt `HashMap`; tọa độ được làm tròn tới `0.01 px`.
- **Bộ máy bố cục phức hợp:** Làm phẳng cây đồ thị con cùng hướng với nút giả biên/khoảng đệm (`src/layout/compound.rs`), sàng lọc chu trình có trọng số chuỗi (`dag.rs`), nén đơn hình mạng trên rừng khít (`rank.rs`), quét trọng tâm/trung vị phân tầng + đếm giao cắt bằng cây Fenwick (`order.rs`) và định tuyến chu vi theo rãnh khe phẳng (`route.rs`).

### Cú pháp Mermaid được hỗ trợ

- **Tiêu đề & hướng:** `flowchart` / `graph` với `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 hình dạng nút:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, cùng ID thuần.
- **Đồ thị con (subgraph):** Lồng nhau `subgraph id [Title]`, ghi đè `direction`, tham chiếu xuôi, cạnh nối tới/từ ID cụm, cổng biên nhận biết liên cụm.
- **Cạnh & nhãn:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, nhãn nội tuyến (`-->|Yes|`, `-.retry.->`, `--UART-->`), chuỗi liên tiếp, nhóm `A & B --> C & D`, `<br/>` và `\n`, thực thể HTML/Mermaid, hiển thị hỗn hợp CJK + Latin.
- **Kiểu dáng & cấu hình:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` cùng các tham số mở rộng của `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Tham chiếu CLI / Thư viện / WASM / MCP

### Các lệnh CLI

| Lệnh | Mục đích |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Kết xuất SVG độc lập hoặc PNG độ phân giải cao |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Kết xuất hàng loạt nhiều sơ đồ trong một tiến trình (chỉ phân tích phông một lần) |
| `grf lint <in.mmd> [--format text\|json]` | Chạy cả 15 quy tắc hình học, khả năng đọc & WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Xem trước hoặc áp dụng các bản sửa đã kiểm chứng, bảo toàn ngữ nghĩa |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Chứng minh ứng viên giữ nguyên chính xác nút, nhãn và cạnh |
| `grf themes` | Liệt kê 22 mẫu chủ đề, bí danh, chế độ & tỷ lệ tương phản WCAG thực đo |
| `grf mcp` | Khởi động máy chủ MCP stdio JSON-RPC 2.0 không cần `tokio` (4 công cụ) |
| `grf doctor [--verify-handshake]` | Kiểm tra tệp nhị phân, phông chữ, cấu hình client & bắt tay MCP trực tiếp |

### Thư viện Rust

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

Crate `grf` biên dịch gọn gàng sang `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Vì byte phông chữ được truyền tường minh qua `FontSet::with_font_bytes(...)` và nét vẽ tay được tạo hạt giống tất định, WASM trên trình duyệt tạo ra **kết quả SVG và PNG giống hệt từng byte** so với CLI gốc.

### MCP & Kỹ năng Agent (Skill)

`grf mcp` cung cấp **4 công cụ trọng tâm** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`) cùng `initialize.instructions` tích hợp sẵn và tài nguyên `grf://skill/SKILL.md` — giúp agent kết xuất, chẩn đoán và sửa sơ đồ mà không phải đoán tọa độ:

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

Đọc hướng dẫn đầy đủ về giao thức & thiết lập client trong **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** và **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Lộ trình phát triển

- [x] **Giai đoạn 1 — Bộ máy cốt lõi & tập dữ liệu 20 kho:** bộ phân tích Mermaid, bố cục Sugiyama, bộ kết xuất SVG/PNG, phông Latin + CJK nhúng sẵn, 8 quy tắc lint hình học (nhị phân `< 2 MB`).
- [x] **Giai đoạn 2 — Bố cục phức hợp, 22 chủ đề & `--autofix` kiểm chứng:** sắp xếp phức hợp phẳng + cổng chu vi (`298 → 60` giao cắt), 15 quy tắc lint gồm WCAG `low_contrast`, 22 mẫu thuộc 4 nhóm, bộ máy vẽ tay tất định, tự động sửa bảo toàn ngữ nghĩa `15/15`, MCP + Agent Skill.
- [ ] **Giai đoạn 3 — Nhiều loại sơ đồ Mermaid hơn:** tiếp theo là sơ đồ tuần tự (Sequence) và sơ đồ thực thể-quan hệ (ER), tái sử dụng cùng chỉ số phông, bộ máy chủ đề, đồ thị cảnh và quy trình lint.
- [ ] **Mở rộng khả năng lưu đồ:** tập con `flowchart-elk`, nhãn chuỗi Markdown, liên kết `click` tương tác trong SVG và tính năng phông CJK mở rộng nén WOFF2 tùy chọn.
- [ ] **Đóng gói & hệ sinh thái:** phát hành gói bọc npm/WASM, tối ưu thêm định tuyến phân nhánh hai phía dày đặc (`08_argo`) và dành sẵn hành lang nhãn khi tính khoảng cách tầng.

---

<a name="languages"></a>
## Ngôn ngữ

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · **Tiếng Việt** · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Giấy phép

Cấp phép kép **MIT OR Apache-2.0** — xem [`LICENSE-MIT`](../../LICENSE-MIT) và [`LICENSE-APACHE`](../../LICENSE-APACHE). Các phông chữ đi kèm (Liberation Sans và tập con Noto Sans SC) sử dụng giấy phép SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
