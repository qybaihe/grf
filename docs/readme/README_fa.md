<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: موتور چیدمان، رندر و بررسی Mermaid با Rust خالص

موتور چیدمان فلوچارت‌های Mermaid، رندر SVG/PNG و بررسی هندسی + کنتراست WCAG با Rust خالص، بدون نیاز به GPU و با حجم `< 2 MB` — **188× سریع‌تر** و **198×–223× کوچک‌تر** از `mermaid-cli` (Chromium)، همراه با **22 پوسته در سطح طراحی حرفه‌ای** و قابلیت **`--autofix`** تأییدشده برای ایجنت‌های هوش مصنوعی.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[وب‌سایت رسمی](https://qybaihe.github.io/grf/) · [کاوشگر تعاملی پوسته‌ها](https://qybaihe.github.io/grf/#themes) · [راهنمای ایجنت و MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [گزارش بنچمارک](../../benches/RESULTS.md)**

[شروع سریع](#quick-start) · [گالری پوسته‌ها](#theme-gallery) · [بررسی و اصلاح خودکار](#lint-autofix) · [بنچمارک](#benchmark) · [معماری](#architecture) · [CLI / WASM / MCP](#reference) · [نقشه راه](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="همان فلوچارت Mermaid که توسط grf به‌ترتیب با پوسته‌های editorial، sketch، tokyo-night و cjk-ink رندر می‌شود — کاملاً قطعی، با Rust خالص و بدون Chromium." width="960" />

</div>

<div dir="rtl">

<a name="quick-start"></a>
## شروع سریع

با قرار داشتن `grf` در `PATH`، [جریان ورود](../../examples/login_flow.mmd) یا [قالب تأیید چینی](../../examples/themes/cjk_approval_flow.mmd) همراه مخزن را از **ریشه مخزن** رندر کنید:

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

`grf` مستقیماً در Rust کد Mermaid را تجزیه می‌کند، پهنای واقعی گلیف‌ها را می‌سنجد (از جمله شکست خط CJK بر اساس واژه)، چیدمان مرکب Sugiyama با مسیریابی درگاه‌های پیرامونی را اجرا می‌کند و از یک گراف صحنه مشترک، خروجی SVG مستقل یا PNG هموارشده تولید می‌کند. **بدون Chromium، بدون Node.js، بدون کتابخانه C و بدون GPU.**

کدهای خروجی: `0` = موفقیت / بدون خطای lint · `1` = خطای هندسی lint یا ناسازگاری معنایی · `2` = خطای تجزیه، ورودی/خروجی یا استفاده از CLI.

<a name="install"></a>
### نصب

**دستور تک‌جمله‌ای برای ایجنت هوش مصنوعی شما** (در Claude Code، Codex، Cursor، Kimi Code یا Antigravity جای‌گذاری کنید):

<div dir="ltr">

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

</div>

**راه‌اندازی با یک خط در ترمینال** (با اعتبارسنجی اجباری SHA-256 از GitHub Releases):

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

همچنین می‌توانید فایل باینری آماده را از [Releases](https://github.com/qybaihe/grf/releases) دانلود کنید، از crates.io نصب کنید یا با Rust پایدار از سورس بسازید:

<div dir="ltr">

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

</div>

---

<a name="theme-gallery"></a>
## گالری پوسته‌ها: 4 خانواده، 22 پیش‌تنظیم WCAG AA

هر پیش‌تنظیم **قرارداد کنتراست WCAG 2.x AA** داخلی را پاس می‌کند (متن گره‌ها و برچسب یال‌ها **≥ 4.5:1**، حاشیه‌ها و رابط‌ها **≥ 3.0:1**). ضربه‌های دست‌نویس از هش بذر SplitMix64 + FNV-1a در Rust خالص استفاده می‌کنند، بنابراین **خروجی Native و `wasm32-unknown-unknown` بایت‌به‌بایت یکسان است**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="چهار خانواده پوسته grf — Editorial & Minimal، Developer IDE، Material & Sketch و CJK / Chinese — رندرشده روی قالب‌های واقعی فلوچارت." width="960" />
</div>

| خانواده | پیش‌تنظیم‌ها (نام‌های استاندارد) | نکات برجسته طراحی |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | اسطوخودوسی کلاسیک Mermaid؛ کاغذ و مرکب سوئیسی با یک رنگ تأکیدی نارنجی سوخته `#bf4520`؛ رنگ‌های خنثی به سبک Notion/Linear؛ خاکستری مناسب چاپ؛ رنگ‌های پاستلی معنایی امن برای کوررنگی |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | اشتقاق از دو رنگ از طریق `Theme::from_bg_fg(bg, fg, opts)` با ترکیب linear/sRGB و تضمین خودکار حداقل کنتراست WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | خطوط دوگانه دست‌نویس روی کاغذ گرم با پوشش‌های `solid`/`hachure`/`zigzag`؛ تخته گچی؛ نقشه مهندسی با شبکه فیروزه‌ای؛ ترمینال D2 با درخشش فسفری |
| **CJK / چینی** | `cjk-editorial`, `cjk-ink` | شکست خط چینی بر پایه واژه با قواعد نقطه‌گذاری kinsoku، ارتفاع خط `1.52×–1.58×`، فاصله داخلی جادار، مرکب قلم‌مو روی کاغذ برنجی و قرمز مُهر چینی |

تمام نام‌های قدیمی (`minimal`، `dark`، `notion`، `midnight`، `hand-drawn`، `excalidraw`، `shuimo`، `feishu` و…) همچنان به‌عنوان نام مستعار کار می‌کنند. برای دیدن خانواده، نام‌های مستعار، حالت روشن/تیره و نسبت کنتراست اندازه‌گیری‌شده هر پوسته، دستور `grf themes` را اجرا کنید.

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

هر 22 پیش‌تنظیم را در **[کاوشگر تعاملی پوسته‌ها](https://qybaihe.github.io/grf/#themes)**، گالری خودکفای [`benches/themes_gallery.html`](../../benches/themes_gallery.html) یا تصاویر ترکیبی خانواده‌ها ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)) ببینید.

---

<a name="lint-autofix"></a>
## بررسی هندسی + WCAG و `--autofix` تأییدشده

ایجنت‌های کدنویسی هوش مصنوعی در نوشتن نحو Mermaid عالی‌اند، اما برچسب‌های هم‌پوشان، لوزی‌های فشرده، نسبت ابعاد افراطی و کنتراست ناخوانا را نمی‌بینند. `grf lint` این چرخه را با **15 قاعده قطعی**، تشخیص‌های JSON ساختاریافته همراه با راهنمایی‌های مشخص `fix.action` و **`--autofix` حافظ معنا** کامل می‌کند.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="قبل و بعد از grf lint --autofix: 4 خطای text_overflow و نسبت ابعاد 0.23:1 به 0 مشکل و چیدمان متعادل 1.28:1 تبدیل می‌شوند در حالی که معنای دقیق حفظ شده است." width="960" />
</div>

| قاعده | شدت | چه چیزی را تشخیص می‌دهد |
| --- | --- | --- |
| `node_overlap` | `error` | برخورد چندضلعی‌های محدب گره‌ها با یکدیگر |
| `text_overflow` | `error` | خروج کادر برچسب از فضای داخلی شکل |
| `edge_node_collision` | `error` | عبور قطعه یال مسیریابی‌شده از میان یک گره نامرتبط |
| `edge_crossing` | `warning` | تقاطع‌های عرضی واقعی میان یال‌ها (به استثنای راهروهای بادبزنی درگاه‌های مشترک) |
| `edge_overlap` | `info` | اشتراک یال‌های نامرتبط در یک قطعه کانال هم‌خط |
| `edge_label_overlap` | `warning` | برخورد برچسب یال با شکل‌ها، عناوین خوشه‌ها، یال‌ها یا سایر برچسب‌ها (با ارائه اهداف فاصله دقیق بر حسب پیکسل) |
| `edge_cluster_title_collision` | `warning` | عبور یال مسیریابی‌شده از عنوان یک زیرگراف (subgraph) |
| `subgraph_overlap` | `error` / `info` | خروج فرزند از خوشه، هم‌پوشانی خوشه‌های هم‌سطح یا عنوان بیش از حد عریض خوشه |
| `aspect_ratio` | `info` | نسبت ابعاد افراطی، اعتبارسنجی‌شده با شبیه‌سازی تغییر جهت در حافظه (یا پیشنهاد تاشدن مارپیچ) |
| `awkward_line_break` | `info` | شکست خط خودکار که کلمه ASCII، URL، عدد یا شناسه را از وسط قطع می‌کند |
| `disconnected_components` | `info` | مولفه‌های جزیره‌ای جداشده و نامتوازن |
| `canvas_void` | `info` | جزیره کوچک کنار جریان اصلی عمیق که ربع‌های خالی بوم را رها می‌کند |
| `excessive_spacing` | `warning` / `info` | مقادیر بازنویسی‌شده بیش از حد بزرگ برای `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | زنجیره بلند و باریک (≥ 8 رتبه) که باید به مراحل متعامد تا شود |
| `low_contrast` | `warning` | نقض WCAG AA در پوسته فعال و در `style`/`classDef`/`linkStyle` (متن `< 4.5:1`، خطوط `< 3.0:1`) همراه با `suggested_color` که ته‌رنگ را حفظ می‌کند |

### نگهبان معنایی (بدون اصلاحات تقلبی)

هر تبدیل کاندیدای `--autofix` روی سورس اعمال، دوباره تجزیه، چیده و در حافظه lint می‌شود و **فقط در صورتی** اعمال نهایی می‌گردد که:
1. **معنای دقیق را حفظ کند** (`grf::semantics`): مجموعه یکسان شناسه‌های گره‌ها، برچسب‌های قابل مشاهده نویسه‌به‌نویسه یکسان پس از یکسان‌سازی فاصله‌ها/`<br/>` (بدون تزریق فاصله در URL/شناسه‌ها، شکست خط CJK بدون فاصله)، مجموعه چندتایی یکسان از یال‌های جهت‌دار و برچسب‌ها، و **عدم سوءاستفاده از یال‌های نامرئی `~~~`**.
2. **هیچ خطا، هشدار یا تقاطع جدیدی ایجاد نکند** و مشکل هدف را به‌طور دقیق بهبود بخشد.

نمودارهای ویرایش‌شده دستی یا توسط ایجنت را در هر زمان بررسی کنید:

<div dir="ltr">

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

</div>

ارزیابی کامل **15 / 15** از `--autofix` مستقل و مطالعه کور **6 / 6** زیرایجنت‌ها را در [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md) ببینید.

---

<a name="benchmark"></a>
## مقایسه بنچمارک با `mermaid-cli` (20 مخزن واقعی متن‌باز)

اندازه‌گیری روی **20 فلوچارت پیچیده Mermaid که عیناً از 20 مخزن متن‌باز با مجوزهای آزاد استخراج شده‌اند** (OpenTelemetry، Apache Airflow، FluidFramework، RAGFlow، `rustc`، Apache Doris، Kubernetes، Argo Workflows، Nacos، RISC-V و بیشتر). روش‌شناسی، اعداد هر نمودار و بازبینی‌های بصری: [`benches/RESULTS.md`](../../benches/RESULTS.md) و [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="مقایسه grf با mermaid-cli در تأخیر شروع سرد، حجم نصب، حداکثر حافظه RSS، تقاطع یال‌ها و نرخ موفقیت اصلاح خودکار تأییدشده." width="960" />
</div>

| معیار | **grf v0.1.0 (Rust خالص)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | تفاوت |
| --- | ---: | ---: | ---: |
| **باینری strip شده / حجم نصب** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, قلم‌های لاتین + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× کوچک‌تر** |
| **میانه شروع سرد SVG (20 نمودار)** | **6.64 ms** | **1,283.12 ms** | **188.5× سریع‌تر** |
| **حداکثر RSS (میانه / بیشینه)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× کمتر** |
| **دسته‌ای: 20 SVG در یک فرایند گرم** | **109.1 ms** (5.5 ms/نمودار) | **9,151.2 ms** (persistent Chrome) | **83.9× سریع‌تر** |
| **مجموع تقاطع‌های یال SVG (20 نمودار)** | **60** (`58` via `grf lint`, کاهش از `298` در Phase 1B) | **54** | در فاصله 11٪ از Dagre؛ **12/20** نمودار بدون تقاطع |
| **خطاهای lint هندسی (20 نمودار)** | **0** | n/a (بدون موتور lint) | اعتبارسنجی قطعی |
| **`--autofix` تأییدشده (15 مورد dogfood)** | **15 / 15** معنا حفظ شد (**14 / 15** به 0 مشکل رسیدند) | n/a | ساخته‌شده برای ایجنت‌های خودگردان |
| **پوسته‌های داخلی** | **22 پیش‌تنظیم در 4 خانواده (همگی WCAG AA) + اشتقاق دورنگی** | 4 Mermaid themes | کیفیت طراحی حرفه‌ای از همان ابتدا |

### شواهد و محدودیت‌ها

- **مقایسه صادقانه تقاطع‌ها:** Dagre هنوز در بادبزن‌های متراکم گراف دوبخشی (`08_argo_workflows_tracing`: 39 در برابر 36) کمی جلوتر است، در حالی که مرتب‌سازی مرکب با گره‌های ساختگی مرز و مسیریاب درگاه‌های پیرامونی N/S/E/W در `grf` تقاطع‌های پیکره را **80%** کاهش داده‌اند (`04_ragflow_syncer` **102 → 1**، `12_riscv32i_core` **45 → 5**).
- **مصالحه زیرمجموعه CJK:** یک قلم کامل CJK حجمی بین 7 تا 16 مگابایت دارد. برای ماندن زیر `< 2 MB`، `grf` قلم Liberation Sans (~73 کیلوبایت) و زیرمجموعه Noto Sans SC Common-2500 (~812 کیلوبایت: 2,525 ایدئوگراف هان + 794 کانا/نماد) را تحت مجوز SIL OFL تعبیه می‌کند. نقطه‌های کد نادر به‌صورت قطعی به مقادیر عرض شرق آسیا (EAW) بازمی‌گردند یا می‌توانید `--font /path/to/font.ttc` بدهید. ساخت با `--no-default-features` باینری **~1.02 MB** تولید می‌کند.
- **دامنه زمان‌سنجی:** شروع‌های سرد، میانه 7 اجرا (`grf`) و 5 اجرا (`mmdc`) در فرایندهای جدیدِ درهم‌تنیده برای هر نمودار روی Apple M5 Pro است. سخت‌افزار و ترکیب نمودارهای شما میلی‌ثانیه‌های مطلق را تغییر می‌دهند، اما شکاف دو مرتبه بزرگی ناشی از راه‌اندازی مرورگر ثابت می‌ماند.

بازتولید محلی:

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
## معماری (رندرشده توسط خودِ `grf`)

این نمودار خط لوله، سورس Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) است که توسط **`grf --theme editorial`** چیده و رندر شده و دارای **0 مشکل lint و 0 تقاطع یال** است:

<div align="center">
<img src="../assets/pipeline.svg" alt="معماری Rust خالص grf: سورس Mermaid → تجزیه‌گر و AST → مقادیر قلم و CJK → چیدمان مرکب Sugiyama → گراف صحنه مشترک → رندرکننده‌های SVG، PNG، Sketch و بررسی هندسی + WCAG با اصلاح خودکار تأییدشده." width="820" />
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


- **درخت وابستگی‌های Rust خالص:** `ttf-parser`، `tiny-skia`، `fdeflate` (رمزگذاری مستقیم PNG با جدول ثابت CRC32)، `serde`، `serde_json`. صفر وابستگی به C.
- **گراف صحنه مشترک:** SVG (`src/render/svg.rs`)، PNG هموارشده روی CPU (`src/render/png.rs`) و ضربه‌های دست‌نویس (`src/render/sketch.rs`) همگی دقیقاً از همان `Scene` و `FontSet` استفاده می‌کنند.
- **قطعی بودن Native == WASM:** کتابخانه `grf` **از هیچ API سیستم‌عامل، فایل‌سیستم، شبکه یا ساعت سیستم استفاده نمی‌کند** — تمام ورودی/خروجی فایل در CLI قرار دارد. هیچ تصادفی بودنی در ترتیب پیمایش `HashMap` وجود ندارد و مختصات تا `0.01 px` گرد می‌شوند.
- **موتور چیدمان مرکب:** مسطح‌سازی درخت‌های زیرگراف هم‌جهت با گره‌های ساختگی مرز/فاصله‌گذار (`src/layout/compound.rs`)، الک کردن چرخه‌های وزن‌دارشده با زنجیر (`dag.rs`)، فشرده‌سازی سیمپلکس شبکه روی جنگل متراکم (`rank.rs`)، جاروب‌های صفحه‌ای مرکزجرم/میانه + شمارش تقاطع با درخت Fenwick (`order.rs`) و مسیریابی پیرامونی مسطح روی مسیرهای شکاف (`route.rs`).

### نحو Mermaid پشتیبانی‌شده

- **سرآیندها و جهت‌ها:** `flowchart` / `graph` با `TB`، `TD`، `BT`، `LR`، `RL`.
- **14 شکل گره:** `[rect]`، `(round)`، `([stadium])`، `[[subroutine]]`، `[(cylinder)]`، `((circle))`، `(((double circle)))`، `>flag]`، `{diamond}`، `{{hexagon}}`، `[/parallelogram/]`، `[\parallelogram_alt\]`، `[/trapezoid\]`، `[\trapezoid_alt/]` و شناسه‌های ساده.
- **زیرگراف‌ها:** `subgraph id [Title]` تودرتو، بازنویسی `direction`، ارجاعات رو به جلو، یال‌های به/از شناسه خوشه‌ها و درگاه‌های مرزی آگاه از خوشه.
- **یال‌ها و برچسب‌ها:** `-->`، `---`، `-.->`، `-.-`، `==>`، `===`، `--o`، `--x`، `<-->`، `o--o`، `x--x`، `~~~`، برچسب‌های درون‌خطی (`-->|Yes|`، `-.retry.->`، `--UART-->`)، زنجیره‌ها، گروه‌های `A & B --> C & D`، `<br/>` و `\n`، موجودیت‌های HTML/Mermaid و حروف‌چینی ترکیبی CJK + لاتین.
- **استایل و پیکربندی:** `classDef`، `class`، `:::class`، `style`، `linkStyle`، `%%{init: {"theme": ..., "themeVariables": {...}}}%%` به همراه افزونه‌های `grf` (`roughness`، `fillStyle`، `seed`، `lineHeight`، `padding`، `arrowhead`).

---

<a name="reference"></a>
## مرجع CLI / کتابخانه / WASM / MCP

### دستورات CLI

| دستور | کاربرد |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | رندر SVG مستقل یا PNG با تراکم بالا (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | رندر دسته‌ای نمودارهای متعدد در یک فرایند (تجزیه قلم فقط یک بار) |
| `grf lint <in.mmd> [--format text\|json]` | اجرای هر 15 قاعده هندسی، خوانایی و WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | پیش‌نمایش یا اعمال اصلاحات تأییدشده حافظ معنا |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | اثبات حفظ دقیق گره‌ها، برچسب‌ها و یال‌ها در کاندید |
| `grf themes` | فهرست 22 پیش‌تنظیم، نام‌های مستعار، حالت‌ها و نسبت‌های کنتراست WCAG |
| `grf mcp` | اجرای سرور MCP مبتنی بر stdio JSON-RPC 2.0 بدون `tokio` (4 ابزار) |
| `grf doctor [--verify-handshake]` | بررسی باینری، قلم‌ها، تنظیمات کلاینت و دست‌دهی زنده MCP |

### کتابخانه Rust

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

کریت `grf` به‌طور تمیز برای `wasm32-unknown-unknown` کامپایل می‌شود (`cargo check --target wasm32-unknown-unknown --lib`). از آنجا که بایت‌های قلم صریحاً از طریق `FontSet::with_font_bytes(...)` ارسال می‌شوند و ضربه‌های sketch بذر قطعی دارند، WASM در مرورگر **خروجی SVG و PNG بایت‌به‌بایت یکسان** با CLI بومی تولید می‌کند.

### MCP و مهارت ایجنت (Skill)

`grf mcp` **4 ابزار متمرکز** (`grf_render`، `grf_lint`، `grf_autofix`، `grf_themes`) به همراه `initialize.instructions` داخلی و منبع `grf://skill/SKILL.md` ارائه می‌دهد — تا ایجنت‌ها بدون حدس زدن مختصات، نمودارها را رندر، تشخیص و تعمیر کنند:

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


راهنمای کامل پروتکل و تنظیم کلاینت‌ها را در **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** و **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)** بخوانید.

---

<a name="roadmap"></a>
## نقشه راه

- [x] **فاز 1 — موتور هسته و پیکره 20 مخزن:** تجزیه‌گر Mermaid، چیدمان Sugiyama، رندرکننده‌های SVG/PNG، قلم‌های تعبیه‌شده لاتین + CJK، 8 قاعده lint هندسی (باینری `< 2 MB`).
- [x] **فاز 2 — چیدمان مرکب، 22 پوسته و `--autofix` تأییدشده:** مرتب‌سازی مرکب مسطح + درگاه‌های پیرامونی (`298 → 60` تقاطع)، 15 قاعده lint شامل WCAG `low_contrast`، 22 پیش‌تنظیم در 4 خانواده، موتور sketch قطعی، اصلاح خودکار `15/15` حافظ معنا، MCP + Agent Skill.
- [ ] **فاز 3 — انواع بیشتر نمودارهای Mermaid:** گام بعدی نمودارهای توالی (Sequence) و موجودیت-رابطه (ER) است که از همان مقادیر قلم، موتور پوسته، گراف صحنه و خط lint استفاده مجدد می‌کنند.
- [ ] **پوشش گسترده‌تر فلوچارت‌ها:** زیرمجموعه `flowchart-elk`، برچسب‌های رشته‌ای Markdown، پیوندهای تعاملی `click` در خروجی SVG و قابلیت اختیاری قلم CJK گسترده فشرده‌شده با WOFF2.
- [ ] **بسته‌بندی و اکوسیستم:** انتشار بسته npm/WASM، مسیریابی فشرده‌تر بادبزن‌های دوبخشی متراکم (`08_argo`) و رزرو راهروهای برچسب هنگام محاسبه فاصله رتبه‌ها.

---

<a name="languages"></a>
## زبان‌ها

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## مجوز

دارای مجوز دوگانه **MIT OR Apache-2.0** — به [`LICENSE-MIT`](../../LICENSE-MIT) و [`LICENSE-APACHE`](../../LICENSE-APACHE) مراجعه کنید. قلم‌های همراه (Liberation Sans و زیرمجموعه Noto Sans SC) تحت مجوز SIL OFL 1.1 هستند ([`assets/fonts/README.md`](../../assets/fonts/README.md)).

</div>
