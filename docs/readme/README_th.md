<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: เอนจินจัดเลย์เอาต์ เรนเดอร์ และตรวจสอบ Mermaid ด้วย Rust ล้วน

เอนจินจัดเลย์เอาต์ผังงาน Mermaid เรนเดอร์ SVG/PNG และตรวจสอบเรขาคณิต + ความคมชัด WCAG ด้วย Rust ล้วน ไม่ต้องใช้ GPU ขนาด `< 2 MB` — **เร็วกว่า 188×** และ **เล็กกว่า 198×–223×** เมื่อเทียบกับ `mermaid-cli` (Chromium) พร้อม **22 ธีมระดับดีไซเนอร์** และ **`--autofix`** ที่ผ่านการตรวจสอบแล้วสำหรับ AI Agent

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[เว็บไซต์ทางการ](https://qybaihe.github.io/grf/) · [ตัวสำรวจธีมแบบโต้ตอบ](https://qybaihe.github.io/grf/#themes) · [คู่มือ Agent และ MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [รายงานผลการวัดประสิทธิภาพ](../../benches/RESULTS.md)**

[เริ่มต้นอย่างรวดเร็ว](#quick-start) · [แกลเลอรีธีม](#theme-gallery) · [การตรวจสอบและแก้ไขอัตโนมัติ](#lint-autofix) · [การวัดประสิทธิภาพ](#benchmark) · [สถาปัตยกรรม](#architecture) · [CLI / WASM / MCP](#reference) · [แผนงาน (Roadmap)](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="ผังงาน Mermaid เดียวกันที่ถูกเรนเดอร์โดย grf ด้วยธีม editorial, sketch, tokyo-night และ cjk-ink สลับกันอย่างแน่นอนด้วย Rust ล้วนโดยไม่ต้องใช้ Chromium" width="960" />

</div>

<a name="quick-start"></a>
## เริ่มต้นอย่างรวดเร็ว

เมื่อมี `grf` อยู่ใน `PATH` แล้ว ให้ลองเรนเดอร์ [ผังงานล็อกอิน](../../examples/login_flow.mmd) หรือ [เทมเพลตการอนุมัติภาษาจีน](../../examples/themes/cjk_approval_flow.mmd) ที่แนบมาจาก **รูทของรีพอซิทอรี**:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` แยกวิเคราะห์ Mermaid โดยตรงด้วย Rust วัดความกว้างกลีฟจริง (รวมถึงการตัดบรรทัด CJK ตามคำ) จัดเลย์เอาต์ Sugiyama แบบผสมพร้อมการเดินเส้นผ่านพอร์ตรอบนอก และสร้าง SVG อิสระหรือ PNG แบบป้องกันขอบหยักจากกราฟฉาก (Scene Graph) กลางชุดเดียว **ไม่ต้องใช้ Chromium, Node.js, ไลบรารี C หรือ GPU**

รหัสออก (Exit code): `0` = สำเร็จ / ไม่มีข้อผิดพลาดจาก lint · `1` = พบข้อผิดพลาดเรขาคณิตหรือความหมายไม่ตรงกัน · `2` = ข้อผิดพลาดการแยกวิเคราะห์ / IO / การใช้งาน CLI

<a name="install"></a>
### การติดตั้ง

**พรอมป์ต์ 1 ประโยคสำหรับ AI Agent ของคุณ** (วางลงใน Claude Code, Codex, Cursor, Kimi Code หรือ Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**ติดตั้งด้วยคำสั่ง 1 บรรทัดในเทอร์มินัล** (บังคับตรวจสอบ SHA-256 จาก GitHub Releases):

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

หรือดาวน์โหลดไบนารีที่คอมไพล์แล้วจาก [Releases](https://github.com/qybaihe/grf/releases) ติดตั้งผ่าน crates.io หรือคอมไพล์จากซอร์สด้วย Rust เวอร์ชันเสถียร:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## แกลเลอรีธีม: 4 ตระกูล 22 พรีเซ็ตผ่าน WCAG AA

ทุกพรีเซ็ตผ่าน **ข้อกำหนดความคมชัด WCAG 2.x AA** ในตัว (ข้อความโหนดและป้ายเส้น **≥ 4.5:1** เส้นขอบและตัวเชื่อม **≥ 3.0:1**) เส้นขีดสไตล์วาดมือใช้แฮช SplitMix64 + FNV-1a ด้วย Rust ล้วน ทำให้ **ผลลัพธ์บน Native และ `wasm32-unknown-unknown` เหมือนกันทุกไบต์**

<div align="center">
<img src="../assets/theme-grid.svg" alt="ธีมทั้ง 4 ตระกูลของ grf — Editorial & Minimal, Developer IDE, Material & Sketch และ CJK / Chinese — เรนเดอร์บนเทมเพลตผังงานจริง" width="960" />
</div>

| ตระกูล | พรีเซ็ต (ชื่อมาตรฐาน) | จุดเด่นด้านการออกแบบ |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | สีลาเวนเดอร์คลาสสิกของ Mermaid; สไตล์กระดาษและหมึกสวิสที่เน้นสีส้มเข้ม `#bf4520` เพียงจุดเดียว; โทนกลางแบบ Notion/Linear; ขาวดำสำหรับงานพิมพ์; สีพาสเทลตามบทบาทที่รองรับผู้บกพร่องทางสี |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | สร้างจากสองสีผ่าน `Theme::from_bg_fg(bg, fg, opts)` พร้อมการผสมสี linear/sRGB และปรับพื้นความคมชัด WCAG อัตโนมัติ |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | เส้นวาดมือซ้อนบนกระดาษโทนอุ่นพร้อมการลงสี `solid`/`hachure`/`zigzag`; กระดานดำชอล์ก; พิมพ์เขียวตารางสีฟ้า; เทอร์มินัล D2 สีฟอสเฟอร์ |
| **CJK / ภาษาจีน** | `cjk-editorial`, `cjk-ink` | การตัดบรรทัดภาษาจีนตามคำและกฎวรรคยุกต์ kinsoku ความสูงบรรทัด `1.52×–1.58×` ระยะห่างภายในกว้างขวาง กระดาษสาฝนพู่กันหมึกจีนและสีแดงตราประทับ |

ชื่อเดิมทั้งหมด (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` ฯลฯ) ยังใช้งานเป็นชื่อแฝง (alias) ได้ตามปกติ รัน `grf themes` เพื่อดูตระกูล ชื่อแฝง โหมดสว่าง/มืด และอัตราส่วนความคมชัดที่วัดได้ของแต่ละธีม

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

สำรวจทั้ง 22 พรีเซ็ตได้ใน **[ตัวสำรวจธีมแบบโต้ตอบ](https://qybaihe.github.io/grf/#themes)** หน้า [`benches/themes_gallery.html`](../../benches/themes_gallery.html) ที่ใช้งานได้ด้วยตัวเอง หรือภาพรวมแต่ละตระกูล ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png))

---

<a name="lint-autofix"></a>
## การตรวจสอบเรขาคณิต + WCAG และ `--autofix` ที่ผ่านการพิสูจน์

AI Agent เก่งในการเขียนไวยากรณ์ Mermaid แต่มองไม่เห็นป้ายที่ซ้อนทับกัน สี่เหลี่ยมข้าวหลามตัดที่ถูกบีบ สัดส่วนภาพที่ยาวเกินไป หรือความคมชัดที่อ่านยาก `grf lint` เติมเต็มช่องว่างนี้ด้วย **15 กฎแบบกำหนดแน่นอน (deterministic)** ผลวินิจฉัย JSON พร้อมคำแนะนำ `fix.action` ที่ชัดเจน และ **`--autofix` ที่รักษาความหมายเดิมไว้**

<div align="center">
<img src="../assets/lint-autofix.svg" alt="ก่อนและหลังใช้ grf lint --autofix: ข้อผิดพลาด text_overflow 4 จุดและสัดส่วน 0.23:1 กลายเป็น 0 ปัญหา สัดส่วนสมดุล 1.28:1 โดยรักษาความหมายเดิมไว้สมบูรณ์" width="960" />
</div>

| กฎ | ระดับ | สิ่งที่ตรวจพบ |
| --- | --- | --- |
| `node_overlap` | `error` | การชนกันของรูปหลายเหลี่ยมนูนระหว่างโหนด |
| `text_overflow` | `error` | กรอบข้อความล้นออกนอกพื้นที่ภายในรูปทรง |
| `edge_node_collision` | `error` | ส่วนของเส้นเชื่อมตัดผ่านโหนดที่ไม่เกี่ยวข้อง |
| `edge_crossing` | `warning` | จุดตัดขวางจริงระหว่างเส้นเชื่อม (ยกเว้นทางแยก/รวมจากพอร์ตเดียวกัน) |
| `edge_overlap` | `info` | เส้นเชื่อมที่ไม่เกี่ยวข้องใช้ช่องทางเส้นตรงร่วมกัน |
| `edge_label_overlap` | `warning` | ป้ายเส้นชนกับรูปทรง ชื่อคลัสเตอร์ เส้น หรือป้ายอื่น (ระบุเป้าหมายระยะห่างเป็นพิกเซลที่แน่นอน) |
| `edge_cluster_title_collision` | `warning` | เส้นเชื่อมตัดผ่านชื่อของซับกราฟ (subgraph) |
| `subgraph_overlap` | `error` / `info` | โหนดลูกหลุดออกนอกคลัสเตอร์ คลัสเตอร์ข้างเคียงซ้อนกัน หรือชื่อคลัสเตอร์กว้างเกินไป |
| `aspect_ratio` | `info` | สัดส่วนภาพสุดโต่ง ตรวจสอบโดยจำลองการสลับทิศทางในหน่วยความจำ (หรือแนะนำการพับแบบงู) |
| `awkward_line_break` | `info` | การตัดบรรทัดอัตโนมัติแบ่งคำ ASCII, URL, ตัวเลข หรือตัวระบุออกครึ่งคำ |
| `disconnected_components` | `info` | ส่วนประกอบที่แยกขาดจากกันกระจายตัวไม่สมดุล |
| `canvas_void` | `info` | กลุ่มเล็กข้างผังหลักที่ลึก ทำให้เหลือพื้นที่ว่างมากผิดปกติ |
| `excessive_spacing` | `warning` / `info` | การกำหนด `nodeSpacing` / `rankSpacing` ที่มากเกินจำเป็น |
| `deep_chain_ranks` | `info` | ลำดับโซ่ยาวและแคบ (≥ 8 ระดับ) ที่ควรพับเป็นขั้นตอนมุมฉาก |
| `low_contrast` | `warning` | ความคมชัดไม่ผ่าน WCAG AA ในธีมที่ใช้งานและ `style`/`classDef`/`linkStyle` (ข้อความ `< 4.5:1`, เส้น `< 3.0:1`) พร้อมแนะนำ `suggested_color` ที่คงโทนสีเดิม |

### การป้องกันความหมายเดิม (ป้องกันการแก้ไขแบบลัดเลาะ)

ทุกการแปลงที่เสนอโดย `--autofix` จะถูกนำไปใช้กับซอร์ส แยกวิเคราะห์ใหม่ จัดเลย์เอาต์ใหม่ และตรวจ lint ซ้ำในหน่วยความจำ และจะถูกบันทึก **ก็ต่อเมื่อ**:
1. **รักษาความหมายเดิมอย่างแม่นยำ** (`grf::semantics`): ชุด ID โหนดเหมือนเดิม ข้อความที่มองเห็นตรงกันทุกตัวอักษรหลังปรับช่องว่าง/`<br/>` ให้เป็นมาตรฐาน (ไม่แทรกช่องว่างใน URL/ตัวระบุ ไม่เติมช่องว่างเมื่อตัดบรรทัด CJK) ชุดเส้นเชื่อมมีทิศทางและป้ายเหมือนเดิม และ **ไม่ใช้เส้นล่องหน `~~~` เพื่อหลบเลี่ยงการตรวจสอบ**
2. ไม่ก่อให้เกิด **ข้อผิดพลาด คำเตือน หรือจุดตัดใหม่** และต้องแก้ปัญหาเป้าหมายให้ดีขึ้นอย่างชัดเจน

ตรวจสอบผังงานที่แก้ไขด้วยมือหรือโดย Agent ได้ทุกเมื่อ:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

ดูผลการประเมิน `--autofix` แบบอิสระ **15 / 15** และการทดลอง sub-agent แบบปิดตา **6 / 6** ได้ที่ [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md)

---

<a name="benchmark"></a>
## เปรียบเทียบกับ `mermaid-cli` (20 รีพอซิทอรีโอเพนซอร์สจริง)

วัดผลบน **ผังงาน Mermaid ซับซ้อน 20 รูปที่สกัดมาแบบคำต่อคำจากรีพอซิทอรีโอเพนซอร์ส 20 แห่ง** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V และอื่น ๆ) ดูวิธีวัด ตัวเลขรายแผนภูมิ และการตรวจสอบด้วยสายตาได้ที่ [`benches/RESULTS.md`](../../benches/RESULTS.md) และ [`benches/gallery.html`](../../benches/gallery.html)

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="เปรียบเทียบ grf กับ mermaid-cli ด้านความหน่วงตอนเริ่มเย็น ขนาดติดตั้ง หน่วยความจำสูงสุด RSS จุดตัดเส้น และอัตราความสำเร็จของการแก้ไขอัตโนมัติ" width="960" />
</div>

| ตัวชี้วัด | **grf v0.1.0 (Rust ล้วน)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | ความแตกต่าง |
| --- | ---: | ---: | ---: |
| **ไบนารี strip แล้ว / ขนาดติดตั้ง** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, ฟอนต์ Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **เล็กกว่า 198×–223×** |
| **ค่ามัธยฐานการเรนเดอร์ SVG แบบเริ่มเย็น (20 รูป)** | **6.64 ms** | **1,283.12 ms** | **เร็วกว่า 188.5×** |
| **หน่วยความจำสูงสุด RSS (มัธยฐาน / สูงสุด)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **ต่ำกว่า 48.4×** |
| **แบทช์: 20 SVG ในโปรเซสเดียวที่อุ่นเครื่องแล้ว** | **109.1 ms** (5.5 ms/รูป) | **9,151.2 ms** (persistent Chrome) | **เร็วกว่า 83.9×** |
| **จุดตัดเส้น SVG รวม (20 รูป)** | **60** (`58` via `grf lint`, ลดจาก `298` ใน Phase 1B) | **54** | ใกล้เคียง Dagre ภายใน 11%; **12/20** รูปไม่มีจุดตัด |
| **ข้อผิดพลาดเรขาคณิตจาก lint (20 รูป)** | **0** | n/a (ไม่มีเอนจิน lint) | การตรวจสอบแบบกำหนดแน่นอน |
| **`--autofix` ที่ผ่านการพิสูจน์ (15 เคส dogfood)** | **15 / 15** รักษาความหมายเดิม (**14 / 15** เหลือ 0 ปัญหา) | n/a | ออกแบบมาเพื่อ Agent อัตโนมัติ |
| **ธีมในตัว** | **22 พรีเซ็ตใน 4 ตระกูล (ผ่าน WCAG AA ทั้งหมด) + การสร้างจาก 2 สี** | 4 Mermaid themes | คุณภาพระดับดีไซเนอร์พร้อมใช้ทันที |

### หลักฐานและข้อจำกัด

- **การเปรียบเทียบจุดตัดอย่างตรงไปตรงมา:** Dagre ยังทำได้ดีกว่าเล็กน้อยในกราฟสองส่วนที่แตกกิ่งหนาแน่น (`08_argo_workflows_tracing`: 39 เทียบ 36) ขณะที่การจัดลำดับโหนดจำลองขอบคลัสเตอร์และตัวเดินเส้นพอร์ตรอบนอก N/S/E/W ของ `grf` ลดจุดตัดรวมลง **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**)
- **การแลกเปลี่ยนฟอนต์ย่อย CJK:** ฟอนต์ CJK เต็มชุดมีขนาด 7–16 MB เพื่อรักษาขนาด `< 2 MB` `grf` จึงฝัง Liberation Sans (~73 KB) และชุดย่อย Noto Sans SC Common-2500 (~812 KB: อักษรฮั่น 2,525 ตัว + คะนะ/สัญลักษณ์ 794 ตัว) ภายใต้สัญญาอนุญาต SIL OFL อักขระหายากจะถูกวัดตามความกว้างเอเชียตะวันออก (EAW) อย่างแน่นอน หรือคุณสามารถระบุ `--font /path/to/font.ttc` ได้ หากคอมไพล์ด้วย `--no-default-features` จะได้ไบนารีขนาด **~1.02 MB**
- **ขอบเขตเวลาที่วัดได้:** เวลาเริ่มเย็นเป็นค่ามัธยฐานจากการรันโปรเซสใหม่สลับกัน 7 ครั้ง (`grf`) และ 5 ครั้ง (`mmdc`) ต่อรูปบน Apple M5 Pro ฮาร์ดแวร์และลักษณะผังงานของคุณจะทำให้มิลลิวินาทีเปลี่ยนไป แต่ช่องว่างสอง orders of magnitude จากการเปิดเบราว์เซอร์จะยังคงเหมือนเดิม

ทดสอบซ้ำบนเครื่องของคุณ:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## สถาปัตยกรรม (เรนเดอร์โดย `grf` เอง)

แผนภาพไปป์ไลน์นี้คือซอร์ส Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) ที่จัดเลย์เอาต์และเรนเดอร์ด้วย **`grf --theme editorial`** โดยมี **0 ปัญหา lint และ 0 จุดตัดเส้น**:

<div align="center">
<img src="../assets/pipeline.svg" alt="สถาปัตยกรรม Rust ล้วนของ grf: ซอร์ส Mermaid → ตัวแยกวิเคราะห์และ AST → การวัดฟอนต์และ CJK → เลย์เอาต์ Sugiyama แบบผสม → กราฟฉากกลาง → ตัวเรนเดอร์ SVG, PNG, Sketch และการตรวจเรขาคณิต + WCAG พร้อมแก้ไขอัตโนมัติที่ผ่านการพิสูจน์" width="820" />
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

- **ต้นไม้การพึ่งพา Rust ล้วน:** `ttf-parser`, `tiny-skia`, `fdeflate` (เข้ารหัส PNG โดยตรงพร้อมตาราง CRC32 คงที่), `serde`, `serde_json` ไม่พึ่งพาไลบรารี C เลย
- **กราฟฉากกลาง (Shared Scene Graph):** SVG (`src/render/svg.rs`), PNG ป้องกันขอบหยักบน CPU (`src/render/png.rs`) และเส้นวาดมือ (`src/render/sketch.rs`) ใช้ `Scene` และ `FontSet` ชุดเดียวกันทั้งหมด
- **ความแน่นอน Native == WASM:** ไลบรารี `grf` **ไม่เรียกใช้ API ของ OS, ระบบไฟล์, เครือข่าย หรือนาฬิการะบบเลย** — การ I/O ไฟล์ทั้งหมดอยู่ใน CLI ไม่มีความสุ่มจากลำดับการวน `HashMap` และพิกัดถูกปัดเศษที่ `0.01 px`
- **เอนจินเลย์เอาต์แบบผสม:** การแผ่ต้นไม้ซับกราฟทิศทางเดียวกันพร้อมโหนดจำลองขอบ/ช่องว่าง (`src/layout/compound.rs`), การคัดรอบวนแบบถ่วงน้ำหนักโซ่ (`dag.rs`), การบีบอัด network-simplex บน tight forest (`rank.rs`), การกวาด barycenter/median แบบ laminar + นับจุดตัดด้วย Fenwick (`order.rs`) และการเดินเส้นรอบนอกตามร่องช่องว่างเชิงระนาบ (`route.rs`)

### ไวยากรณ์ Mermaid ที่รองรับ

- **ส่วนหัวและทิศทาง:** `flowchart` / `graph` พร้อมทิศทาง `TB`, `TD`, `BT`, `LR`, `RL`
- **รูปทรงโหนด 14 แบบ:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]` และ ID ล้วน
- **ซับกราฟ (Subgraph):** `subgraph id [Title]` ซ้อนกัน การกำหนด `direction` ทับ การอ้างอิงล่วงหน้า เส้นเชื่อมไป/จาก ID คลัสเตอร์ และพอร์ตขอบที่รองรับข้ามคลัสเตอร์
- **เส้นเชื่อมและป้าย:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, ป้ายแทรกในบรรทัด (`-->|Yes|`, `-.retry.->`, `--UART-->`), โซ่ต่อเนื่อง, กลุ่ม `A & B --> C & D`, `<br/>` และ `\n`, เอนทิตี HTML/Mermaid และตัวอักษรผสม CJK + Latin
- **สไตล์และการตั้งค่า:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` พร้อมค่าขยายเฉพาะของ `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`)

---

<a name="reference"></a>
## เอกสารอ้างอิง CLI / ไลบรารี / WASM / MCP

### คำสั่ง CLI

| คำสั่ง | หน้าที่ |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | เรนเดอร์ SVG อิสระหรือ PNG ความละเอียดสูง |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | เรนเดอร์หลายแผนภาพในโปรเซสเดียว (แยกวิเคราะห์ฟอนต์เพียงครั้งเดียว) |
| `grf lint <in.mmd> [--format text\|json]` | รันกฎเรขาคณิต ความอ่านง่าย และ WCAG ทั้ง 15 ข้อ |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | ดูตัวอย่างหรือใช้การแก้ไขที่ผ่านการพิสูจน์และรักษาความหมายเดิม |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | พิสูจน์ว่าไฟล์ที่แก้ไขแล้วยังคงโหนด ป้าย และเส้นเชื่อมเดิมทั้งหมด |
| `grf themes` | แสดงรายการ 22 พรีเซ็ต ชื่อแฝง โหมด และอัตราส่วนความคมชัด WCAG ที่วัดได้ |
| `grf mcp` | เริ่มเซิร์ฟเวอร์ MCP แบบ stdio JSON-RPC 2.0 โดยไม่ใช้ `tokio` (4 เครื่องมือ) |
| `grf doctor [--verify-handshake]` | ตรวจสอบไบนารี ฟอนต์ การตั้งค่าไคลเอนต์ และการจับมือ MCP แบบสด |

### ไลบรารี Rust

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

Crate `grf` คอมไพล์ไปยัง `wasm32-unknown-unknown` ได้อย่างสมบูรณ์ (`cargo check --target wasm32-unknown-unknown --lib`) เนื่องจากไบต์ฟอนต์ถูกส่งผ่าน `FontSet::with_font_bytes(...)` อย่างชัดเจน และเส้นวาดมือใช้ค่า seed ที่กำหนดแน่นอน WASM บนเบราว์เซอร์จึงสร้าง **ผลลัพธ์ SVG และ PNG ที่เหมือนกับ CLI แบบเนทีฟทุกไบต์**

### MCP และ Agent Skill

`grf mcp` เปิดให้ใช้ **4 เครื่องมือที่เน้นเฉพาะทาง** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`) พร้อม `initialize.instructions` ในตัวและทรัพยากร `grf://skill/SKILL.md` — ช่วยให้ Agent เรนเดอร์ วินิจฉัย และซ่อมแซมผังงานได้โดยไม่ต้องเดาพิกัด:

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

อ่านคู่มือโปรโตคอลและการตั้งค่าไคลเอนต์ฉบับเต็มได้ใน **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** และ **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**

---

<a name="roadmap"></a>
## แผนงาน (Roadmap)

- [x] **ระยะที่ 1 — เอนจินหลักและชุดข้อมูล 20 รีพอซิทอรี:** ตัวแยกวิเคราะห์ Mermaid, เลย์เอาต์ Sugiyama, ตัวเรนเดอร์ SVG/PNG, ฟอนต์ Latin + CJK ในตัว, กฎ lint เรขาคณิต 8 ข้อ (ไบนารี `< 2 MB`)
- [x] **ระยะที่ 2 — เลย์เอาต์แบบผสม, 22 ธีม และ `--autofix` ที่ผ่านการพิสูจน์:** การจัดลำดับแบบผสมแบบแผ่ + พอร์ตรอบนอก (จุดตัด `298 → 60`), กฎ lint 15 ข้อรวม WCAG `low_contrast`, 22 พรีเซ็ตใน 4 ตระกูล, เอนจินวาดมือแบบกำหนดแน่นอน, แก้ไขอัตโนมัติรักษาความหมาย `15/15`, MCP + Agent Skill
- [ ] **ระยะที่ 3 — รองรับแผนภาพ Mermaid เพิ่มเติม:** ลำดับถัดไปคือแผนภาพลำดับ (Sequence) และแผนภาพความสัมพันธ์ของเอนทิตี (ER) โดยนำการวัดฟอนต์ เอนจินธีม กราฟฉาก และไปป์ไลน์ lint ชุดเดิมกลับมาใช้ใหม่
- [ ] **ขยายความสามารถผังงาน:** ชุดย่อย `flowchart-elk`, ป้ายสตริง Markdown, ลิงก์ `click` แบบโต้ตอบใน SVG และฟีเจอร์เสริมฟอนต์ CJK ขยายแบบบีบอัด WOFF2
- [ ] **การจัดแพ็กเกจและระบบนิเวศ:** เผยแพร่ตัวห่อ npm/WASM, ปรับการเดินเส้นแตกกิ่งกราฟสองส่วนหนาแน่นให้กระชับยิ่งขึ้น (`08_argo`) และจองช่องทางสำหรับป้ายขณะคำนวณระยะห่างระดับ

---

<a name="languages"></a>
## ภาษาอื่น ๆ

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## สัญญาอนุญาต

เผยแพร่ภายใต้สัญญาอนุญาตคู่ **MIT OR Apache-2.0** — ดู [`LICENSE-MIT`](../../LICENSE-MIT) และ [`LICENSE-APACHE`](../../LICENSE-APACHE) ฟอนต์ที่แนบมา (Liberation Sans และชุดย่อย Noto Sans SC) ใช้สัญญาอนุญาต SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md))
