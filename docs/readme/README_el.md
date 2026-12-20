<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · **Ελληνικά** · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<img src="../assets/logo.svg" alt="grf" width="88" />

# grf: Διάταξη, απόδοση και lint Mermaid σε καθαρή Rust

Μηχανή διάταξης διαγραμμάτων ροής Mermaid, απόδοσης SVG/PNG και γεωμετρικού + WCAG lint σε καθαρή Rust, χωρίς GPU, μεγέθους `< 2 MB` — **188× ταχύτερη** και **192×–223× μικρότερη** από το `mermaid-cli` (Chromium), με **22 θέματα επιπέδου σχεδιαστή** και επαληθευμένο **`--autofix`** για πράκτορες ΤΝ.

[![Release v0.1.0](../assets/badge-release.svg)](https://github.com/qybaihe/grf/releases) [![Engine: Pure Rust · < 2 MB](../assets/badge-engine.svg)](#benchmark) [![Themes: 22 WCAG AA](../assets/badge-themes.svg)](#theme-gallery) [![Agents: CLI + WASM + MCP + Skill](../assets/badge-agents.svg)](#reference) [![License: MIT OR Apache-2.0](../assets/badge-license.svg)](#license)

**[Επίσημος ιστότοπος](https://qybaihe.github.io/grf/) · [Διαδραστικός εξερευνητής θεμάτων](https://qybaihe.github.io/grf/#themes) · [Οδηγός Agent & MCP](https://github.com/qybaihe/grf/blob/main/docs/mcp.md) · [Αναφορά επιδόσεων](../../benches/RESULTS.md)**

[Γρήγορη εκκίνηση](#quick-start) · [Συλλογή θεμάτων](#theme-gallery) · [Lint & Autofix](#lint-autofix) · [Επιδόσεις](#benchmark) · [Αρχιτεκτονική](#architecture) · [CLI / WASM / MCP](#reference) · [Χάρτης πορείας](#roadmap)

<a name="hero-showcase"></a>
<img src="../assets/grf-hero-showcase.svg" alt="Το ίδιο διάγραμμα ροής Mermaid αποδίδεται από το grf με εναλλαγή των θεμάτων editorial, sketch, tokyo-night και cjk-ink — ντετερμινιστικά, σε καθαρή Rust και χωρίς Chromium." width="960" />

</div>

<a name="quick-start"></a>
## Γρήγορη εκκίνηση

Με το `grf` στο `PATH` σας, αποδώστε από τον **ρίζα του αποθετηρίου** το ενσωματωμένο [διάγραμμα σύνδεσης](../../examples/login_flow.mmd) ή το [κινεζικό πρότυπο έγκρισης](../../examples/themes/cjk_approval_flow.mmd):

```sh
# Render Mermaid flowchart to standalone SVG (stdout if -o omitted) or 2x PNG
grf render examples/login_flow.mmd -o login.svg
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink -o approval.png --scale 2 --lint

# Inspect geometry + WCAG contrast (text or agent-ready JSON), then preview & apply verified fixes
grf lint examples/login_flow.mmd --format json
grf lint diagram.mmd --autofix --dry-run
grf render diagram.mmd --autofix --theme editorial -o fixed.svg
```

Το `grf` αναλύει τη Mermaid απευθείας σε Rust, μετρά το πραγματικό πλάτος των γλυφών (συμπεριλαμβανομένης της αλλαγής γραμμής CJK ανά λέξη), εκτελεί σύνθετη διάταξη Sugiyama με δρομολόγηση περιμετρικών θυρών και παράγει αυτόνομο SVG ή PNG με αντι-αλίασινγκ από ένα ενιαίο κοινόχρηστο γράφημα σκηνής. **Χωρίς Chromium, χωρίς Node.js, χωρίς βιβλιοθήκες C και χωρίς GPU.**

Κωδικοί εξόδου: `0` = επιτυχία / χωρίς σφάλματα lint · `1` = γεωμετρικά σφάλματα lint ή ασυμφωνία σημασιολογίας · `2` = σφάλμα ανάλυσης, Ε/Ε ή χρήσης CLI.

<a name="install"></a>
### Εγκατάσταση

**Προτροπή μίας πρότασης για τον πράκτορα ΤΝ σας** (επικολλήστε σε Claude Code, Codex, Cursor, Kimi Code ή Antigravity):

```text
Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.
```

**Ρύθμιση με μία εντολή στο τερματικό** (υποχρεωτικός έλεγχος SHA-256 από τα GitHub Releases):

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

Εναλλακτικά, κατεβάστε έτοιμο δυαδικό αρχείο από τα [Releases](https://github.com/qybaihe/grf/releases), εγκαταστήστε από το crates.io ή μεταγλωττίστε από τον πηγαίο κώδικα με σταθερή Rust:

```sh
cargo install --locked grf
# From a local checkout:
cargo build --release   # target/release/grf — 1,698,816 bytes (1.70 MB / 1.62 MiB) stripped on macOS arm64; 1,979,976 bytes (1.98 MB / 1.89 MiB) on Linux x86_64 (< 2 MB)
```

---

<a name="theme-gallery"></a>
## Συλλογή θεμάτων: 4 οικογένειες, 22 προεπιλογές WCAG AA

Κάθε προεπιλογή περνά μια ενσωματωμένη **σύμβαση αντίθεσης WCAG 2.x AA** (κείμενο κόμβων και ετικετών ακμών **≥ 4.5:1**, περιγράμματα και συνδέσεις **≥ 3.0:1**). Οι χειροποίητες πινελιές χρησιμοποιούν κατακερματισμό σπόρου SplitMix64 + FNV-1a σε καθαρή Rust, ώστε **οι έξοδοι Native και `wasm32-unknown-unknown` να είναι πανομοιότυπες byte προς byte**.

<div align="center">
<img src="../assets/theme-grid.svg" alt="Οι τέσσερις οικογένειες θεμάτων του grf — Editorial & Minimal, Developer IDE, Material & Sketch και CJK / Chinese — αποδομένες σε πραγματικά πρότυπα διαγραμμάτων ροής." width="960" />
</div>

| Οικογένεια | Προεπιλογές (κανονικά ονόματα) | Χαρακτηριστικά σχεδίασης |
| --- | --- | --- |
| **Editorial & Minimal** | `default`, `editorial`, `zinc-light`, `zinc-dark`, `graphite`, `enterprise` | Κλασική λεβάντα Mermaid· ελβετικό χαρτί και μελάνι με μία μόνο τονισμένη απόχρωση καμένου μανταρινιού `#bf4520`· ουδέτερες αποχρώσεις Notion/Linear· κλίμακα του γκρι φιλική προς εκτύπωση· σημασιολογικά παστέλ ασφαλή για αχρωματοψία |
| **Developer IDE** | `github-light`, `github-dark`, `tokyo-night`, `tokyo-night-storm`, `catppuccin-mocha`, `catppuccin-latte`, `nord`, `dracula`, `solarized-light`, `solarized-dark` | Παράγονται από δύο χρώματα μέσω `Theme::from_bg_fg(bg, fg, opts)` με μίξη linear/sRGB και αυτόματο κατώτατο όριο αντίθεσης WCAG |
| **Material & Sketch** | `sketch`, `sketch-dark`, `blueprint`, `terminal` | Διπλές χειροποίητες πινελιές σε ζεστό χαρτί με γεμίσματα `solid`/`hachure`/`zigzag`· μαυροπίνακας με κιμωλία· τεχνικό σχέδιο με κυανό πλέγμα· τερματικό D2 με φωσφόρο |
| **CJK / Κινεζικά** | `cjk-editorial`, `cjk-ink` | Αλλαγή γραμμής κινεζικών ανά λέξη με κανόνες kinsoku, ύψος γραμμής `1.52×–1.58×`, γενναιόδωρα εσωτερικά περιθώρια, μελάνι πινέλου σε χαρτί ρυζιού και κιννάβαρι σφραγίδας |

Όλα τα παλαιότερα ονόματα (`minimal`, `dark`, `notion`, `midnight`, `hand-drawn`, `excalidraw`, `shuimo`, `feishu` κ.ά.) συνεχίζουν να λειτουργούν ως ψευδώνυμα. Εκτελέστε `grf themes` για να δείτε την οικογένεια, τα ψευδώνυμα, τη λειτουργία φωτεινού/σκοτεινού και τους μετρημένους λόγους αντίθεσης κάθε θέματος.

```sh
# Deterministic hand-drawn sketch (same --seed => identical bytes on macOS, Linux, Windows & WASM)
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 -o sketch.svg

# Custom two-color theme JSON or Mermaid %%{init}%% themeVariables
grf render diagram.mmd --theme-file my-theme.json -o custom.svg

# Pair with any external .ttf / .otf / .ttc font (e.g. LXGW WenKai for brush ink)
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-ink --font LXGWWenKai-Regular.ttf -o ink.png
```

Εξερευνήστε και τις 22 προεπιλογές στον **[Διαδραστικό εξερευνητή θεμάτων](https://qybaihe.github.io/grf/#themes)**, στην αυτόνομη συλλογή [`benches/themes_gallery.html`](../../benches/themes_gallery.html) ή στα σύνθετα δείγματα οικογενειών ([Editorial](../../benches/results/theme_families_editorial.png) · [IDE](../../benches/results/theme_families_ide.png) · [Material & Sketch](../../benches/results/theme_families_material.png) · [CJK](../../benches/results/theme_families_cjk.png)).

---

<a name="lint-autofix"></a>
## Γεωμετρικό + WCAG Lint & επαληθευμένο `--autofix`

Οι πράκτορες προγραμματισμού ΤΝ γράφουν άψογα σύνταξη Mermaid, αλλά δεν βλέπουν επικαλυπτόμενες ετικέτες, στριμωγμένους ρόμβους, ακραίες αναλογίες διαστάσεων και δυσανάγνωστη αντίθεση. Το `grf lint` κλείνει αυτόν τον βρόχο με **15 ντετερμινιστικούς κανόνες**, δομημένες διαγνώσεις JSON με συγκεκριμένες υποδείξεις `fix.action` και **`--autofix` που διατηρεί τη σημασιολογία**.

<div align="center">
<img src="../assets/lint-autofix.svg" alt="Πριν και μετά το grf lint --autofix: 4 σφάλματα text_overflow και αναλογία 0.23:1 γίνονται 0 προβλήματα και ισορροπημένη διάταξη 1.28:1 με πλήρη διατήρηση της σημασιολογίας." width="960" />
</div>

| Κανόνας | Σοβαρότητα | Τι εντοπίζει |
| --- | --- | --- |
| `node_overlap` | `error` | Σύγκρουση κυρτών πολυγώνων μεταξύ κόμβων |
| `text_overflow` | `error` | Πλαίσιο ετικέτας εκτός του εσωτερικού του σχήματος |
| `edge_node_collision` | `error` | Δρομολογημένο τμήμα ακμής που διασχίζει άσχετο κόμβο |
| `edge_crossing` | `warning` | Πραγματικές εγκάρσιες τομές ακμών (εξαιρούνται οι διάδρομοι βεντάλιας κοινών θυρών) |
| `edge_overlap` | `info` | Άσχετες ακμές που μοιράζονται συγγραμμικό τμήμα καναλιού |
| `edge_label_overlap` | `warning` | Ετικέτα ακμής που συγκρούεται με σχήματα, τίτλους συστάδων, ακμές ή άλλες ετικέτες (εξάγει ακριβείς στόχους απόστασης σε px) |
| `edge_cluster_title_collision` | `warning` | Δρομολογημένη ακμή που περνά μέσα από τίτλο υπογραφήματος |
| `subgraph_overlap` | `error` / `info` | Θυγατρικός κόμβος εκτός συστάδας, επικάλυψη γειτονικών συστάδων ή υπερβολικά πλατύς τίτλος συστάδας |
| `aspect_ratio` | `info` | Ακραία αναλογία διαστάσεων, επαληθευμένη με προσομοίωση αλλαγής κατεύθυνσης στη μνήμη (ή υπόδειξη αναδίπλωσης φιδιού) |
| `awkward_line_break` | `info` | Αυτόματη αναδίπλωση γραμμής που κόβει λέξη ASCII, URL, αριθμό ή αναγνωριστικό στη μέση |
| `disconnected_components` | `info` | Μη ισορροπημένες ασύνδετες νησιδικές συνιστώσες |
| `canvas_void` | `info` | Μικρή νησίδα δίπλα σε βαθιά κύρια ροή που αφήνει νεκρά τεταρτημόρια καμβά |
| `excessive_spacing` | `warning` / `info` | Υπερβολικά διογκωμένες παρακάμψεις `nodeSpacing` / `rankSpacing` |
| `deep_chain_ranks` | `info` | Μακριά στενή αλυσίδα (≥ 8 βαθμοί) που πρέπει να αναδιπλωθεί σε ορθογώνια στάδια |
| `low_contrast` | `warning` | Παραβιάσεις WCAG AA στο ενεργό θέμα και σε `style`/`classDef`/`linkStyle` (κείμενο `< 4.5:1`, πινελιές `< 3.0:1`), με προτεινόμενο `suggested_color` που διατηρεί την απόχρωση |

### Σημασιολογική προστασία (χωρίς ευφυολογήματα στις διορθώσεις)

Κάθε υποψήφιος μετασχηματισμός `--autofix` εφαρμόζεται στην πηγή, επαναναλύεται, επαναδιατάσσεται και ελέγχεται ξανά στη μνήμη — και εφαρμόζεται οριστικά **μόνο εάν**:
1. **Διατηρεί την ακριβή σημασιολογία** (`grf::semantics`): ίδιο σύνολο ID κόμβων, χαρακτήρα προς χαρακτήρα ίδιες ορατές ετικέτες μετά την κανονικοποίηση κενών/`<br/>` (χωρίς εισαγωγή κενών σε URL/αναγνωριστικά, αλλαγές γραμμής CJK χωρίς κενά), ίδιο πολυσύνολο κατευθυνόμενων ακμών και ετικετών, **μηδενική κατάχρηση αόρατων ακμών `~~~`**.
2. Δεν εισάγει **νέα σφάλματα, προειδοποιήσεις ή τομές** και βελτιώνει αυστηρά το πρόβλημα-στόχο.

Επαληθεύστε ανά πάσα στιγμή διαγράμματα που επεξεργάστηκαν χειροκίνητα ή από πράκτορα:

```sh
grf lint fixed.mmd --check-semantics original.mmd
grf lint fixed.mmd --check-semantics original.mmd --preserve-subgraphs
```

Δείτε την πλήρη αξιολόγηση **15 / 15** του αυτόνομου `--autofix` και την τυφλή μελέτη **6 / 6** υπο-πρακτόρων στο [`benches/dogfood/RESULTS.md`](../../benches/dogfood/RESULTS.md).

---

<a name="benchmark"></a>
## Σύγκριση επιδόσεων με `mermaid-cli` (20 πραγματικά αποθετήρια ανοιχτού κώδικα)

Μετρήθηκε σε **20 σύνθετα διαγράμματα ροής Mermaid που εξήχθησαν αυτούσια από 20 αποθετήρια ανοιχτού κώδικα με ελεύθερες άδειες** (OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, `rustc`, Apache Doris, Kubernetes, Argo Workflows, Nacos, RISC-V και άλλα). Μεθοδολογία, αριθμοί ανά διάγραμμα και οπτικοί έλεγχοι: [`benches/RESULTS.md`](../../benches/RESULTS.md) και [`benches/gallery.html`](../../benches/gallery.html).

<div align="center">
<img src="../assets/benchmark-vs-mmdc.svg" alt="Σύγκριση grf και mermaid-cli ως προς την καθυστέρηση ψυχρής εκκίνησης, το μέγεθος εγκατάστασης, τη μέγιστη μνήμη RSS, τις τομές ακμών και το ποσοστό επιτυχίας του επαληθευμένου autofix." width="960" />
</div>

| Μετρική | **grf v0.1.0 (Καθαρή Rust)** | `mermaid-cli` 12.2.0 (Chromium + Dagre) | Διαφορά |
| --- | ---: | ---: | ---: |
| **Δυαδικό μετά το strip / αποτύπωμα εγκατάστασης** | **< 2 MB** (`1,698,816 B` / `1.70 MB` macOS arm64 · `1,979,976 B` / `1.98 MB` Linux x86_64, γραμματοσειρές Latin + CJK) | **379.40 MB** (`node_modules` + Chrome launcher) | **192×–223× μικρότερο** |
| **Διάμεσος ψυχρής εκκίνησης SVG (20 διαγράμματα)** | **6.64 ms** | **1,283.12 ms** | **188.5× ταχύτερο** |
| **Μέγιστη RSS (διάμεσος / μέγ.)** | **5.08 MB** / 5.26 MB | **245.72 MB** / 253.43 MB | **48.4× χαμηλότερη** |
| **Ομαδικά: 20 SVG σε μία θερμή διεργασία** | **109.1 ms** (5.5 ms/διάγραμμα) | **9,151.2 ms** (persistent Chrome) | **83.9× ταχύτερο** |
| **Συνολικές τομές ακμών SVG (20 διαγράμματα)** | **60** (`58` via `grf lint`, μειωμένες από `298` στη Phase 1B) | **54** | Εντός 11% του Dagre· **12/20** διαγράμματα με 0 τομές |
| **Γεωμετρικά σφάλματα lint (20 διαγράμματα)** | **0** | n/a (χωρίς μηχανή lint) | Ντετερμινιστική επαλήθευση |
| **Επαληθευμένο `--autofix` (15 περιπτώσεις dogfood)** | **15 / 15** με διατήρηση σημασιολογίας (**14 / 15** φτάνουν σε 0 προβλήματα) | n/a | Σχεδιασμένο για αυτόνομους πράκτορες |
| **Ενσωματωμένα θέματα** | **22 προεπιλογές σε 4 οικογένειες (όλες WCAG AA) + παραγωγή από 2 χρώματα** | 4 Mermaid themes | Ποιότητα σχεδιαστή από το κουτί |

### Τεκμήρια και όρια

- **Ειλικρινής σύγκριση τομών:** Το Dagre υπερτερεί ελαφρώς σε πυκνές διμερείς βεντάλιες (`08_argo_workflows_tracing`: 39 έναντι 36), ενώ η σύνθετη ταξινόμηση με εικονικούς κόμβους περιγράμματος και ο δρομολογητής περιμετρικών θυρών N/S/E/W του `grf` μείωσαν τις τομές του σώματος δεδομένων κατά **80%** (`04_ragflow_syncer` **102 → 1**, `12_riscv32i_core` **45 → 5**).
- **Συμβιβασμός υποσυνόλου CJK:** Μια πλήρης γραμματοσειρά CJK έχει μέγεθος 7–16 MB. Για να μείνει κάτω από `< 2 MB`, το `grf` ενσωματώνει Liberation Sans (~73 KB) και το υποσύνολο Noto Sans SC Common-2500 (~812 KB: 2.525 ιδεογράμματα Han + 794 kana/σύμβολα) με άδεια SIL OFL. Σπάνιοι κωδικοί χαρακτήρων επιστρέφουν ντετερμινιστικά στις μετρικές East Asian Width (EAW), ή μπορείτε να δώσετε `--font /path/to/font.ttc`. Η μεταγλώττιση με `--no-default-features` δίνει δυαδικό **~1.02 MB**.
- **Εμβέλεια χρόνων:** Οι ψυχρές εκκινήσεις είναι οι διάμεσοι 7 (`grf`) και 5 (`mmdc`) εναλλασσόμενων εκτελέσεων σε νέες διεργασίες ανά διάγραμμα σε Apple M5 Pro. Το υλικό και το μείγμα διαγραμμάτων σας θα αλλάξουν τα απόλυτα χιλιοστά του δευτερολέπτου, όχι όμως τη διαφορά δύο τάξεων μεγέθους λόγω εκκίνησης του προγράμματος περιήγησης.

Αναπαραγωγή τοπικά:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release && wc -c < target/release/grf
python3 benches/run_benchmark.py
```

---

<a name="architecture"></a>
## Αρχιτεκτονική (αποδομένη από το ίδιο το `grf`)

Αυτό το διάγραμμα ροής εργασιών είναι πηγαίος κώδικας Mermaid ([`docs/assets/pipeline.mmd`](../assets/pipeline.mmd)) διατεταγμένος και αποδομένος με **`grf --theme editorial`**, με **0 προβλήματα lint και 0 τομές ακμών**:

<div align="center">
<img src="../assets/pipeline.svg" alt="Αρχιτεκτονική καθαρής Rust του grf: πηγή Mermaid → Αναλυτής & AST → Μετρικές γραμματοσειρών & CJK → Σύνθετη διάταξη Sugiyama → Κοινό γράφημα σκηνής → Αποδότες SVG, PNG, Sketch και Γεωμετρικό + WCAG Lint με επαληθευμένο autofix." width="820" />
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

- **Δέντρο εξαρτήσεων καθαρής Rust:** `ttf-parser`, `tiny-skia`, `fdeflate` (απευθείας κωδικοποίηση PNG με σταθερό πίνακα CRC32), `serde`, `serde_json`. Μηδενικές εξαρτήσεις C.
- **Κοινό γράφημα σκηνής:** SVG (`src/render/svg.rs`), PNG με αντι-αλίασινγκ σε CPU (`src/render/png.rs`) και χειροποίητες πινελιές (`src/render/sketch.rs`) καταναλώνουν ακριβώς το ίδιο `Scene` και `FontSet`.
- **Ντετερμινισμός Native == WASM:** Η βιβλιοθήκη `grf` **δεν χρησιμοποιεί API λειτουργικού συστήματος, συστήματος αρχείων, δικτύου ή ρολογιού συστήματος** — όλο το Ε/Ε αρχείων βρίσκεται στο CLI. Καμία τυχαιότητα από τη σειρά επανάληψης του `HashMap`· οι συντεταγμένες στρογγυλοποιούνται σε `0.01 px`.
- **Μηχανή σύνθετης διάταξης:** Ισοπέδωση δέντρων υπογραφημάτων ίδιας κατεύθυνσης με εικονικούς κόμβους περιγράμματος/απόστασης (`src/layout/compound.rs`), κόσκινο κύκλων με βάρη αλυσίδας (`dag.rs`), συμπύκνωση δικτυακού simplex σε σφιχτό δάσος (`rank.rs`), σαρώσεις βαρυκέντρου/διάμεσου σε στρώματα + καταμέτρηση τομών με δέντρο Fenwick (`order.rs`) και επίπεδη περιμετρική δρομολόγηση διαδρομών κενού (`route.rs`).

### Υποστηριζόμενη σύνταξη Mermaid

- **Κεφαλίδες και κατευθύνσεις:** `flowchart` / `graph` με `TB`, `TD`, `BT`, `LR`, `RL`.
- **14 σχήματα κόμβων:** `[rect]`, `(round)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`, `(((double circle)))`, `>flag]`, `{diamond}`, `{{hexagon}}`, `[/parallelogram/]`, `[\parallelogram_alt\]`, `[/trapezoid\]`, `[\trapezoid_alt/]`, καθώς και απλά ID.
- **Υπογραφήματα:** Ένθετα `subgraph id [Title]`, παρακάμψεις `direction`, εμπρόσθιες αναφορές, ακμές προς/από ID συστάδων, θύρες περιγράμματος με επίγνωση συστάδων.
- **Ακμές και ετικέτες:** `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `--o`, `--x`, `<-->`, `o--o`, `x--x`, `~~~`, ενσωματωμένες ετικέτες (`-->|Yes|`, `-.retry.->`, `--UART-->`), αλυσίδες, ομάδες `A & B --> C & D`, `<br/>` και `\n`, οντότητες HTML/Mermaid, μικτή τυπογραφία CJK + λατινικών.
- **Στυλ και διαμόρφωση:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init: {"theme": ..., "themeVariables": {...}}}%%` καθώς και επεκτάσεις `grf` (`roughness`, `fillStyle`, `seed`, `lineHeight`, `padding`, `arrowhead`).

---

<a name="reference"></a>
## Αναφορά CLI / Βιβλιοθήκης / WASM / MCP

### Εντολές CLI

| Εντολή | Σκοπός |
| --- | --- |
| `grf render <in.mmd> [-o out.svg\|png] [--scale N] [--theme NAME] [--lint] [--autofix]` | Απόδοση αυτόνομου SVG ή PNG υψηλής ανάλυσης (DPI) |
| `grf batch <out_dir> <files...> [--format svg\|png\|both] [--scale N]` | Ομαδική απόδοση πολλών διαγραμμάτων σε μία διεργασία (ανάλυση γραμματοσειρών μία φορά) |
| `grf lint <in.mmd> [--format text\|json]` | Εκτέλεση και των 15 κανόνων γεωμετρίας, αναγνωσιμότητας & WCAG |
| `grf lint <in.mmd> --autofix [--dry-run] [-o fixed.mmd]` | Προεπισκόπηση ή εφαρμογή επαληθευμένων διορθώσεων που διατηρούν τη σημασιολογία |
| `grf lint <fixed.mmd> --check-semantics <orig.mmd> [--preserve-subgraphs]` | Απόδειξη ότι ένας υποψήφιος διατηρεί ακριβώς κόμβους, ετικέτες & ακμές |
| `grf themes` | Λίστα των 22 προεπιλογών, ψευδωνύμων, λειτουργιών & μετρημένων λόγων αντίθεσης WCAG |
| `grf mcp` | Εκκίνηση διακομιστή MCP stdio JSON-RPC 2.0 χωρίς `tokio` (4 εργαλεία) |
| `grf doctor [--verify-handshake]` | Έλεγχος δυαδικού, γραμματοσειρών, ρύθμισης πελάτη & ζωντανής χειραψίας MCP |

### Βιβλιοθήκη Rust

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

Το crate `grf` μεταγλωττίζεται καθαρά σε `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown --lib`). Επειδή τα byte των γραμματοσειρών περνούν ρητά μέσω `FontSet::with_font_bytes(...)` και οι πινελιές sketch έχουν ντετερμινιστικό σπόρο, το WASM στον φυλλομετρητή παράγει **έξοδο SVG και PNG πανομοιότυπη byte προς byte** με το εγγενές CLI.

### MCP & Skill Πράκτορα

Το `grf mcp` εκθέτει **4 στοχευμένα εργαλεία** (`grf_render`, `grf_lint`, `grf_autofix`, `grf_themes`), συν ενσωματωμένα `initialize.instructions` και τον πόρο `grf://skill/SKILL.md` — έτσι οι πράκτορες αποδίδουν, διαγιγνώσκουν και επισκευάζουν διαγράμματα χωρίς να μαντεύουν συντεταγμένες:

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

Διαβάστε τον πλήρη οδηγό πρωτοκόλλου και ρύθμισης πελατών στο **[`docs/mcp.md`](https://github.com/qybaihe/grf/blob/main/docs/mcp.md)** και στο **[`llms.txt`](https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt)**.

---

<a name="roadmap"></a>
## Χάρτης πορείας

- [x] **Φάση 1 — Πυρήνας μηχανής & σώμα 20 αποθετηρίων:** αναλυτής Mermaid, διάταξη Sugiyama, αποδότες SVG/PNG, ενσωματωμένες γραμματοσειρές Latin + CJK, 8 κανόνες γεωμετρικού lint (δυαδικό `< 2 MB`).
- [x] **Φάση 2 — Σύνθετη διάταξη, 22 θέματα & επαληθευμένο `--autofix`:** ισοπεδωμένη σύνθετη ταξινόμηση + περιμετρικές θύρες (`298 → 60` τομές), 15 κανόνες lint συμπ. WCAG `low_contrast`, 22 προεπιλογές σε 4 οικογένειες, ντετερμινιστική μηχανή sketch, autofix `15/15` με διατήρηση σημασιολογίας, MCP + Agent Skill.
- [ ] **Φάση 3 — Περισσότεροι τύποι διαγραμμάτων Mermaid:** ακολουθούν τα διαγράμματα ακολουθίας (Sequence) και οντοτήτων-συσχετίσεων (ER), επαναχρησιμοποιώντας τις ίδιες μετρικές γραμματοσειρών, μηχανή θεμάτων, γράφημα σκηνής και γραμμή lint.
- [ ] **Εκτεταμένη κάλυψη διαγραμμάτων ροής:** υποσύνολο `flowchart-elk`, ετικέτες συμβολοσειρών Markdown, διαδραστικοί σύνδεσμοι `click` στην έξοδο SVG και προαιρετική δυνατότητα εκτεταμένης γραμματοσειράς CJK συμπιεσμένης σε WOFF2.
- [ ] **Πακετάρισμα & οικοσύστημα:** δημοσίευση περιτυλίγματος npm/WASM, πιο συμπαγής δρομολόγηση πυκνών διμερών βενταλιών (`08_argo`) και δέσμευση διαδρόμων ετικετών κατά τον υπολογισμό των αποστάσεων βαθμών.

---

<a name="languages"></a>
## Γλώσσες

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · **Ελληνικά** · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<a name="license"></a>
## Άδεια

Διπλή άδεια **MIT OR Apache-2.0** — δείτε [`LICENSE-MIT`](../../LICENSE-MIT) και [`LICENSE-APACHE`](../../LICENSE-APACHE). Οι ενσωματωμένες γραμματοσειρές (Liberation Sans και υποσύνολο Noto Sans SC) διατίθενται υπό την άδεια SIL OFL 1.1 ([`assets/fonts/README.md`](../../assets/fonts/README.md)).
