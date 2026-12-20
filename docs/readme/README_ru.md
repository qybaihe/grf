<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: компоновка, рендеринг и линтинг Mermaid на чистом Rust

Движок компоновки блок-схем Mermaid, рендеринга SVG/PNG и проверки геометрии и контраста WCAG на чистом Rust без GPU размером `< 2 MB` — в **188× быстрее** и в **198×–223× меньше**, чем `mermaid-cli` (Chromium), с **22 дизайнерскими темами** и проверенным **`--autofix`** для ИИ-агентов.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Официальный сайт](https://qybaihe.github.io/grf/) · [Интерактивный каталог тем](https://qybaihe.github.io/grf/#themes) · [Руководство по Agent и MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Отчёт о бенчмарках](../../benches/RESULTS.md)**

[Быстрый старт](#quick-start) · [Галерея тем](#theme-gallery) · [Линтинг и автоисправление](#lint-autofix) · [Бенчмарк](#benchmark) · [Архитектура](#architecture) · [CLI / WASM / MCP](#reference) · [Дорожная карта](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Одна и та же блок-схема Mermaid, отрисованная grf в темах editorial, sketch, tokyo-night и cjk-ink — детерминированно, на чистом Rust и без Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Быстрый старт

Когда `grf` доступен в `PATH`, отрисуйте из **корня репозитория** встроенную [схему входа](../../examples/login_flow.mmd) или [шаблон согласования на китайском](../../examples/themes/cjk_approval_flow.mmd):

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` напрямую разбирает Mermaid на Rust, измеряет реальную ширину глифов (включая перенос CJK по словам), выполняет составную компоновку Сугиямы с маршрутизацией через периметральные порты и генерирует автономный SVG или сглаженный PNG из единого графа сцены. **Без Chromium, без Node.js, без C-библиотек и без GPU.**

Коды возврата: `0` = успех / нет ошибок линтера · `1` = ошибки геометрии или нарушение семантики · `2` = ошибка разбора, ввода-вывода или аргументов CLI.

<a name="install"></a>
### Установка

**Промпт в одно предложение для вашего ИИ-агента** (вставьте в Claude Code, Codex, Cursor, Kimi Code или Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Установка одной строкой в терминале** (строгая проверка SHA-256 из GitHub Releases):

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

Также можно скачать готовый бинарник на странице [Releases](https://github.com/qybaihe/grf/releases), установить с crates.io или собрать из исходников стабильной версией Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Галерея тем: 4 семейства, 22 пресета WCAG AA

Каждый пресет проходит встроенную проверку **контраста WCAG 2.x AA** (текст узлов и подписей рёбер **≥ 4.5:1**, рамки и соединители **≥ 3.0:1**). Рукописные штрихи генерируются на чистом Rust через SplitMix64 + хеш FNV-1a, поэтому **результат в нативном коде и в `wasm32-unknown-unknown` совпадает побайтово**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Четыре семейства тем grf — Editorial & Minimal, Developer IDE, Material & Sketch и CJK / Chinese — на реальных шаблонах блок-схем." width="960" />
</div>

| Семейство | Пресеты (канонические имена) | Особенности дизайна |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Классическая лавандовая палитра Mermaid; швейцарская бумага и тушь с одним жжено-оранжевым акцентом `#bf4520`; нейтральные палитры Notion/Linear; чистая градация серого для печати; семантические пастельные цвета с учётом дальтонизма |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Генерация из двух цветов через `Theme::from_bg_fg(bg, fg, opts)` со смешиванием в linear/sRGB и автоматическим соблюдением порога контраста WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Рукописные двойные штрихи на тёплой бумаге с заливкой `solid`/`hachure`/`zigzag`; меловая доска; инженерная синька с голубой сеткой; фосфорный терминал D2 |
| **CJK / Китайский** | `cjk-editorial`, `cjk-ink` | Перенос китайского текста по словам и правила кинсоку, межстрочный интервал `1.52×–1.58×`, щедрые отступы, рисовая бумага, мазки тушью и киноварно-красная печать |

Все прежние названия (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` и др.) продолжают работать как псевдонимы. Выполните `grf themes`, чтобы увидеть семейство, псевдонимы, светлый/тёмный режим и точные коэффициенты контраста каждой темы.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Изучите все 22 пресета в **[Интерактивном каталоге тем](https://qybaihe.github.io/grf/#themes)**, в автономной галерее [`benches/themes_gallery.html`](../../benches/themes_gallery.html) или в сводных карточках семейств ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Геометрия + линтинг WCAG и проверенный `--autofix`

ИИ-агенты отлично пишут синтаксис Mermaid, но не замечают наложения подписей, сплющенных ромбов, экстремальных пропорций и нечитаемого контраста. `grf lint` закрывает этот цикл благодаря **15 детерминированным правилам**, структурированной JSON-диагностике с конкретными подсказками `fix.action` и **`--autofix` с сохранением семантики**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="До и после grf lint --autofix: 4 ошибки text_overflow и пропорция 0.23:1 превращаются в 0 проблем и сбалансированную компоновку 1.28:1 с полным сохранением семантики." width="960" />
</div>

| Правило | Важность | Что обнаруживает |
| --- | --- | --- |
| `node_overlap` | `error` | Пересечение выпуклых многоугольников узлов |
| `text_overflow` | `error` | Выход ограничивающей рамки подписи за внутренние границы фигуры |
| `edge_node_collision` | `error` | Прохождение сегмента ребра через посторонний узел |
| `edge_crossing` | `warning` | Истинные поперечные пересечения рёбер (исключая коридоры ветвления из общих портов) |
| `edge_overlap` | `info` | Использование посторонними рёбрами общего коллинеарного сегмента маршрута |
| `edge_label_overlap` | `warning` | Столкновение подписи ребра с фигурами, заголовками кластеров, рёбрами или другими подписями (указывает точные отступы в px) |
| `edge_cluster_title_collision` | `warning` | Прохождение ребра сквозь заголовок подграфа |
| `subgraph_overlap` | `error` / `info` | Выход дочернего узла за пределы кластера, наложение соседних кластеров или слишком широкий заголовок |
| `aspect_ratio` | `info` | Экстремальное соотношение сторон, проверенное симуляцией смены направления в памяти (или подсказка о змейке) |
| `awkward_line_break` | `info` | Автоматический перенос строки, разрывающий слово ASCII, URL, число или идентификатор посередине |
| `disconnected_components` | `info` | Несбалансированные несвязные компоненты-«острова» |
| `canvas_void` | `info` | Маленький «остров» рядом с глубоким основным потоком, оставляющий пустые квадранты холста |
| `excessive_spacing` | `warning` / `info` | Чрезмерно раздутые значения `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | Длинная узкая цепочка (≥ 8 рангов), которую стоит сложить в ортогональные этапы |
| `low_contrast` | `warning` | Нарушения WCAG AA в активной теме и переопределениях `style`/`classDef`/`linkStyle` (текст `< 4.5:1`, обводка `< 3.0:1`) с сохраняющим оттенок `suggested_color` |

### Семантическая защита (никаких «читерских» исправлений)

Каждое кандидатное преобразование `--autofix` применяется к исходнику, заново разбирается, компонуется и проверяется линтером в памяти — и применяется **только если** оно:
1. **Сохраняет точную семантику** (`grf::semantics`): идентичный набор ID узлов, посимвольно точные видимые подписи после нормализации пробелов/`<br/>` (без вставки пробелов в URL/идентификаторы и без пробелов при переносе CJK), идентичное мультимножество направленных рёбер и их подписей, **ноль скрытых рёбер `~~~` ради обхода проверок**.
2. Не добавляет **ни одной новой ошибки, предупреждения или пересечения** и строго улучшает целевую метрику.

Проверяйте схемы после ручного или агентского редактирования в любой момент:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Полная оценка **15 / 15** автономного `--autofix` и слепое исследование **6 / 6** субагентов приведены в [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Сравнение с `mermaid-cli` (20 реальных open-source репозиториев)

Замеры выполнены на **20 сложных блок-схемах Mermaid, дословно извлечённых из 20 репозиториев с permissive-лицензиями** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V и другие). Методология, пометодичные числа по каждой схеме и визуальный аудит: [`benches/RESULTS.md`](../../benches/RESULTS.md) и [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Сравнение grf и mermaid-cli по холодному старту, размеру установки, пиковому RSS, числу пересечений рёбер и успешности автоисправлений." width="960" />
</div>

| Метрика | **grf v0.1.0 (Чистый Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Разница |
| --- | ---: | ---: | ---: |
| **Бинарник после strip / размер установки** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, шрифты Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **В 198×–223× меньше** |
| **Медианный холодный старт SVG (20 схем)** | **6.64 ms** | **1,283.12 ms** | **В 188.5× быстрее** |
| **Пиковый RSS (медиана / макс.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **В 48.4× ниже** |
| **Пакетная обработка: 20 SVG в одном процессе** | **109.1 ms** (5.5 ms/схему) | **9,151.2 ms** (persistent Chrome) | **В 83.9× быстрее** |
| **Всего пересечений рёбер в SVG (20 схем)** | **60** (`58` via `grf lint`, против `298` в Phase 1B) | **54** | В пределах 11% от Dagre; **12/20** схем без пересечений |
| **Ошибки геометрического линтера (20 схем)** | **0** | n/a (нет линтера) | Детерминированная проверка |
| **Проверенный `--autofix` (15 dogfood-кейсов)** | **15 / 15** с сохранением семантики (**14 / 15** без единой проблемы) | n/a | Создан для автономных агентов |
| **Встроенные темы** | **22 пресета в 4 семействах (все WCAG AA) + генерация из 2 цветов** | 4 Mermaid themes | Дизайнерский уровень из коробки |

### Доказательная база и ограничения

- **Честно о пересечениях:** На плотных двудольных графах с сильным ветвлением (`08_argo_workflows_tracing`: 39 против 36) Dagre по-прежнему немного впереди. При этом составное упорядочивание с фиктивными узлами границ и маршрутизатор периметральных портов N/S/E/W в `grf` сократили общее число пересечений на **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Компромисс с подмножеством CJK:** Полный CJK-шрифт весит 7–16 МБ. Чтобы уложиться в `< 2 MB`, `grf` включает Liberation Sans (~73 КБ) и подмножество Noto Sans SC Common-2500 (~812 КБ: 2 525 иероглифов + 794 знака каны и символов) под лицензией SIL OFL. Редкие кодовые точки детерминированно откатываются на метрики East Asian Width (EAW), либо можно передать `--font /path/to/font.ttc`. Сборка с `--no-default-features` уменьшает бинарник до **~1.02 МБ**.
- **Условия замеров:** Холодный старт — это медиана из 7 (`grf`) и 5 (`mmdc`) чередующихся запусков в новых процессах на каждую схему на Apple M5 Pro. На вашем железе и ваших схемах абсолютные миллисекунды изменятся, но двухпорядковый разрыв из-за запуска браузера сохранится.

Воспроизведение локально:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Архитектура (отрисовано самим `grf`)

Эта схема конвейера — исходник Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)), скомпонованный и отрисованный командой **`grf --theme editorial`** с **0 проблем линтера и 0 пересечений рёбер**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Архитектура grf на чистом Rust: исходник Mermaid → Парсер и AST → Метрики шрифтов и CJK → Составная компоновка Сугиямы → Общий граф сцены → Рендереры SVG, PNG, Sketch и линтер геометрии + WCAG с проверенным автоисправлением." width="820" />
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

- **Дерево зависимостей на чистом Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (прямое кодирование PNG с таблицей CRC32), `serde`, `serde_json`. Ноль зависимостей от C.
- **Общий граф сцены:** SVG (`src/render/svg.rs`), сглаженный на CPU PNG (`src/render/png.rs`) и рукописные штрихи (`src/render/sketch.rs`) используют один и тот же `Scene` и `FontSet`.
- **Детерминизм Native == WASM:** Библиотека `grf` **не обращается к API ОС, файловой системы, сети или системных часов** — весь файловый ввод-вывод находится в CLI. Никакой случайности от порядка итерации `HashMap`; координаты округляются до `0.01 px`.
- **Движок составной компоновки:** Выравнивание однонаправленных деревьев подграфов с фиктивными узлами границ и распорками (`src/layout/compound.rs`), просеивание циклов с весами цепочек (`dag.rs`), сжатие методом сетевого симплекса на узком лесе (`rank.rs`), ламинарные проходы барицентров/медиан + подсчёт пересечений деревом Фенвика (`order.rs`) и планарная маршрутизация по трекам зазоров и периметру (`route.rs`).

### Поддерживаемый синтаксис Mermaid

- **Заголовки и направления:** `flowchart` / `graph` с направлениями `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 форм узлов:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, а также простые ID.
- **Подграфы:** Вложенные `subgraph id [Title]`, переопределения `direction`, прямые ссылки, рёбра к/от ID кластеров, порты на границах с учётом пересечений.
- **Рёбра и подписи:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, встроенные подписи (`-->|Yes|`, `-.retry.->`, `--UART-->`), цепочки, группы `A & B --> C & D`, `<br/>` и `\n`, сущности HTML/Mermaid, смешанная типографика CJK + Latin.
- **Стили и конфигурация:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` и расширения `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Справочник CLI / библиотеки / WASM / MCP

### Команды CLI

| Команда | Назначение |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Отрисовка автономного SVG или PNG с высоким DPI |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Пакетная отрисовка множества схем в одном процессе (шрифты разбираются один раз) |
| `grf lint <in.mmd> [--format text\|json]` | Запуск всех 15 правил геометрии, читаемости и WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Предпросмотр или применение проверенных исправлений с сохранением семантики |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Доказательство того, что кандидат сохраняет точные узлы, подписи и рёбра |
| `grf themes` | Список всех 22 пресетов, псевдонимов, режимов и замеренных коэффициентов WCAG |
| `grf mcp` | Запуск MCP-сервера stdio JSON-RPC 2.0 без `tokio` (4 инструмента) |
| `grf doctor [--verify-handshake]` | Проверка бинарника, шрифтов, конфигурации клиентов и живого MCP-рукопожатия |

### Библиотека Rust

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

Крейт `grf` без проблем компилируется в `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Поскольку байты шрифтов передаются явно через `FontSet::with_font_bytes(...)`, а рукописные штрихи детерминированно инициализируются зерном, браузерный WASM выдаёт **побайтово идентичный нативному CLI результат SVG и PNG**.

### MCP и навык для агента (Agent Skill)

`grf mcp` предоставляет **4 сфокусированных инструмента** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), встроенные `initialize.instructions` и ресурс `grf://skill/SKILL.md` — агенты могут отрисовывать, диагностировать и исправлять схемы, не угадывая координаты:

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

Полное руководство по протоколу и настройке клиентов читайте в **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** и **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Дорожная карта

- [x] **Фаза 1 — Базовый движок и корпус из 20 репозиториев:** парсер Mermaid, компоновка Сугиямы, рендереры SVG/PNG, встроенные шрифты Latin + CJK, 8 правил геометрического линтинга (бинарник `< 2 MB`).
- [x] **Фаза 2 — Составная компоновка, 22 темы и проверенный `--autofix`:** плоское составное упорядочивание + периметральные порты (`298 → 60` пересечений), 15 правил линтинга включая WCAG `low_contrast`, 22 пресета в 4 семействах, детерминированный sketch-движок, автоисправление с сохранением семантики `15/15`, MCP + Agent Skill.
- [ ] **Фаза 3 — Больше типов диаграмм Mermaid:** следующими идут диаграммы последовательностей (Sequence) и диаграммы «сущность-связь» (ER) с переиспользованием тех же метрик шрифтов, движка тем, графа сцены и конвейера линтинга.
- [ ] **Расширенная поддержка блок-схем:** подмножество `flowchart-elk`, подписи в формате Markdown, интерактивные ссылки `click` в SVG и опциональная функция расширенного CJK-шрифта со сжатием WOFF2.
- [ ] **Пакетирование и экосистема:** публикация обёртки npm/WASM, более плотная маршрутизация веерных связей в двудольных графах (`08_argo`) и резервирование коридоров под подписи при расчёте межранговых промежутков.

---

<a name="languages"></a>
## Языки

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Лицензия

Двойная лицензия **MIT OR Apache-2.0** — см. [`LICENSE-MIT`](../../LICENSE-MIT) и [`LICENSE-APACHE`](../../LICENSE-APACHE). Встроенные шрифты (Liberation Sans и подмножество Noto Sans SC) распространяются по лицензии SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
