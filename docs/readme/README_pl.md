<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · **Polski** · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: układanie, renderowanie i lint Mermaid w czystym języku Rust

Silnik układania schematów blokowych Mermaid, renderowania SVG/PNG i lintowania geometrii + WCAG w czystym języku Rust, bez GPU, o rozmiarze `< 2 MB` — **188× szybszy** i **192×–223× mniejszy** niż `mermaid-cli` (Chromium), z **22 motywami klasy projektowej** i zweryfikowanym **`--autofix`** dla agentów AI.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Oficjalna strona](https://qybaihe.github.io/grf/) · [Interaktywna przeglądarka motywów](https://qybaihe.github.io/grf/#themes) · [Przewodnik po Agentach i MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Raport z testów wydajności](../../benches/RESULTS.md)**

[Szybki start](#quick-start) · [Galeria motywów](#theme-gallery) · [Lint i Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architektura](#architecture) · [CLI / WASM / MCP](#reference) · [Plan rozwoju](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Ten sam schemat blokowy Mermaid renderowany przez grf z naprzemiennymi motywami editorial, sketch, tokyo-night i cjk-ink — w pełni deterministycznie, w czystym języku Rust i bez Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Szybki start

Gdy `grf` znajduje się w `PATH`, wyrenderuj z **katalogu głównego repozytorium** dołączony [przepływ logowania](../../examples/login_flow.mmd) lub [chiński szablon zatwierdzania](../../examples/themes/cjk_approval_flow.mmd):

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` parsuje Mermaid bezpośrednio w Ruście, mierzy rzeczywistą szerokość glifów (w tym łamanie wierszy CJK z uwzględnieniem słów), wykonuje złożone układanie Sugiyamy z routingiem przez porty obwodowe i generuje samodzielny SVG lub wygładzany PNG z jednego wspólnego grafu sceny. **Bez Chromium, bez Node.js, bez bibliotek C i bez GPU.**

Kody wyjścia: `0` = sukces / brak błędów lintu · `1` = błędy geometrii lub rozbieżność semantyczna · `2` = błąd parsowania, wejścia/wyjścia lub użycia CLI.

<a name="install"></a>
### Instalacja

**Jednozdaniowy prompt dla Twojego agenta AI** (wklej do Claude Code, Codex, Cursor, Kimi Code lub Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Jednoliniowa konfiguracja w terminalu** (bezwzględna weryfikacja SHA-256 z GitHub Releases):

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

Możesz też pobrać gotowy plik binarny z [Releases](https://github.com/qybaihe/grf/releases), zainstalować z crates.io albo zbudować ze źródeł stabilną wersją Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galeria motywów: 4 rodziny, 22 presetów WCAG AA

Każdy preset przechodzi wbudowany **kontrakt kontrastu WCAG 2.x AA** (tekst węzłów i etykiet krawędzi **≥ 4.5:1**, obramowania i łączniki **≥ 3.0:1**). Odręczne pociągnięcia używają czysto-rustowego hasha ziarna SplitMix64 + FNV-1a, dzięki czemu **wyniki natywne i `wasm32-unknown-unknown` są identyczne bajt w bajt**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Cztery rodziny motywów grf — Editorial & Minimal, Developer IDE, Material & Sketch oraz CJK / Chinese — wyrenderowane na prawdziwych szablonach schematów." width="960" />
</div>

| Rodzina | Presety (kanoniczne nazwy) | Najważniejsze cechy projektu |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Klasyczny lawendowy Mermaid; szwajcarski papier i tusz z pojedynczym akcentem przypalonej mandarynki `#bf4520`; neutralne tony Notion/Linear; skala szarości przyjazna drukowi; semantyczne pastele bezpieczne dla daltonistów |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Wywiedzione z dwóch kolorów przez `Theme::from_bg_fg(bg, fg, opts)` z mieszaniem linear/sRGB i automatyczną dolną granicą kontrastu WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Odręczne podwójne pociągnięcia na ciepłym papierze z wypełnieniami `solid`/`hachure`/`zigzag`; tablica kredowa; niebieski schemat techniczny z cyjanową siatką; fosforowy terminal D2 |
| **CJK / Chiński** | `cjk-editorial`, `cjk-ink` | Łamanie wierszy chińskiego według słów z regułami kinsoku, interlinia `1.52×–1.58×`, hojne wcięcia wewnętrzne, tusz pędzla na papierze ryżowym i cynobrowa czerwień pieczęci |

Wszystkie dawne nazwy (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` itd.) nadal działają jako aliasy. Uruchom `grf themes`, aby zobaczyć rodzinę, aliasy, tryb jasny/ciemny i zmierzone współczynniki kontrastu każdego motywu.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Odkryj wszystkie 22 presety w **[Interaktywnej przeglądarce motywów](https://qybaihe.github.io/grf/#themes)**, samodzielnej galerii [`benches/themes_gallery.html`](../../benches/themes_gallery.html) lub zestawieniach rodzin ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint geometrii + WCAG i zweryfikowany `--autofix`

Agenty AI świetnie piszą składnię Mermaid, ale nie widzą nakładających się etykiet, zgniecionych rombów, skrajnych proporcji ani nieczytelnego kontrastu. `grf lint` zamyka tę pętlę dzięki **15 deterministycznym regułom**, ustrukturyzowanej diagnostyce JSON z konkretnymi wskazówkami `fix.action` oraz **`--autofix` zachowującym semantykę**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Przed i po grf lint --autofix: 4 błędy text_overflow i proporcje 0.23:1 zmieniają się w 0 problemów i zbalansowany układ 1.28:1 z zachowaniem dokładnej semantyki." width="960" />
</div>

| Reguła | Waga | Co wykrywa |
| --- | --- | --- |
| `node_overlap` | `error` | Kolizja wypukłych wielokątów węzłów |
| `text_overflow` | `error` | Ramka otaczająca etykiety wystająca poza wnętrze kształtu |
| `edge_node_collision` | `error` | Poprowadzony odcinek krawędzi przecinający niepowiązany węzeł |
| `edge_crossing` | `warning` | Prawdziwe poprzeczne przecięcia krawędzi (z wyłączeniem korytarzy wachlarzowych wspólnych portów) |
| `edge_overlap` | `info` | Niepowiązane krawędzie dzielące współliniowy segment kanału |
| `edge_label_overlap` | `warning` | Etykieta krawędzi kolidująca z kształtami, tytułami klastrów, krawędziami lub innymi etykietami (podaje dokładne cele odstępów w px) |
| `edge_cluster_title_collision` | `warning` | Poprowadzona krawędź przechodząca przez tytuł podgrafu |
| `subgraph_overlap` | `error` / `info` | Dziecko poza klastrem, nakładanie się klastrów sąsiednich lub zbyt szeroki tytuł klastra |
| `aspect_ratio` | `info` | Skrajny stosunek szerokości do wysokości, potwierdzony symulacją zmiany kierunku w pamięci (lub wskazówka zwinięcia wężem) |
| `awkward_line_break` | `info` | Automatyczne zawijanie wiersza przecinające słowo ASCII, URL, liczbę lub identyfikator w połowie |
| `disconnected_components` | `info` | Niezbalansowane, rozłączone komponenty-wyspy |
| `canvas_void` | `info` | Mała wyspa obok głębokiego głównego przepływu pozostawiająca puste ćwiartki płótna |
| `excessive_spacing` | `warning` / `info` | Przesadnie rozdmuchane nadpisania `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | Długi, wąski łańcuch (≥ 8 rang), który powinien zostać złożony w ortogonalne etapy |
| `low_contrast` | `warning` | Naruszenia WCAG AA w aktywnym motywie oraz `style`/`classDef`/`linkStyle` (tekst `< 4.5:1`, obrysy `< 3.0:1`), z propozycją `suggested_color` zachowującą odcień |

### Strażnik semantyki (żadnych oszukańczych poprawek)

Każda kandydacka transformacja `--autofix` jest aplikowana do źródła, ponownie parsowana, układana i lintowana w pamięci — i zatwierdzana **tylko wtedy, gdy**:
1. **Zachowuje dokładną semantykę** (`grf::semantics`): identyczny zbiór ID węzłów, znakowo zgodne widoczne etykiety po normalizacji białych znaków/`<br/>` (bez wstawiania spacji do URL-i/identyfikatorów, bezspacjowe łamanie CJK), identyczny multizbiór skierowanych krawędzi i etykiet, **zero nadużywania niewidzialnych krawędzi `~~~`**.
2. Nie wprowadza **żadnych nowych błędów, ostrzeżeń ani przecięć** i ściśle poprawia docelowy problem.

Weryfikuj diagramy edytowane ręcznie lub przez agenta w dowolnym momencie:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Pełną ocenę **15 / 15** samodzielnego `--autofix` oraz ślepe badanie **6 / 6** subagentów znajdziesz w [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark wobec `mermaid-cli` (20 prawdziwych repozytoriów open-source)

Pomiary wykonano na **20 złożonych schematach blokowych Mermaid wyodrębnionych dosłownie z 20 repozytoriów open-source na liberalnych licencjach** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V i inne). Metodologia, wyniki dla każdego wykresu i audyty wizualne: [`benches/RESULTS.md`](../../benches/RESULTS.md) oraz [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Porównanie grf i mermaid-cli pod względem opóźnienia zimnego startu, rozmiaru instalacji, szczytowego RSS, przecięć krawędzi i skuteczności zweryfikowanego autofix." width="960" />
</div>

| Metryka | **grf v0.1.0 (Czysty Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Różnica |
| --- | ---: | ---: | ---: |
| **Plik binarny po strip / rozmiar instalacji** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, czcionki Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× mniejszy** |
| **Mediana zimnego startu SVG (20 wykresów)** | **6.64 ms** | **1,283.12 ms** | **188.5× szybszy** |
| **Szczytowy RSS (mediana / maks.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× niższy** |
| **Wsadowo: 20 SVG w jednym rozgrzanym procesie** | **109.1 ms** (5.5 ms/wykres) | **9,151.2 ms** (persistent Chrome) | **83.9× szybszy** |
| **Łączna liczba przecięć krawędzi SVG (20 wykresów)** | **60** (`58` via `grf lint`, spadek z `298` w Phase 1B) | **54** | W granicach 11% od Dagre; **12/20** wykresów bez przecięć |
| **Błędy lintu geometrii (20 wykresów)** | **0** | n/a (brak silnika lintu) | Deterministyczna weryfikacja |
| **Zweryfikowany `--autofix` (15 przypadków dogfood)** | **15 / 15** z zachowaniem semantyki (**14 / 15** osiąga 0 problemów) | n/a | Zbudowany dla autonomicznych agentów |
| **Wbudowane motywy** | **22 presety w 4 rodzinach (wszystkie WCAG AA) + derywacja dwukolorowa** | 4 Mermaid themes | Jakość projektowa od razu po instalacji |

### Dowody i ograniczenia

- **Uczciwe porównanie przecięć:** Dagre nadal nieznacznie wygrywa przy gęstych dwudzielnych rozgałęzieniach (`08_argo_workflows_tracing`: 39 wobec 36), podczas gdy złożone porządkowanie z węzłami fikcyjnymi obramowania i router portów obwodowych N/S/E/W w `grf` zmniejszyły liczbę przecięć w korpusie o **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Kompromis podzbioru CJK:** Pełna czcionka CJK zajmuje 7–16 MB. Aby zmieścić się poniżej `< 2 MB`, `grf` osadza Liberation Sans (~73 KB) oraz podzbiór Noto Sans SC Common-2500 (~812 KB: 2525 znaków Han + 794 kana/symbole) na licencji SIL OFL. Rzadkie znaki deterministycznie wracają do metryk East Asian Width (EAW) albo można podać `--font /path/to/font.ttc`. Budowa z `--no-default-features` daje plik binarny o rozmiarze **~1.02 MB**.
- **Zakres pomiarów czasu:** Zimne starty to mediany z 7 (`grf`) i 5 (`mmdc`) przeplatanych uruchomień w nowych procesach na wykres na komputerze Apple M5 Pro. Twój sprzęt i zestaw diagramów zmienią bezwzględne milisekundy, ale nie różnicę dwóch rzędów wielkości wynikającą z kosztu uruchomienia przeglądarki.

Odtworzenie lokalnie:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architektura (wyrenderowana przez samego `grf`)

Ten diagram potoku to źródło Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) ułożone i wyrenderowane przez **`grf --theme editorial`**, z **0 problemami lintu i 0 przecięciami krawędzi**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Architektura grf w czystym języku Rust: źródło Mermaid → Parser i AST → Metryki czcionek i CJK → Złożone układanie Sugiyamy → Wspólny graf sceny → Renderery SVG, PNG, Sketch oraz Lint geometrii + WCAG ze zweryfikowanym autofix." width="820" />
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

- **Drzewo zależności w czystym języku Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (bezpośrednie kodowanie PNG ze stałą tablicą CRC32), `serde`, `serde_json`. Zero zależności od C.
- **Wspólny graf sceny:** SVG (`src/render/svg.rs`), wygładzany na CPU PNG (`src/render/png.rs`) i odręczne pociągnięcia sketch (`src/render/sketch.rs`) korzystają z dokładnie tej samej `Scene` i `FontSet`.
- **Determinizm Natywny == WASM:** Biblioteka `grf` **nie korzysta z żadnych API systemu operacyjnego, systemu plików, sieci ani zegara systemowego** — całe wejście/wyjście plików znajduje się w CLI. Brak losowości kolejności iteracji `HashMap`; współrzędne są zaokrąglane do `0.01 px`.
- **Silnik złożonego układania:** Spłaszczanie drzew podgrafów o tym samym kierunku z węzłami fikcyjnymi obramowania/odstępu (`src/layout/compound.rs`), przesiewanie cykli ważone łańcuchem (`dag.rs`), kompaktowanie sympleksem sieciowym na ciasnym lesie (`rank.rs`), laminarne przebiegi barycentrum/mediany + zliczanie przecięć drzewem Fenwicka (`order.rs`) oraz planarny routing obwodowy po ścieżkach szczelin (`route.rs`).

### Obsługiwana składnia Mermaid

- **Nagłówki i kierunki:** `flowchart` / `graph` z `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 kształtów węzłów:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]` oraz zwykłe ID.
- **Podgrafy:** Zagnieżdżone `subgraph id [Title]`, nadpisania `direction`, referencje w przód, krawędzie do/z ID klastrów, porty brzegowe świadome klastrów.
- **Krawędzie i etykiety:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, etykiety inline (`-->|Yes|`, `-.retry.->`, `--UART-->`), łańcuchy, grupy `A & B --> C & D`, `<br/>` i `\n`, encje HTML/Mermaid, mieszana typografia CJK + łacińska.
- **Style i konfiguracja:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` oraz rozszerzenia `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Dokumentacja CLI / Biblioteki / WASM / MCP

### Polecenia CLI

| Polecenie | Przeznaczenie |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Renderowanie samodzielnego SVG lub PNG o wysokim DPI |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Renderowanie wielu diagramów w jednym procesie (czcionki parsowane raz) |
| `grf lint <in.mmd> [--format text\|json]` | Uruchomienie wszystkich 15 reguł geometrii, czytelności i WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Podgląd lub zastosowanie zweryfikowanych poprawek zachowujących semantykę |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Dowód, że kandydat zachowuje dokładne węzły, etykiety i krawędzie |
| `grf themes` | Lista 22 presetów, aliasów, trybów i zmierzonych współczynników kontrastu WCAG |
| `grf mcp` | Uruchomienie serwera MCP stdio JSON-RPC 2.0 bez `tokio` (4 narzędzia) |
| `grf doctor [--verify-handshake]` | Sprawdzenie pliku binarnego, czcionek, konfiguracji klienta i żywego uzgadniania MCP |

### Biblioteka Rust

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

Skrzynka (crate) `grf` kompiluje się czysto do `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Ponieważ bajty czcionek są przekazywane jawnie przez `FontSet::with_font_bytes(...)`, a pociągnięcia sketch mają deterministyczne ziarno, WASM w przeglądarce generuje **wyniki SVG i PNG identyczne bajt po bajcie** z natywnym CLI.

### MCP i Agent Skill

`grf mcp` udostępnia **4 skupione narzędzia** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), wbudowane `initialize.instructions` oraz zasób `grf://skill/SKILL.md` — dzięki czemu agenty renderują, diagnozują i naprawiają diagramy bez zgadywania współrzędnych:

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

Pełny przewodnik po protokole i konfiguracji klientów znajdziesz w **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** oraz **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Plan rozwoju

- [x] **Faza 1 — Silnik rdzenny i korpus 20 repozytoriów:** parser Mermaid, układanie Sugiyamy, renderery SVG/PNG, osadzone czcionki Latin + CJK, 8 reguł lintu geometrii (binarium `< 2 MB`).
- [x] **Faza 2 — Złożone układanie, 22 motywy i zweryfikowany `--autofix`:** spłaszczone porządkowanie złożone + porty obwodowe (`298 → 60` przecięć), 15 reguł lintu w tym WCAG `low_contrast`, 22 presety w 4 rodzinach, deterministyczny silnik sketch, autofix `15/15` z zachowaniem semantyki, MCP + Agent Skill.
- [ ] **Faza 3 — Więcej typów diagramów Mermaid:** kolejne są diagramy sekwencji (Sequence) oraz związków encji (ER), ponownie wykorzystujące te same metryki czcionek, silnik motywów, graf sceny i potok lintu.
- [ ] **Rozszerzona obsługa schematów blokowych:** podzbiór `flowchart-elk`, etykiety w łańcuchach Markdown, interaktywne linki `click` w wyjściu SVG oraz opcjonalna funkcja rozszerzonej czcionki CJK skompresowanej WOFF2.
- [ ] **Pakietowanie i ekosystem:** publikacja opakowania npm/WASM, ciaśniejszy routing gęstych rozgałęzień dwudzielnych (`08_argo`) oraz rezerwowanie korytarzy etykiet podczas wymiarowania odstępów między rangami.

---

<a name="languages"></a>
## Języki

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · **Polski** · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Licencja

Podwójna licencja **MIT OR Apache-2.0** — zobacz [`LICENSE-MIT`](../../LICENSE-MIT) oraz [`LICENSE-APACHE`](../../LICENSE-APACHE). Dołączone czcionki (Liberation Sans i podzbiór Noto Sans SC) są objęte licencją SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
