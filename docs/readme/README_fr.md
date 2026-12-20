<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · **Français** · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf : mise en page, rendu et lint Mermaid en Rust pur

Moteur de mise en page d'organigrammes Mermaid, de rendu SVG/PNG et de lint géométrique + WCAG en Rust pur, sans GPU, de `< 2 MB` — **188× plus rapide** et **192×–223× plus léger** que `mermaid-cli` (Chromium), avec **22 thèmes de qualité professionnelle** et un **`--autofix`** vérifié pour les agents IA.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Site officiel](https://qybaihe.github.io/grf/) · [Explorateur de thèmes interactif](https://qybaihe.github.io/grf/#themes) · [Guide Agents & MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Rapport de benchmark](../../benches/RESULTS.md)**

[Démarrage rapide](#quick-start) · [Galerie de thèmes](#theme-gallery) · [Lint et Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Architecture](#architecture) · [CLI / WASM / MCP](#reference) · [Feuille de route](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Le même organigramme Mermaid rendu par grf en alternant les thèmes editorial, sketch, tokyo-night et cjk-ink — de façon déterministe, en Rust pur et sans Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Démarrage rapide

Avec `grf` dans votre `PATH`, rendez le [flux de connexion](../../examples/login_flow.mmd) ou le [modèle d'approbation chinois](../../examples/themes/cjk_approval_flow.mmd) fournis depuis la **racine du dépôt** :

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` analyse Mermaid directement en Rust, mesure l'avance réelle des glyphes (y compris le retour à la ligne CJK sensible aux mots), exécute une mise en page Sugiyama composée avec routage par ports périphériques et génère des SVG autonomes ou des PNG anticrénelés à partir d'un graphe de scène partagé unique. **Sans Chromium, sans Node.js, sans bibliothèque C et sans GPU.**

Codes de sortie : `0` = succès / aucune erreur de lint · `1` = erreurs de lint géométrique ou divergence sémantique · `2` = erreur d'analyse, d'E/S ou d'utilisation de la CLI.

<a name="install"></a>
### Installation

**Prompt en une phrase pour votre agent IA** (à coller dans Claude Code, Codex, Cursor, Kimi Code ou Antigravity) :

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Installation en une ligne de terminal** (vérification SHA-256 obligatoire depuis GitHub Releases) :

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

Vous pouvez aussi télécharger un binaire précompilé depuis [Releases](https://github.com/qybaihe/grf/releases), l'installer depuis crates.io ou compiler les sources avec Rust stable :

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galerie de thèmes : 4 familles, 22 préréglages WCAG AA

Chaque préréglage respecte un **contrat de contraste WCAG 2.x AA** intégré (texte des nœuds et des étiquettes d'arêtes **≥ 4.5:1**, bordures et connecteurs **≥ 3.0:1**). Les traits dessinés à la main utilisent un hachage de graine SplitMix64 + FNV-1a en Rust pur : **les sorties natives et `wasm32-unknown-unknown` sont identiques octet par octet**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Les quatre familles de thèmes de grf — Editorial & Minimal, Developer IDE, Material & Sketch et CJK / Chinese — rendues sur de vrais modèles d'organigrammes." width="960" />
</div>

| Famille | Préréglages (noms canoniques) | Points forts du design |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Lavande classique de Mermaid ; papier et encre suisses avec un unique accent mandarine brûlée `#bf4520` ; neutres façon Notion/Linear ; niveaux de gris adaptés à l'impression ; pastels sémantiques adaptés au daltonisme |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Dérivés de deux couleurs via `Theme::from_bg_fg(bg, fg, opts)` avec mélange linear/sRGB et plancher automatique de contraste WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Doubles traits à main levée sur papier chaud avec remplissages `solid`/`hachure`/`zigzag` ; tableau noir à la craie ; plan d'ingénierie à grille cyan ; terminal D2 au phosphore |
| **CJK / Chinois** | `cjk-editorial`, `cjk-ink` | Césure chinoise par mot avec règles kinsoku, interligne de `1.52×–1.58×`, marges internes généreuses, encre au pinceau sur papier de riz et rouge cinabre à sceau |

Tous les anciens noms (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) continuent de fonctionner comme alias. Exécutez `grf themes` pour afficher la famille, les alias, le mode clair/sombre et les rapports de contraste mesurés de chaque thème.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Explorez les 22 préréglages dans l'**[Explorateur de thèmes interactif](https://qybaihe.github.io/grf/#themes)**, la galerie autonome [`benches/themes_gallery.html`](../../benches/themes_gallery.html) ou les planches par famille ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint géométrique + WCAG et `--autofix` vérifié

Les agents de codage IA maîtrisent la syntaxe Mermaid, mais restent aveugles aux étiquettes qui se chevauchent, aux losanges écrasés, aux proportions extrêmes et aux contrastes illisibles. `grf lint` boucle la boucle avec **15 règles déterministes**, des diagnostics JSON structurés dotés d'indications `fix.action` concrètes et un **`--autofix` préservant la sémantique**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Avant et après grf lint --autofix : 4 erreurs text_overflow et un rapport d'aspect de 0.23:1 deviennent 0 problème et une mise en page équilibrée de 1.28:1, avec une sémantique strictement préservée." width="960" />
</div>

| Règle | Gravité | Ce qui est détecté |
| --- | --- | --- |
| `node_overlap` | `error` | Collision de polygones convexes entre nœuds |
| `text_overflow` | `error` | Boîte englobante d'une étiquette dépassant de l'intérieur de la forme |
| `edge_node_collision` | `error` | Segment d'arête routé traversant un nœud non concerné |
| `edge_crossing` | `warning` | Vraies intersections transversales entre arêtes (hors couloirs en éventail de ports partagés) |
| `edge_overlap` | `info` | Arêtes indépendantes partageant un segment de canal colinéaire |
| `edge_label_overlap` | `warning` | Étiquette d'arête entrant en collision avec des formes, titres de clusters, arêtes ou d'autres étiquettes (fournit des objectifs d'espacement exacts en px) |
| `edge_cluster_title_collision` | `warning` | Arête routée traversant le titre d'un sous-graphe |
| `subgraph_overlap` | `error` / `info` | Nœud enfant hors du cluster, chevauchement de clusters voisins ou titre de cluster trop large |
| `aspect_ratio` | `info` | Rapport d'aspect extrême, validé par une simulation en mémoire d'inversion de direction (ou suggestion de pliage en serpentin) |
| `awkward_line_break` | `info` | Retour à la ligne automatique coupant un mot ASCII, une URL, un nombre ou un identifiant en plein milieu |
| `disconnected_components` | `info` | Composantes déconnectées en îlots déséquilibrés |
| `canvas_void` | `info` | Petit îlot à côté d'un flux principal profond laissant des quadrants de canevas vides |
| `excessive_spacing` | `warning` / `info` | Valeurs `nodeSpacing` / `rankSpacing` excessivement gonflées |
| `deep_chain_ranks` | `info` | Longue chaîne étroite (≥ 8 rangs) qui devrait être repliée en étapes orthogonales |
| `low_contrast` | `warning` | Non-conformités WCAG AA sur le thème actif et `style`/`classDef`/`linkStyle` (texte `< 4.5:1`, traits `< 3.0:1`), avec une `suggested_color` préservant la teinte |

### Garde-fou sémantique (aucune correction trompeuse)

Chaque transformation candidate de `--autofix` est appliquée à la source, réanalysée, réagencée et relintée en mémoire, et n'est validée **que si** elle :
1. **Préserve la sémantique exacte** (`grf::semantics`) : ensemble identique d'ID de nœuds, étiquettes visibles identiques caractère par caractère après normalisation des espaces/`<br/>` (aucune espace injectée dans les URL/identifiants, césures CJK sans espace), multiensemble identique d'arêtes orientées et d'étiquettes, **zéro triche avec des arêtes invisibles `~~~`**.
2. N'introduit **aucune nouvelle erreur, aucun nouvel avertissement ni croisement**, et améliore strictement le problème ciblé.

Vérifiez à tout moment les diagrammes modifiés à la main ou par un agent :

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Consultez l'évaluation complète **15 / 15** de `--autofix` autonome et l'étude en aveugle **6 / 6** avec sous-agents dans [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark face à `mermaid-cli` (20 dépôts open source réels)

Mesuré sur **20 organigrammes Mermaid complexes extraits mot pour mot de 20 dépôts open source sous licences permissives** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V, etc.). Méthodologie, chiffres par graphique et audits visuels : [`benches/RESULTS.md`](../../benches/RESULTS.md) et [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf comparé à mermaid-cli sur la latence à froid, la taille d'installation, la RSS maximale, les croisements d'arêtes et le taux de réussite de l'autofix vérifié." width="960" />
</div>

| Métrique | **grf v0.1.0 (Rust pur)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Écart |
| --- | ---: | ---: | ---: |
| **Binaire strippé / empreinte d'installation** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, polices Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× plus léger** |
| **Médiane à froid SVG (20 graphiques)** | **6.64 ms** | **1,283.12 ms** | **188.5× plus rapide** |
| **RSS maximale (médiane / max.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× plus faible** |
| **Lot : 20 SVG dans un processus chaud unique** | **109.1 ms** (5.5 ms/graphique) | **9,151.2 ms** (persistent Chrome) | **83.9× plus rapide** |
| **Croisements d'arêtes SVG au total (20 graphiques)** | **60** (`58` via `grf lint`, contre `298` en Phase 1B) | **54** | À moins de 11 % de Dagre ; **12/20** graphiques sans croisement |
| **Erreurs de lint géométrique (20 graphiques)** | **0** | n/a (pas de moteur de lint) | Vérification déterministe |
| **`--autofix` vérifié (15 cas dogfood)** | **15 / 15** sémantique préservée (**14 / 15** atteignent 0 problème) | n/a | Conçu pour les agents autonomes |
| **Thèmes intégrés** | **22 préréglages dans 4 familles (tous WCAG AA) + dérivation bicolore** | 4 Mermaid themes | Qualité de designer prête à l'emploi |

### Preuves et limites

- **Comparaison honnête des croisements :** Dagre conserve une légère avance sur les éventails bipartites denses (`08_argo_workflows_tracing` : 39 contre 36), tandis que l'ordonnancement composé à nœuds fictifs de bordure et le routeur de ports périphériques N/S/E/W de `grf` ont réduit les croisements du corpus de **80 %** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Compromis du sous-ensemble CJK :** Une police CJK complète pèse 7 à 16 Mo. Pour rester sous `< 2 MB`, `grf` embarque Liberation Sans (~73 Ko) et le sous-ensemble Noto Sans SC Common-2500 (~812 Ko : 2 525 idéogrammes Han + 794 kanas/symboles) sous licence SIL OFL. Les caractères rares retombent de façon déterministe sur les métriques de largeur est-asiatique (EAW), ou passez `--font /path/to/font.ttc`. Compiler avec `--no-default-features` produit un binaire d'**~1.02 MB**.
- **Portée des mesures :** Les démarrages à froid sont les médianes de 7 (`grf`) et 5 (`mmdc`) exécutions entrelacées en nouveaux processus par graphique sur un Apple M5 Pro. Votre matériel et vos diagrammes modifieront les millisecondes absolues, pas l'écart de deux ordres de grandeur lié au lancement d'un navigateur.

Reproduire localement :

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Architecture (rendue par `grf` lui-même)

Ce diagramme de pipeline est du code source Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) mis en page et rendu par **`grf --theme editorial`**, avec **0 problème de lint et 0 croisement d'arêtes** :

<div align="center">
<img src="../assets/pipeline.svg" alt="Architecture Rust pur de grf : source Mermaid → Analyseur et AST → Métriques de polices et CJK → Mise en page Sugiyama composée → Graphe de scène partagé → Moteurs de rendu SVG, PNG, Sketch et Lint géométrique + WCAG avec autofix vérifié." width="820" />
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

- **Arbre de dépendances en Rust pur :** `ttf-parser`, `tiny-skia`, `fdeflate` (encodage PNG direct avec table CRC32 constante), `serde`, `serde_json`. Zéro dépendance C.
- **Graphe de scène partagé :** SVG (`src/render/svg.rs`), PNG anticrénelé sur CPU (`src/render/png.rs`) et traits dessinés à la main (`src/render/sketch.rs`) consomment exactement les mêmes `Scene` et `FontSet`.
- **Déterminisme Natif == WASM :** La bibliothèque `grf` **n'utilise aucune API OS, système de fichiers, réseau ou horloge système** — toutes les E/S fichiers résident dans la CLI. Aucun aléa d'ordre d'itération de `HashMap` ; les coordonnées sont arrondies à `0.01 px`.
- **Moteur de mise en page composée :** Aplatissement des arbres de sous-graphes de même direction avec nœuds fictifs de bordure/espacement (`src/layout/compound.rs`), criblage de cycles pondéré par chaîne (`dag.rs`), compactage simplexe réseau sur forêt tendue (`rank.rs`), balayages laminaires barycentre/médiane + comptage des croisements par arbre de Fenwick (`order.rs`) et routage périphérique planaire par pistes d'interstice (`route.rs`).

### Syntaxe Mermaid prise en charge

- **En-têtes et directions :** `flowchart` / `graph` avec `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 formes de nœuds :** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, ainsi que les ID nus.
- **Sous-graphes :** `subgraph id [Title]` imbriqués, remplacements de `direction`, références anticipées, arêtes vers/depuis des ID de clusters, ports de bordure inter-clusters.
- **Arêtes et étiquettes :** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, étiquettes en ligne (`-->|Yes|`, `-.retry.->`, `--UART-->`), chaînes, groupes `A & B --> C & D`, `<br/>` et `\n`, entités HTML/Mermaid, typographie mixte CJK + latine.
- **Styles et configuration :** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` ainsi que les extensions `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Référence CLI / Bibliothèque / WASM / MCP

### Commandes CLI

| Commande | Rôle |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Rendre un SVG autonome ou un PNG haute densité (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Rendre de nombreux diagrammes en un seul processus (polices analysées une seule fois) |
| `grf lint <in.mmd> [--format text\|json]` | Exécuter les 15 règles de géométrie, lisibilité et WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Prévisualiser ou appliquer des corrections vérifiées préservant la sémantique |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Prouver qu'un candidat conserve exactement nœuds, étiquettes et arêtes |
| `grf themes` | Lister les 22 préréglages, alias, modes et rapports de contraste WCAG mesurés |
| `grf mcp` | Démarrer le serveur MCP stdio JSON-RPC 2.0 sans `tokio` (4 outils) |
| `grf doctor [--verify-handshake]` | Vérifier le binaire, les polices, la configuration client et la poignée de main MCP en direct |

### Bibliothèque Rust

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

Le crate `grf` se compile proprement vers `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Comme les octets de police sont fournis explicitement via `FontSet::with_font_bytes(...)` et que les traits à main levée sont ensemencés de façon déterministe, le WASM navigateur produit des **sorties SVG et PNG identiques octet pour octet** à la CLI native.

### MCP et Skill pour agent

`grf mcp` expose **4 outils ciblés** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), plus des `initialize.instructions` intégrées et la ressource `grf://skill/SKILL.md` — permettant aux agents de rendre, diagnostiquer et réparer des diagrammes sans deviner les coordonnées :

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

Lisez le guide complet du protocole et de la configuration client dans **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** et **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Feuille de route

- [x] **Phase 1 — Moteur cœur et corpus de 20 dépôts :** analyseur Mermaid, mise en page Sugiyama, moteurs SVG/PNG, polices Latin + CJK embarquées, 8 règles de lint géométrique (binaire `< 2 MB`).
- [x] **Phase 2 — Mise en page composée, 22 thèmes et `--autofix` vérifié :** ordonnancement composé aplati + ports périphériques (`298 → 60` croisements), 15 règles de lint dont WCAG `low_contrast`, 22 préréglages dans 4 familles, moteur sketch déterministe, autofix `15/15` préservant la sémantique, MCP + Agent Skill.
- [ ] **Phase 3 — Davantage de types de diagrammes Mermaid :** les diagrammes de séquence et entité-association (ER) arrivent ensuite, en réutilisant les mêmes métriques de polices, moteur de thèmes, graphe de scène et pipeline de lint.
- [ ] **Couverture étendue des organigrammes :** sous-ensemble `flowchart-elk`, étiquettes en chaînes Markdown, liens `click` interactifs dans la sortie SVG et fonctionnalité optionnelle de police CJK étendue compressée en WOFF2.
- [ ] **Packaging et écosystème :** publication d'un wrapper npm/WASM, routage plus compact des éventails bipartites denses (`08_argo`) et réservation de couloirs d'étiquettes lors du dimensionnement des intervalles de rangs.

---

<a name="languages"></a>
## Langues

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · **Français** · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Licence

Double licence **MIT OR Apache-2.0** — voir [`LICENSE-MIT`](../../LICENSE-MIT) et [`LICENSE-APACHE`](../../LICENSE-APACHE). Les polices fournies (Liberation Sans et sous-ensemble Noto Sans SC) sont sous licence SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
