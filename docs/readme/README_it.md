<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · **Italiano** · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: layout, rendering e lint di Mermaid in puro Rust

Motore di layout per diagrammi di flusso Mermaid, renderer SVG/PNG e lint geometrico + WCAG in puro Rust, senza GPU e da `< 2 MB` — **188× più veloce** e **198×–223× più piccolo** di `mermaid-cli` (Chromium), con **22 temi di livello professionale** e **`--autofix`** verificato per agenti IA.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Sito ufficiale](https://qybaihe.github.io/grf/) · [Esploratore interattivo dei temi](https://qybaihe.github.io/grf/#themes) · [Guida ad Agenti e MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Report dei benchmark](../../benches/RESULTS.md)**

[Avvio rapido](#quick-start) · [Galleria dei temi](#theme-gallery) · [Lint e Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architettura](#architecture) · [CLI / WASM / MCP](#reference) · [Roadmap](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Lo stesso diagramma di flusso Mermaid renderizzato da grf alternando i temi editorial, sketch, tokyo-night e cjk-ink — in modo deterministico, in puro Rust e senza Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Avvio rapido

Con `grf` nel tuo `PATH`, renderizza il [flusso di accesso](../../examples/login_flow.mmd) o il [modello di approvazione cinese](../../examples/themes/cjk_approval_flow.mmd) inclusi dalla **radice del repository**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` analizza Mermaid direttamente in Rust, misura l'avanzamento reale dei glifi (incluso il ritorno a capo CJK consapevole delle parole), esegue un layout Sugiyama composto con instradamento su porte perimetrali ed emette SVG autonomi o PNG con antialiasing da un unico grafo di scena condiviso. **Niente Chromium, niente Node.js, nessuna libreria C, nessuna GPU.**

Codici di uscita: `0` = successo / nessun errore di lint · `1` = errori di lint geometrico o mancata corrispondenza semantica · `2` = errore di parsing, I/O o uso della CLI.

<a name="install"></a>
### Installazione

**Prompt di una frase per il tuo agente IA** (incollalo in Claude Code, Codex, Cursor, Kimi Code o Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Installazione in una riga di terminale** (verifica SHA-256 obbligatoria da GitHub Releases):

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

In alternativa scarica un binario precompilato da [Releases](https://github.com/qybaihe/grf/releases), installa da crates.io o compila dai sorgenti con Rust stabile:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galleria dei temi: 4 famiglie, 22 preset WCAG AA

Ogni preset supera un **contratto di contrasto WCAG 2.x AA** integrato (testo di nodi ed etichette degli archi **≥ 4.5:1**, bordi e connettori **≥ 3.0:1**). I tratti disegnati a mano usano un hash con seme SplitMix64 + FNV-1a in puro Rust, quindi **gli output nativi e `wasm32-unknown-unknown` sono identici byte per byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Le quattro famiglie di temi di grf — Editorial & Minimal, Developer IDE, Material & Sketch e CJK / Chinese — renderizzate su modelli reali di diagrammi di flusso." width="960" />
</div>

| Famiglia | Preset (nomi canonici) | Punti di forza del design |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Classico lavanda di Mermaid; carta e inchiostro svizzeri con un unico accento mandarino bruciato `#bf4520`; toni neutri stile Notion/Linear; scala di grigi adatta alla stampa; pastelli semantici accessibili ai daltonici |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Derivati da due colori tramite `Theme::from_bg_fg(bg, fg, opts)` con miscelazione linear/sRGB e soglia minima automatica di contrasto WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Doppi tratti a mano libera su carta calda con riempimenti `solid`/`hachure`/`zigzag`; lavagna a gesso; blueprint tecnico con griglia ciano; terminale D2 al fosforo |
| **CJK / Cinese** | `cjk-editorial`, `cjk-ink` | Ritorno a capo cinese per parola con regole kinsoku, interlinea `1.52×–1.58×`, spaziatura interna generosa, inchiostro a pennello su carta di riso e rosso cinabro da sigillo |

Tutti i vecchi nomi (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) continuano a funzionare come alias. Esegui `grf themes` per vedere famiglia, alias, modalità chiaro/scuro e rapporti di contrasto misurati di ogni tema.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Esplora tutti i 22 preset nell'**[Esploratore interattivo dei temi](https://qybaihe.github.io/grf/#themes)**, nella galleria autonoma [`benches/themes_gallery.html`](../../benches/themes_gallery.html) o nelle tavole per famiglia ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint geometrico + WCAG e `--autofix` verificato

Gli agenti di coding IA scrivono bene la sintassi Mermaid, ma non vedono etichette sovrapposte, rombi schiacciati, proporzioni estreme e contrasti illeggibili. `grf lint` chiude questo ciclo con **15 regole deterministiche**, diagnostica JSON strutturata con suggerimenti `fix.action` concreti e un **`--autofix` che preserva la semantica**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Prima e dopo grf lint --autofix: 4 errori text_overflow e un rapporto d'aspetto di 0.23:1 diventano 0 problemi e un layout equilibrato 1.28:1 con semantica perfettamente preservata." width="960" />
</div>

| Regola | Gravità | Cosa rileva |
| --- | --- | --- |
| `node_overlap` | `error` | Collisione tra poligoni convessi dei nodi |
| `text_overflow` | `error` | Riquadro di delimitazione dell'etichetta che fuoriesce dall'interno della forma |
| `edge_node_collision` | `error` | Segmento di arco instradato che taglia un nodo non correlato |
| `edge_crossing` | `warning` | Vere intersezioni trasversali tra archi (esclusi i corridoi a ventaglio su porte condivise) |
| `edge_overlap` | `info` | Archi indipendenti che condividono un segmento di canale collineare |
| `edge_label_overlap` | `warning` | Etichetta d'arco in collisione con forme, titoli di cluster, archi o altre etichette (emette obiettivi esatti di spaziatura in px) |
| `edge_cluster_title_collision` | `warning` | Arco instradato che attraversa il titolo di un sottografo |
| `subgraph_overlap` | `error` / `info` | Nodo figlio fuori dal cluster, sovrapposizione di cluster fratelli o titolo del cluster troppo largo |
| `aspect_ratio` | `info` | Rapporto d'aspetto estremo, validato simulando in memoria l'inversione di direzione (o suggerendo una piegatura a serpente) |
| `awkward_line_break` | `info` | Ritorno a capo automatico che spezza a metà una parola ASCII, un URL, un numero o un identificatore |
| `disconnected_components` | `info` | Componenti a isola disconnesse e sbilanciate |
| `canvas_void` | `info` | Piccola isola accanto a un flusso principale profondo che lascia quadranti vuoti sulla tela |
| `excessive_spacing` | `warning` / `info` | Override di `nodeSpacing` / `rankSpacing` eccessivamente gonfiati |
| `deep_chain_ranks` | `info` | Catena lunga e stretta (≥ 8 livelli) che dovrebbe essere ripiegata in fasi ortogonali |
| `low_contrast` | `warning` | Violazioni WCAG AA sul tema attivo e su `style`/`classDef`/`linkStyle` (testo `< 4.5:1`, tratti `< 3.0:1`), con un `suggested_color` che mantiene la tonalità |

### Protezione semantica (niente correzioni furbesche)

Ogni trasformazione candidata di `--autofix` viene applicata al sorgente, rianalizzata, ridisposta e riesaminata dal lint in memoria, ed è confermata **solo se**:
1. **Preserva la semantica esatta** (`grf::semantics`): insieme identico di ID dei nodi, etichette visibili identiche carattere per carattere dopo la normalizzazione di spazi/`<br/>` (nessuno spazio iniettato in URL/identificatori, ritorni a capo CJK senza spazi), identico multiinsieme di archi orientati ed etichette, **zero uso illecito di archi invisibili `~~~`**.
2. Non introduce **nuovi errori, avvisi o incroci**, e migliora strettamente il problema mirato.

Verifica in qualsiasi momento i diagrammi modificati a mano o da un agente:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Consulta la valutazione completa **15 / 15** di `--autofix` autonomo e lo studio in cieco **6 / 6** con sub-agenti in [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark contro `mermaid-cli` (20 repository open source reali)

Misurato su **20 diagrammi di flusso Mermaid complessi estratti letteralmente da 20 repository open source con licenze permissive** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V e altri). Metodologia, dati per singolo grafico e verifiche visive: [`benches/RESULTS.md`](../../benches/RESULTS.md) e [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Confronto tra grf e mermaid-cli su latenza ad avvio a freddo, dimensione d'installazione, RSS di picco, incroci degli archi e tasso di successo dell'autofix verificato." width="960" />
</div>

| Metrica | **grf v0.1.0 (Puro Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Differenza |
| --- | ---: | ---: | ---: |
| **Binario strippato / impronta d'installazione** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, font Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× più piccolo** |
| **Mediana avvio a freddo SVG (20 grafici)** | **6.64 ms** | **1,283.12 ms** | **188.5× più veloce** |
| **RSS di picco (mediana / max)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× inferiore** |
| **Batch: 20 SVG in un singolo processo caldo** | **109.1 ms** (5.5 ms/grafico) | **9,151.2 ms** (persistent Chrome) | **83.9× più veloce** |
| **Incroci totali degli archi SVG (20 grafici)** | **60** (`58` via `grf lint`, in calo da `298` della Phase 1B) | **54** | Entro l'11% da Dagre; **12/20** grafici con 0 incroci |
| **Errori di lint geometrico (20 grafici)** | **0** | n/a (nessun motore di lint) | Verifica deterministica |
| **`--autofix` verificato (15 casi dogfood)** | **15 / 15** semantica preservata (**14 / 15** raggiungono 0 problemi) | n/a | Pensato per agenti autonomi |
| **Temi integrati** | **22 preset in 4 famiglie (tutti WCAG AA) + derivazione bicolore** | 4 Mermaid themes | Qualità da designer fin da subito |

### Evidenze e limiti

- **Parità onesta sugli incroci:** Dagre mantiene un leggero vantaggio sui ventagli bipartiti densi (`08_argo_workflows_tracing`: 39 contro 36), mentre l'ordinamento composto con nodi fittizi di bordo e il router di porte perimetrali N/S/E/W di `grf` hanno ridotto gli incroci del corpus dell'**80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Compromesso sul sottoinsieme CJK:** Un font CJK completo pesa 7–16 MB. Per restare sotto `< 2 MB`, `grf` incorpora Liberation Sans (~73 KB) e il sottoinsieme Noto Sans SC Common-2500 (~812 KB: 2.525 ideogrammi Han + 794 kana/simboli) sotto licenza SIL OFL. I caratteri rari ricadono deterministicamente sulle metriche East Asian Width (EAW), oppure puoi passare `--font /path/to/font.ttc`. Compilando con `--no-default-features` ottieni un binario da **~1.02 MB**.
- **Ambito delle misurazioni:** Gli avvii a freddo sono mediane di 7 (`grf`) e 5 (`mmdc`) esecuzioni interallacciate in nuovi processi per grafico su un Apple M5 Pro. Il tuo hardware e il mix di diagrammi cambieranno i millisecondi assoluti, non il divario di due ordini di grandezza dovuto all'avvio del browser.

Riproduci in locale:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architettura (renderizzata da `grf` stesso)

Questo diagramma della pipeline è codice sorgente Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) disposto e renderizzato da **`grf --theme editorial`**, con **0 problemi di lint e 0 incroci degli archi**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Architettura in puro Rust di grf: sorgente Mermaid → Parser e AST → Metriche font e CJK → Layout Sugiyama composto → Grafo di scena condiviso → Renderer SVG, PNG, Sketch e Lint geometrico + WCAG con autofix verificato." width="820" />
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

- **Albero delle dipendenze in puro Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (codifica PNG diretta con tabella CRC32 costante), `serde`, `serde_json`. Zero dipendenze C.
- **Grafo di scena condiviso:** SVG (`src/render/svg.rs`), PNG con antialiasing su CPU (`src/render/png.rs`) e tratti a mano libera (`src/render/sketch.rs`) consumano esattamente la stessa `Scene` e `FontSet`.
- **Determinismo Nativo == WASM:** La libreria `grf` **non usa alcuna API di OS, filesystem, rete o orologio di sistema** — tutto l'I/O su file risiede nella CLI. Nessuna casualità nell'ordine di iterazione di `HashMap`; le coordinate sono arrotondate a `0.01 px`.
- **Motore di layout composto:** Appiattimento di alberi di sottografi con stessa direzione tramite nodi fittizi di bordo/distanziatore (`src/layout/compound.rs`), siftamento dei cicli pesato per catena (`dag.rs`), compattazione simplesso di rete su foresta tesa (`rank.rs`), passate laminari di baricentro/mediana + conteggio incroci con albero di Fenwick (`order.rs`) e instradamento perimetrale planare su piste d'intercapedine (`route.rs`).

### Sintassi Mermaid supportata

- **Intestazioni e direzioni:** `flowchart` / `graph` con `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 forme di nodo:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, oltre agli ID semplici.
- **Sottografi:** `subgraph id [Title]` annidati, override di `direction`, riferimenti in avanti, archi da/verso ID di cluster, porte di bordo consapevoli dei cluster.
- **Archi ed etichette:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, etichette inline (`-->|Yes|`, `-.retry.->`, `--UART-->`), catene, gruppi `A & B --> C & D`, `<br/>` e `\n`, entità HTML/Mermaid, tipografia mista CJK + latina.
- **Stili e configurazione:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` più le estensioni `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Riferimento CLI / Libreria / WASM / MCP

### Comandi CLI

| Comando | Scopo |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Renderizzare SVG autonomi o PNG ad alta densità (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Renderizzare molti diagrammi in un unico processo (analizza i font una sola volta) |
| `grf lint <in.mmd> [--format text\|json]` | Eseguire tutte le 15 regole di geometria, leggibilità e WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Anteprima o applicazione di correzioni verificate che preservano la semantica |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Dimostrare che un candidato conserva esattamente nodi, etichette e archi |
| `grf themes` | Elencare tutti i 22 preset, alias, modalità e rapporti di contrasto WCAG misurati |
| `grf mcp` | Avviare il server MCP stdio JSON-RPC 2.0 senza `tokio` (4 strumenti) |
| `grf doctor [--verify-handshake]` | Controllare binario, font, configurazione client e handshake MCP dal vivo |

### Libreria Rust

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

Il crate `grf` compila senza problemi per `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Poiché i byte dei font vengono passati esplicitamente tramite `FontSet::with_font_bytes(...)` e i tratti a mano libera hanno un seme deterministico, WASM nel browser produce **output SVG e PNG identici byte per byte** rispetto alla CLI nativa.

### MCP e Skill per agenti

`grf mcp` espone **4 strumenti mirati** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), oltre a `initialize.instructions` integrato e alla risorsa `grf://skill/SKILL.md` — così gli agenti possono renderizzare, diagnosticare e riparare diagrammi senza tirare a indovinare le coordinate:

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

Leggi la guida completa al protocollo e alla configurazione dei client in **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** e **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Roadmap

- [x] **Fase 1 — Motore di base e corpus di 20 repository:** parser Mermaid, layout Sugiyama, renderer SVG/PNG, font Latin + CJK integrati, 8 regole di lint geometrico (binario `< 2 MB`).
- [x] **Fase 2 — Layout composto, 22 temi e `--autofix` verificato:** ordinamento composto appiattito + porte perimetrali (`298 → 60` incroci), 15 regole di lint inclusa WCAG `low_contrast`, 22 preset in 4 famiglie, motore sketch deterministico, autofix `15/15` con semantica preservata, MCP + Agent Skill.
- [ ] **Fase 3 — Più tipi di diagrammi Mermaid:** i prossimi sono i diagrammi di sequenza e entità-relazione (ER), che riutilizzano le stesse metriche dei font, il motore dei temi, il grafo di scena e la pipeline di lint.
- [ ] **Copertura estesa dei diagrammi di flusso:** sottoinsieme `flowchart-elk`, etichette in stringhe Markdown, link `click` interattivi nell'output SVG e funzionalità opzionale di font CJK esteso compresso in WOFF2.
- [ ] **Packaging ed ecosistema:** pubblicazione del wrapper npm/WASM, instradamento più compatto dei ventagli bipartiti densi (`08_argo`) e prenotazione dei corridoi per le etichette durante il calcolo delle distanze tra livelli.

---

<a name="languages"></a>
## Lingue

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · **Italiano** · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Licenza

Rilasciato con doppia licenza **MIT OR Apache-2.0** — vedi [`LICENSE-MIT`](../../LICENSE-MIT) e [`LICENSE-APACHE`](../../LICENSE-APACHE). I font inclusi (Liberation Sans e sottoinsieme Noto Sans SC) sono distribuiti sotto licenza SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
