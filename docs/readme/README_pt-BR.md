<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · **Português (Brasil)** · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Layout, renderização e lint de Mermaid em Rust puro

Motor de layout de fluxogramas Mermaid, renderizador SVG/PNG e lint geométrico + WCAG em Rust puro, sem GPU e com `< 2 MB` — **188× mais rápido** e **198×–223× menor** que o `mermaid-cli` (Chromium), com **22 temas de nível profissional** e **`--autofix`** verificado para agentes de IA.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Site oficial](https://qybaihe.github.io/grf/) · [Explorador interativo de temas](https://qybaihe.github.io/grf/#themes) · [Guia de Agentes e MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Relatório de benchmark](../../benches/RESULTS.md)**

[Início rápido](#quick-start) · [Galeria de temas](#theme-gallery) · [Lint e Autofix](#lint-autofix) · [Benchmark](#benchmark) · [Arquitetura](#architecture) · [CLI / WASM / MCP](#reference) · [Roadmap](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="O mesmo fluxograma Mermaid renderizado pelo grf alternando entre os temas editorial, sketch, tokyo-night e cjk-ink — de forma determinística, em Rust puro e sem Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Início rápido

Com `grf` no seu `PATH`, renderize o [fluxo de login](../../examples/login_flow.mmd) ou o [modelo de aprovação em chinês](../../examples/themes/cjk_approval_flow.mmd) incluídos a partir da **raiz do repositório**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

O `grf` analisa Mermaid diretamente em Rust, mede a largura real dos glifos (incluindo quebra de linha CJK por palavra), executa um layout Sugiyama composto com roteamento por portas perimetrais e gera SVG independente ou PNG com antialiasing a partir de um único grafo de cena compartilhado. **Sem Chromium, sem Node.js, sem bibliotecas C e sem GPU.**

Códigos de saída: `0` = sucesso / sem erros de lint · `1` = erros de lint geométrico ou divergência semântica · `2` = erro de análise, E/S ou uso da CLI.

<a name="install"></a>
### Instalação

**Prompt de uma frase para o seu agente de IA** (cole no Claude Code, Codex, Cursor, Kimi Code ou Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Instalação em uma linha de terminal** (verificação SHA-256 obrigatória do GitHub Releases):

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

Ou baixe um binário pré-compilado em [Releases](https://github.com/qybaihe/grf/releases), instale pelo crates.io ou compile a partir do código-fonte com Rust estável:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Galeria de temas: 4 famílias, 22 predefinições WCAG AA

Cada predefinição cumpre um **contrato integrado de contraste WCAG 2.x AA** (texto de nós e rótulos de arestas **≥ 4.5:1**, bordas e conectores **≥ 3.0:1**). Os traços desenhados à mão usam hash de semente SplitMix64 + FNV-1a em Rust puro, garantindo que **as saídas nativas e `wasm32-unknown-unknown` sejam idênticas byte a byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="As quatro famílias de temas do grf — Editorial & Minimal, Developer IDE, Material & Sketch e CJK / Chinese — renderizadas em modelos reais de fluxogramas." width="960" />
</div>

| Família | Predefinições (nomes canônicos) | Destaques de design |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Lavanda clássica do Mermaid; papel e tinta suíços com um único acento tangerina queimada `#bf4520`; neutros estilo Notion/Linear; tons de cinza ideais para impressão; pastéis semânticos seguros para daltônicos |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Derivados de duas cores via `Theme::from_bg_fg(bg, fg, opts)` com mistura linear/sRGB e piso automático de contraste WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Traços duplos à mão livre em papel quente com preenchimentos `solid`/`hachure`/`zigzag`; quadro-negro a giz; blueprint de engenharia com grade ciano; terminal D2 com fósforo |
| **CJK / Chinês** | `cjk-editorial`, `cjk-ink` | Quebra de linha chinesa por palavra com regras kinsoku, entrelinha de `1.52×–1.58×`, preenchimento interno generoso, tinta de pincel em papel de arroz e vermelho cinábrio de selo |

Todos os nomes antigos (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu`, …) continuam funcionando como aliases. Execute `grf themes` para ver a família, os aliases, o modo claro/escuro e as taxas de contraste medidas de cada tema.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Explore as 22 predefinições no **[Explorador interativo de temas](https://qybaihe.github.io/grf/#themes)**, na galeria autocontida [`benches/themes_gallery.html`](../../benches/themes_gallery.html) ou nos painéis por família ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Lint geométrico + WCAG e `--autofix` verificado

Agentes de codificação de IA são ótimos em escrever sintaxe Mermaid, mas não enxergam rótulos sobrepostos, losangos espremidos, proporções extremas e contrastes ilegíveis. O `grf lint` fecha esse ciclo com **15 regras determinísticas**, diagnósticos JSON estruturados com dicas concretas de `fix.action` e um **`--autofix` que preserva a semântica**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Antes e depois do grf lint --autofix: 4 erros text_overflow e proporção de 0.23:1 tornam-se 0 problemas e um layout equilibrado de 1.28:1 com a semântica exata preservada." width="960" />
</div>

| Regra | Gravidade | O que detecta |
| --- | --- | --- |
| `node_overlap` | `error` | Colisão de polígonos convexos entre nós |
| `text_overflow` | `error` | Caixa delimitadora do rótulo fora do interior da forma |
| `edge_node_collision` | `error` | Segmento de aresta roteado cortando um nó não relacionado |
| `edge_crossing` | `warning` | Cruzamentos transversais reais entre arestas (corredores em leque de portas compartilhadas são isentos) |
| `edge_overlap` | `info` | Arestas não relacionadas compartilhando um segmento de canal colinear |
| `edge_label_overlap` | `warning` | Rótulo de aresta colidindo com formas, títulos de clusters, arestas ou outros rótulos (emite metas exatas de espaçamento em px) |
| `edge_cluster_title_collision` | `warning` | Aresta roteada passando pelo título de um subgrafo |
| `subgraph_overlap` | `error` / `info` | Nó filho fora do cluster, sobreposição de clusters irmãos ou título de cluster largo demais |
| `aspect_ratio` | `info` | Proporção extrema de largura/altura, validada por simulação de mudança de direção na memória (ou dica de dobra em serpente) |
| `awkward_line_break` | `info` | Quebra de linha automática dividindo palavra ASCII, URL, número ou identificador no meio |
| `disconnected_components` | `info` | Componentes desconectados em ilhas desequilibradas |
| `canvas_void` | `info` | Pequena ilha ao lado de um fluxo principal profundo deixando quadrantes vazios na tela |
| `excessive_spacing` | `warning` / `info` | Substituições de `nodeSpacing` / `rankSpacing` excessivamente infladas |
| `deep_chain_ranks` | `info` | Cadeia longa e estreita (≥ 8 níveis) que deveria ser dobrada em estágios ortogonais |
| `low_contrast` | `warning` | Falhas de WCAG AA no tema ativo e em `style`/`classDef`/`linkStyle` (texto `< 4.5:1`, traços `< 3.0:1`), com `suggested_color` que preserva o matiz |

### Proteção semântica (sem correções fraudulentas)

Cada transformação candidata do `--autofix` é aplicada ao código-fonte, reanalisada, reposicionada e lintada novamente na memória, sendo confirmada **somente se**:
1. **Preservar a semântica exata** (`grf::semantics`): mesmo conjunto de IDs de nós, rótulos visíveis idênticos caractere a caractere após normalização de espaços/`<br/>` (sem espaços injetados em URLs/identificadores e quebras CJK sem espaços), mesmo multiconjunto de arestas direcionadas e rótulos, **zero trapaça com arestas invisíveis `~~~`**.
2. Não introduzir **novos erros, avisos ou cruzamentos**, melhorando estritamente o problema alvo.

Verifique diagramas editados manualmente ou por agentes a qualquer momento:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Veja a avaliação completa **15 / 15** do `--autofix` independente e o estudo cego **6 / 6** com subagentes em [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Benchmark vs `mermaid-cli` (20 repositórios reais de código aberto)

Medido em **20 fluxogramas Mermaid complexos extraídos literalmente de 20 repositórios de código aberto com licenças permissivas** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V e mais). Metodologia, números por gráfico e auditorias visuais: [`benches/RESULTS.md`](../../benches/RESULTS.md) e [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="grf comparado ao mermaid-cli em latência de inicialização a frio, tamanho de instalação, RSS de pico, cruzamentos de arestas e taxa de sucesso de autocorreção verificada." width="960" />
</div>

| Métrica | **grf v0.1.0 (Rust puro)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Diferença |
| --- | ---: | ---: | ---: |
| **Binário strippado / tamanho da instalação** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, fontes Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× menor** |
| **Mediana de inicialização a frio SVG (20 gráficos)** | **6.64 ms** | **1,283.12 ms** | **188.5× mais rápido** |
| **RSS de pico (mediana / máx.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× menor** |
| **Lote: 20 SVGs em um único processo aquecido** | **109.1 ms** (5.5 ms/gráfico) | **9,151.2 ms** (persistent Chrome) | **83.9× mais rápido** |
| **Total de cruzamentos de arestas SVG (20 gráficos)** | **60** (`58` via `grf lint`, contra `298` na Phase 1B) | **54** | Dentro de 11% do Dagre; **12/20** gráficos com 0 cruzamentos |
| **Erros de lint geométrico (20 gráficos)** | **0** | n/a (sem motor de lint) | Verificação determinística |
| **`--autofix` verificado (15 casos dogfood)** | **15 / 15** com semântica preservada (**14 / 15** chegam a 0 problemas) | n/a | Feito para agentes autônomos |
| **Temas integrados** | **22 predefinições em 4 famílias (todas WCAG AA) + derivação bicolor** | 4 Mermaid themes | Qualidade de designer pronta para uso |

### Evidências e limites

- **Paridade honesta de cruzamentos:** O Dagre ainda leva pequena vantagem em leques bipartidos densos (`08_argo_workflows_tracing`: 39 contra 36), enquanto a ordenação composta com nós fictícios de borda e o roteador de portas perimetrais N/S/E/W do `grf` reduziram os cruzamentos do corpus em **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Compromisso do subconjunto CJK:** Uma fonte CJK completa tem 7–16 MB. Para ficar abaixo de `< 2 MB`, o `grf` incorpora Liberation Sans (~73 KB) e o subconjunto Noto Sans SC Common-2500 (~812 KB: 2.525 ideogramas Han + 794 kanas/símbolos) sob licença SIL OFL. Caracteres raros recorrem deterministicamente às métricas de largura do Leste Asiático (EAW), ou você pode passar `--font /path/to/font.ttc`. Compilar com `--no-default-features` gera um binário de **~1.02 MB**.
- **Escopo das medições:** As inicializações a frio são medianas de 7 (`grf`) e 5 (`mmdc`) execuções intercaladas em novos processos por gráfico em um Apple M5 Pro. Seu hardware e mix de diagramas mudarão os milissegundos absolutos, mas não a diferença de duas ordens de grandeza causada pela inicialização do navegador.

Reproduza localmente:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Arquitetura (renderizada pelo próprio `grf`)

Este diagrama de pipeline é código-fonte Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) posicionado e renderizado pelo **`grf --theme editorial`**, com **0 problemas de lint e 0 cruzamentos de arestas**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Arquitetura em Rust puro do grf: fonte Mermaid → Analisador e AST → Métricas de fontes e CJK → Layout Sugiyama composto → Grafo de cena compartilhado → Renderizadores SVG, PNG, Sketch e Lint geométrico + WCAG com autofix verificado." width="820" />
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

- **Árvore de dependências em Rust puro:** `ttf-parser`, `tiny-skia`, `fdeflate` (codificação PNG direta com tabela CRC32 constante), `serde`, `serde_json`. Zero dependências C.
- **Grafo de cena compartilhado:** SVG (`src/render/svg.rs`), PNG com antialiasing na CPU (`src/render/png.rs`) e traços à mão livre (`src/render/sketch.rs`) consomem exatamente a mesma `Scene` e `FontSet`.
- **Determinismo Nativo == WASM:** A biblioteca `grf` **não usa APIs de SO, sistema de arquivos, rede ou relógio do sistema** — toda E/S de arquivo fica na CLI. Sem aleatoriedade de ordem de iteração de `HashMap`; as coordenadas são arredondadas para `0.01 px`.
- **Motor de layout composto:** Achatamento de árvores de subgrafos de mesma direção com nós fictícios de borda/espaçador (`src/layout/compound.rs`), peneiramento de ciclos ponderado por cadeia (`dag.rs`), compactação simplex de rede em floresta compacta (`rank.rs`), varreduras laminares de baricentro/mediana + contagem de cruzamentos com árvore de Fenwick (`order.rs`) e roteamento perimetral planar por trilhas de vão (`route.rs`).

### Sintaxe Mermaid suportada

- **Cabeçalhos e direções:** `flowchart` / `graph` com `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 formas de nó:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, além de IDs simples.
- **Subgrafos:** `subgraph id [Title]` aninhados, substituições de `direction`, referências futuras, arestas de/para IDs de clusters, portas de borda conscientes de cruzamentos.
- **Arestas e rótulos:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, rótulos inline (`-->|Yes|`, `-.retry.->`, `--UART-->`), cadeias, grupos `A & B --> C & D`, `<br/>` e `\n`, entidades HTML/Mermaid, tipografia mista CJK + latina.
- **Estilos e configuração:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` e extensões do `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Referência de CLI / Biblioteca / WASM / MCP

### Comandos da CLI

| Comando | Finalidade |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Renderizar SVG independente ou PNG de alta densidade (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Renderizar vários diagramas em um único processo (analisa as fontes uma só vez) |
| `grf lint <in.mmd> [--format text\|json]` | Executar todas as 15 regras de geometria, legibilidade e WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Visualizar ou aplicar correções verificadas que preservam a semântica |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Provar que um candidato preserva exatamente nós, rótulos e arestas |
| `grf themes` | Listar as 22 predefinições, aliases, modos e taxas de contraste WCAG medidas |
| `grf mcp` | Iniciar o servidor MCP stdio JSON-RPC 2.0 sem `tokio` (4 ferramentas) |
| `grf doctor [--verify-handshake]` | Verificar binário, fontes, configuração do cliente e handshake MCP ao vivo |

### Biblioteca Rust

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

O crate `grf` compila limpo para `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Como os bytes de fonte são passados explicitamente via `FontSet::with_font_bytes(...)` e os traços à mão livre têm semente determinística, o WASM no navegador produz **saídas SVG e PNG idênticas byte por byte** às da CLI nativa.

### MCP e Skill de Agente

O `grf mcp` expõe **4 ferramentas focadas** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), além de `initialize.instructions` integrado e o recurso `grf://skill/SKILL.md` — permitindo que agentes renderizem, diagnostiquem e reparem diagramas sem adivinhar coordenadas:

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

Leia o guia completo de protocolo e configuração de clientes em **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** e **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Roadmap

- [x] **Fase 1 — Motor central e corpus de 20 repositórios:** analisador Mermaid, layout Sugiyama, renderizadores SVG/PNG, fontes Latin + CJK incorporadas, 8 regras de lint geométrico (binário `< 2 MB`).
- [x] **Fase 2 — Layout composto, 22 temas e `--autofix` verificado:** ordenação composta achatada + portas perimetrais (`298 → 60` cruzamentos), 15 regras de lint incluindo WCAG `low_contrast`, 22 predefinições em 4 famílias, motor sketch determinístico, autocorreção `15/15` preservando semântica, MCP + Agent Skill.
- [ ] **Fase 3 — Mais tipos de diagramas Mermaid:** diagramas de sequência e entidade-relacionamento (ER) vêm a seguir, reutilizando as mesmas métricas de fonte, motor de temas, grafo de cena e pipeline de lint.
- [ ] **Cobertura estendida de fluxogramas:** subconjunto `flowchart-elk`, rótulos em strings Markdown, links `click` interativos na saída SVG e recurso opcional de fonte CJK estendida comprimida em WOFF2.
- [ ] **Empacotamento e ecossistema:** publicação do wrapper npm/WASM, roteamento mais compacto de leques bipartidos densos (`08_argo`) e reserva de corredores para rótulos durante o cálculo de espaçamento entre níveis.

---

<a name="languages"></a>
## Idiomas

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · **Português (Brasil)** · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Licença

Licenciado sob dupla licença **MIT OR Apache-2.0** — veja [`LICENSE-MIT`](../../LICENSE-MIT) e [`LICENSE-APACHE`](../../LICENSE-APACHE). As fontes incluídas (Liberation Sans e subconjunto Noto Sans SC) são licenciadas sob SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
