<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · **Español** · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Maquetación, renderizado y lint de Mermaid en Rust puro

Motor de maquetación de diagramas de flujo Mermaid, renderizado SVG/PNG y lint geométrico + WCAG en Rust puro, sin GPU y de `< 2 MB` — **188× más rápido** y **192×–223× más pequeño** que `mermaid-cli` (Chromium), con **22 temas de nivel profesional** y **`--autofix`** verificado para agentes de IA.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Sitio web oficial](https://qybaihe.github.io/grf/) · [Explorador interactivo de temas](https://qybaihe.github.io/grf/#themes) · [Guía de Agentes y MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Informe de rendimiento](../../benches/RESULTS.md)**

[Inicio rápido](#quick-start) · [Galería de temas](#theme-gallery) · [Lint y Autofix](#lint-autofix) · [Rendimiento](#benchmark) · [Arquitectura](#architecture) · [CLI / WASM / MCP](#reference) · [Hoja de ruta](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="El mismo diagrama de flujo Mermaid renderizado por grf alternando los temas editorial, sketch, tokyo-night y cjk-ink: de forma determinista, en Rust puro y sin Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Inicio rápido

Con `grf` en tu `PATH`, renderiza el [flujo de inicio de sesión](../../examples/login_flow.mmd) o la [plantilla china de aprobación](../../examples/themes/cjk_approval_flow.mmd) incluidos desde la **raíz del repositorio**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` analiza Mermaid directamente en Rust, mide el avance real de los glifos (incluido el salto de línea CJK sensible a palabras), ejecuta una maquetación Sugiyama compuesta con enrutamiento por puertos perimetrales y genera SVG independientes o PNG con suavizado desde un único grafo de escena compartido. **Sin Chromium, sin Node.js, sin bibliotecas C y sin GPU.**

Códigos de salida: `0` = éxito / sin errores de lint · `1` = errores geométricos de lint o discrepancia semántica · `2` = error de análisis, E/S o uso de la CLI.

<a name="install"></a>
### Instalación

**Prompt de una sola frase para tu agente de IA** (pégalo en Claude Code, Codex, Cursor, Kimi Code o Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Instalación en una línea de terminal** (verificación SHA-256 obligatoria desde GitHub Releases):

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

También puedes descargar un binario precompilado desde [Releases](https://github.com/qybaihe/grf/releases), instalarlo desde crates.io o compilarlo desde el código fuente con Rust estable:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galería de temas: 4 familias, 22 ajustes WCAG AA

Cada ajuste supera un **contrato integrado de contraste WCAG 2.x AA** (texto de nodos y etiquetas de aristas **≥ 4.5:1**, bordes y conectores **≥ 3.0:1**). Los trazos a mano alzada usan un hash de semilla SplitMix64 + FNV-1a en Rust puro, por lo que **las salidas nativas y de `wasm32-unknown-unknown` son idénticas byte a byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Las cuatro familias de temas de grf — Editorial & Minimal, Developer IDE, Material & Sketch y CJK / Chinese — renderizadas sobre plantillas de flujo reales." width="960" />
</div>

| Familia | Ajustes (nombres canónicos) | Aspectos destacados del diseño |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Lavanda clásica de Mermaid; papel y tinta suizos con un único acento naranja tostado `#bf4520`; neutros estilo Notion/Linear; escala de grises lista para imprimir; pasteles semánticos aptos para daltonismo |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Derivados de dos colores mediante `Theme::from_bg_fg(bg, fg, opts)` con mezcla linear/sRGB y un suelo automático de contraste WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Trazos dobles a mano alzada sobre papel cálido con rellenos `solid`/`hachure`/`zigzag`; pizarra de tiza; plano de ingeniería con cuadrícula cian; terminal D2 con fósforo |
| **CJK / Chino** | `cjk-editorial`, `cjk-ink` | Ajuste de línea chino por palabras con reglas kinsoku, interlineado de `1.52×–1.58×`, relleno generoso, tinta de pincel sobre papel de arroz y rojo cinabrio de sello |

Todos los nombres anteriores (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) siguen funcionando como alias. Ejecuta `grf themes` para ver la familia, los alias, el modo claro/oscuro y las relaciones de contraste medidas de cada tema.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Explora los 22 ajustes en el **[Explorador interactivo de temas](https://qybaihe.github.io/grf/#themes)**, la galería autocontenida [`benches/themes_gallery.html`](../../benches/themes_gallery.html) o las composiciones por familia ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint geométrico + WCAG y `--autofix` verificado

Los agentes de programación de IA dominan la sintaxis de Mermaid, pero son ciegos a etiquetas superpuestas, rombos aplastados, relaciones de aspecto extremas y contrastes ilegibles. `grf lint` cierra ese ciclo con **15 reglas deterministas**, diagnósticos JSON estructurados con sugerencias `fix.action` concretas y un **`--autofix` que preserva la semántica**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Antes y después de grf lint --autofix: 4 errores text_overflow y una relación de aspecto de 0.23:1 se convierten en 0 problemas y una maquetación equilibrada de 1.28:1 conservando la semántica exacta." width="960" />
</div>

| Regla | Gravedad | Qué detecta |
| --- | --- | --- |
| `node_overlap` | `error` | Colisión de polígonos convexos entre nodos |
| `text_overflow` | `error` | Cuadro delimitador de la etiqueta fuera del interior de la forma |
| `edge_node_collision` | `error` | Segmento de arista enrutado atravesando un nodo no relacionado |
| `edge_crossing` | `warning` | Intersecciones transversales reales entre aristas (excluye corredores en abanico de puertos compartidos) |
| `edge_overlap` | `info` | Aristas no relacionadas compartiendo un segmento de canal colineal |
| `edge_label_overlap` | `warning` | Etiqueta de arista chocando con formas, títulos de clústeres, aristas u otras etiquetas (emite objetivos exactos de separación en px) |
| `edge_cluster_title_collision` | `warning` | Arista enrutada pasando por el título de un subgrafo |
| `subgraph_overlap` | `error` / `info` | Nodo hijo fuera del clúster, solapamiento entre clústeres hermanos o título de clúster demasiado ancho |
| `aspect_ratio` | `info` | Relación de aspecto extrema, validada simulando en memoria un cambio de dirección (o sugiriendo plegado en serpiente) |
| `awkward_line_break` | `info` | Salto de línea automático que parte una palabra ASCII, URL, número o identificador por la mitad |
| `disconnected_components` | `info` | Componentes insulares desconectados y desequilibrados |
| `canvas_void` | `info` | Pequeña isla junto a un flujo principal profundo que deja cuadrantes muertos en el lienzo |
| `excessive_spacing` | `warning` / `info` | Valores `nodeSpacing` / `rankSpacing` excesivamente inflados |
| `deep_chain_ranks` | `info` | Cadena larga y estrecha (≥ 8 rangos) que debería plegarse en etapas ortogonales |
| `low_contrast` | `warning` | Incumplimientos de WCAG AA en el tema activo y en `style`/`classDef`/`linkStyle` (texto `< 4.5:1`, trazos `< 3.0:1`), con un `suggested_color` que conserva el tono |

### Protección semántica (sin trucos para falsear arreglos)

Cada transformación candidata de `--autofix` se aplica al código fuente, se vuelve a analizar, maquetar y lintar en memoria, y **solo se confirma si**:
1. **Preserva la semántica exacta** (`grf::semantics`): el mismo conjunto de IDs de nodos, etiquetas visibles idénticas carácter a carácter tras normalizar espacios/`<br/>` (sin espacios inyectados en URL/identificadores y saltos CJK sin espacios), el mismo multiconjunto de aristas dirigidas y etiquetas, y **cero uso engañoso de aristas invisibles `~~~`**.
2. No introduce **nuevos errores, advertencias ni cruces**, y mejora estrictamente el problema objetivo.

Verifica en cualquier momento los diagramas editados a mano o por un agente:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Consulta la evaluación completa **15 / 15** de `--autofix` independiente y el estudio ciego **6 / 6** con subagentes en [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Comparativa frente a `mermaid-cli` (20 repositorios reales de código abierto)

Medido sobre **20 diagramas de flujo Mermaid complejos extraídos literalmente de 20 repositorios de código abierto con licencias permisivas** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V y más). Metodología, cifras por gráfico y auditorías visuales: [`benches/RESULTS.md`](../../benches/RESULTS.md) y [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf frente a mermaid-cli en latencia de arranque en frío, tamaño de instalación, RSS máximo, cruces de aristas y tasa de éxito de autocorrección verificada." width="960" />
</div>

| Métrica | **grf v0.1.0 (Rust puro)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Diferencia |
| --- | ---: | ---: | ---: |
| **Binario strippeado / huella de instalación** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, fuentes Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× más pequeño** |
| **Mediana de arranque en frío SVG (20 gráficos)** | **6.64 ms** | **1,283.12 ms** | **188.5× más rápido** |
| **RSS máximo (mediana / máx.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× menor** |
| **Lote: 20 SVG en un solo proceso caliente** | **109.1 ms** (5.5 ms/gráfico) | **9,151.2 ms** (persistent Chrome) | **83.9× más rápido** |
| **Cruces de aristas SVG totales (20 gráficos)** | **60** (`58` via `grf lint`, frente a `298` en Phase 1B) | **54** | A menos del 11 % de Dagre; **12/20** gráficos con 0 cruces |
| **Errores de lint geométrico (20 gráficos)** | **0** | n/a (sin motor de lint) | Verificación determinista |
| **`--autofix` verificado (15 casos dogfood)** | **15 / 15** conservan la semántica (**14 / 15** llegan a 0 problemas) | n/a | Creado para agentes autónomos |
| **Temas integrados** | **22 ajustes en 4 familias (todos WCAG AA) + derivación bicolor** | 4 Mermaid themes | Calidad de diseñador desde el primer momento |

### Evidencias y límites

- **Paridad honesta en cruces:** Dagre aún supera ligeramente a `grf` en abanicos bipartitos densos (`08_argo_workflows_tracing`: 39 frente a 36), mientras que la ordenación compuesta con nodos ficticios de borde y el enrutador de puertos perimetrales N/S/E/W de `grf` redujeron los cruces del corpus un **80 %** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Compromiso del subconjunto CJK:** Una fuente CJK completa ocupa 7–16 MB. Para mantenerse por debajo de `< 2 MB`, `grf` incrusta Liberation Sans (~73 KB) y el subconjunto Noto Sans SC Common-2500 (~812 KB: 2.525 ideogramas Han + 794 kanas/símbolos) bajo licencia SIL OFL. Los caracteres poco frecuentes recurren de forma determinista a métricas de ancho de Asia Oriental (EAW), o puedes pasar `--font /path/to/font.ttc`. Compilar con `--no-default-features` produce un binario de **~1.02 MB**.
- **Alcance de los tiempos:** Los arranques en frío son medianas de 7 (`grf`) y 5 (`mmdc`) ejecuciones intercaladas en procesos nuevos por gráfico en un Apple M5 Pro. Tu hardware y mezcla de diagramas variarán los milisegundos absolutos, pero no la brecha de dos órdenes de magnitud derivada de arrancar un navegador.

Reproducir localmente:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Arquitectura (renderizada por el propio `grf`)

Este diagrama de canalización es código fuente Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) maquetado y renderizado por **`grf --theme editorial`**, con **0 problemas de lint y 0 cruces de aristas**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Arquitectura en Rust puro de grf: fuente Mermaid → Analizador y AST → Métricas de fuentes y CJK → Maquetación Sugiyama compuesta → Grafo de escena compartido → Renderizadores SVG, PNG y Sketch junto con Lint geométrico + WCAG y autofix verificado." width="820" />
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

- **Árbol de dependencias en Rust puro:** `ttf-parser`, `tiny-skia`, `fdeflate` (codificación PNG directa con tabla CRC32 constante), `serde`, `serde_json`. Cero dependencias de C.
- **Grafo de escena compartido:** SVG (`src/render/svg.rs`), PNG con suavizado en CPU (`src/render/png.rs`) y trazos a mano alzada (`src/render/sketch.rs`) consumen exactamente la misma `Scene` y `FontSet`.
- **Determinismo Nativo == WASM:** La biblioteca `grf` **no utiliza API del SO, sistema de archivos, red ni reloj del sistema** — toda la E/S de archivos reside en la CLI. Sin aleatoriedad por orden de iteración de `HashMap`; las coordenadas se redondean a `0.01 px`.
- **Motor de maquetación compuesta:** Aplanamiento de árboles de subgrafos de igual dirección con nodos ficticios de borde/espaciador (`src/layout/compound.rs`), cribado de ciclos ponderado por cadenas (`dag.rs`), compactación simplex de red sobre bosque ajustado (`rank.rs`), barridos laminares de baricentro/mediana + conteo de cruces con árbol de Fenwick (`order.rs`) y enrutamiento perimetral por pistas de hueco planares (`route.rs`).

### Sintaxis de Mermaid soportada

- **Cabeceras y direcciones:** `flowchart` / `graph` con `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 formas de nodo:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, además de IDs simples.
- **Subgrafos:** `subgraph id [Title]` anidados, reemplazos de `direction`, referencias adelantadas, aristas hacia/desde IDs de clústeres y puertos de borde conscientes de cruces.
- **Aristas y etiquetas:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, etiquetas en línea (`-->|Yes|`, `-.retry.->`, `--UART-->`), cadenas, grupos `A & B --> C & D`, `<br/>` y `\n`, entidades HTML/Mermaid y tipografía mixta CJK + latina.
- **Estilos y configuración:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` y extensiones de `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Referencia de CLI / Biblioteca / WASM / MCP

### Comandos de la CLI

| Comando | Propósito |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Renderizar SVG independiente o PNG de alta densidad (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Renderizar muchos diagramas en un solo proceso (analiza las fuentes una sola vez) |
| `grf lint <in.mmd> [--format text\|json]` | Ejecutar las 15 reglas de geometría, legibilidad y WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Previsualizar o aplicar correcciones verificadas que preservan la semántica |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Demostrar que un candidato conserva nodos, etiquetas y aristas exactos |
| `grf themes` | Listar los 22 ajustes, alias, modos y relaciones de contraste WCAG medidas |
| `grf mcp` | Iniciar el servidor MCP stdio JSON-RPC 2.0 sin `tokio` (4 herramientas) |
| `grf doctor [--verify-handshake]` | Comprobar binario, fuentes, configuración de clientes y handshake MCP en vivo |

### Biblioteca de Rust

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

El crate `grf` compila limpiamente a `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Como los bytes de fuente se pasan explícitamente mediante `FontSet::with_font_bytes(...)` y los trazos a mano alzada tienen semilla determinista, WASM en el navegador produce **salidas SVG y PNG idénticas byte por byte** a la CLI nativa.

### MCP y Skill para agentes

`grf mcp` expone **4 herramientas enfocadas** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), además de `initialize.instructions` integrado y el recurso `grf://skill/SKILL.md`, para que los agentes rendericen, diagnostiquen y reparen diagramas sin adivinar coordenadas:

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

Lee la guía completa de protocolo y configuración de clientes en **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** y **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Hoja de ruta

- [x] **Fase 1 — Motor central y corpus de 20 repositorios:** analizador Mermaid, maquetación Sugiyama, renderizadores SVG/PNG, fuentes Latin + CJK incrustadas, 8 reglas de lint geométrico (binario `< 2 MB`).
- [x] **Fase 2 — Maquetación compuesta, 22 temas y `--autofix` verificado:** ordenación compuesta aplanada + puertos perimetrales (`298 → 60` cruces), 15 reglas de lint incluida WCAG `low_contrast`, 22 ajustes en 4 familias, motor sketch determinista, autocorrección `15/15` con semántica preservada, MCP + Agent Skill.
- [ ] **Fase 3 — Más tipos de diagramas Mermaid:** los siguientes son los diagramas de secuencia y de entidad-relación (ER), reutilizando las mismas métricas de fuentes, motor de temas, grafo de escena y canalización de lint.
- [ ] **Cobertura ampliada de diagramas de flujo:** subconjunto `flowchart-elk`, etiquetas con cadenas Markdown, enlaces `click` interactivos en la salida SVG y función opcional de fuente CJK ampliada comprimida en WOFF2.
- [ ] **Empaquetado y ecosistema:** publicación del envoltorio npm/WASM, enrutamiento más compacto de abanicos bipartitos densos (`08_argo`) y reserva de corredores para etiquetas durante el cálculo de huecos entre rangos.

---

<a name="languages"></a>
## Idiomas

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · **Español** · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Licencia

Doble licencia **MIT OR Apache-2.0** — consulta [`LICENSE-MIT`](../../LICENSE-MIT) y [`LICENSE-APACHE`](../../LICENSE-APACHE). Las fuentes incluidas (Liberation Sans y el subconjunto Noto Sans SC) se distribuyen bajo SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
