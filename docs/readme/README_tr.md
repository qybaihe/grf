<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · **Türkçe** · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Saf Rust ile Mermaid Yerleşimi, Render ve Lint Motoru

`< 2 MB` boyutunda saf Rust, GPU gerektirmeyen Mermaid akış şeması yerleşimi, SVG/PNG render ve geometri+WCAG lint motoru — `mermaid-cli` (Chromium) ile kıyaslandığında **188× daha hızlı** ve **198×–223× daha küçük**; **22 tasarımcı kalitesinde tema** ve AI ajanları için doğrulanmış **`--autofix`** içerir.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Resmî Web Sitesi](https://qybaihe.github.io/grf/) · [Etkileşimli Tema Gezgini](https://qybaihe.github.io/grf/#themes) · [Ajan ve MCP Rehberi](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Kıyaslama Raporu](../../benches/RESULTS.md)**

[Hızlı Başlangıç](#quick-start) · [Tema Galerisi](#theme-gallery) · [Lint ve Otomatik Düzeltme](#lint-autofix) · [Kıyaslama](#benchmark) · [Mimari](#architecture) · [CLI / WASM / MCP](#reference) · [Yol Haritası](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Aynı Mermaid akış şemasının grf ile editorial, sketch, tokyo-night ve cjk-ink temalarında art arda render edilmesi — Chromium olmadan tamamen saf Rust ile deterministik çıktı." width="960" />

</div>

<a name="quick-start"></a>
## Hızlı Başlangıç

`grf` `PATH` içindeyken, **depo kök dizininden** paketle gelen [giriş akışını](../../examples/login_flow.mmd) veya [Çince onay şablonunu](../../examples/themes/cjk_approval_flow.mmd) render edin:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf`, Mermaid dosyasını doğrudan Rust ile ayrıştırır, gerçek glif genişliklerini (kelime duyarlı CJK satır sonlandırma dahil) ölçer, çevre port yönlendirmeli bileşik Sugiyama yerleşimi uygular ve tek bir paylaşılan sahne grafiğinden bağımsız SVG veya kenar yumuşatmalı PNG üretir. **Chromium, Node.js, C kütüphanesi veya GPU gerektirmez.**

Çıkış kodları: `0` = başarılı / lint hatası yok · `1` = geometri lint hatası veya anlamsal uyumsuzluk · `2` = ayrıştırma / GÇ / CLI kullanım hatası.

<a name="install"></a>
### Kurulum

**AI Ajanınız için Tek Cümlelik İstem** (Claude Code, Codex, Cursor, Kimi Code veya Antigravity'e yapıştırın):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Tek Satır Terminal Kurulumu** (GitHub Releases üzerinden zorunlu SHA-256 doğrulaması):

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

Alternatif olarak [Releases](https://github.com/qybaihe/grf/releases) sayfasından hazır ikili dosyayı indirebilir, crates.io üzerinden kurabilir veya kararlı Rust ile kaynaktan derleyebilirsiniz:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Tema Galerisi: 4 Aile, 22 WCAG AA Ön Ayarı

Her ön ayar, yerleşik **WCAG 2.x AA kontrast sözleşmesini** geçer (düğüm ve kenar etiketi metni **≥ 4.5:1**, kenarlıklar ve bağlayıcılar **≥ 3.0:1**). El çizimi darbeleri saf Rust SplitMix64 + FNV-1a tohum özeti kullandığından **yerel (Native) ve `wasm32-unknown-unknown` çıktıları bayt bazında birebir aynıdır**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Gerçek akış şeması şablonlarında render edilen dört grf tema ailesi — Editorial & Minimal, Developer IDE, Material & Sketch ve CJK / Chinese." width="960" />
</div>

| Aile | Ön ayarlar (standart adlar) | Tasarım özellikleri |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Klasik Mermaid lavantası; tek koyu turuncu `#bf4520` vurgulu İsviçre kâğıt-mürekkep stili; Notion/Linear nötr tonları; baskıya uygun gri tonlama; renk körü dostu anlamsal pastel renkler |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | `Theme::from_bg_fg(bg, fg, opts)` ile linear/sRGB karışımı ve otomatik WCAG kontrast tabanı kullanarak iki renkten türetme |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Sıcak kâğıt dokulu el çizimi çift darbeler ve `solid`/`hachure`/`zigzag` dolgular; kara tahta tebeşir stili; camgöbeği ızgaralı mühendislik planı (blueprint); D2 fosfor terminali |
| **CJK / Çince** | `cjk-editorial`, `cjk-ink` | Kelime duyarlı Çince satır bölme ve kinsoku noktalama kuralları, `1.52×–1.58×` satır yüksekliği, geniş iç boşluk, pirinç kâğıdı fırça mürekkebi ve mühür kırmızısı |

Tüm eski adlar (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) takma ad (alias) olarak çalışmaya devam eder. Her ön ayarın ailesini, takma adlarını, açık/koyu modunu ve ölçülen kontrast oranlarını görmek için `grf themes` komutunu çalıştırın.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

22 ön ayarın tamamını **[Etkileşimli Tema Gezgini](https://qybaihe.github.io/grf/#themes)**'nde, bağımsız [`benches/themes_gallery.html`](../../benches/themes_gallery.html) sayfasında veya aile kolajlarında ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)) inceleyin.

---

<a name="lint-autofix"></a>
## Geometri + WCAG Lint ve Doğrulanmış `--autofix`

AI kodlama ajanları Mermaid sözdizimi yazmakta başarılıdır ancak üst üste binen etiketleri, ezilen eşkenar dörtgenleri, aşırı en-boy oranlarını ve okunaksız kontrastı göremez. `grf lint`, **15 deterministik kural**, somut `fix.action` ipuçları içeren yapılandırılmış JSON tanıları ve **anlamı koruyan `--autofix`** ile bu döngüyü kapatır.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix öncesi ve sonrası: 4 text_overflow hatası ve 0.23:1 en-boy oranı; anlam birebir korunarak 0 sorun ve dengeli 1.28:1 yerleşime dönüşür." width="960" />
</div>

| Kural | Önem | Ne tespit eder |
| --- | --- | --- |
| `node_overlap` | `error` | Düğümler arasında dışbükey çokgen çakışması |
| `text_overflow` | `error` | Etiket sınır kutusunun şeklin iç sınırını aşması |
| `edge_node_collision` | `error` | Yönlendirilen kenar parçasının ilgisiz bir düğümün üzerinden geçmesi |
| `edge_crossing` | `warning` | Gerçek enine kenar-kenar kesişimleri (paylaşılan port yelpaze koridorları hariç) |
| `edge_overlap` | `info` | İlgisiz kenarların aynı doğrusal yönlendirme kanalını paylaşması |
| `edge_label_overlap` | `warning` | Kenar etiketinin şekiller, küme başlıkları, kenarlar veya diğer etiketlerle çakışması (tam piksel boşluk hedefleri üretir) |
| `edge_cluster_title_collision` | `warning` | Yönlendirilen kenarın bir alt graf başlığından geçmesi |
| `subgraph_overlap` | `error` / `info` | Alt öğenin küme dışına taşması, kardeş kümelerin çakışması veya aşırı geniş küme başlığı |
| `aspect_ratio` | `info` | Bellek içi simüle edilmiş yön değişikliği (veya yılan katlama ipucu) ile doğrulanan aşırı en-boy oranı |
| `awkward_line_break` | `info` | Otomatik satır bölmenin ASCII kelimeyi, URL'yi, sayıyı veya tanımlayıcıyı ortadan bölmesi |
| `disconnected_components` | `info` | Dengesiz dağılmış bağlantısız ada bileşenleri |
| `canvas_void` | `info` | Derin ana akışın yanındaki küçük adanın tuvalde boş bölgeler bırakması |
| `excessive_spacing` | `warning` / `info` | Gereğinden büyük `nodeSpacing` / `rankSpacing` geçersiz kılmaları |
| `deep_chain_ranks` | `info` | Dik açılı aşamalara katlanması gereken uzun ince zincir (≥ 8 seviye) |
| `low_contrast` | `warning` | Etkin tema ve `style`/`classDef`/`linkStyle` genelinde WCAG AA ihlalleri (metin `< 4.5:1`, çizgiler `< 3.0:1`); tonu koruyan `suggested_color` önerisi |

### Anlamsal Koruma (Hileli Düzeltmeleri Engelleme)

Her `--autofix` aday dönüşümü kaynağa uygulanır, yeniden ayrıştırılır, yeniden yerleştirilir ve bellekte yeniden lint'ten geçirilir; **yalnızca şu koşullar sağlanırsa** uygulanır:
1. **Anlamı birebir korur** (`grf::semantics`): aynı düğüm kimlikleri, boşluk/`<br/>` normalizasyonu altında karakter bazında aynı görünür etiketler (URL'lere/tanımlayıcılara boşluk eklenmez, CJK satır bölmelerinde boşluk olmaz), aynı yönlü kenar çoklu kümesi ve etiketleri, **`~~~` görünmez kenar hilesi kesinlikle yok**.
2. **Yeni hata, uyarı veya kesişim eklemez** ve hedef sorunu kesin olarak iyileştirir.

Elle veya ajan tarafından düzenlenmiş diyagramları istediğiniz zaman doğrulayın:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

**15 / 15** bağımsız `--autofix` değerlendirmesinin tamamı ve **6 / 6** kör alt-ajan çalışması için [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md) dosyasına bakın.

---

<a name="benchmark"></a>
## `mermaid-cli` ile Kıyaslama (20 Gerçek Açık Kaynak Deposu)

**İzinli lisanslı 20 açık kaynak deposundan birebir alınan 20 karmaşık Mermaid akış şeması** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V ve diğerleri) üzerinde ölçülmüştür. Yöntem, grafik bazında sonuçlar ve görsel denetimler: [`benches/RESULTS.md`](../../benches/RESULTS.md) ve [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Soğuk başlangıç gecikmesi, kurulum boyutu, en yüksek RSS, kenar kesişimleri ve doğrulanmış otomatik düzeltme başarı oranı açısından grf ve mermaid-cli karşılaştırması." width="960" />
</div>

| Ölçüt | **grf v0.1.0 (Saf Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Fark |
| --- | ---: | ---: | ---: |
| **Ayıklanmış ikili / kurulum boyutu** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, Latin + CJK yazı tipleri) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× daha küçük** |
| **Medyan soğuk başlangıç SVG (20 grafik)** | **6.64 ms** | **1,283.12 ms** | **188.5× daha hızlı** |
| **En yüksek RSS (medyan / maks.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× daha düşük** |
| **Toplu iş: tek sıcak süreçte 20 SVG** | **109.1 ms** (5.5 ms/grafik) | **9,151.2 ms** (persistent Chrome) | **83.9× daha hızlı** |
| **Toplam SVG kenar kesişimi (20 grafik)** | **60** (`58` via `grf lint`, Phase 1B'deki `298` değerinden düştü) | **54** | Dagre'nin %11 yakınında; **12/20** grafikte 0 kesişim |
| **Geometri lint hataları (20 grafik)** | **0** | n/a (lint motoru yok) | Deterministik doğrulama |
| **Doğrulanmış `--autofix` (15 dogfood vakası)** | **15 / 15** anlam korundu (**14 / 15** 0 soruna ulaştı) | n/a | Otonom ajanlar için tasarlandı |
| **Yerleşik temalar** | **4 ailede 22 ön ayar (tamamı WCAG AA) + iki renkten türetme** | 4 Mermaid themes | Kutusundan çıktığı haliyle tasarımcı kalitesi |

### Kanıtlar ve Sınırlar

- **Dürüst kesişim karşılaştırması:** Yoğun iki parçalı (bipartite) çatallanmalarda (`08_argo_workflows_tracing`: 39'a karşı 36) Dagre hâlâ bir adım öndedir; ancak `grf`'nin bileşik sınır kukla (border-dummy) sıralaması ve N/S/E/W çevre port yönlendiricisi toplam kesişimleri **%80** azaltmıştır (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **CJK alt kümesi dengesi:** Tam bir CJK yazı tipi 7–16 MB boyutundadır. `grf`, `< 2 MB` sınırında kalmak için SIL OFL lisanslı Liberation Sans (~73 KB) ve Noto Sans SC Common-2500 alt kümesini (~812 KB: 2.525 Han ideografı + 794 kana/sembol) gömer. Kapsanmayan nadir karakterler Doğu Asya Genişliği (EAW) metriklerine deterministik olarak geri döner veya `--font /path/to/font.ttc` ile harici yazı tipi verebilirsiniz. `--no-default-features` ile derleyerek **~1.02 MB** boyutunda ikili dosya elde edebilirsiniz.
- **Zamanlamaların kapsamı:** Soğuk başlangıçlar, Apple M5 Pro üzerinde grafik başına `grf` için 7 ve `mmdc` için 5 yeni süreç çalıştırmasının sırayla alınmış medyanlarıdır. Donanımınız ve diyagram karmanız mutlak milisaniyeleri değiştirir, ancak tarayıcı başlatma maliyetinden doğan iki büyüklük mertebesi farkı değiştirmez.

Yerelde yeniden üretmek için:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Mimari (`grf` Tarafından Render Edilmiştir)

Bu iş hattı diyagramı, **`grf --theme editorial`** ile yerleştirilip render edilmiş Mermaid kaynağıdır ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)); **0 lint sorunu ve 0 kenar kesişimi** içerir:

<div align="center">
<img src="../assets/pipeline.svg" alt="grf saf Rust mimarisi: Mermaid kaynağı → Ayrıştırıcı ve AST → Yazı tipi ve CJK metrikleri → Bileşik Sugiyama yerleşimi → Paylaşılan Sahne Grafiği → SVG, PNG, Sketch render araçları ile Geometri + WCAG Lint ve doğrulanmış otomatik düzeltme." width="820" />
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

- **Saf Rust bağımlılık ağacı:** `ttf-parser`, `tiny-skia`, `fdeflate` (sabit CRC32 ile doğrudan PNG kodlama), `serde`, `serde_json`. Sıfır C bağımlılığı.
- **Paylaşılan Sahne Grafiği:** SVG (`src/render/svg.rs`), CPU kenar yumuşatmalı PNG (`src/render/png.rs`) ve el çizimi sketch darbeleri (`src/render/sketch.rs`) tam olarak aynı `Scene` ve `FontSet` yapılarını kullanır.
- **Native == WASM determinizmi:** `grf` kütüphanesi **sıfır işletim sistemi, dosya sistemi, ağ veya sistem saati API'si** kullanır — tüm dosya G/Ç işlemleri CLI ikilisindedir. `HashMap` yineleme rastgeleliği yoktur; koordinatlar `0.01 px` hassasiyetine yuvarlanır.
- **Bileşik yerleşim motoru:** Aynı yönlü alt graf ağaçlarının sınır/boşluk kuklalarıyla düzleştirilmesi (`src/layout/compound.rs`), zincir ağırlıklı döngü eleme (`dag.rs`), sıkı orman ağ simpleks sıkıştırması (`rank.rs`), laminar ağırlık merkezi/medyan taramaları + Fenwick kesişim sayımı (`order.rs`) ve düzlemsel boşluk parkuru çevre yönlendirmesi (`route.rs`).

### Desteklenen Mermaid Sözdizimi

- **Başlıklar ve yönler:** `TB`, `TD`, `BT`, `LR`, `RL` yönleriyle `flowchart` / `graph`.
- **14 düğüm şekli:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]` ve yalın kimlikler.
- **Alt graflar:** İç içe `subgraph id [Title]`, `direction` geçersiz kılmaları, ileri referanslar, küme kimliklerine/kimliklerinden kenarlar, kümeler arası sınır portları.
- **Kenarlar ve etiketler:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, satır içi etiketler (`-->|Yes|`, `-.retry.->`, `--UART-->`), zincirler, `A & B --> C & D` grupları, `<br/>` ve `\n`, HTML/Mermaid varlıkları, CJK + Latin karma tipografi.
- **Biçimlendirme ve yapılandırma:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` ve `grf` uzantıları (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI / Kütüphane / WASM / MCP Başvurusu

### CLI Komutları

| Komut | Amaç |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Bağımsız SVG veya yüksek DPI PNG render et |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Tek süreçte birden çok diyagramı toplu render et (yazı tipleri bir kez ayrıştırılır) |
| `grf lint <in.mmd> [--format text\|json]` | 15 geometri, okunabilirlik ve WCAG kuralının tamamını çalıştır |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Doğrulanmış, anlamı koruyan düzeltmeleri önizle veya uygula |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Aday diyagramın düğüm, etiket ve kenarları birebir koruduğunu kanıtla |
| `grf themes` | 22 ön ayarı, takma adları, modları ve ölçülen WCAG kontrast oranlarını listele |
| `grf mcp` | `tokio` gerektirmeyen stdio JSON-RPC 2.0 MCP sunucusunu başlat (4 araç) |
| `grf doctor [--verify-handshake]` | İkili dosyayı, yazı tiplerini, istemci yapılandırmasını ve canlı MCP el sıkışmasını denetle |

### Rust Kütüphanesi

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

`grf` sandığı (crate), `wasm32-unknown-unknown` hedefine sorunsuz derlenir (`cargo check --target wasm32-unknown-unknown --lib`). Yazı tipi baytları `FontSet::with_font_bytes(...)` ile açıkça iletildiği ve sketch darbeleri deterministik olarak tohumlandığı için tarayıcı WASM'ı, yerel CLI ile **bayt bazında tamamen aynı SVG ve PNG çıktısını** üretir.

### MCP ve Ajan Becerisi (Skill)

`grf mcp`, **4 odaklı araç** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`) ile yerleşik `initialize.instructions` ve `grf://skill/SKILL.md` kaynağını sunar — böylece ajanlar koordinat tahmin etmek zorunda kalmadan diyagramları render eder, tanılar ve onarır:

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

Tam protokol ve istemci kurulum rehberi için **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** ve **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)** belgelerini okuyun.

---

<a name="roadmap"></a>
## Yol Haritası

- [x] **Faz 1 — Çekirdek motor ve 20 depoluk derlem:** Mermaid ayrıştırıcı, Sugiyama yerleşimi, SVG/PNG render araçları, gömülü Latin + CJK yazı tipleri, 8 geometri lint kuralı (`< 2 MB` ikili).
- [x] **Faz 2 — Bileşik yerleşim, 22 tema ve doğrulanmış `--autofix`:** Düzleştirilmiş bileşik sıralama + çevre portları (`298 → 60` kesişim), WCAG `low_contrast` dahil 15 lint kuralı, 4 ailede 22 ön ayar, deterministik sketch motoru, `15/15` anlam koruyan otomatik düzeltme, MCP + Ajan Becerisi.
- [ ] **Faz 3 — Daha geniş Mermaid diyagram türleri:** Sırada aynı yazı tipi metriklerini, tema motorunu, sahne grafiğini ve lint hattını yeniden kullanan Sıra (Sequence) ve Varlık-İlişki (ER) diyagramları var.
- [ ] **Genişletilmiş akış şeması kapsamı:** `flowchart-elk` alt kümesi, Markdown dize etiketleri, SVG çıktısında etkileşimli `click` bağlantıları ve isteğe bağlı WOFF2 sıkıştırmalı genişletilmiş CJK yazı tipi özelliği.
- [ ] **Paketleme ve ekosistem:** Yayınlanmış npm/WASM sarmalayıcısı, daha sıkı yoğun iki-parçalı çatallanma yönlendirmesi (`08_argo`) ve seviye aralığı boyutlandırması sırasında etiket koridoru rezervasyonu.

---

<a name="languages"></a>
## Diller

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · **Türkçe** · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Lisans

**MIT OR Apache-2.0** kapsamında çift lisanslıdır — [`LICENSE-MIT`](../../LICENSE-MIT) ve [`LICENSE-APACHE`](../../LICENSE-APACHE) dosyalarına bakın. Paketlenmiş yazı tipleri (Liberation Sans ve Noto Sans SC alt kümesi) SIL OFL 1.1 lisanslıdır ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
