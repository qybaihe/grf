<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · **العربية** · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: محرك تخطيط وعرض وفحص Mermaid بلغة Rust الخالصة

محرك لتخطيط مخططات Mermaid الانسيابية وعرضها بصيغتي SVG/PNG وفحصها هندسياً ووفق معايير تباين WCAG، مكتوب بلغة Rust الخالصة دون الحاجة إلى GPU وبحجم `< 2 MB` — **أسرع بـ 188×** و**أصغر بـ 198×–223×** من `mermaid-cli` (Chromium)، مع **22 سمة بتصميم احترافي** وميزة **`--autofix`** الموثوقة لوكلاء الذكاء الاصطناعي.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[الموقع الرسمي](https://qybaihe.github.io/grf/) · [مستكشف السمات التفاعلي](https://qybaihe.github.io/grf/#themes) · [دليل الوكلاء و MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [تقرير الأداء القياسي](../../benches/RESULTS.md)**

[البدء السريع](#quick-start) · [معرض السمات](#theme-gallery) · [الفحص والإصلاح التلقائي](#lint-autofix) · [اختبار الأداء](#benchmark) · [البنية المعمارية](#architecture) · [CLI / WASM / MCP](#reference) · [خارطة الطريق](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="نفس مخطط Mermaid الانسيابي يعرضه grf بالتناوب عبر سمات editorial و sketch و tokyo-night و cjk-ink — بشكل حتمي بالكامل بلغة Rust الخالصة ودون Chromium." width="960" />

</div>

<div dir="rtl">

<a name="quick-start"></a>
## البدء السريع

بعد إضافة `grf` إلى `PATH`، اعرض [مخطط تسجيل الدخول](../../examples/login_flow.mmd) أو [قالب الموافقات الصيني](../../examples/themes/cjk_approval_flow.mmd) المرفقين من **المجلد الجذر للمستودع**:

<div dir="ltr">

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

</div>

يحلل `grf` شيفرة Mermaid مباشرةً بلغة Rust، ويقيس العرض الفعلي للمحارف (بما في ذلك التفاف الأسطر الصينية واليابانية والكورية على حدود الكلمات)، وينفذ تخطيط Sugiyama المركب مع توجيه المنافذ المحيطية، ثم يُخرج ملف SVG مستقل أو PNG مُنعّم الحواف من رسم بياني واحد مشترك للمشهد. **دون Chromium، ودون Node.js، ودون مكتبات C، ودون GPU.**

رموز الخروج: `0` = نجاح / لا أخطاء فحص · `1` = أخطاء فحص هندسي أو عدم تطابق دلالي · `2` = خطأ في التحليل أو الإدخال/الإخراج أو استخدام سطر الأوامر.

<a name="install"></a>
### التثبيت

**أمر من جملة واحدة لوكيل الذكاء الاصطناعي الخاص بك** (الصقه في Claude Code أو Codex أو Cursor أو Kimi Code أو Antigravity):

<div dir="ltr">

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

</div>

**إعداد الطرفية بسطر واحد** (تحقق إلزامي من بصمة SHA-256 عبر GitHub Releases):

<div dir="ltr">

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

</div>

أو نزّل ملفاً ثنائياً جاهزاً من صفحة [Releases](https://github.com/qybaihe/grf/releases)، أو ثبّته عبر crates.io، أو ابنِه من المصدر باستخدام إصدار Rust المستقر:

<div dir="ltr">

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

</div>

---

<a name="theme-gallery"></a>
## معرض السمات: 4 عائلات و 22 سمة متوافقة مع WCAG AA

تجتاز كل سمة **معيار تباين WCAG 2.x AA** المدمج (نص العقد وتسميات الحواف **≥ 4.5:1**، والإطارات والوصلات **≥ 3.0:1**). وتعتمد الخطوط المرسومة يدوياً على تجزئة بذرة SplitMix64 + FNV-1a بلغة Rust الخالصة، مما يجعل **مخرجات النسخة الأصلية (Native) و `wasm32-unknown-unknown` متطابقة بايتاً ببايت**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="عائلات السمات الأربع في grf — Editorial & Minimal و Developer IDE و Material & Sketch و CJK / Chinese — معروضة على قوالب مخططات انسيابية حقيقية." width="960" />
</div>

| العائلة | السمات (الأسماء القياسية) | أبرز مزايا التصميم |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | لون الخزامى الكلاسيكي في Mermaid؛ ورق وحبر على الطراز السويسري مع لون برتقالي محروق واحد `#bf4520`؛ ألوان محايدة بأسلوب Notion/Linear؛ تدرج رمادي مناسب للطباعة؛ ألوان باستيل دلالية آمنة لعمى الألوان |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | مشتقة من لونين عبر `Theme::from_bg_fg(bg, fg, opts)` مع مزج ألوان linear/sRGB وحد أدنى تلقائي لتباين WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | ضربات مزدوجة مرسومة يدوياً على ورق دافئ مع أنماط تعبئة `solid`/`hachure`/`zigzag`؛ سبورة طباشيرية؛ مخطط هندسي أزرق بشبكة سماوية؛ طرفية D2 بتوهج فسفوري |
| **CJK / الصينية** | `cjk-editorial`, `cjk-ink` | التفاف الأسطر الصينية على حدود الكلمات مع قواعد علامات الترقيم kinsoku، وارتفاع سطر `1.52×–1.58×`، وحشوة داخلية واسعة، وحبر بالفرشاة على ورق الأرز وأحمر ختم صيني |

تستمر جميع الأسماء السابقة (`minimal` و `dark` و `notion` و `midnight` و `hand-drawn` و `excalidraw` و `shuimo` و `feishu` وغيرها) في العمل كأسماء مستعارة. شغّل `grf themes` لعرض عائلة كل سمة وأسمائها المستعارة ووضعها الفاتح/الداكن ونسب التباين المقاسة.

<div dir="ltr">

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

</div>

استكشف السمات الـ 22 كلها في **[مستكشف السمات التفاعلي](https://qybaihe.github.io/grf/#themes)**، أو المعرض المستقل [`benches/themes_gallery.html`](../../benches/themes_gallery.html)، أو اللوحات المجمعة لكل عائلة ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## الفحص الهندسي + WCAG والإصلاح التلقائي الموثوق `--autofix`

يجيد وكلاء البرمجة بالذكاء الاصطناعي كتابة صياغة Mermaid، لكنهم لا يرون التسميات المتداخلة أو المعينات المضغوطة أو نسب العرض إلى الارتفاع المتطرفة أو التباين غير المقروء. يعالج `grf lint` هذه الفجوة عبر **15 قاعدة حتمية**، وتشخيصات JSON منظمة مع تلميحات `fix.action` محددة، وميزة **`--autofix` التي تحافظ على الدلالة**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="قبل وبعد grf lint --autofix: تتحول 4 أخطاء text_overflow ونسبة أبعاد 0.23:1 إلى 0 مشاكل وتخطيط متوازن بنسبة 1.28:1 مع الحفاظ التام على الدلالة." width="960" />
</div>

| القاعدة | الخطورة | ما الذي ترصده |
| --- | --- | --- |
| `node_overlap` | `error` | تصادم المضلعات المحدبة بين العقد |
| `text_overflow` | `error` | خروج المربع المحيط بالتسمية خارج حدود الشكل الداخلية |
| `edge_node_collision` | `error` | مرور مقطع حافة موجّه عبر عقدة غير مرتبطة به |
| `edge_crossing` | `warning` | تقاطعات عرضية حقيقية بين الحواف (باستثناء ممرات التفرع من المنافذ المشتركة) |
| `edge_overlap` | `info` | اشتراك حواف مستقلة في مقطع قناة خطية واحدة |
| `edge_label_overlap` | `warning` | تداخل تسمية الحافة مع الأشكال أو عناوين المجموعات أو الحواف أو تسميات أخرى (مع تحديد مسافات دقيقة بالبكسل) |
| `edge_cluster_title_collision` | `warning` | مرور حافة موجّهة عبر عنوان مخطط فرعي (subgraph) |
| `subgraph_overlap` | `error` / `info` | خروج عقدة فرعية خارج مجموعتها، أو تداخل المجموعات المتجاورة، أو عنوان مجموعة واسع جداً |
| `aspect_ratio` | `info` | نسبة أبعاد متطرفة، يتم التحقق منها بمحاكاة عكس الاتجاه في الذاكرة (أو اقتراح الطي المتعرج) |
| `awkward_line_break` | `info` | التفاف تلقائي يقطع كلمة ASCII أو رابط URL أو رقماً أو معرّفاً من منتصفه |
| `disconnected_components` | `info` | مكونات معزولة غير متصلة وغير متوازنة |
| `canvas_void` | `info` | جزيرة صغيرة بجانب مسار رئيسي عميق تترك أرباعاً فارغة في اللوحة |
| `excessive_spacing` | `warning` / `info` | قيم تجاوز متضخمة لـ `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | سلسلة طويلة وضيقة (≥ 8 مستويات) يجدر طيّها إلى مراحل متعامدة |
| `low_contrast` | `warning` | مخالفات WCAG AA في السمة النشطة وفي `style`/`classDef`/`linkStyle` (النص `< 4.5:1`، والخطوط `< 3.0:1`) مع اقتراح `suggested_color` يحافظ على درجة اللون |

### حارس الدلالة (لا إصلاحات ملتوية)

يُطبَّق كل تحويل مرشح من `--autofix` على المصدر، ثم يُعاد تحليله وتخطيطه وفحصه في الذاكرة، ولا يُعتمد **إلا إذا**:
1. **حافظ على الدلالة الدقيقة** (`grf::semantics`): نفس مجموعة معرّفات العقد تماماً، وتسميات مرئية متطابقة حرفاً بحرف بعد توحيد الفراغات/`<br/>` (دون إدخال فراغات في الروابط/المعرّفات، والتفاف CJK دون فراغات)، ونفس المجموعة المضاعفة للحواف الموجهة وتسمياتها، و**عدم استخدام الحواف الخفية `~~~` للتحايل إطلاقاً**.
2. لا يُدخل **أي أخطاء أو تحذيرات أو تقاطعات جديدة**، ويُحسّن المشكلة المستهدفة تحسيناً قاطعاً.

تحقق في أي وقت من المخططات المعدّلة يدوياً أو بواسطة وكيل:

<div dir="ltr">

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

</div>

اطّلع على التقييم الكامل **15 / 15** لميزة `--autofix` المستقلة والدراسة العمياء **6 / 6** للوكلاء الفرعيين في [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## مقارنة الأداء مع `mermaid-cli` (20 مستودعاً مفتوح المصدر)

قيس الأداء على **20 مخططاً انسيابياً معقداً من Mermaid مستخرجاً حرفياً من 20 مستودعاً مفتوح المصدر بتراخيص متساهلة** (OpenTelemetry و Apache Airflow و FluidFramework و RAGFlow و `rustc` و Apache Doris و Kubernetes و Argo Workflows و Nacos و RISC-V وغيرها). المنهجية والأرقام التفصيلية والمراجعة البصرية في [`benches/RESULTS.md`](../../benches/RESULTS.md) و [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="مقارنة grf مع mermaid-cli من حيث زمن البدء البارد، وحجم التثبيت، وذروة الذاكرة RSS، وتقاطعات الحواف، ونسبة نجاح الإصلاح التلقائي الموثوق." width="960" />
</div>

| المقياس | **grf v0.1.0 (Rust خالصة)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | الفارق |
| --- | ---: | ---: | ---: |
| **حجم الملف الثنائي المقتطع / التثبيت** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, خطوط لاتينية + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **أصغر بـ 198×–223×** |
| **وسيط البدء البارد لـ SVG (20 مخططاً)** | **6.64 ms** | **1,283.12 ms** | **أسرع بـ 188.5×** |
| **ذروة الذاكرة RSS (الوسيط / الأقصى)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **أقل بـ 48.4×** |
| **دفعة: 20 ملف SVG في عملية واحدة جاهزة** | **109.1 ms** (5.5 ms/مخطط) | **9,151.2 ms** (persistent Chrome) | **أسرع بـ 83.9×** |
| **إجمالي تقاطعات الحواف في SVG (20 مخططاً)** | **60** (`58` via `grf lint`, انخفاضاً من `298` في Phase 1B) | **54** | ضمن 11% من Dagre؛ **12/20** مخططاً بلا أي تقاطعات |
| **أخطاء الفحص الهندسي (20 مخططاً)** | **0** | n/a (لا يوجد محرك فحص) | تحقق حتمي |
| **`--autofix` الموثوق (15 حالة اختبار داخلية)** | **15 / 15** حافظت على الدلالة (**14 / 15** وصلت إلى 0 مشاكل) | n/a | مصمم للوكلاء المستقلين |
| **السمات المدمجة** | **22 سمة في 4 عائلات (كلها WCAG AA) + اشتقاق من لونين** | 4 Mermaid themes | جودة تصميم احترافية جاهزة فوراً |

### الأدلة والقيود

- **مقارنة صادقة للتقاطعات:** لا يزال Dagre يتفوق قليلاً في التفرعات الكثيفة للرسوم الثنائية (`08_argo_workflows_tracing`: 39 مقابل 36)، بينما خفّض الترتيب المركب بالعقد الوهمية للحدود وموجّه المنافذ المحيطية N/S/E/W في `grf` إجمالي التقاطعات بنسبة **80%** (`04_ragflow_syncer` **102 → 1**، `12_riscv32i_core` **45 → 5**).
- **المفاضلة في مجموعة CJK الفرعية:** يتراوح حجم خط CJK الكامل بين 7 و 16 ميغابايت. للبقاء تحت `< 2 MB`، يضمّن `grf` خط Liberation Sans (~73 كيلوبايت) والمجموعة الفرعية Noto Sans SC Common-2500 (~812 كيلوبايت: 2,525 حرفاً صينياً + 794 رمزاً وكانا) بترخيص SIL OFL. وتعود المحارف النادرة حتمياً إلى مقاييس عرض شرق آسيا (EAW)، أو يمكنك تمرير `--font /path/to/font.ttc`. ويؤدي البناء مع `--no-default-features` إلى ملف ثنائي بحجم **~1.02 MB**.
- **نطاق القياسات الزمنية:** أزمنة البدء البارد هي وسيط 7 تشغيلات (`grf`) و 5 تشغيلات (`mmdc`) متداخلة لعمليات جديدة لكل مخطط على جهاز Apple M5 Pro. سيغيّر عتادك وتنوع مخططاتك أرقام المللي ثانية المطلقة، لكن لن يغيّر فجوة الدرجتين في القياس الناتجة عن إقلاع المتصفح.

لإعادة الاختبار محلياً:

<div dir="ltr">

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

</div>

---

<a name="architecture"></a>
## البنية المعمارية (معروضة بواسطة `grf` نفسه)

مخطط خط المعالجة هذا هو شيفرة مصدر Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) خُطِّط وعُرِض بواسطة **`grf --theme editorial`**، محققاً **0 مشاكل فحص و 0 تقاطعات حواف**:

<div align="center">
<img src="../assets/pipeline.svg" alt="بنية grf بلغة Rust الخالصة: مصدر Mermaid ← المحلل وشجرة AST ← مقاييس الخطوط و CJK ← تخطيط Sugiyama المركب ← الرسم البياني المشترك للمشهد ← عارضات SVG و PNG و Sketch وفاحص الهندسة + WCAG مع الإصلاح التلقائي الموثوق." width="820" />
</div>

<div dir="ltr">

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
</div>


- **شجرة اعتماديات بلغة Rust الخالصة:** `ttf-parser` و `tiny-skia` و `fdeflate` (ترميز PNG مباشر بجدول CRC32 ثابت) و `serde` و `serde_json`. صفر اعتماديات C.
- **رسم بياني مشترك للمشهد:** يستهلك كل من SVG (`src/render/svg.rs`) و PNG المنعّم على المعالج (`src/render/png.rs`) والخطوط اليدوية (`src/render/sketch.rs`) نفس بنيتَي `Scene` و `FontSet` تماماً.
- **حتمية Native == WASM:** مكتبة `grf` **لا تستخدم أي واجهات برمجية لنظام التشغيل أو نظام الملفات أو الشبكة أو ساعة النظام** — فكل عمليات إدخال/إخراج الملفات موجودة في أداة سطر الأوامر. لا عشوائية في ترتيب تكرار `HashMap`، وتُقرَّب الإحداثيات إلى `0.01 px`.
- **محرك التخطيط المركب:** تسطيح أشجار المخططات الفرعية المتجانسة الاتجاه بعقد وهمية للحدود والفراغات (`src/layout/compound.rs`)، وغربلة الدورات الموزونة بالسلاسل (`dag.rs`)، وضغط الشبكة بطريقة السيمبلكس على غابة محكمة (`rank.rs`)، ومسح مراكز الثقل/الوسيط الطبقي مع عدّ التقاطعات بشجرة Fenwick (`order.rs`)، وتوجيه محيطي مستوٍ عبر مسارات الفجوات (`route.rs`).

### صياغة Mermaid المدعومة

- **الترويسات والاتجاهات:** `flowchart` / `graph` مع `TB` و `TD` و `BT` و `LR` و `RL`.
- **14 شكلاً للعقد:** `[rect]` و `(round)` و `([stadium])` و `[[subroutine]]` و `[(cylinder)]` و `((circle))` و `(((double circle)))` و `>flag]` و `{diamond}` و `{{hexagon}}` و `[/parallelogram/]` و `[\parallelogram_alt\]` و `[/trapezoid\]` و `[\trapezoid_alt/]`، بالإضافة إلى المعرّفات المجردة.
- **المخططات الفرعية:** `subgraph id [Title]` متداخلة، وتجاوزات `direction`، والمراجع الأمامية، وحواف من/إلى معرّفات المجموعات، ومنافذ حدود تراعي التقاطعات.
- **الحواف والتسميات:** `-->` و `---` و `-.->` و `-.-` و `==>` و `===` و `--o` و `--x` و `<-->` و `o--o` و `x--x` و `~~~`، وتسميات مضمنة (`-->|Yes|` و `-.retry.->` و `--UART-->`)، وسلاسل، ومجموعات `A & B --> C & D`، و`<br/>` و `\n`، وكيانات HTML/Mermaid، وطباعة مختلطة لاتينية و CJK.
- **التنسيق والإعداد:** `classDef` و `class` و `:::class` و `style` و `linkStyle` و `%%{init: {"theme": ..., "themeVariables": {...}}}%%`، إضافةً إلى امتدادات `grf` (`roughness` و `fillStyle` و `seed` و `lineHeight` و `padding` و `arrowhead`).

---

<a name="reference"></a>
## مرجع CLI / المكتبة / WASM / MCP

### أوامر سطر الأوامر CLI

| الأمر | الغرض |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | عرض SVG مستقل أو PNG عالي الدقة |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | عرض مخططات متعددة في عملية واحدة (تحليل الخطوط مرة واحدة فقط) |
| `grf lint <in.mmd> [--format text\|json]` | تشغيل قواعد الهندسة والقابلية للقراءة و WCAG الـ 15 كلها |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | معاينة أو تطبيق إصلاحات موثوقة تحافظ على الدلالة |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | إثبات أن المرشح يحافظ على العقد والتسميات والحواف بدقة |
| `grf themes` | عرض السمات الـ 22 وأسمائها المستعارة وأوضاعها ونسب تباين WCAG المقاسة |
| `grf mcp` | تشغيل خادم MCP عبر stdio JSON-RPC 2.0 دون `tokio` (4 أدوات) |
| `grf doctor [--verify-handshake]` | فحص الملف الثنائي والخطوط وإعدادات العميل ومصافحة MCP الحية |

### مكتبة Rust

<div dir="ltr">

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
</div>


### WebAssembly (`wasm32-unknown-unknown`)

تُترجم حزمة `grf` بسلاسة إلى `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). ولأن بايتات الخط تُمرَّر صراحةً عبر `FontSet::with_font_bytes(...)` ولأن الخطوط اليدوية تُبذَر حتمياً، فإن WASM في المتصفح يُنتج **مخرجات SVG و PNG مطابقة بايتاً ببايت** لتلك الصادرة عن أداة سطر الأوامر الأصلية.

### MCP ومهارة الوكيل (Skill)

يوفر `grf mcp` **4 أدوات مركّزة** (`grf_render` و `grf_lint` و `grf_autofix` و `grf_themes`)، بالإضافة إلى `initialize.instructions` مدمجة ومورد `grf://skill/SKILL.md` — مما يتيح للوكلاء عرض المخططات وتشخيصها وإصلاحها دون تخمين الإحداثيات:

<div dir="ltr">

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
</div>


اقرأ الدليل الكامل للبروتوكول وإعداد العملاء في **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** و **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## خارطة الطريق

- [x] **المرحلة 1 — المحرك الأساسي ومجموعة بيانات 20 مستودعاً:** محلل Mermaid، وتخطيط Sugiyama، وعارضا SVG/PNG، وخطوط لاتينية + CJK مدمجة، و 8 قواعد فحص هندسي (ملف ثنائي `< 2 MB`).
- [x] **المرحلة 2 — التخطيط المركب و 22 سمة و `--autofix` الموثوق:** ترتيب مركب مسطّح + منافذ محيطية (`298 → 60` تقاطعاً)، و 15 قاعدة فحص تشمل WCAG `low_contrast`، و 22 سمة في 4 عائلات، ومحرك رسم يدوي حتمي، وإصلاح تلقائي `15/15` يحافظ على الدلالة، و MCP + Agent Skill.
- [ ] **المرحلة 3 — أنواع أوسع من مخططات Mermaid:** التالي هو مخططات التسلسل (Sequence) ومخططات الكيان والعلاقة (ER)، بإعادة استخدام مقاييس الخطوط ومحرك السمات والرسم البياني للمشهد وخط الفحص نفسها.
- [ ] **تغطية موسعة للمخططات الانسيابية:** مجموعة فرعية من `flowchart-elk`، وتسميات بنصوص Markdown، وروابط `click` تفاعلية في مخرجات SVG، وميزة اختيارية لخط CJK موسّع ومضغوط بصيغة WOFF2.
- [ ] **التغليف والمنظومة:** نشر غلاف npm/WASM، وتحسين توجيه التفرعات الثنائية الكثيفة (`08_argo`)، وحجز ممرات التسميات أثناء حساب الفجوات بين المستويات.

---

<a name="languages"></a>
## اللغات

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · **العربية** · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## الترخيص

مرخّص بترخيص مزدوج **MIT OR Apache-2.0** — راجع [`LICENSE-MIT`](../../LICENSE-MIT) و [`LICENSE-APACHE`](../../LICENSE-APACHE). الخطوط المرفقة (Liberation Sans والمجموعة الفرعية Noto Sans SC) مرخّصة بموجب SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).

</div>
