<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · **Română**

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: aranjare, randare și lint Mermaid în Rust pur

Motor de aranjare a diagramelor de flux Mermaid, randare SVG/PNG și lint geometric + WCAG în Rust pur, fără GPU, de `< 2 MB` — de **188× mai rapid** și de **192×–223× mai mic** decât `mermaid-cli` (Chromium), cu **22 de teme de calitate profesională** și **`--autofix`** verificat pentru agenții IA.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Site oficial](https://qybaihe.github.io/grf/) · [Explorator interactiv de teme](https://qybaihe.github.io/grf/#themes) · [Ghid pentru Agenți și MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Raport de benchmark](../../benches/RESULTS.md)**

[Pornire rapidă](#quick-start) · [Galerie de teme](#theme-gallery) · [Lint și Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Arhitectură](#architecture) · [CLI / WASM / MCP](#reference) · [Foaie de parcurs](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Aceeași diagramă de flux Mermaid randată de grf prin rotația temelor editorial, sketch, tokyo-night și cjk-ink — deterministic, în Rust pur și fără Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Pornire rapidă

Cu `grf` în `PATH`, randează [fluxul de autentificare](../../examples/login_flow.mmd) sau [șablonul chinezesc de aprobare](../../examples/themes/cjk_approval_flow.mmd) incluse, din **rădăcina depozitului**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` analizează Mermaid direct în Rust, măsoară avansul real al glifelor (inclusiv împărțirea pe rânduri CJK la nivel de cuvânt), execută o aranjare Sugiyama compusă cu rutare prin porturi perimetrale și emite SVG autonom sau PNG cu antialiasing dintr-un singur graf de scenă partajat. **Fără Chromium, fără Node.js, fără biblioteci C și fără GPU.**

Coduri de ieșire: `0` = succes / fără erori de lint · `1` = erori de lint geometric sau neconcordanță semantică · `2` = eroare de parsare, I/O sau utilizare CLI.

<a name="install"></a>
### Instalare

**Prompt într-o singură frază pentru agentul tău IA** (lipește-l în Claude Code, Codex, Cursor, Kimi Code sau Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Configurare dintr-o singură linie în terminal** (verificare SHA-256 obligatorie din GitHub Releases):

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

Sau descarcă un binar precompilat din [Releases](https://github.com/qybaihe/grf/releases), instalează de pe crates.io ori compilează din sursă cu Rust stabil:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galerie de teme: 4 familii, 22 de presetări WCAG AA

Fiecare presetare trece un **contract integrat de contrast WCAG 2.x AA** (textul nodurilor și al etichetelor muchiilor **≥ 4.5:1**, chenarele și conectorii **≥ 3.0:1**). Traseele desenate de mână folosesc un hash de sămânță SplitMix64 + FNV-1a în Rust pur, astfel încât **ieșirile native și `wasm32-unknown-unknown` sunt identice octet cu octet**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Cele patru familii de teme grf — Editorial & Minimal, Developer IDE, Material & Sketch și CJK / Chinese — randate pe șabloane reale de diagrame de flux." width="960" />
</div>

| Familie | Presetări (nume canonice) | Puncte forte de design |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Lavanda clasică Mermaid; hârtie și cerneală elvețiene cu un singur accent mandarină arsă `#bf4520`; tonuri neutre în stil Notion/Linear; tonuri de gri prietenoase cu tipărirea; pasteluri semantice sigure pentru daltonism |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Derivate din două culori prin `Theme::from_bg_fg(bg, fg, opts)` cu amestec linear/sRGB și prag minim automat de contrast WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Trasee duble de mână pe hârtie caldă cu umpleri `solid`/`hachure`/`zigzag`; tablă cu cretă; plan tehnic cu grilă cyan; terminal D2 cu fosfor |
| **CJK / Chineză** | `cjk-editorial`, `cjk-ink` | Împărțire pe rânduri a textului chinezesc pe cuvinte cu reguli kinsoku, înălțime de rând `1.52×–1.58×`, spațiere interioară generoasă, tuș de pensulă pe hârtie de orez și roșu cinabru de sigiliu |

Toate denumirile vechi (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` etc.) continuă să funcționeze ca aliasuri. Rulează `grf themes` pentru a vedea familia, aliasurile, modul luminos/întunecat și rapoartele de contrast măsurate pentru fiecare temă.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Explorează toate cele 22 de presetări în **[Exploratorul interactiv de teme](https://qybaihe.github.io/grf/#themes)**, galeria autonomă [`benches/themes_gallery.html`](../../benches/themes_gallery.html) sau planșele pe familii ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint geometric + WCAG și `--autofix` verificat

Agenții IA de programare scriu excelent sintaxa Mermaid, dar nu observă etichetele suprapuse, romburile strivite, proporțiile extreme și contrastul ilizibil. `grf lint` închide această buclă cu **15 reguli deterministe**, diagnostice JSON structurate cu sugestii concrete `fix.action` și un **`--autofix` care păstrează semantica**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Înainte și după grf lint --autofix: 4 erori text_overflow și un raport de aspect de 0.23:1 devin 0 probleme și o aranjare echilibrată 1.28:1, cu semantica exact păstrată." width="960" />
</div>

| Regulă | Severitate | Ce detectează |
| --- | --- | --- |
| `node_overlap` | `error` | Coliziune între poligoanele convexe ale nodurilor |
| `text_overflow` | `error` | Chenarul etichetei iese în afara interiorului formei |
| `edge_node_collision` | `error` | Segmentul de muchie rutat taie un nod fără legătură |
| `edge_crossing` | `warning` | Intersecții transversale reale între muchii (exclud coridoarele în evantai ale porturilor partajate) |
| `edge_overlap` | `info` | Muchii independente ce împart un segment coliniar rutat |
| `edge_label_overlap` | `warning` | Eticheta muchiei se suprapune cu forme, titluri de clustere, muchii sau alte etichete (emite ținte exacte de spațiere în px) |
| `edge_cluster_title_collision` | `warning` | Muchie rutată ce trece prin titlul unui subgraf |
| `subgraph_overlap` | `error` / `info` | Copil în afara clusterului, suprapunere între clustere surori sau titlu de cluster prea lat |
| `aspect_ratio` | `info` | Raport de aspect extrem, validat prin simularea în memorie a schimbării direcției (sau sugestie de pliere în șarpe) |
| `awkward_line_break` | `info` | Întrerupere automată de rând ce taie la jumătate un cuvânt ASCII, URL, număr sau identificator |
| `disconnected_components` | `info` | Componente-insulă deconectate și dezechilibrate |
| `canvas_void` | `info` | Insulă mică lângă un flux principal adânc, lăsând cadrane goale pe pânză |
| `excessive_spacing` | `warning` / `info` | Suprascrieri `nodeSpacing` / `rankSpacing` excesiv de umflate |
| `deep_chain_ranks` | `info` | Lanț lung și îngust (≥ 8 ranguri) care ar trebui pliat în etape ortogonale |
| `low_contrast` | `warning` | Încălcări WCAG AA în tema activă și în `style`/`classDef`/`linkStyle` (text `< 4.5:1`, contururi `< 3.0:1`), cu o `suggested_color` ce păstrează nuanța |

### Protecție semantică (fără corecții măsluite)

Fiecare transformare candidată `--autofix` este aplicată sursei, reparsată, rearanjată și verificată din nou în memorie, fiind aplicată definitiv **doar dacă**:
1. **Păstrează semantica exactă** (`grf::semantics`): același set de ID-uri de noduri, etichete vizibile identice caracter cu caracter după normalizarea spațiilor/`<br/>` (fără spații injectate în URL-uri/identificatori, despărțiri CJK fără spații), aceeași multimulțime de muchii orientate și etichete, **zero abuz de muchii invizibile `~~~`**.
2. Nu introduce **erori, avertismente sau intersecții noi** și îmbunătățește strict problema vizată.

Verifică oricând diagramele editate manual sau de un agent:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Vezi evaluarea completă **15 / 15** a `--autofix` autonom și studiul oarb **6 / 6** cu subagenți în [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark comparativ cu `mermaid-cli` (20 de depozite open-source reale)

Măsurat pe **20 de diagrame de flux Mermaid complexe, extrase ad litteram din 20 de depozite open-source cu licențe permisive** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V și altele). Metodologia, cifrele pe fiecare grafic și auditurile vizuale: [`benches/RESULTS.md`](../../benches/RESULTS.md) și [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf față de mermaid-cli în privința latenței la pornire la rece, dimensiunii instalării, RSS maxim, intersecțiilor de muchii și ratei de succes a autocorecției verificate." width="960" />
</div>

| Metrică | **grf v0.1.0 (Rust pur)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Diferență |
| --- | ---: | ---: | ---: |
| **Binar strippat / amprenta instalării** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, fonturi Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **De 192×–223× mai mic** |
| **Mediana pornirii la rece SVG (20 grafice)** | **6.64 ms** | **1,283.12 ms** | **De 188.5× mai rapid** |
| **RSS maxim (mediană / max.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **De 48.4× mai redus** |
| **Lot: 20 SVG-uri într-un singur proces încălzit** | **109.1 ms** (5.5 ms/grafic) | **9,151.2 ms** (persistent Chrome) | **De 83.9× mai rapid** |
| **Total intersecții de muchii SVG (20 grafice)** | **60** (`58` via `grf lint`, în scădere de la `298` în Phase 1B) | **54** | La sub 11% de Dagre; **12/20** grafice cu 0 intersecții |
| **Erori de lint geometric (20 grafice)** | **0** | n/a (fără motor de lint) | Verificare deterministică |
| **`--autofix` verificat (15 cazuri dogfood)** | **15 / 15** semantica păstrată (**14 / 15** ajung la 0 probleme) | n/a | Construit pentru agenți autonomi |
| **Teme integrate** | **22 de presetări în 4 familii (toate WCAG AA) + derivare bicoloră** | 4 Mermaid themes | Calitate de designer din prima |

### Dovezi și limite

- **Paritate onestă la intersecții:** Dagre încă întrece ușor `grf` la evantaiele bipartite dense (`08_argo_workflows_tracing`: 39 față de 36), în timp ce ordonarea compusă cu noduri fictive de margine și ruterul de porturi perimetrale N/S/E/W din `grf` au redus intersecțiile din corpus cu **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Compromisul subsetului CJK:** Un font CJK complet are 7–16 MB. Pentru a rămâne sub `< 2 MB`, `grf` încorporează Liberation Sans (~73 KB) și subsetul Noto Sans SC Common-2500 (~812 KB: 2.525 ideograme Han + 794 kana/simboluri) sub licența SIL OFL. Caracterele rare revin deterministic la metricile East Asian Width (EAW), sau poți transmite `--font /path/to/font.ttc`. Compilarea cu `--no-default-features` produce un binar de **~1.02 MB**.
- **Domeniul măsurătorilor:** Pornirile la rece sunt medianele a 7 (`grf`) și 5 (`mmdc`) rulări intercalate în procese noi per grafic pe un Apple M5 Pro. Hardware-ul și combinația ta de diagrame vor schimba milisecundele absolute, nu și diferența de două ordine de mărime cauzată de pornirea browserului.

Reproducere locală:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Arhitectură (randată de însuși `grf`)

Această diagramă de pipeline este cod sursă Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) aranjat și randat cu **`grf --theme editorial`**, cu **0 probleme de lint și 0 intersecții de muchii**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Arhitectura Rust pur grf: sursă Mermaid → Parser și AST → Metrici fonturi și CJK → Aranjare Sugiyama compusă → Graf de scenă partajat → Randere SVG, PNG, Sketch și Lint geometric + WCAG cu autofix verificat." width="820" />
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

- **Arbore de dependințe în Rust pur:** `ttf-parser`, `tiny-skia`, `fdeflate` (codare PNG directă cu tabel CRC32 constant), `serde`, `serde_json`. Zero dependințe C.
- **Graf de scenă partajat:** SVG (`src/render/svg.rs`), PNG cu antialiasing pe CPU (`src/render/png.rs`) și traseele de mână sketch (`src/render/sketch.rs`) consumă exact aceleași `Scene` și `FontSet`.
- **Determinism Nativ == WASM:** Biblioteca `grf` **nu folosește API-uri de OS, sistem de fișiere, rețea sau ceas de sistem** — tot I/O-ul pe fișiere se află în CLI. Fără aleatorism din ordinea de iterare a `HashMap`; coordonatele sunt rotunjite la `0.01 px`.
- **Motor de aranjare compusă:** Aplatizarea arborilor de subgrafuri cu aceeași direcție folosind noduri fictive de margine/distanțiere (`src/layout/compound.rs`), cerne de cicluri ponderată pe lanț (`dag.rs`), compactare simplex de rețea pe pădure tensionată (`rank.rs`), treceri laminare baricentru/mediană + numărarea intersecțiilor cu arbore Fenwick (`order.rs`) și rutare perimetrală planară pe piste de gol (`route.rs`).

### Sintaxa Mermaid suportată

- **Antete și direcții:** `flowchart` / `graph` cu `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 forme de nod:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, plus ID-uri simple.
- **Subgrafuri:** `subgraph id [Title]` imbricate, suprascrieri `direction`, referințe înainte, muchii către/de la ID-uri de clustere, porturi de margine conștiente de clustere.
- **Muchii și etichete:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, etichete inline (`-->|Yes|`, `-.retry.->`, `--UART-->`), lanțuri, grupuri `A & B --> C & D`, `<br/>` și `\n`, entități HTML/Mermaid, tipografie mixtă CJK + latină.
- **Stiluri și configurare:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` plus extensiile `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Referință CLI / Bibliotecă / WASM / MCP

### Comenzi CLI

| Comandă | Scop |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Randare SVG autonom sau PNG de înaltă densitate (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Randare multor diagrame într-un singur proces (parsează fonturile o singură dată) |
| `grf lint <in.mmd> [--format text\|json]` | Rularea tuturor celor 15 reguli de geometrie, lizibilitate și WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Previzualizare sau aplicare a corecțiilor verificate ce păstrează semantica |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Demonstrarea faptului că un candidat păstrează exact nodurile, etichetele și muchiile |
| `grf themes` | Listarea celor 22 de presetări, aliasuri, moduri și rapoarte de contrast WCAG măsurate |
| `grf mcp` | Pornirea serverului MCP stdio JSON-RPC 2.0 fără `tokio` (4 unelte) |
| `grf doctor [--verify-handshake]` | Verificarea binarului, fonturilor, configurației clientului și handshake-ului MCP live |

### Bibliotecă Rust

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

Crate-ul `grf` se compilează curat pentru `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Deoarece octeții fonturilor sunt transmiși explicit prin `FontSet::with_font_bytes(...)`, iar traseele sketch au sămânță deterministică, WASM-ul din browser produce **ieșiri SVG și PNG identice octet cu octet** cu CLI-ul nativ.

### MCP și Skill pentru agenți

`grf mcp` expune **4 unelte concentrate** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), plus `initialize.instructions` integrat și resursa `grf://skill/SKILL.md` — astfel agenții randează, diagnostichează și repară diagrame fără să ghicească coordonate:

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

Citește ghidul complet de protocol și configurare a clienților în **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** și **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Foaie de parcurs

- [x] **Faza 1 — Motorul de bază și corpusul de 20 de depozite:** parser Mermaid, aranjare Sugiyama, randere SVG/PNG, fonturi Latin + CJK încorporate, 8 reguli de lint geometric (binar `< 2 MB`).
- [x] **Faza 2 — Aranjare compusă, 22 de teme și `--autofix` verificat:** ordonare compusă aplatizată + porturi perimetrale (`298 → 60` intersecții), 15 reguli de lint inclusiv WCAG `low_contrast`, 22 de presetări în 4 familii, motor sketch deterministic, autocorecție `15/15` cu semantica păstrată, MCP + Agent Skill.
- [ ] **Faza 3 — Mai multe tipuri de diagrame Mermaid:** urmează diagramele de secvență și entitate-relație (ER), refolosind aceleași metrici de fonturi, motor de teme, graf de scenă și pipeline de lint.
- [ ] **Acoperire extinsă a diagramelor de flux:** subset `flowchart-elk`, etichete cu șiruri Markdown, linkuri `click` interactive în ieșirea SVG și funcție opțională de font CJK extins comprimat WOFF2.
- [ ] **Împachetare și ecosistem:** publicarea wrapperului npm/WASM, rutare mai compactă a evantaielor bipartite dense (`08_argo`) și rezervarea coridoarelor pentru etichete în timpul calculării spațiilor între ranguri.

---

<a name="languages"></a>
## Limbi

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · **Română**

<a name="license"></a>
## Licență

Dublu licențiat sub **MIT OR Apache-2.0** — vezi [`LICENSE-MIT`](../../LICENSE-MIT) și [`LICENSE-APACHE`](../../LICENSE-APACHE). Fonturile incluse (Liberation Sans și subsetul Noto Sans SC) sunt licențiate sub SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
