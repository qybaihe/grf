<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: компонування, рендеринг і лінтинг Mermaid на чистому Rust

Рушій компонування блок-схем Mermaid, рендерингу SVG/PNG і перевірки геометрії та контрасту WCAG на чистому Rust без GPU розміром `< 2 MB` — у **188× швидший** і в **192×–223× менший**, ніж `mermaid-cli` (Chromium), із **22 дизайнерськими темами** та перевіреним **`--autofix`** для ШІ-агентів.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Офіційний сайт](https://qybaihe.github.io/grf/) · [Інтерактивний оглядач тем](https://qybaihe.github.io/grf/#themes) · [Посібник з Agent і MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Звіт про бенчмарки](../../benches/RESULTS.md)**

[Швидкий старт](#quick-start) · [Галерея тем](#theme-gallery) · [Лінтинг і автовиправлення](#lint-autofix) · [Бенчмарк](#benchmark) · [Архітектура](#architecture) · [CLI / WASM / MCP](#reference) · [Дорожня карта](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Та сама блок-схема Mermaid, відмальована grf із поетапним перемиканням тем editorial, sketch, tokyo-night і cjk-ink — детерміновано, на чистому Rust і без Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Швидкий старт

Коли `grf` доступний у `PATH`, відрендерьте з **кореня репозиторію** вбудовану [схему входу](../../examples/login_flow.mmd) або [шаблон погодження китайською](../../examples/themes/cjk_approval_flow.mmd):

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` напряму розбирає Mermaid на Rust, вимірює реальну ширину гліфів (зокрема переноси CJK за словами), виконує складене компонування Суґіями з маршрутизацією через периметральні порти й генерує автономний SVG або згладжений PNG з єдиного спільного графа сцени. **Без Chromium, без Node.js, без C-бібліотек і без GPU.**

Коди виходу: `0` = успіх / немає помилок лінтера · `1` = геометричні помилки лінтера або розбіжність семантики · `2` = помилка розбору, введення-виведення або аргументів CLI.

<a name="install"></a>
### Встановлення

**Промпт в одне речення для вашого ШІ-агента** (вставте в Claude Code, Codex, Cursor, Kimi Code або Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Встановлення одним рядком у терміналі** (обов’язкова перевірка SHA-256 з GitHub Releases):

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

Або завантажте готовий бінарник зі сторінки [Releases](https://github.com/qybaihe/grf/releases), встановіть із crates.io чи зберіть із вихідного коду стабільною версією Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Галерея тем: 4 родини, 22 пресети WCAG AA

Кожен пресет проходить вбудовану перевірку **контрасту WCAG 2.x AA** (текст вузлів і підписів ребер **≥ 4.5:1**, рамки та з’єднувачі **≥ 3.0:1**). Рукописні штрихи генеруються на чистому Rust через SplitMix64 + хеш FNV-1a, тому **результат у нативному коді та в `wasm32-unknown-unknown` збігається побайтово**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Чотири родини тем grf — Editorial & Minimal, Developer IDE, Material & Sketch і CJK / Chinese — на реальних шаблонах блок-схем." width="960" />
</div>

| Родина | Пресети (канонічні назви) | Особливості дизайну |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Класична лавандова палітра Mermaid; швейцарський папір і туш із єдиним палено-помаранчевим акцентом `#bf4520`; нейтральні палітри Notion/Linear; чисті відтінки сірого для друку; семантичні пастельні кольори з урахуванням дальтонізму |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Генерація з двох кольорів через `Theme::from_bg_fg(bg, fg, opts)` зі змішуванням у linear/sRGB та автоматичним дотриманням порогу контрасту WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Рукописні подвійні штрихи на теплому папері із заливкою `solid`/`hachure`/`zigzag`; крейдяна дошка; інженерне креслення з блакитною сіткою; фосфорний термінал D2 |
| **CJK / Китайська** | `cjk-editorial`, `cjk-ink` | Перенос китайського тексту за словами та правила кінсоку, міжрядковий інтервал `1.52×–1.58×`, щедрі відступи, рисовий папір, мазки пензля і кіноварно-червона печатка |

Усі старі назви (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` тощо) продовжують працювати як псевдоніми. Виконайте `grf themes`, щоб переглянути родину, псевдоніми, світлий/темний режим і виміряні коефіцієнти контрасту кожної теми.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Перегляньте всі 22 пресети в **[Інтерактивному оглядачі тем](https://qybaihe.github.io/grf/#themes)**, в автономній галереї [`benches/themes_gallery.html`](../../benches/themes_gallery.html) або на зведених картках родин ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Геометрія + лінтинг WCAG і перевірений `--autofix`

ШІ-агенти чудово пишуть синтаксис Mermaid, але не помічають накладань підписів, сплющених ромбів, екстремальних пропорцій і нечитабельного контрасту. `grf lint` замикає цей цикл завдяки **15 детермінованим правилам**, структурованій JSON-діагностиці з конкретними підказками `fix.action` і **`--autofix` із збереженням семантики**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="До і після grf lint --autofix: 4 помилки text_overflow і пропорція 0.23:1 перетворюються на 0 проблем та збалансоване компонування 1.28:1 із повним збереженням семантики." width="960" />
</div>

| Правило | Важливість | Що виявляє |
| --- | --- | --- |
| `node_overlap` | `error` | Зіткнення опуклих багатокутників вузлів |
| `text_overflow` | `error` | Вихід обмежувальної рамки підпису за внутрішні межі фігури |
| `edge_node_collision` | `error` | Проходження сегмента ребра крізь сторонній вузол |
| `edge_crossing` | `warning` | Справжні поперечні перетини ребер (окрім коридорів розгалуження зі спільних портів) |
| `edge_overlap` | `info` | Використання непов’язаними ребрами спільного колінеарного сегмента маршруту |
| `edge_label_overlap` | `warning` | Зіткнення підпису ребра з фігурами, заголовками кластерів, ребрами чи іншими підписами (вказує точні відступи в px) |
| `edge_cluster_title_collision` | `warning` | Проходження ребра крізь заголовок підграфа |
| `subgraph_overlap` | `error` / `info` | Вихід дочірнього вузла за межі кластера, накладання сусідніх кластерів або занадто широкий заголовок |
| `aspect_ratio` | `info` | Екстремальне співвідношення сторін, перевірене симуляцією зміни напрямку в пам’яті (або підказка про згортання змійкою) |
| `awkward_line_break` | `info` | Автоматичний перенос рядка, що розриває слово ASCII, URL, число чи ідентифікатор посередині |
| `disconnected_components` | `info` | Незбалансовані незв’язні компоненти-«острови» |
| `canvas_void` | `info` | Маленький «острів» поруч із глибоким основним потоком, що залишає порожні квадранти полотна |
| `excessive_spacing` | `warning` / `info` | Надмірно роздуті значення `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | Довгий вузький ланцюжок (≥ 8 рангів), який варто скласти в ортогональні етапи |
| `low_contrast` | `warning` | Порушення WCAG AA в активній темі та перевизначеннях `style`/`classDef`/`linkStyle` (текст `< 4.5:1`, обводка `< 3.0:1`) із запропонованим `suggested_color`, що зберігає відтінок |

### Семантичний захист (жодних «хитрих» виправлень)

Кожне кандидатне перетворення `--autofix` застосовується до вихідного коду, заново розбирається, компонується й перевіряється лінтером у пам’яті — і затверджується **лише якщо** воно:
1. **Зберігає точну семантику** (`grf::semantics`): ідентичний набір ID вузлів, посимвольно точні видимі підписи після нормалізації пробілів/`<br/>` (без додавання пробілів у URL/ідентифікатори та без пробілів під час переносу CJK), ідентичне мультимножина напрямлених ребер та їхніх підписів, **нуль прихованих ребер `~~~` заради обходу перевірок**.
2. Не додає **жодної нової помилки, попередження чи перетину** та строго покращує цільову метрику.

Перевіряйте схеми після ручного або агентського редагування в будь-який момент:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Повну оцінку **15 / 15** автономного `--autofix` і сліпе дослідження **6 / 6** субагентів наведено в [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Порівняння з `mermaid-cli` (20 реальних open-source репозиторіїв)

Вимірювання виконано на **20 складних блок-схемах Mermaid, дослівно витягнутих із 20 репозиторіїв із permissive-ліцензіями** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V та інші). Методологія, показники кожної схеми та візуальний аудит: [`benches/RESULTS.md`](../../benches/RESULTS.md) і [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Порівняння grf і mermaid-cli за холодним стартом, розміром встановлення, піковим RSS, кількістю перетинів ребер і успішністю автовиправлень." width="960" />
</div>

| Метрика | **grf v0.1.0 (Чистий Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Різниця |
| --- | ---: | ---: | ---: |
| **Бінарник після strip / розмір встановлення** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, шрифти Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **У 192×–223× менший** |
| **Медіанний холодний старт SVG (20 схем)** | **6.64 ms** | **1,283.12 ms** | **У 188.5× швидший** |
| **Піковий RSS (медіана / макс.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **У 48.4× нижчий** |
| **Пакетно: 20 SVG в одному теплому процесі** | **109.1 ms** (5.5 ms/схему) | **9,151.2 ms** (persistent Chrome) | **У 83.9× швидший** |
| **Усього перетинів ребер у SVG (20 схем)** | **60** (`58` via `grf lint`, проти `298` у Phase 1B) | **54** | У межах 11% від Dagre; **12/20** схем без перетинів |
| **Помилки геометричного лінтера (20 схем)** | **0** | n/a (немає лінтера) | Детермінована перевірка |
| **Перевірений `--autofix` (15 dogfood-кейсів)** | **15 / 15** із збереженням семантики (**14 / 15** досягають 0 проблем) | n/a | Створений для автономних агентів |
| **Вбудовані теми** | **22 пресети в 4 родинах (усі WCAG AA) + генерація з 2 кольорів** | 4 Mermaid themes | Дизайнерська якість одразу після встановлення |

### Докази та обмеження

- **Чесно про перетини:** На щільних дводольних графах із сильним розгалуженням (`08_argo_workflows_tracing`: 39 проти 36) Dagre досі трохи попереду. Водночас складене впорядкування з фіктивними вузлами меж і маршрутизатор периметральних портів N/S/E/W у `grf` скоротили загальну кількість перетинів на **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Компроміс із підмножиною CJK:** Повний CJK-шрифт важить 7–16 МБ. Щоб вкластися в `< 2 MB`, `grf` вбудовує Liberation Sans (~73 КБ) і підмножину Noto Sans SC Common-2500 (~812 КБ: 2 525 ієрогліфів + 794 знаки кани й символів) за ліцензією SIL OFL. Рідкісні кодові точки детерміновано відкочуються на метрики East Asian Width (EAW), або можна передати `--font /path/to/font.ttc`. Збірка з `--no-default-features` зменшує бінарник до **~1.02 MB**.
- **Умови вимірювань:** Холодний старт — це медіана з 7 (`grf`) і 5 (`mmdc`) почергових запусків у нових процесах на кожну схему на Apple M5 Pro. На вашому залізі й ваших схемах абсолютні мілісекунди зміняться, але двопорядковий розрив через запуск браузера залишиться.

Відтворення локально:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Архітектура (відрендерена самим `grf`)

Ця схема конвеєра — вихідний код Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)), скомпонований і відрендерений командою **`grf --theme editorial`** з **0 проблем лінтера та 0 перетинів ребер**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Архітектура grf на чистому Rust: джерело Mermaid → Парсер і AST → Метрики шрифтів і CJK → Складене компонування Суґіями → Спільний граф сцени → Рендерери SVG, PNG, Sketch і лінтер геометрії + WCAG із перевіреним автовиправленням." width="820" />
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

- **Дерево залежностей на чистому Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (пряме кодування PNG із константною таблицею CRC32), `serde`, `serde_json`. Жодних залежностей від C.
- **Спільний граф сцени:** SVG (`src/render/svg.rs`), згладжений на CPU PNG (`src/render/png.rs`) і рукописні штрихи (`src/render/sketch.rs`) використовують ті самі `Scene` і `FontSet`.
- **Детермінізм Native == WASM:** Бібліотека `grf` **не звертається до API ОС, файлової системи, мережі чи системного годинника** — усе файлове введення-виведення міститься в CLI. Жодної випадковості від порядку ітерації `HashMap`; координати заокруглюються до `0.01 px`.
- **Рушій складеного компонування:** Сплощення односпрямованих дерев підграфів із фіктивними вузлами меж і розпірок (`src/layout/compound.rs`), просіювання циклів із вагами ланцюжків (`dag.rs`), стиснення методом мережевого симплекса на вузькому лісі (`rank.rs`), ламінарні проходи барицентрів/медіан + підрахунок перетинів деревом Фенвіка (`order.rs`) і планарна маршрутизація треками зазорів та периметром (`route.rs`).

### Підтримуваний синтаксис Mermaid

- **Заголовки й напрямки:** `flowchart` / `graph` із напрямками `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 форм вузлів:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, а також прості ID.
- **Підграфи:** Вкладені `subgraph id [Title]`, перевизначення `direction`, прямі посилання, ребра до/від ID кластерів, порти на межах із урахуванням перетинів.
- **Ребра й підписи:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, вбудовані підписи (`-->|Yes|`, `-.retry.->`, `--UART-->`), ланцюжки, групи `A & B --> C & D`, `<br/>` і `\n`, сутності HTML/Mermaid, змішана типографіка CJK + Latin.
- **Стилі й конфігурація:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` і розширення `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Довідник CLI / бібліотеки / WASM / MCP

### Команди CLI

| Команда | Призначення |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Рендеринг автономного SVG або PNG із високим DPI |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Пакетний рендеринг багатьох схем в одному процесі (шрифти розбираються один раз) |
| `grf lint <in.mmd> [--format text\|json]` | Запуск усіх 15 правил геометрії, читабельності та WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Попередній перегляд або застосування перевірених виправлень зі збереженням семантики |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Доведення того, що кандидат зберігає точні вузли, підписи й ребра |
| `grf themes` | Список усіх 22 пресетів, псевдонімів, режимів і виміряних коефіцієнтів WCAG |
| `grf mcp` | Запуск MCP-сервера stdio JSON-RPC 2.0 без `tokio` (4 інструменти) |
| `grf doctor [--verify-handshake]` | Перевірка бінарника, шрифтів, конфігурації клієнтів і живого MCP-рукостискання |

### Бібліотека Rust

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

Крейт `grf` чисто компілюється в `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Оскільки байти шрифтів передаються явно через `FontSet::with_font_bytes(...)`, а рукописні штрихи детерміновано ініціалізуються зерном, браузерний WASM видає **побайтово ідентичний нативному CLI результат SVG і PNG**.

### MCP і навичка для агента (Agent Skill)

`grf mcp` надає **4 сфокусовані інструменти** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), вбудовані `initialize.instructions` і ресурс `grf://skill/SKILL.md` — агенти можуть рендерити, діагностувати й виправляти схеми, не вгадуючи координати:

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

Повний посібник із протоколу та налаштування клієнтів читайте в **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** і **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Дорожня карта

- [x] **Фаза 1 — Базовий рушій і корпус із 20 репозиторіїв:** парсер Mermaid, компонування Суґіями, рендерери SVG/PNG, вбудовані шрифти Latin + CJK, 8 правил геометричного лінтингу (бінарник `< 2 MB`).
- [x] **Фаза 2 — Складене компонування, 22 теми й перевірений `--autofix`:** сплощене складене впорядкування + периметральні порти (`298 → 60` перетинів), 15 правил лінтингу включно з WCAG `low_contrast`, 22 пресети в 4 родинах, детермінований sketch-рушій, автовиправлення зі збереженням семантики `15/15`, MCP + Agent Skill.
- [ ] **Фаза 3 — Більше типів діаграм Mermaid:** далі йдуть діаграми послідовностей (Sequence) і діаграми «сутність-зв’язок» (ER) із повторним використанням тих самих метрик шрифтів, рушія тем, графа сцени й конвеєра лінтингу.
- [ ] **Розширена підтримка блок-схем:** підмножина `flowchart-elk`, підписи у форматі Markdown, інтерактивні посилання `click` у SVG та опціональна функція розширеного CJK-шрифту зі стисненням WOFF2.
- [ ] **Пакування й екосистема:** публікація обгортки npm/WASM, щільніша маршрутизація віялових зв’язків у дводольних графах (`08_argo`) і резервування коридорів під підписи під час розрахунку міжрангових проміжків.

---

<a name="languages"></a>
## Мови

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Ліцензія

Подвійна ліцензія **MIT OR Apache-2.0** — див. [`LICENSE-MIT`](../../LICENSE-MIT) та [`LICENSE-APACHE`](../../LICENSE-APACHE). Вбудовані шрифти (Liberation Sans і підмножина Noto Sans SC) поширюються за ліцензією SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
