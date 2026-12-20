<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Mermaid-Layout, Rendering & Lint in reinem Rust

`< 2 MB` große Engine für Mermaid-Flussdiagramm-Layout, SVG/PNG-Rendering sowie Geometrie- & WCAG-Lint in reinem Rust ganz ohne GPU — **188× schneller** und **198×–223× kleiner** als `mermaid-cli` (Chromium), mit **22 Design-Themes** und verifiziertem **`--autofix`** für KI-Agenten.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Offizielle Website](https://qybaihe.github.io/grf/) · [Interaktiver Theme-Explorer](https://qybaihe.github.io/grf/#themes) · [Agent- & MCP-Anleitung](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Benchmark-Bericht](../../benches/RESULTS.md)**

[Schnellstart](#quick-start) · [Theme-Galerie](#theme-gallery) · [Lint & Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architektur](#architecture) · [CLI / WASM / MCP](#reference) · [Roadmap](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Dasselbe Mermaid-Flussdiagramm, von grf abwechselnd in den Presets editorial, sketch, tokyo-night und cjk-ink gerendert — vollständig deterministisch in reinem Rust ohne Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Schnellstart

Wenn `grf` in Ihrem `PATH` liegt, rendern Sie im **Repository-Stammverzeichnis** den mitgelieferten [Login-Ablauf](../../examples/login_flow.mmd) oder die [chinesische Genehmigungsvorlage](../../examples/themes/cjk_approval_flow.mmd):

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` parst Mermaid direkt in Rust, misst echte Glyphenbreiten (inklusive wortbewusstem CJK-Zeilenumbruch), führt ein Compound-Sugiyama-Layout mit Perimeter-Port-Routing aus und erzeugt aus einem einzigen gemeinsamen Szenengraphen eigenständige SVGs oder kantengeglättete PNGs. **Kein Chromium, kein Node.js, keine C-Bibliotheken, keine GPU.**

Exit-Codes: `0` = Erfolg / keine Lint-Fehler · `1` = Geometrie-Lint-Fehler oder Semantik-Abweichung · `2` = Parse-, E/A- oder CLI-Nutzungsfehler.

<a name="install"></a>
### Installation

**Ein-Satz-Prompt für Ihren KI-Agenten** (in Claude Code, Codex, Cursor, Kimi Code oder Antigravity einfügen):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Einzeilige Terminal-Einrichtung** (SHA-256-Prüfung ohne Umgehung aus GitHub Releases):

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

Alternativ laden Sie ein fertiges Binary von [Releases](https://github.com/qybaihe/grf/releases) herunter, installieren über crates.io oder bauen aus dem Quellcode mit stabilem Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Theme-Galerie: 4 Familien, 22 WCAG-AA-Presets

Jedes Preset erfüllt einen eingebauten **WCAG-2.x-AA-Kontrastvertrag** (Knoten- und Kantenbeschriftungen **≥ 4.5:1**, Rahmen und Verbindungslinien **≥ 3.0:1**). Handgezeichnete Striche nutzen einen SplitMix64 + FNV-1a-Seed-Hash in reinem Rust, sodass **Native- und `wasm32-unknown-unknown`-Ausgaben Byte für Byte identisch sind**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Die vier grf-Theme-Familien — Editorial & Minimal, Developer IDE, Material & Sketch und CJK / Chinese — gerendert auf echten Flussdiagramm-Vorlagen." width="960" />
</div>

| Familie | Presets (kanonische Namen) | Design-Highlights |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Klassisches Mermaid-Lavendel; Schweizer Papier & Tusche mit einem einzigen gebrannten Mandarinen-Akzent `#bf4520`; Notion/Linear-Neutraltöne; druckfreundliche Graustufen; farbenblind-sichere semantische Pastelltöne |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Aus zwei Farben abgeleitet über `Theme::from_bg_fg(bg, fg, opts)` mit linear/sRGB-Farbmischung und automatischer WCAG-Kontrastuntergrenze |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Handgezeichnete Doppelstriche auf warmem Papier mit `solid`/`hachure`/`zigzag`-Füllungen; Tafelkreide-Look; Bauplan mit Cyan-Raster; D2-Leuchtterminal |
| **CJK / Chinesisch** | `cjk-editorial`, `cjk-ink` | Wortbewusster chinesischer Zeilenumbruch mit Kinsoku-Regeln, `1.52×–1.58×` Zeilenhöhe, großzügiger Innenabstand, Reispapier-Pinseltusche und Siegelrot |

Alle früheren Namen (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` usw.) funktionieren weiterhin als Aliase. Führen Sie `grf themes` aus, um Familie, Aliase, Hell-/Dunkelmodus und gemessene Kontrastverhältnisse jedes Presets anzuzeigen.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Entdecken Sie alle 22 Presets im **[Interaktiven Theme-Explorer](https://qybaihe.github.io/grf/#themes)**, in der eigenständigen Galerie [`benches/themes_gallery.html`](../../benches/themes_gallery.html) oder in den Familienübersichten ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Geometrie- + WCAG-Lint & verifizierter `--autofix`

KI-Coding-Agenten beherrschen die Mermaid-Syntax, übersehen aber überlappende Labels, gequetschte Rauten, extreme Seitenverhältnisse und unleserlichen Kontrast. `grf lint` schließt diese Lücke mit **15 deterministischen Regeln**, strukturierten JSON-Diagnosen mit konkreten `fix.action`-Hinweisen und einem **semantikerhaltenden `--autofix`**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Vorher und nachher mit grf lint --autofix: Aus 4 text_overflow-Fehlern und einem Seitenverhältnis von 0.23:1 werden 0 Probleme und ein ausgewogenes 1.28:1-Layout bei exakt erhaltener Semantik." width="960" />
</div>

| Regel | Schweregrad | Was erkannt wird |
| --- | --- | --- |
| `node_overlap` | `error` | Kollision konvexer Formpolygone zwischen Knoten |
| `text_overflow` | `error` | Label-Bounding-Box ragt über das Forminnere hinaus |
| `edge_node_collision` | `error` | Geroutetes Kantensegment schneidet einen unbeteiligten Knoten |
| `edge_crossing` | `warning` | Echte transversale Kantenkreuzungen (gemeinsame Port-Fächerkorridore ausgenommen) |
| `edge_overlap` | `info` | Unbeteiligte Kanten teilen sich ein kollineares Routing-Segment |
| `edge_label_overlap` | `warning` | Kantenlabel kollidiert mit Formen, Cluster-Titeln, Kanten oder anderen Labels (gibt exakte px-Abstandsziele aus) |
| `edge_cluster_title_collision` | `warning` | Geroutete Kante durchquert einen Subgraphen-Titel |
| `subgraph_overlap` | `error` / `info` | Kindknoten außerhalb des Clusters, Überlappung benachbarter Cluster oder zu breiter Cluster-Titel |
| `aspect_ratio` | `info` | Extremes Seitenverhältnis, validiert durch simulierten Richtungswechsel im Speicher (oder Schlangen-Faltungshinweis) |
| `awkward_line_break` | `info` | Automatischer Zeilenumbruch trennt ASCII-Wort, URL, Zahl oder Bezeichner mitten im Token |
| `disconnected_components` | `info` | Unausgewogene, unverbundene Inselkomponenten |
| `canvas_void` | `info` | Kleine Insel neben einem tiefen Hauptfluss lässt leere Canvas-Quadranten zurück |
| `excessive_spacing` | `warning` / `info` | Übermäßig aufgeblähte `nodeSpacing`- / `rankSpacing`-Überschreibungen |
| `deep_chain_ranks` | `info` | Lange, schmale Kette (≥ 8 Ränge), die in orthogonale Stufen gefaltet werden sollte |
| `low_contrast` | `warning` | WCAG-AA-Verstöße im aktiven Theme sowie in `style`/`classDef`/`linkStyle` (Text `< 4.5:1`, Striche `< 3.0:1`) inklusive farbtonerhaltendem `suggested_color` |

### Semantik-Schutz (keine unzulässigen Tricks)

Jede `--autofix`-Kandidatentransformation wird auf die Quelle angewendet, neu geparst, neu angeordnet und im Speicher erneut gelintet — und **nur übernommen, wenn** sie:
1. **Die exakte Semantik bewahrt** (`grf::semantics`): identische Knoten-IDs, zeichengetreue sichtbare Labels nach Leerzeichen-/`<br/>`-Normalisierung (keine eingefügten Leerzeichen in URLs/Bezeichnern, leerzeichenfreie CJK-Umbrüche), identische Multimenge gerichteter Kanten samt Labels, **kein Missbrauch unsichtbarer `~~~`-Kanten**.
2. **Keine neuen Fehler, Warnungen oder Kreuzungen einführt** und das Zielproblem strikt verbessert.

Prüfen Sie manuell oder agentenbasiert bearbeitete Diagramme jederzeit:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Die vollständige **15 / 15**-Evaluierung des eigenständigen `--autofix` und die **6 / 6**-Blindstudie mit Sub-Agenten finden Sie in [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark gegen `mermaid-cli` (20 reale Open-Source-Repositories)

Gemessen an **20 komplexen Mermaid-Flussdiagrammen, die wörtlich aus 20 freizügig lizenzierten Open-Source-Repositories extrahiert wurden** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V u. a.). Methodik, Einzelwerte pro Diagramm und visuelle Audits: [`benches/RESULTS.md`](../../benches/RESULTS.md) und [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf im Vergleich zu mermaid-cli bei Kaltstart-Latenz, Installationsgröße, maximalem RSS, Kantenkreuzungen und Erfolgsquote verifizierter Autofixes." width="960" />
</div>

| Metrik | **grf v0.1.0 (Reines Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Unterschied |
| --- | ---: | ---: | ---: |
| **Gestriptes Binary / Installationsgröße** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, Latin- + CJK-Schriften) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× kleiner** |
| **Median Kaltstart SVG (20 Diagramme)** | **6.64 ms** | **1,283.12 ms** | **188.5× schneller** |
| **Maximaler RSS (Median / Max.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× geringer** |
| **Batch: 20 SVGs in einem warmen Prozess** | **109.1 ms** (5.5 ms/Diagramm) | **9,151.2 ms** (persistent Chrome) | **83.9× schneller** |
| **SVG-Kantenkreuzungen gesamt (20 Diagramme)** | **60** (`58` via `grf lint`, gesenkt von `298` in Phase 1B) | **54** | Innerhalb von 11 % zu Dagre; **12/20** Diagramme ohne Kreuzungen |
| **Geometrie-Lint-Fehler (20 Diagramme)** | **0** | n/a (keine Lint-Engine) | Deterministische Verifikation |
| **Verifizierter `--autofix` (15 Dogfood-Fälle)** | **15 / 15** Semantik erhalten (**14 / 15** erreichen 0 Probleme) | n/a | Für autonome Agenten konzipiert |
| **Eingebaute Themes** | **22 Presets in 4 Familien (alle WCAG AA) + Zwei-Farben-Ableitung** | 4 Mermaid themes | Designerqualität ab Werk |

### Belege und Grenzen

- **Ehrlicher Kreuzungsvergleich:** Bei dichten bipartiten Auffächerungen (`08_argo_workflows_tracing`: 39 vs. 36) liegt Dagre weiterhin leicht vorn, während `grf` mit Compound-Border-Dummy-Ordering und N/S/E/W-Perimeter-Port-Router die Gesamtkreuzungen im Korpus um **80 %** senkte (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Abwägung beim CJK-Subset:** Ein vollständiger CJK-Font ist 7–16 MB groß. Um unter `< 2 MB` zu bleiben, bettet `grf` Liberation Sans (~73 KB) und das Subset Noto Sans SC Common-2500 (~812 KB: 2.525 Han-Zeichen + 794 Kana/Symbole) unter SIL OFL ein. Seltene Codepoints fallen deterministisch auf East-Asian-Width-Metriken (EAW) zurück; alternativ übergeben Sie `--font /path/to/font.ttc`. Ein Build mit `--no-default-features` ergibt ein **~1.02 MB** großes Binary.
- **Aussagekraft der Zeiten:** Kaltstarts sind Mediane aus 7 (`grf`) bzw. 5 (`mmdc`) verschachtelten Neuprozessläufen pro Diagramm auf einem Apple M5 Pro. Ihre Hardware und Diagrammmischung verschieben die absoluten Millisekunden, nicht jedoch den um zwei Größenordnungen höheren Browser-Startoverhead.

Lokal reproduzieren:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architektur (von `grf` selbst gerendert)

Dieses Pipeline-Diagramm ist Mermaid-Quelltext ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)), angeordnet und gerendert mit **`grf --theme editorial`** — mit **0 Lint-Problemen und 0 Kantenkreuzungen**:

<div align="center">
<img src="../assets/pipeline.svg" alt="grf-Architektur in reinem Rust: Mermaid-Quelle → Parser & AST → Font- & CJK-Metriken → Compound-Sugiyama-Layout → Gemeinsamer Szenengraph → SVG-, PNG- und Sketch-Renderer sowie Geometrie- + WCAG-Lint mit verifiziertem Autofix." width="820" />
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

- **Abhängigkeitsbaum in reinem Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (direkte PNG-Kodierung mit konstanter CRC32-Tabelle), `serde`, `serde_json`. Null C-Abhängigkeiten.
- **Gemeinsamer Szenengraph:** SVG (`src/render/svg.rs`), CPU-kantengeglättetes PNG (`src/render/png.rs`) und handgezeichnete Sketch-Striche (`src/render/sketch.rs`) nutzen exakt dieselbe `Scene` und `FontSet`.
- **Determinismus Native == WASM:** Die Bibliothek `grf` verwendet **keinerlei OS-, Dateisystem-, Netzwerk- oder Systemuhr-APIs** — sämtliche Datei-E/A liegt ausschließlich im CLI. Keine Zufälligkeit durch `HashMap`-Iterationsreihenfolge; Koordinaten werden auf `0.01 px` gerundet.
- **Compound-Layout-Engine:** Abgeflachte gleichgerichtete Subgraphenbäume mit Rand-/Abstands-Dummy-Knoten (`src/layout/compound.rs`), ketten-gewichtetes Zyklus-Sifting (`dag.rs`), Tight-Forest-Network-Simplex-Kompaktierung (`rank.rs`), laminare Barycenter-/Median-Sweeps + Fenwick-Kreuzungszählung (`order.rs`) sowie planares Gap-Track-Perimeter-Routing (`route.rs`).

### Unterstützte Mermaid-Syntax

- **Header & Richtungen:** `flowchart` / `graph` mit `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 Knotenformen:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]` sowie nackte IDs.
- **Subgraphen:** Verschachtelte `subgraph id [Title]`, `direction`-Überschreibungen, Vorwärtsreferenzen, Kanten zu/von Cluster-IDs, clusterübergreifende Rand-Ports.
- **Kanten & Labels:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, Inline-Labels (`-->|Yes|`, `-.retry.->`, `--UART-->`), Ketten, `A & B --> C & D`-Gruppen, `<br/>` und `\n`, HTML-/Mermaid-Entities, gemischte CJK- + Latin-Typografie.
- **Styling & Konfiguration:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` sowie `grf`-Erweiterungen (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI- / Bibliotheks- / WASM- / MCP-Referenz

### CLI-Befehle

| Befehl | Zweck |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Eigenständiges SVG oder hochauflösendes PNG rendern |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Viele Diagramme in einem Prozess rendern (Fonts nur einmal parsen) |
| `grf lint <in.mmd> [--format text\|json]` | Alle 15 Geometrie-, Lesbarkeits- und WCAG-Regeln ausführen |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Verifizierte, semantikerhaltende Korrekturen anzeigen oder anwenden |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Nachweisen, dass ein Kandidat Knoten, Labels und Kanten exakt bewahrt |
| `grf themes` | Alle 22 Presets, Aliase, Modi und gemessenen WCAG-Kontraste auflisten |
| `grf mcp` | `tokio`-freien stdio-JSON-RPC-2.0-MCP-Server starten (4 Tools) |
| `grf doctor [--verify-handshake]` | Binary, Fonts, Client-Konfiguration und Live-MCP-Handshake prüfen |

### Rust-Bibliothek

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

Die Crate `grf` kompiliert sauber nach `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Da Font-Bytes explizit über `FontSet::with_font_bytes(...)` übergeben und Sketch-Striche deterministisch geseedet werden, erzeugt Browser-WASM **Byte für Byte identische SVG- und PNG-Ausgaben** wie das native CLI.

### MCP & Agent Skill

`grf mcp` stellt **4 fokussierte Tools** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`) bereit, ergänzt um eingebaute `initialize.instructions` und die Ressource `grf://skill/SKILL.md` — so rendern, diagnostizieren und reparieren Agenten Diagramme, ohne Koordinaten raten zu müssen:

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

Lesen Sie die vollständige Protokoll- und Client-Einrichtungsanleitung in **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** und **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Roadmap

- [x] **Phase 1 — Kern-Engine & 20-Repo-Korpus:** Mermaid-Parser, Sugiyama-Layout, SVG/PNG-Renderer, eingebettete Latin- + CJK-Fonts, 8 Geometrie-Lint-Regeln (`< 2 MB` Binary).
- [x] **Phase 2 — Compound-Layout, 22 Themes & verifizierter `--autofix`:** Abgeflachtes Compound-Ordering + Perimeter-Ports (`298 → 60` Kreuzungen), 15 Lint-Regeln inkl. WCAG `low_contrast`, 22 Presets in 4 Familien, deterministische Sketch-Engine, `15/15` semantikerhaltende Autofixes, MCP + Agent Skill.
- [ ] **Phase 3 — Weitere Mermaid-Diagrammtypen:** Als Nächstes folgen Sequenzdiagramme und Entity-Relationship-Diagramme (ER), die dieselben Font-Metriken, die Theme-Engine, den Szenengraphen und die Lint-Pipeline wiederverwenden.
- [ ] **Erweiterte Flussdiagramm-Abdeckung:** `flowchart-elk`-Teilmenge, Markdown-String-Labels, interaktive `click`-Links in SVG-Ausgaben sowie optionales WOFF2-komprimiertes erweitertes CJK-Font-Feature.
- [ ] **Paketierung & Ökosystem:** Veröffentlichung eines npm/WASM-Wrappers, noch kompakteres Routing dichter bipartiter Auffächerungen (`08_argo`) und Reservierung von Label-Korridoren bereits bei der Rangabstandsberechnung.

---

<a name="languages"></a>
## Sprachen

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Lizenz

Duallizenziert unter **MIT OR Apache-2.0** — siehe [`LICENSE-MIT`](../../LICENSE-MIT) und [`LICENSE-APACHE`](../../LICENSE-APACHE). Die gebündelten Schriften (Liberation Sans & Noto Sans SC Subset) stehen unter der SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
