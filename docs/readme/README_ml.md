<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: ശുദ്ധ Rust-ൽ Mermaid ലേഔട്ട്, റെൻഡറിംഗ് & ലിന്റ് എഞ്ചിൻ

GPU ഇല്ലാതെ പ്രവർത്തിക്കുന്ന `< 2 MB` വലുപ്പമുള്ള ശുദ്ധ Rust Mermaid ഫ്ലോചാർട്ട് ലേഔട്ട്, SVG/PNG റെൻഡറർ, ജ്യാമിതി + WCAG ലിന്റ് എഞ്ചിൻ — `mermaid-cli` (Chromium)-നേക്കാൾ **188× വേഗതയേറിയതും** **198×–223× ചെറുതും**, **22 ഡിസൈനർ-ഗ്രേഡ് തീമുകളും** AI ഏജന്റുകൾക്കായി പരിശോധിച്ചുറപ്പിച്ച **`--autofix`**-ഉം സഹിതം.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[ഔദ്യോഗിക വെബ്സൈറ്റ്](https://qybaihe.github.io/grf/) · [ഇന്ററാക്ടീവ് തീം എക്സ്പ്ലോറർ](https://qybaihe.github.io/grf/#themes) · [ഏജന്റ് & MCP ഗൈഡ്](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [ബെഞ്ച്മാർക്ക് റിപ്പോർട്ട്](../../benches/RESULTS.md)**

[വേഗത്തിൽ തുടങ്ങാം](#quick-start) · [തീം ഗാലറി](#theme-gallery) · [ലിന്റും ഓട്ടോഫിക്സും](#lint-autofix) · [ബെഞ്ച്മാർക്ക്](#benchmark) · [ആർക്കിടെക്ചർ](#architecture) · [CLI / WASM / MCP](#reference) · [റോഡ്മാപ്പ്](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="ഒരേ Mermaid ഫ്ലോചാർട്ട് grf editorial, sketch, tokyo-night, cjk-ink തീമുകളിലൂടെ മാറിമാറി റെൻഡർ ചെയ്യുന്നു — Chromium ഇല്ലാതെ പൂർണ്ണമായും നിർണ്ണായകമായി (deterministic) ശുദ്ധ Rust-ൽ." width="960" />

</div>

<a name="quick-start"></a>
## വേഗത്തിൽ തുടങ്ങാം

`grf` നിങ്ങളുടെ `PATH`-ൽ ഉണ്ടെങ്കിൽ, **റിപ്പോസിറ്ററി റൂട്ടിൽ** നിന്ന് ഉൾക്കൊള്ളിച്ച [ലോഗിൻ ഫ്ലോ](../../examples/login_flow.mmd) അല്ലെങ്കിൽ [ചൈനീസ് അംഗീകാര ടെംപ്ലേറ്റ്](../../examples/themes/cjk_approval_flow.mmd) റെൻഡർ ചെയ്യുക:

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

`grf` Mermaid നേരിട്ട് Rust-ൽ പാർസ് ചെയ്യുന്നു, യഥാർത്ഥ ഗ്ലിഫ് വീതി അളക്കുന്നു (വാക്ക് അടിസ്ഥാനമാക്കിയുള്ള CJK ലൈൻ റാപ്പിംഗ് ഉൾപ്പെടെ), പെരിമീറ്റർ പോർട്ട് റൂട്ടിംഗോടെ കോംപൗണ്ട് Sugiyama ലേഔട്ട് നടത്തുന്നു, ഒരേ സ്സീൻ ഗ്രാഫിൽ നിന്ന് സ്വതന്ത്ര SVG അല്ലെങ്കിൽ ആന്റി-ഏലിയാസ്ഡ് PNG സൃഷ്ടിക്കുന്നു. **Chromium-ഉം Node.js-ഉം C ലൈബ്രറികളും GPU-യുമില്ലാതെ.**

എക്സിറ്റ് കോഡുകൾ: `0` = വിജയം / ലിന്റ് പിശകുകളില്ല · `1` = ജ്യാമിതി ലിന്റ് പിശകുകളോ അർത്ഥവ്യത്യാസമോ · `2` = പാർസ് / IO / CLI ഉപയോഗ പിശക്.

<a name="install"></a>
### ഇൻസ്റ്റാളേഷൻ

**നിങ്ങളുടെ AI ഏജന്റിനുള്ള ഒറ്റ-വാക്യ പ്രോംപ്റ്റ്** (Claude Code, Codex, Cursor, Kimi Code, അല്ലെങ്കിൽ Antigravity-യിൽ ഒട്ടിക്കുക):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**ഒറ്റ-വരി ടെർമിനൽ സെറ്റപ്പ്** (GitHub Releases-ൽ നിന്ന് നിർബന്ധിത SHA-256 പരിശോധന):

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

അല്ലെങ്കിൽ [Releases](https://github.com/qybaihe/grf/releases)-ൽ നിന്ന് മുൻകൂറ് നിർമ്മിച്ച ബൈനറി ഡൗൺലോഡ് ചെയ്യുക, crates.io-യിൽ നിന്ന് ഇൻസ്റ്റാൾ ചെയ്യുക, അല്ലെങ്കിൽ സ്ഥിരതയുള്ള Rust ഉപയോഗിച്ച് സോഴ്സിൽ നിന്ന് ബിൽഡ് ചെയ്യുക:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,918,232 bytes (1.92 MB / 1.83 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## തീം ഗാലറി: 4 കുടുംബങ്ങൾ, 22 WCAG AA പ്രീസെറ്റുകൾ

ഓരോ പ്രീസെറ്റും ബിൽറ്റ്-ഇൻ **WCAG 2.x AA കോൺട്രാസ്റ്റ് കരാർ** പാസ്സ് ചെയ്യുന്നു (നോഡ്, എഡ്ജ് ലേബൽ ടെക്സ്റ്റ് **≥ 4.5:1**, ബോർഡറുകളും കണക്ടറുകളും **≥ 3.0:1**). കൈയ്യെഴുത്ത് സ്ട്രോക്കുകൾ ശുദ്ധ Rust SplitMix64 + FNV-1a സീഡ് ഹാഷ് ഉപയോഗിക്കുന്നതിനാൽ **Native, `wasm32-unknown-unknown` ഔട്ട്പുട്ടുകൾ ബൈറ്റ് തോറും തുല്യമാണ്**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="grf-യുടെ നാല് തീം കുടുംബങ്ങൾ — Editorial & Minimal, Developer IDE, Material & Sketch, CJK / Chinese — യഥാർത്ഥ ഫ്ലോചാർട്ട് ടെംപ്ലേറ്റുകളിൽ റെൻഡർ ചെയ്തത്." width="960" />
</div>

| കുടുംബം | പ്രീസെറ്റുകൾ (ഔദ്യോഗിക പേരുകൾ) | ഡിസൈൻ സവിശേഷതകൾ |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | ക്ലാസിക് Mermaid ലാവെൻഡർ; ഒറ്റ ബർന്റ്-ടാംജറിൻ `#bf4520` ആക്സന്റോടുകൂടിയ സ്വിസ് പേപ്പർ & ഇങ്ക്; Notion/Linear ന്യൂട്രൽ ഷേഡുകൾ; പ്രിന്റിന് അനുയോജ്യമായ ഗ്രേസ്കെയിൽ; വർണ്ണാന്ധത ബാധിച്ചവർക്ക് സുരക്ഷിതമായ സെമാന്റിക് പാസ്റ്റലുകൾ |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | `Theme::from_bg_fg(bg, fg, opts)` വഴി linear/sRGB കലർത്തലോടും സ്വയമേവയുള്ള WCAG കോൺട്രാസ്റ്റ് പരിധിയോടും രണ്ട് നിറങ്ങളിൽ നിന്ന് ഉരുത്തിരിഞ്ഞത് |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | ചൂടുള്ള പേപ്പറിൽ കൈയ്യെഴുത്ത് ഇരട്ട സ്ട്രോക്കുകളും `solid`/`hachure`/`zigzag` ഫില്ലുകളും; ചോക്ക് ബോർഡ്; സയാൻ ഗ്രിഡ് എഞ്ചിനീയറിംഗ് ബ്ലൂപ്രിന്റ്; D2 ഫോസ്ഫർ ടെർമിനൽ |
| **CJK / ചൈനീസ്** | `cjk-editorial`, `cjk-ink` | വാക്ക് അടിസ്ഥാനമാക്കിയ ചൈനീസ് ലൈൻ റാപ്പിംഗും kinsoku വിരാമചിഹ്ന നിയമങ്ങളും, `1.52×–1.58×` ലൈൻ ഉയരം, വിശാലമായ പാഡിംഗ്, റൈസ് പേപ്പർ ബ്രഷ് ഇങ്ക്, മുദ്ര ചുവപ്പ് |

പഴയ എല്ലാ പേരുകളും (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` തുടങ്ങിയവ) അപരനാമങ്ങളായി (aliases) തുടരും. ഓരോ തീമിന്റെയും കുടുംബം, അപരനാമങ്ങൾ, ലൈറ്റ്/ഡാർക്ക് മോഡ്, അളന്ന കോൺട്രാസ്റ്റ് അനുപാതം എന്നിവ കാണാൻ `grf themes` റൺ ചെയ്യുക.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

**[ഇന്ററാക്ടീവ് തീം എക്സ്പ്ലോറർ](https://qybaihe.github.io/grf/#themes)**-ലോ, സ്വയംപര്യാപ്തമായ [`benches/themes_gallery.html`](../../benches/themes_gallery.html)-ലോ, കുടുംബ കോംപോസിറ്റുകളിലോ ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)) എല്ലാ 22 പ്രീസെറ്റുകളും പര്യവേക്ഷണം ചെയ്യുക.

---

<a name="lint-autofix"></a>
## ജ്യാമിതി + WCAG ലിന്റും പരിശോധിച്ച `--autofix`-ഉം

AI കോഡിംഗ് ഏജന്റുകൾ Mermaid സിന്റാക്സ് എഴുതുന്നതിൽ മിടുക്കരാണ്, പക്ഷേ ഒത്തുചേരുന്ന ലേബലുകൾ, ചുരുങ്ങിയ ഡയമണ്ടുകൾ, അമിതമായ അസ്പെക്റ്റ് അനുപാതം, വായിക്കാൻ പ്രയാസമുള്ള കോൺട്രാസ്റ്റ് എന്നിവ അവർ കാണുന്നില്ല. **15 നിർണ്ണായക നിയമങ്ങളോടെയും** കൃത്യമായ `fix.action` സൂചനകളുള്ള ഘടനാപരമായ JSON റിപ്പോർട്ടുകളോടെയും **അർത്ഥം നിലനിർത്തുന്ന `--autofix`**-ഓടെയും `grf lint` ഈ വിടവ് നികത്തുന്നു.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="grf lint --autofix-ന് മുമ്പും ശേഷവും: 4 text_overflow പിശകുകളും 0.23:1 അസ്പെക്റ്റ് അനുപാതവും 0 പ്രശ്നങ്ങളിലേക്കും സമതുലിതമായ 1.28:1 ലേഔട്ടിലേക്കും മാറുന്നു; കൃത്യമായ അർത്ഥം നിലനിൽക്കുന്നു." width="960" />
</div>

| നിയമം | തീവ്രത | എന്താണ് കണ്ടെത്തുന്നത് |
| --- | --- | --- |
| `node_overlap` | `error` | നോഡുകൾ തമ്മിലുള്ള കോൺവെക്സ് പോളിഗൺ കൂട്ടിമുട്ടൽ |
| `text_overflow` | `error` | ലേബലിന്റെ ബൗണ്ടിംഗ് ബോക്സ് ഷേപ്പിന് പുറത്തേക്ക് കവിയുന്നു |
| `edge_node_collision` | `error` | റൂട്ട് ചെയ്ത എഡ്ജ് ബന്ധമില്ലാത്ത നോഡിലൂടെ മുറിച്ചുകടക്കുന്നു |
| `edge_crossing` | `warning` | യഥാർത്ഥ കുറുകെ-മുറിക്കുന്ന എഡ്ജ് ഇന്റർസെക്ഷനുകൾ (പങ്കിട്ട പോർട്ട് ഫാൻ കോറിഡോറുകൾ ഒഴികെ) |
| `edge_overlap` | `info` | ബന്ധമില്ലാത്ത എഡ്ജുകൾ ഒരേ നേർരേഖാ ചാനൽ പങ്കിടുന്നു |
| `edge_label_overlap` | `warning` | എഡ്ജ് ലേബൽ ഷേപ്പുകൾ, ക്ലസ്റ്റർ ശീർഷകങ്ങൾ, എഡ്ജുകൾ, മറ്റ് ലേബലുകൾ എന്നിവയുമായി കൂട്ടിമുട്ടുന്നു (കൃത്യമായ px വിടവ് ലക്ഷ്യങ്ങൾ നൽകുന്നു) |
| `edge_cluster_title_collision` | `warning` | റൂട്ട് ചെയ്ത എഡ്ജ് സബ്ഗ്രാഫ് ശീർഷകത്തിലൂടെ കടന്നുപോകുന്നു |
| `subgraph_overlap` | `error` / `info` | ചൈൽഡ് ക്ലസ്റ്ററിന് പുറത്ത്, അയൽ ക്ലസ്റ്ററുകൾ തമ്മിൽ ഓവർലാപ്പ്, അല്ലെങ്കിൽ വളരെ വീതിയേറിയ ക്ലസ്റ്റർ ശീർഷകം |
| `aspect_ratio` | `info` | അമിതമായ വീതി/ഉയര അനുപാതം — മെമ്മറിയിൽ ദിശ മാറ്റി സിമുലേറ്റ് ചെയ്ത് പരിശോധിക്കുന്നു (അല്ലെങ്കിൽ സ്നേക്ക്-ഫോൾഡ് സൂചന) |
| `awkward_line_break` | `info` | ഓട്ടോമാറ്റിക് റാപ്പിംഗ് ASCII വാക്ക്, URL, സംഖ്യ, ഐഡന്റിഫയർ എന്നിവയെ നടുവിൽ നിന്ന് മുറിക്കുന്നു |
| `disconnected_components` | `info` | അസന്തുലിതമായ വിഛിന്നമായ ദ്വീപ് ഘടകങ്ങൾ |
| `canvas_void` | `info` | ആഴമേറിയ പ്രധാന ഫ്ലോയുടെ അടുത്തുള്ള ചെറിയ ദ്വീപ് ക്യാൻവാസിൽ വലിയ ശൂന്യ സ്ഥലം ഉണ്ടാക്കുന്നു |
| `excessive_spacing` | `warning` / `info` | അമിതമായി വീർപ്പിച്ച `nodeSpacing` / `rankSpacing` ഓവർറൈഡുകൾ |
| `deep_chain_ranks` | `info` | ഓർത്തോഗണൽ ഘട്ടങ്ങളായി മടക്കേണ്ട നീണ്ട നേർത്ത ശൃംഖല (≥ 8 റാങ്കുകൾ) |
| `low_contrast` | `warning` | സജീവ തീമിലും `style`/`classDef`/`linkStyle`-ലും WCAG AA ലംഘനങ്ങൾ (ടെക്സ്റ്റ് `< 4.5:1`, സ്ട്രോക്കുകൾ `< 3.0:1`); നിറസ്വഭാവം നിലനിർത്തുന്ന `suggested_color` നിർദ്ദേശം |

### സെമാന്റിക് ഗാർഡ് (വഞ്ചനാപരമായ ഫിക്സുകൾ ഇല്ല)

ഓരോ `--autofix` കാൻഡിഡേറ്റ് രൂപാന്തരവും സോഴ്സിൽ പ്രയോഗിച്ച് വീണ്ടും പാർസ് ചെയ്യുകയും ലേഔട്ട് ചെയ്യുകയും മെമ്മറിയിൽ വീണ്ടും ലിന്റ് ചെയ്യുകയും ചെയ്യുന്നു; **താഴെ പറയുന്നവ പാലിക്കുമ്പോൾ മാത്രമേ** അത് സ്വീകരിക്കൂ:
1. **കൃത്യമായ അർത്ഥം നിലനിർത്തുന്നു** (`grf::semantics`): ഒരേ നോഡ് ID ഗണം, വൈറ്റ്‌സ്പേസ്/`<br/>` നോർമലൈസേഷനു ശേഷം അക്ഷരം തോറും ഒരേ ദൃശ്യ ലേബലുകൾ (URL/ഐഡന്റിഫയറുകളിൽ സ്പേസ് ചേർക്കുന്നില്ല, CJK റാപ്പുകളിൽ സ്പേസ് ഇല്ല), ഒരേ ഡയറക്റ്റഡ് എഡ്ജ് മൾട്ടിസെറ്റും ലേബലുകളും, **`~~~` അദൃശ്യ എഡ്ജ് വഞ്ചന പൂർണ്ണമായുമില്ല**.
2. **പുതിയ പിശകുകളോ മുന്നറിയിപ്പുകളോ ക്രോസിംഗുകളോ ചേർക്കാതെ** ലക്ഷ്യ പ്രശ്നത്തെ കർശനമായി മെച്ചപ്പെടുത്തുന്നു.

കൈകൊണ്ടോ ഏജന്റ് വഴിയോ എഡിറ്റ് ചെയ്ത ഡയഗ്രമები എപ്പോൾ വേണമെങ്കിലും പരിശോധിക്കുക:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

സമ്പൂർണ്ണ **15 / 15** സ്വതന്ത്ര `--autofix` വിലയിരുത്തലും **6 / 6** ബ്ലൈൻഡ് സബ്-ഏജന്റ് പഠനവും [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md)-ൽ കാണുക.

---

<a name="benchmark"></a>
## `mermaid-cli`-യുമായി ബെഞ്ച്മാർക്ക് താരതമ്യം (20 യഥാർത്ഥ ഓപ്പൺ സോഴ്സ് റിപ്പോസിറ്ററികൾ)

**അനുവാദമുള്ള ലൈസൻസുള്ള 20 ഓപ്പൺ സോഴ്സ് റിപ്പോസിറ്ററികളിൽ നിന്ന് അക്ഷരശഃ എടുത്ത 20 സങ്കീർണ്ണ Mermaid ഫ്ലോചാർട്ടുകളിൽ** അളന്നത് (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V തുടങ്ങിയവ). രീതിശാസ്ത്രം, ചാർട്ട് തിരിച്ചുള്ള കണക്കുകൾ, വിഷ്വൽ ഓഡിറ്റുകൾ: [`benches/RESULTS.md`](../../benches/RESULTS.md), [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="കോൾഡ്-സ്റ്റാർട്ട് സമയം, ഇൻസ്റ്റാൾ വലുപ്പം, പീക്ക് RSS, എഡ്ജ് ക്രോസിംഗുകൾ, പരിശോധിച്ച ഓട്ടോഫിക്സ് വിജയനിരക്ക് എന്നിവയിൽ grf-ഉം mermaid-cli-യും തമ്മിലുള്ള താരതമ്യം." width="960" />
</div>

| അളവ് | **grf v0.1.0 (ശുദ്ധ Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | വ്യത്യാസം |
| --- | ---: | ---: | ---: |
| **സ്ട്രിപ്പ് ചെയ്ത ബൈനറി / ഇൻസ്റ്റാൾ വലുപ്പം** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,918,232 B` / `1.92 MB` Linux x86_64, ലാറ്റിൻ + CJK ഫോണ്ടുകൾ) | **379.40 MB** (`node_modules` + Chrome launcher) | **198×–223× ചെറുത്** |
| **മീഡിയൻ കോൾഡ്-സ്റ്റാർട്ട് SVG (20 ചാർട്ടുകൾ)** | **6.64 ms** | **1,283.12 ms** | **188.5× വേഗത** |
| **പീക്ക് RSS (മീഡിയൻ / പരമാവധി)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× കുറവ്** |
| **ബാച്ച്: ഒറ്റ വാം പ്രോസസ്സിൽ 20 SVG** | **109.1 ms** (5.5 ms/ചാർട്ട്) | **9,151.2 ms** (persistent Chrome) | **83.9× വേഗത** |
| **ആകെ SVG എഡ്ജ് ക്രോസിംഗുകൾ (20 ചാർട്ടുകൾ)** | **60** (`58` via `grf lint`, Phase 1B-യിലെ `298`-ൽ നിന്ന് കുറഞ്ഞത്) | **54** | Dagre-യുടെ 11% പരിധിക്കുള്ളിൽ; **12/20** ചാർട്ടുകളിൽ 0 ക്രോസിംഗ് |
| **ജ്യാമിതി ലിന്റ് പിശകുകൾ (20 ചാർട്ടുകൾ)** | **0** | n/a (ലിന്റ് എഞ്ചിൻ ഇല്ല) | നിർണ്ണായക സാക്ഷ്യപ്പെടുത്തൽ |
| **പരിശോധിച്ച `--autofix` (15 ഡോഗ്ഫുഡ് കേസുകൾ)** | **15 / 15** അർത്ഥം നിലനിർത്തി (**14 / 15** 0 പ്രശ്നങ്ങളിലെത്തി) | n/a | സ്വയംപ്രവർത്തക ഏജന്റുകൾക്കായി നിർമ്മിച്ചത് |
| **ബിൽറ്റ്-ഇൻ തീമുകൾ** | **4 കുടുംബങ്ങളിൽ 22 പ്രീസെറ്റുകൾ (എല്ലാം WCAG AA) + രണ്ട്-നിറ ഡെറിവേഷൻ** | 4 Mermaid themes | ഉടൻ ഉപയോഗിക്കാവുന്ന ഡിസൈനർ നിലവാരം |

### തെളിവുകളും പരിമിതികളും

- **ക്രോസിംഗ് സത്യസന്ധമായ താരതമ്യം:** സാന്ദ്രമായ ബൈപാർട്ടൈറ്റ് ഫാൻ-ഔട്ടുകളിൽ (`08_argo_workflows_tracing`: 39 എതിർ 36) Dagre ഇപ്പോഴും അല്പം മുന്നിലാണ്; അതേസമയം `grf`-യുടെ കോംപൗണ്ട് ബോർഡർ-ഡമ്മി ഓർഡറിംഗും N/S/E/W പെരിമീറ്റർ-പോർട്ട് റൂട്ടറും കോർപ്പസിലെ ആകെ ക്രോസിംഗുകൾ **80%** കുറച്ചു (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **CJK സബ്‌സെറ്റ് സമാധാനം:** പൂർണ്ണ CJK ഫോണ്ടിന് 7–16 MB വലുപ്പമുണ്ട്. `< 2 MB` പരിധിയിൽ നിൽക്കാനായി `grf` SIL OFL ലൈസൻസിലുള്ള Liberation Sans (~73 KB), Noto Sans SC Common-2500 സബ്‌സെറ്റ് (~812 KB: 2,525 ഹാൻ അക്ഷരങ്ങളും 794 കാന/ചിഹ്നങ്ങളും) എന്നിവ ഉൾക്കൊള്ളിക്കുന്നു. അപൂർവ്വ അക്ഷരങ്ങൾ നിർണ്ണായകമായി East Asian Width (EAW) മെട്രിക്സിലേക്ക് മാറുന്നു, അല്ലെങ്കിൽ `--font /path/to/font.ttc` നൽകാം. `--no-default-features` ഉപയോഗിച്ചാൽ **~1.02 MB** ബൈനറി ലഭിക്കും.
- **സമയ അളവിന്റെ പരിധി:** കോൾഡ്-സ്റ്റാർട്ടുകൾ Apple M5 Pro-യിൽ ഓരോ ചാർട്ടിനും `grf` 7 തവണയുടെയും `mmdc` 5 തവണയുടെയും മാറിമാറി റൺ ചെയ്ത പുതിയ പ്രോസസ്സുകളുടെ മീഡിയനാണ്. നിങ്ങളുടെ ഹാർഡ്‌വെയറും ഡയഗ്രം മിശ്രിതവും മില്ലിസെക്കൻഡുകളെ മാറ്റുമെങ്കിലും ബ്രൗസർ സ്റ്റാർട്ടപ്പ് കാരണമുള്ള രണ്ട് ഓർഡർ വ്യത്യാസം മാറില്ല.

ലോക്കലായി വീണ്ടും റൺ ചെയ്യാൻ:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## ആർക്കിടെക്ചർ (`grf` സ്വയം റെൻഡർ ചെയ്തത്)

ഈ പൈപ്പ്‌ലൈൻ ഡയഗ്രം ഒരു Mermaid സോഴ്സാണ് ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)); **`grf --theme editorial`** കൊണ്ട് ലേഔട്ട് ചെയ്ത് റെൻഡർ ചെയ്തതാണ് — **0 ലിന്റ് പ്രശ്നങ്ങളും 0 എഡ്ജ് ക്രോസിംഗുകളുമുണ്ട്**:

<div align="center">
<img src="../assets/pipeline.svg" alt="grf ശുദ്ധ Rust ആർക്കിടെക്ചർ: Mermaid സോഴ്സ് → പാർസർ & AST → ഫോണ്ട് & CJK മെട്രിക്സ് → കോംപൗണ്ട് Sugiyama ലേഔട്ട് → പങ്കിട്ട സ്സീൻ ഗ്രാഫ് → SVG, PNG, Sketch റെൻഡററുകളും ജ്യാമിതി + WCAG ലിന്റും പരിശോധിച്ച ഓട്ടോഫിക്സും." width="820" />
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

- **ശുദ്ധ Rust ഡിപൻഡൻസി ട്രീ:** `ttf-parser`, `tiny-skia`, `fdeflate` (കോൺസ്റ്റന്റ് CRC32 ടേബിളുള്ള നേരിട്ടുള്ള PNG എൻകോഡിംഗ്), `serde`, `serde_json`. C ഡിപൻഡൻസികൾ പൂർണ്ണമായുമില്ല.
- **പങ്കിട്ട സ്സീൻ ഗ്രാഫ്:** SVG (`src/render/svg.rs`), CPU ആന്റി-ഏലിയാസ്ഡ് PNG (`src/render/png.rs`), കൈയ്യെഴുത്ത് സ്കെച്ച് സ്ട്രോക്കുകൾ (`src/render/sketch.rs`) എന്നിവയെല്ലാം ഒരേ `Scene`-ഉം `FontSet`-ഉം ഉപയോഗിക്കുന്നു.
- **Native == WASM നിർണ്ണായകത:** `grf` ലൈബ്രറി **OS, ഫയൽ സിസ്റ്റം, നെറ്റ്‌വർക്ക്, ക്ലോക്ക് API-കളൊന്നും ഉപയോഗിക്കുന്നില്ല** — എല്ലാ ഫയൽ I/O-യും CLI-യിലാണ്. `HashMap` ഇറ്ററേഷൻ ക്രമത്തിന്റെ യാദൃച്ഛികതയില്ല; കോർഡിനേറ്റുകൾ `0.01 px`-ലേക്ക് റൗണ്ട് ചെയ്യുന്നു.
- **കോംപൗണ്ട് ലേഔട്ട് എഞ്ചിൻ:** ബോർഡർ/സ്പേസർ ഡമ്മികൾ കൊണ്ട് ഒരേ ദിശയിലുള്ള സബ്ഗ്രാഫ് ട്രീകളുടെ ഫ്ലാറ്റണിംഗ് (`src/layout/compound.rs`), ചെയിൻ-വെയ്റ്റഡ് സൈക്കിൾ സിഫ്റ്റിംഗ് (`dag.rs`), ടൈറ്റ്-ഫോറസ്റ്റ് നെറ്റ്‌വർക്ക്-സിമ്പ്ലക്സ് കോംപാക്ഷൻ (`rank.rs`), ലാമിനാർ ബാരിസെന്റർ/മീഡിയൻ സ്വീപ്പുകൾ + Fenwick ക്രോസിംഗ് കൗണ്ടിംഗ് (`order.rs`), പ്ലാനാർ ഗാപ്-ട്രാക്ക് പെരിമീറ്റർ റൂട്ടിംഗ് (`route.rs`).

### പിന്തുണയ്ക്കുന്ന Mermaid സിന്റാക്സ്

- **ഹെഡറുകളും ദിശകളും:** `TB`, `TD`, `BT`, `LR`, `RL` എന്നിവയോടെ `flowchart` / `graph`.
- **14 നോഡ് ഷേപ്പുകൾ:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, കൂടാതെ സാധാരണ ID-കളും.
- **സബ്ഗ്രാഫുകൾ:** നെസ്റ്റഡ് `subgraph id [Title]`, `direction` ഓവർറൈഡുകൾ, ഫോർവേഡ് റഫറൻസുകൾ, ക്ലസ്റ്റർ ID-കളിലേക്കുള്ള/അവിടെ നിന്നുള്ള എഡ്ജുകൾ, ക്ലസ്റ്റർ-ബോധമുള്ള ബോർഡർ പോർട്ടുകൾ.
- **എഡ്ജുകളും ലേബലുകളും:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, ഇൻലൈൻ ലേബലുകൾ (`-->|Yes|`, `-.retry.->`, `--UART-->`), ചെയിനുകൾ, `A & B --> C & D` ഗ്രൂപ്പുകൾ, `<br/>`, `\n`, HTML/Mermaid എന്റിറ്റികൾ, CJK + ലാറ്റിൻ മിശ്രിത ടൈപ്പോഗ്രഫി.
- **സ്റ്റൈലിംഗും കോൺഫിഗറേഷനും:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%`, കൂടാതെ `grf` വിപുലീകരണങ്ങൾ (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## CLI / ലൈബ്രറി / WASM / MCP റഫറൻസ്

### CLI കമാൻഡുകൾ

| കമാൻഡ് | ആവശ്യം |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | സ്വതന്ത്ര SVG അല്ലെങ്കിൽ ഹൈ-DPI PNG റെൻഡർ ചെയ്യുക |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | ഒറ്റ പ്രോസസ്സിൽ നിരവധി ഡയഗ്രമങ്ങൾ ബാച്ച് റെൻഡർ ചെയ്യുക (ഫോണ്ടുകൾ ഒരിക്കൽ മാത്രം പാർസ് ചെയ്യുന്നു) |
| `grf lint <in.mmd> [--format text\|json]` | എല്ലാ 15 ജ്യാമിതി, വായനാക്ഷമത, WCAG നിയമങ്ങളും റൺ ചെയ്യുക |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | പരിശോധിച്ച, അർത്ഥം നിലനിർത്തുന്ന ഫിക്സുകൾ പ്രിവ്യൂ ചെയ്യുകയോ പ്രയോഗിക്കുകയോ ചെയ്യുക |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | കാൻഡിഡേറ്റ് കൃത്യമായ നോഡുകൾ, ലേബലുകൾ, എഡ്ജുകൾ എന്നിവ നിലനിർത്തുന്നുവെന്ന് തെളിയിക്കുക |
| `grf themes` | 22 പ്രീസെറ്റുകളും അപരനാമങ്ങളും മോഡുകളും അളന്ന WCAG കോൺട്രാസ്റ്റ് അനുപാതങ്ങളും ലിസ്റ്റ് ചെയ്യുക |
| `grf mcp` | `tokio` ഇല്ലാത്ത stdio JSON-RPC 2.0 MCP സെർവർ ആരംഭിക്കുക (4 ടൂളുകൾ) |
| `grf doctor [--verify-handshake]` | ബൈനറി, ഫോണ്ടുകൾ, ക്ലയന്റ് കോൺഫിഗറേഷൻ, ലൈവ് MCP ഹാൻഡ്‌ഷേക്ക് എന്നിവ പരിശോധിക്കുക |

### Rust ലൈബ്രറി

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

`grf` ക്രേറ്റ് `wasm32-unknown-unknown`-ലേക്ക് വൃത്തിയായി കംപൈൽ ചെയ്യുന്നു (`cargo check --target wasm32-unknown-unknown --lib`). ഫോണ്ട് ബൈറ്റുകൾ `FontSet::with_font_bytes(...)` വഴി നേരിട്ട് കൈമാറുന്നതിനാലും സ്കെച്ച് സ്ട്രോക്കുകൾ നിർണ്ണായകമായി സീഡ് ചെയ്യപ്പെടുന്നതിനാലും ബ്രൗസർ WASM നേറ്റീവ് CLI-യുടെ **ബൈറ്റ്-ടു-ബൈറ്റ് സമാനമായ SVG, PNG ഔട്ട്പുട്ട്** നൽകുന്നു.

### MCP & ഏജന്റ് സ്കിൽ

`grf mcp` **4 ശ്രദ്ധാകേന്ദ്രീകൃത ടൂളുകൾ** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), ബിൽറ്റ്-ഇൻ `initialize.instructions`, `grf://skill/SKILL.md` റിസോഴ്സ് എന്നിവ നൽകുന്നു — കോർഡിനേറ്റുകൾ ഊഹിക്കാതെ തന്നെ ഏജന്റുകൾക്ക് ഡയഗ്രമങ്ങൾ റെൻഡർ ചെയ്യാനും രോഗനിർണ്ണയം നടത്താനും തിരുത്താനും കഴിയും:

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

പ്രോട്ടോകോളും ക്ലയന്റ് സെറ്റപ്പും സംബന്ധിച്ച സമ്പൂർണ്ണ ഗൈഡിനായി **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)**, **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)** എന്നിവ വായിക്കുക.

---

<a name="roadmap"></a>
## റോഡ്മാപ്പ്

- [x] **ഘട്ടം 1 — കോർ എഞ്ചിനും 20 റിപ്പോ കോർപ്പസും:** Mermaid പാർസർ, Sugiyama ലേഔട്ട്, SVG/PNG റെൻഡററുകൾ, ഉൾക്കൊള്ളിച്ച ലാറ്റിൻ + CJK ഫോണ്ടുകൾ, 8 ജ്യാമിതി ലിന്റ് നിയമങ്ങൾ (`< 2 MB` ബൈനറി).
- [x] **ഘട്ടം 2 — കോംപൗണ്ട് ലേഔട്ട്, 22 തീമുകൾ, പരിശോധിച്ച `--autofix`:** ഫ്ലാറ്റൺഡ് കോംപൗണ്ട് ഓർഡറിംഗ് + പെരിമീറ്റർ പോർട്ടുകൾ (`298 → 60` ക്രോസിംഗുകൾ), WCAG `low_contrast` ഉൾപ്പെടെ 15 ലിന്റ് നിയമങ്ങൾ, 4 കുടുംബങ്ങളിൽ 22 പ്രീസെറ്റുകൾ, നിർണ്ണായക സ്കെച്ച് എഞ്ചിൻ, `15/15` അർത്ഥം നിലനിർത്തുന്ന ഓട്ടോഫിക്സ്, MCP + Agent Skill.
- [ ] **ഘട്ടം 3 — കൂടുതൽ Mermaid ഡയഗ്രം തരങ്ങൾ:** അടുത്തതായി സീക്വൻസ് (Sequence), എന്റിറ്റി-റിലേഷൻഷിപ്പ് (ER) ഡയഗ്രമങ്ങൾ; ഒരേ ഫോണ്ട് മെട്രിക്സ്, തീം എഞ്ചിൻ, സ്സീൻ ഗ്രാഫ്, ലിന്റ് പൈപ്പ്‌ലൈൻ എന്നിവ വീണ്ടും ഉപയോഗിക്കുന്നു.
- [ ] **വിപുലീകൃത ഫ്ലോചാർട്ട് പിന്തുണ:** `flowchart-elk` സബ്‌സെറ്റ്, മാർക്ക്ഡൗൺ സ്ട്രിംഗ് ലേബലുകൾ, SVG ഔട്ട്പുട്ടിൽ ഇന്ററാക്ടീവ് `click` ലിങ്കുകൾ, ഓപ്ഷണൽ WOFF2 കംപ്രസ്ഡ് വിപുലീകൃത CJK ഫോണ്ട് ഫീച്ചർ.
- [ ] **പാക്കേജിംഗും ഇക്കോസിസ്റ്റവും:** പരസ്യപ്പെടുത്തിയ npm/WASM റാപ്പർ, കൂടുതൽ മിടുക്കേറിയ സാന്ദ്ര ബൈപാർട്ടൈറ്റ് ഫാൻ-ഔട്ട് റൂട്ടിംഗ് (`08_argo`), റാങ്ക്-ഗാപ് കണക്കാക്കുമ്പോൾ ലേബൽ കോറിഡോർ മുൻകൂര് നീക്കിവയ്ക്കൽ.

---

<a name="languages"></a>
## ഭാഷകൾ

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## ലൈസൻസ്

**MIT OR Apache-2.0** ഇരട്ട ലൈസൻസിന് കീഴിൽ — [`LICENSE-MIT`](../../LICENSE-MIT), [`LICENSE-APACHE`](../../LICENSE-APACHE) കാണുക. ഉൾക്കൊള്ളിച്ച ഫോണ്ടുകൾ (Liberation Sans, Noto Sans SC സബ്‌സെറ്റ്) SIL OFL 1.1 ലൈസൻസിലാണ് ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
