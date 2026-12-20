<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · **Bahasa Indonesia** · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Tata Letak, Rendering & Lint Mermaid dalam Rust Murni

Mesin tata letak diagram alir Mermaid, perender SVG/PNG, dan lint geometri + WCAG dalam Rust murni tanpa GPU berukuran `< 2 MB` — **188× lebih cepat** dan **198×–223× lebih kecil** dibandingkan `mermaid-cli` (Chromium), dengan **22 tema kelas desainer** dan **`--autofix`** terverifikasi untuk agen AI.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Situs Web Resmi](https://qybaihe.github.io/grf/) · [Penjelajah Tema Interaktif](https://qybaihe.github.io/grf/#themes) · [Panduan Agen & MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Laporan Benchmark](../../benches/RESULTS.md)**

[Mulai Cepat](#quick-start) · [Galeri Tema](#theme-gallery) · [Lint & Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Arsitektur](#architecture) · [CLI / WASM / MCP](#reference) · [Peta Jalan](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Diagram alir Mermaid yang sama dirender oleh grf secara bergantian dengan tema editorial, sketch, tokyo-night, dan cjk-ink — deterministik sepenuhnya dalam Rust murni tanpa Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Mulai Cepat

Dengan `grf` di `PATH` Anda, render [alur login](../../examples/login_flow.mmd) atau [templat persetujuan bahasa Mandarin](../../examples/themes/cjk_approval_flow.mmd) bawaan dari **direktori root repositori**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` memparsing Mermaid langsung di Rust, mengukur lebar glif sebenarnya (termasuk pemenggalan baris CJK yang sadar kata), menjalankan tata letak Sugiyama majemuk dengan perutean port perimeter, dan menghasilkan SVG mandiri atau PNG anti-aliasing dari satu graf scene bersama. **Tanpa Chromium, tanpa Node.js, tanpa pustaka C, tanpa GPU.**

Kode keluar: `0` = sukses / tidak ada error lint · `1` = error lint geometri atau ketidakcocokan semantik · `2` = error parsing, I/O, atau penggunaan CLI.

<a name="install"></a>
### Instalasi

**Prompt 1 Kalimat untuk Agen AI Anda** (tempelkan ke Claude Code, Codex, Cursor, Kimi Code, atau Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Pengaturan Terminal 1 Baris** (verifikasi SHA-256 wajib dari GitHub Releases):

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

Atau unduh biner siap pakai dari [Releases](https://github.com/qybaihe/grf/releases), instal dari crates.io, atau bangun dari sumber dengan Rust stabil:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galeri Tema: 4 Keluarga, 22 Preset WCAG AA

Setiap preset lolos **kontrak kontras WCAG 2.x AA** bawaan (teks node dan label edge **≥ 4.5:1**, border dan konektor **≥ 3.0:1**). Goresan gambar tangan menggunakan hash seed SplitMix64 + FNV-1a dalam Rust murni, sehingga **output Native dan `wasm32-unknown-unknown` identik byte demi byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Empat keluarga tema grf — Editorial & Minimal, Developer IDE, Material & Sketch, dan CJK / Chinese — dirender pada templat diagram alir nyata." width="960" />
</div>

| Keluarga | Preset (nama kanonik) | Sorotan desain |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Lavender klasik Mermaid; kertas & tinta Swiss dengan satu aksen jingga bakar `#bf4520`; warna netral ala Notion/Linear; skala abu-abu ramah cetak; pastel semantik yang aman untuk buta warna |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Diturunkan dari dua warna melalui `Theme::from_bg_fg(bg, fg, opts)` dengan pencampuran linear/sRGB dan batas bawah kontras WCAG otomatis |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Goresan ganda gambar tangan di kertas hangat dengan isian `solid`/`hachure`/`zigzag`; papan tulis kapur; cetak biru teknik bergrid cyan; terminal D2 berfosfor |
| **CJK / Mandarin** | `cjk-editorial`, `cjk-ink` | Pemenggalan baris Mandarin sadar kata dengan aturan tanda baca kinsoku, tinggi baris `1.52×–1.58×`, padding lega, tinta kuas di kertas beras, dan merah cinabbar stempel |

Semua nama lama (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) tetap berfungsi sebagai alias. Jalankan `grf themes` untuk melihat keluarga, alias, mode terang/gelap, dan rasio kontras terukur dari setiap tema.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Jelajahi ke-22 preset di **[Penjelajah Tema Interaktif](https://qybaihe.github.io/grf/#themes)**, galeri mandiri [`benches/themes_gallery.html`](../../benches/themes_gallery.html), atau komposit per keluarga ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint Geometri + WCAG & `--autofix` Terverifikasi

Agen coding AI mahir menulis sintaks Mermaid, tetapi buta terhadap label yang bertumpuk, belah ketupat yang terhimpit, rasio aspek ekstrem, dan kontras yang sulit dibaca. `grf lint` melengkapi siklus ini dengan **15 aturan deterministik**, diagnostik JSON terstruktur dengan petunjuk `fix.action` konkret, serta **`--autofix` yang menjaga semantik**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Sebelum dan sesudah grf lint --autofix: 4 error text_overflow dan rasio aspek 0.23:1 berubah menjadi 0 masalah dengan tata letak seimbang 1.28:1 sambil mempertahankan semantik persis sama." width="960" />
</div>

| Aturan | Tingkat | Apa yang dideteksi |
| --- | --- | --- |
| `node_overlap` | `error` | Tabrakan poligon cembung antar-node |
| `text_overflow` | `error` | Kotak pembatas label keluar dari bagian dalam bentuk |
| `edge_node_collision` | `error` | Segmen edge yang dirutekan memotong node yang tidak berhubungan |
| `edge_crossing` | `warning` | Perpotongan melintang antar-edge yang sesungguhnya (koridor kipas port bersama dikecualikan) |
| `edge_overlap` | `info` | Edge yang tidak berhubungan berbagi segmen saluran segaris |
| `edge_label_overlap` | `warning` | Label edge bertabrakan dengan bentuk, judul cluster, edge, atau label lain (menghasilkan target jarak px yang presisi) |
| `edge_cluster_title_collision` | `warning` | Edge yang dirutekan melewati judul subgraph |
| `subgraph_overlap` | `error` / `info` | Anak di luar cluster, tumpang tindih antar-cluster sejajar, atau judul cluster terlalu lebar |
| `aspect_ratio` | `info` | Rasio aspek ekstrem, divalidasi lewat simulasi pembalikan arah di memori (atau petunjuk pelipatan ular) |
| `awkward_line_break` | `info` | Pemenggalan baris otomatis memotong kata ASCII, URL, angka, atau identifier di tengah token |
| `disconnected_components` | `info` | Komponen pulau terpisah yang tidak seimbang |
| `canvas_void` | `info` | Pulau kecil di samping alur utama yang dalam menyisakan kuadran kanvas kosong |
| `excessive_spacing` | `warning` / `info` | Override `nodeSpacing` / `rankSpacing` yang terlalu membengkak |
| `deep_chain_ranks` | `info` | Rantai panjang dan ramping (≥ 8 peringkat) yang sebaiknya dilipat menjadi tahap ortogonal |
| `low_contrast` | `warning` | Pelanggaran WCAG AA pada tema aktif serta `style`/`classDef`/`linkStyle` (teks `< 4.5:1`, goresan `< 3.0:1`), disertai `suggested_color` yang mempertahankan rona warna |

### Penjaga Semantik (Tanpa Perbaikan Curang)

Setiap kandidat transformasi `--autofix` diterapkan ke sumber, diparsing ulang, ditata ulang, dan di-lint ulang di memori, dan **hanya diterapkan jika**:
1. **Mempertahankan semantik secara persis** (`grf::semantics`): himpunan ID node identik, label terlihat identik karakter demi karakter setelah normalisasi spasi/`<br/>` (tanpa spasi sisipan di URL/identifier, pemenggalan CJK tanpa spasi), multiset edge berarah dan label identik, **nol kecurangan edge tak terlihat `~~~`**.
2. Tidak memunculkan **error, peringatan, atau perpotongan baru**, dan secara ketat memperbaiki masalah target.

Verifikasi diagram yang diedit manual atau oleh agen kapan saja:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Lihat evaluasi lengkap **15 / 15** `--autofix` mandiri dan studi sub-agen buta **6 / 6** di [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark vs `mermaid-cli` (20 Repositori Open-Source Nyata)

Diukur pada **20 diagram alir Mermaid kompleks yang diekstrak persis dari 20 repositori open-source berlisensi permisif** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V, dan lainnya). Metodologi, angka per grafik, dan audit visual: [`benches/RESULTS.md`](../../benches/RESULTS.md) dan [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Perbandingan grf dengan mermaid-cli pada latensi cold-start, ukuran instalasi, RSS puncak, perpotongan edge, dan tingkat keberhasilan autofix terverifikasi." width="960" />
</div>

| Metrik | **grf v0.1.0 (Rust Murni)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Selisih |
| --- | ---: | ---: | ---: |
| **Biner hasil strip / jejak instalasi** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, font Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× lebih kecil** |
| **Median cold-start SVG (20 grafik)** | **6.64 ms** | **1,283.12 ms** | **188.5× lebih cepat** |
| **RSS puncak (median / maks.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× lebih rendah** |
| **Batch: 20 SVG dalam satu proses hangat** | **109.1 ms** (5.5 ms/grafik) | **9,151.2 ms** (persistent Chrome) | **83.9× lebih cepat** |
| **Total perpotongan edge SVG (20 grafik)** | **60** (`58` via `grf lint`, turun dari `298` di Phase 1B) | **54** | Dalam 11% dari Dagre; **12/20** grafik tanpa perpotongan |
| **Error lint geometri (20 grafik)** | **0** | n/a (tidak ada mesin lint) | Verifikasi deterministik |
| **`--autofix` terverifikasi (15 kasus dogfood)** | **15 / 15** semantik terjaga (**14 / 15** mencapai 0 masalah) | n/a | Dirancang untuk agen otonom |
| **Tema bawaan** | **22 preset dalam 4 keluarga (semua WCAG AA) + derivasi dua warna** | 4 Mermaid themes | Kualitas desainer siap pakai |

### Bukti dan Batasan

- **Perbandingan perpotongan yang jujur:** Dagre masih sedikit unggul pada kipas bipartit padat (`08_argo_workflows_tracing`: 39 vs 36), sementara pengurutan dummy border majemuk dan perute port perimeter N/S/E/W pada `grf` memangkas perpotongan korpus sebesar **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Kompromi subset CJK:** Font CJK lengkap berukuran 7–16 MB. Agar tetap di bawah `< 2 MB`, `grf` menyematkan Liberation Sans (~73 KB) dan subset Noto Sans SC Common-2500 (~812 KB: 2.525 ideograf Han + 794 kana/simbol) berlisensi SIL OFL. Karakter langka secara deterministik kembali ke metrik East Asian Width (EAW), atau berikan `--font /path/to/font.ttc`. Build dengan `--no-default-features` menghasilkan biner **~1.02 MB**.
- **Cakupan pengukuran waktu:** Cold-start adalah median dari 7 (`grf`) dan 5 (`mmdc`) proses baru yang diselang-seling per grafik di Apple M5 Pro. Perangkat keras dan variasi diagram Anda akan mengubah milidetik absolut, tetapi tidak mengubah kesenjangan dua orde magnitudo akibat penyalaan browser.

Reproduksi secara lokal:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Arsitektur (Dirender oleh `grf` Sendiri)

Diagram pipeline ini adalah sumber Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) yang ditata dan dirender oleh **`grf --theme editorial`**, dengan **0 masalah lint dan 0 perpotongan edge**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Arsitektur Rust murni grf: sumber Mermaid → Parser & AST → Metrik font & CJK → Tata letak Sugiyama majemuk → Graf scene bersama → Perender SVG, PNG, Sketch serta Lint geometri + WCAG dengan autofix terverifikasi." width="820" />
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

- **Pohon dependensi Rust murni:** `ttf-parser`, `tiny-skia`, `fdeflate` (enkode PNG langsung dengan tabel CRC32 konstan), `serde`, `serde_json`. Nol dependensi C.
- **Graf scene bersama:** SVG (`src/render/svg.rs`), PNG anti-aliasing CPU (`src/render/png.rs`), dan goresan gambar tangan (`src/render/sketch.rs`) semuanya memakai `Scene` dan `FontSet` yang sama persis.
- **Determinisme Native == WASM:** Pustaka `grf` **tidak menggunakan API OS, sistem berkas, jaringan, atau jam dinding sama sekali** — semua I/O berkas berada di CLI. Tidak ada keacakan urutan iterasi `HashMap`; koordinat dibulatkan ke `0.01 px`.
- **Mesin tata letak majemuk:** Perataan pohon subgraph searah dengan dummy border/spacer (`src/layout/compound.rs`), penyaringan siklus berbobot rantai (`dag.rs`), pemadatan network-simplex pada tight-forest (`rank.rs`), penyapuan barycenter/median laminar + penghitungan perpotongan Fenwick (`order.rs`), serta perutean perimeter jalur celah planar (`route.rs`).

### Sintaks Mermaid yang Didukung

- **Header & arah:** `flowchart` / `graph` dengan `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 bentuk node:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, serta ID polos.
- **Subgraph:** `subgraph id [Title]` bersarang, override `direction`, referensi maju, edge ke/dari ID cluster, port border yang sadar lintas cluster.
- **Edge & label:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, label inline (`-->|Yes|`, `-.retry.->`, `--UART-->`), rantai, grup `A & B --> C & D`, `<br/>` dan `\n`, entitas HTML/Mermaid, tipografi campuran CJK + Latin.
- **Styling & konfigurasi:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` plus ekstensi `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Referensi CLI / Pustaka / WASM / MCP

### Perintah CLI

| Perintah | Tujuan |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Render SVG mandiri atau PNG DPI tinggi |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Render banyak diagram dalam satu proses (parsing font hanya sekali) |
| `grf lint <in.mmd> [--format text\|json]` | Jalankan seluruh 15 aturan geometri, keterbacaan & WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Pratinjau atau terapkan perbaikan terverifikasi yang menjaga semantik |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Buktikan kandidat mempertahankan node, label & edge secara persis |
| `grf themes` | Daftar ke-22 preset, alias, mode & rasio kontras WCAG terukur |
| `grf mcp` | Jalankan server MCP stdio JSON-RPC 2.0 tanpa `tokio` (4 alat) |
| `grf doctor [--verify-handshake]` | Periksa biner, font, konfigurasi klien & handshake MCP langsung |

### Pustaka Rust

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

Crate `grf` terkompilasi bersih ke `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Karena byte font diberikan secara eksplisit melalui `FontSet::with_font_bytes(...)` dan goresan sketch diberi seed deterministik, WASM di browser menghasilkan **output SVG dan PNG yang identik byte demi byte** dengan CLI native.

### MCP & Skill Agen

`grf mcp` menyediakan **4 alat terfokus** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), ditambah `initialize.instructions` bawaan dan resource `grf://skill/SKILL.md` — sehingga agen dapat merender, mendiagnosis, dan memperbaiki diagram tanpa menebak koordinat:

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

Baca panduan lengkap protokol & pengaturan klien di **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** dan **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Peta Jalan

- [x] **Fase 1 — Mesin inti & korpus 20 repositori:** parser Mermaid, tata letak Sugiyama, perender SVG/PNG, font Latin + CJK tersemat, 8 aturan lint geometri (biner `< 2 MB`).
- [x] **Fase 2 — Tata letak majemuk, 22 tema & `--autofix` terverifikasi:** pengurutan majemuk rata + port perimeter (`298 → 60` perpotongan), 15 aturan lint termasuk WCAG `low_contrast`, 22 preset dalam 4 keluarga, mesin sketch deterministik, autofix `15/15` yang menjaga semantik, MCP + Agent Skill.
- [ ] **Fase 3 — Jenis diagram Mermaid yang lebih luas:** berikutnya adalah diagram Sequence dan Entity-Relationship (ER), menggunakan kembali metrik font, mesin tema, graf scene, dan pipeline lint yang sama.
- [ ] **Cakupan diagram alir lanjutan:** subset `flowchart-elk`, label string Markdown, tautan `click` interaktif di output SVG, dan fitur opsional font CJK diperluas terkompresi WOFF2.
- [ ] **Pengemasan & ekosistem:** menerbitkan wrapper npm/WASM, perutean kipas bipartit padat yang lebih rapat (`08_argo`), dan reservasi koridor label saat perhitungan jarak antar-peringkat.

---

<a name="languages"></a>
## Bahasa

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · **Bahasa Indonesia** · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Lisensi

Berlisensi ganda **MIT OR Apache-2.0** — lihat [`LICENSE-MIT`](../../LICENSE-MIT) dan [`LICENSE-APACHE`](../../LICENSE-APACHE). Font bawaan (Liberation Sans & subset Noto Sans SC) dilisensikan di bawah SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
