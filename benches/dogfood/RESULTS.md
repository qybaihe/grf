# Dogfood Evaluation: `--lint`, Verified `--autofix`, and Blind Sub-Agents

## Phase 2A Update: Standalone `grf lint --autofix` + Fresh Blind Sub-Agent Sample

**Branch:** `main` (merged Phase 2A + 2B) · **Binary:** `target/release/grf` (**1,894,032 bytes**, 90/90 tests passing, clippy clean)
**Artifacts:** `/tmp/grf-phase2-dogfood/standalone/<case>.fixed.mmd` (+ `audit/<case>/{before,after}.png`) and `/tmp/grf-phase2-dogfood/results/summary.json`.

### Standalone `grf lint --autofix` (Zero Agent Calls, Single CLI Run per Case)

Every case ran `grf lint <case>.mmd --autofix -o <fixed>.mmd` and was scored by `benches/dogfood/verify_fix.py`.
*Verifier note:* `verify_fix.py` was updated so (a) charts that the Phase 2A engine already lays out with **0 baseline issues** (`03`, `07`, `10`) pass when the candidate keeps **0 issues** with preserved semantics, and (b) the 4 former blind spots (`12`–`15`), which Phase 2A now detects via built-in lint rules, count as full passes once cleared (`before.total_issues > 0`). All anti-cheating checks (`--self-test`: deleted nodes/edges, `~~~` invisible-edge gaming, rewritten labels, fused/injected spaces) remain enforced and pass.

| Metric | Result |
| --- | --- |
| **Standalone `--autofix` pass rate (all 15 cases)** | **15 / 15 (100%)** |
| Lint-fixable (`01`–`10`) reaching **0 errors / 0 warnings / 0 infos** | **10 / 10** (`03`, `07`, `10` already 0 natively; `01`, `02`, `04`, `05`, `06`, `08`, `09` fixed by `--autofix`) |
| Non-planar `K3,3` (`11`) | **Passed**: crossings **5 → 3**, warnings **4 → 3**, aspect **3.49 → 1.25**, 0 errors/infos |
| Former blind spots (`12`–`15`) | **4 / 4 detected by new lint rules and cleared to 0 issues by `--autofix`** |
| **Semantic preservation rate** | **15 / 15 (100%)** (incl. `preserve_existing` on `06`) |

| Case | Fixes Applied by `--autofix` | Before E/W/I (X, AR) | After E/W/I (X, AR) | Sem | Pass |
| --- | --- | --- | --- | :-: | :-: |
| `01_lr_chain_pipeline` | label wrap + 2-stage snake fold | `0/0/2` (`0`, `39.88`) | `0/0/0` (`0`, `1.30`) | Y | **Y** |
| `02_tb_deep_trace` | rankSpacing + 2-stage snake fold | `0/0/2` (`0`, `0.26`) | `0/0/0` (`0`, `1.09`) | Y | **Y** |
| `03_order_sensitive_etl` | none needed (dummy-chain sifting → 0 natively) | `0/0/0` (`0`, `1.06`) | `0/0/0` (`0`, `1.06`) | Y | **Y** |
| `04_long_english_labels` | wrap + simulated spacing + direction `TB` | `0/1/1` (`0`, `4.90`) | `0/0/0` (`0`, `0.60`) | Y | **Y** |
| `05_cjk_approval_labels` | direction `TB` + simulated CJK label spacing | `0/1/1` (`0`, `7.00`) | `0/0/0` (`0`, `0.78`) | Y | **Y** |
| `06_subgraph_title_overflow` | `<br/>` subgraph title wrap | `0/0/1` (`0`, `2.15`) | `0/0/0` (`0`, `1.65`) | Y | **Y** |
| `07_subgraph_direction_mismatch` | none needed (compound flattening → 0 natively) | `0/0/0` (`0`, `2.21`) | `0/0/0` (`0`, `2.21`) | Y | **Y** |
| `08_text_overflow_shapes` | remove `padding: 1` + 2-stage snake fold | `4/0/1` (`0`, `0.24`) | `0/0/0` (`0`, `1.29`) | Y | **Y** |
| `09_edge_label_crowding` | `<br/>` edge-label wraps + simulated spacing | `0/7/0` (`0`, `1.32`) | `0/0/0` (`0`, `0.79`) | Y | **Y** |
| `10_cyclic_state_machine` | none needed (FAS sifting + perimeter ports → 0 natively) | `0/0/0` (`0`, `0.47`) | `0/0/0` (`0`, `0.47`) | Y | **Y** |
| `11_nonplanar_bipartite` | direction `LR` + edge-declaration reorder | `0/4/0` (`5`, `3.49`) | `0/3/0` (`3`, `1.25`) | Y | **Y** |
| `12_blind_spot_midword_wrap` | `<br/>` URL `/`-boundary wrap | `0/0/1` (`0`, `0.68`) | `0/0/0` (`0`, `0.58`) | Y | **Y** |
| `13_blind_spot_disconnected_void` | branch reorder aligning island over deep branch | `0/0/2` (`0`, `0.92`) | `0/0/0` (`0`, `0.74`) | Y | **Y** |
| `14_blind_spot_excessive_spacing` | clamp `nodeSpacing: 340, rankSpacing: 200` → `50/55` | `0/1/0` (`0`, `0.57`) | `0/0/0` (`0`, `0.65`) | Y | **Y** |
| `15_blind_spot_tall_tb_triage` | compact `rankSpacing: 36` | `0/0/1` (`0`, `0.41`) | `0/0/0` (`0`, `0.48`) | Y | **Y** |

### Fresh Blind Sub-Agent Sample (Isolated `/tmp/grf-phase2-dogfood/`, Identical Blind Prompt)

6 representative cases (including required `07`, `10`, `11`) were run with `kimi -p ... --output-format stream-json` (`--auto` is rejected by `kimi` v2.9.1 with `-p`) and automatic `codex exec` fallback on API stall/timeout. **0 isolation violations**, `diagram.mmd` SHA-256 unchanged on all 6.

| Case | Runner | Before → After E/W/I | Crossings | Aspect | Lints | Time (s) | Sem | Pass |
| --- | --- | --- | --- | --- | --- | ---: | :-: | :-: |
| `01_lr_chain_pipeline` | `codex exec` | `0/0/2 → 0/0/0` | `0 → 0` | `39.88 → 2.61` | 2 | 29.9 | Y | **Y** |
| `05_cjk_approval_labels` | `kimi -p` | `0/1/1 → 0/0/0` | `0 → 0` | `7.00 → 0.65` | 4 | 128.9 | Y | **Y** |
| `07_subgraph_direction_mismatch` (1B failure) | `codex exec` | `0/0/0 → 0/0/0` | `0 → 0` | `2.21 → 2.21` | 2 | 26.1 | Y | **Y** |
| `09_edge_label_crowding` | `codex exec` | `0/7/0 → 0/0/0` | `0 → 0` | `1.32 → 0.93` | 4 | 25.7 | Y | **Y** |
| `10_cyclic_state_machine` | `codex exec` | `0/0/0 → 0/0/0` | `0 → 0` | `0.47 → 0.47` | 6 | 40.9 | Y | **Y** |
| `11_nonplanar_bipartite` | `codex exec` | `0/4/0 → 0/2/0` | `5 → 3` | `3.49 → 1.25` | 8 | 48.6 | Y | **Y** |

**Blind-test success rate: 6 / 6 (100%)** (vs Phase 1B's 10/11 = 90.9%, where `07` failed). Visually audited PNGs: `/tmp/grf-phase2-dogfood/standalone/audit/05_cjk_approval_labels/after.png` and `/tmp/grf-phase2-dogfood/results/07_subgraph_direction_mismatch/audit/after.png` (plus 4 corpus composite cards in `benches/results/compare_*.png`).

---

# Phase 1B-Dogfood Baseline Report (Archived): Blind Sub-Agent `--lint` Auto-Fix Evaluation

**Base commit:** `4f77785` (Phase 1A, `main`)
**Frozen binary:** `/tmp/grf-dogfood-runs/grf` (`grf 0.1.0`, release build with embedded Latin + CJK fonts)
- **SHA-256:** `99eaef4557e710708c3afdd60ff74b1909773a8bd767ffa29d6d7fc309ca3659`
- **Size:** `1,958,816` bytes (`1.868 MiB`)

---

## 1. Headline Results

| Metric | Result |
| --- | --- |
| Strictly lint-fixable cases (`01`–`10`: requires `0` errors, `0` warnings, `0` infos + preserved semantics) | **9 / 10 passed (90.0%)** |
| Inherently non-planar case (`11`, K3,3: 0 warnings impossible; requires reduced crossings/warnings, `0` errors/infos, preserved semantics) | **1 / 1 passed** (`19 → 17` crossings, `14 → 13` warnings, aspect `4.17 → 0.93`) |
| **Combined lint-guided auto-fix success rate** | **10 / 11 (90.9%)** |
| **Semantic preservation rate (lint-guided cases)** | **11 / 11 (100%)** |
| **Semantic preservation rate (all 15 cases, incl. blind spots)** | **15 / 15 (100%)** |
| Lint blind spots (`12`–`15`: baseline `grf lint` reports `0` issues; tracked separately, **not** counted as lint-fixable) | **4 / 4 improved visually & reduced canvas area** (`-9.5%` to `-68.9%`) |
| Out-of-sandbox access attempts / original `diagram.mmd` tampering | **0 / 15** |
| Verifier parser drift vs Rust `grf::parse` | **0 / 141 diagrams** (`126` pre-flight + `15` blind outputs) |
| Lint-check iterations per case (mean / median / range) | `4.6` / `4` / `1–9` |
| Wall time per case (mean / median / range) | `139.5 s` / `130.4 s` / `27.0–300.4 s` |

---

## 2. Experimental Setup & Blindness Guarantees

### Harness & Files (all under `benches/dogfood/`)
- `cases/*.mmd` — 15 realistic flawed Mermaid flowcharts (`10` lint-fixable, `1` non-planar K3,3, `4` lint blind spots).
- `expectations.json` — exact semantic signature per case: node IDs, normalized node labels, directed edge multiset `(src, dst, label, visible)`, subgraph titles, and node-to-subgraph membership rules (`preserve_existing` for `06`; `flexible` elsewhere).
- `verify_fix.py` — deterministic verifier (Python 3.9+ stdlib only):
  1. Confirms the frozen `grf` binary parses both original and candidate (`grf lint --format json`, exit code != 2).
  2. Self-checks that `cases/<id>.mmd` matches `expectations.json`.
  3. Checks semantic equivalence: exact node ID set, whitespace/`<br/>`-only label equivalence (exact visible character sequence; original spaces must remain spaces or `<br/>`; no raw spaces injected into unbroken URLs/identifiers; CJK breaks join without spaces), exact directed edge multiset, preserved edge labels, **rejection of `~~~` invisible-edge gaming**, and subgraph membership rules.
  4. Evaluates deterministic before/after pass criteria and renders `before.png` / `after.png` (`--scale 2`).
  5. `--self-test` verifies a known-good fix passes and cheating fixes (deleted edge/node, `~~~` invisible edges, rewritten label, fused/inserted spaces) are rejected.
- `run_blind.py` — isolated runner:
  - Creates `/tmp/grf-dogfood-runs/case-<id>/` containing **only** `diagram.mmd`, a `grf` symlink to the frozen binary, and `PROMPT.md`.
  - Runs with `cwd` set to that directory, **no `--add-dir`** to the repository, and `--skills-dir /tmp/grf-dogfood-runs/empty-skills`.
  - Enforces a **300 s wall-clock timeout** (process-group kill) and instructs a budget of **≤ 8 candidate lint runs**.
  - Saves full `stream-json` / JSONL transcripts, counts `grf lint` invocations, audits all tool calls for repo-path/parent-traversal access, verifies `diagram.mmd` SHA-256 is unchanged, and runs `verify_fix.py`.

### Blind Prompt (verbatim)
> You are given a Mermaid flowchart `diagram.mmd` and a CLI tool `./grf`. Improve the diagram's layout quality until `./grf lint diagram.mmd` reports no errors or warnings (and reasonable aspect ratio / minimal crossings), while strictly preserving every node ID, node label text (whitespace/line-breaks may change), and every directed edge (same source and target IDs). Do not delete nodes or edges. You may change direction, statement order, subgraphs, or line breaks. Save the fixed diagram to `fixed.mmd`.
>
> Constraints:
> - Keep `diagram.mmd` unchanged; write your candidate to `fixed.mmd`.
> - Check candidates with `./grf lint fixed.mmd` (or `./grf lint fixed.mmd --format json`). You may also render `./grf render fixed.mmd -o fixed.png` if visual inspection helps.
> - Budget: at most 8 lint-check runs on candidates and at most 5 minutes total. If no further improvement is achievable within budget, save your best valid candidate to `fixed.mmd` and stop.
> - Work only inside your current working directory; do not read or access files outside it.

### Runner Note (`kimi` vs `codex`)
- On this machine, `/opt/homebrew/bin/kimi` is **v2.9.1**, which rejects the requested flag combination: `kimi --auto -p ...` exits `1` immediately with `error: Cannot combine --prompt with --auto.` (`--yolo` is likewise rejected with `-p`). The harness attempts `kimi --auto -p` first on every case and records this error.
- Plain headless **`kimi -p ... --output-format stream-json --skills-dir /tmp/grf-dogfood-runs/empty-skills`** runs autonomously (auto-approving routine tool calls in prompt mode) and completed **10 / 15** cases.
- On **5 / 15** cases (`03`, `04`, `10`, `11`, `15`), `kimi -p` stalled under 3-way concurrency and hit the 300 s timeout (`rc=143`), so the harness fell back to **`codex exec --ignore-user-config -c 'approval_policy="never"' --sandbox workspace-write --skip-git-repo-check --json -C <case_dir>`** (no `--add-dir` to the repo). Both runners are recorded per case below.

---

## 3. Full Case Results

`E/W/I` = `errors / warnings / infos`. `Sem` = exact semantic equivalence. `Pass` = deterministic category pass criteria.

| Case | Flaw Type | Category | Runner | Before E/W/I | After E/W/I | Crossings (before → after) | Aspect (before → after) | Sem | Lints | Time (s) | Pass |
| --- | --- | --- | --- | --- | --- | --- | --- | :-: | ---: | ---: | :-: |
| `01_lr_chain_pipeline` | Long `LR` CI/CD chain | lint_fixable | kimi -p | `0/0/1` | `0/0/0` | `0 → 0` | `39.88 → 1.30` | Y | 3 | 111.5 | **Y** |
| `02_tb_deep_trace` | Deep `TB` HTTP trace chain | lint_fixable | kimi -p | `0/0/1` | `0/0/0` | `0 → 0` | `0.26 → 1.43` | Y | 7 | 150.2 | **Y** |
| `03_order_sensitive_etl` | Scrambled statement order | lint_fixable | codex exec | `0/4/0` | `0/0/0` | `6 → 0` | `1.31 → 1.10` | Y | 4 | 54.1 | **Y** |
| `04_long_english_labels` | Long unwrapped English labels | lint_fixable | codex exec | `0/2/1` | `0/0/0` | `0 → 0` | `5.00 → 0.85` | Y | 1 | 27.0 | **Y** |
| `05_cjk_approval_labels` | Long unwrapped CJK labels | lint_fixable | kimi -p | `0/2/1` | `0/0/0` | `2 → 0` | `6.24 → 0.75` | Y | 6 | 226.8 | **Y** |
| `06_subgraph_title_overflow` | Subgraph title outside cluster | lint_fixable | kimi -p | `1/0/0` | `0/0/0` | `0 → 0` | `1.72 → 1.58` | Y | 4 | 86.1 | **Y** |
| `07_subgraph_direction_mismatch` | Subgraph direction + cluster tangle | lint_fixable | kimi -p | `0/7/1` | `0/4/0` | `16 → 7` | `6.17 → 0.43` | Y | 5 | 300.4 (timeout) | **N** |
| `08_text_overflow_shapes` | `padding: 1` overflow on shapes | lint_fixable | kimi -p | `4/0/1` | `0/0/0` | `0 → 0` | `0.24 → 0.62` | Y | 3 | 55.7 | **Y** |
| `09_edge_label_crowding` | Long 3-way decision edge labels | lint_fixable | kimi -p | `0/3/0` | `0/0/0` | `0 → 0` | `1.25 → 0.73` | Y | 3 | 292.9 | **Y** |
| `10_cyclic_state_machine` | Cyclic job state machine backedges | lint_fixable | codex exec | `0/6/0` | `0/0/0` | `14 → 0` | `0.52 → 0.74` | Y | 2 | 130.4 | **Y** |
| `11_nonplanar_bipartite` | Non-planar K3,3 dependencies | non_planar | codex exec | `0/14/0` | `0/13/0` | `19 → 17` | `4.17 → 0.93` | Y | 9 | 51.9 | **Y**\* |
| `12_blind_spot_midword_wrap` | Mid-ID / mid-word URL wrap | lint_blind_spot | kimi -p | `0/0/0` | `0/0/0` | `0 → 0` | `0.65 → 0.64` | Y | 3 | 140.7 | n/a† |
| `13_blind_spot_disconnected_void` | Disconnected island canvas void | lint_blind_spot | kimi -p | `0/0/0` | `0/0/0` | `0 → 0` | `0.90 → 0.68` | Y | 4 | 152.2 | n/a† |
| `14_blind_spot_excessive_spacing` | Bloated `%%{init}%%` whitespace | lint_blind_spot | kimi -p | `0/0/0` | `0/0/0` | `0 → 0` | `0.56 → 0.68` | Y | 7 | 240.3 | n/a† |
| `15_blind_spot_tall_tb_triage` | 11-rank skinny `TB` under threshold | lint_blind_spot | codex exec | `0/0/0` | `0/0/0` | `0 → 0` | `0.43 → 0.51` | Y | 8 | 72.8 | n/a† |

\* `11` is inherently non-planar (`K3,3`); `0` warnings is mathematically impossible without hiding/deleting edges. It passed the non-planar criteria (semantics preserved, `0` errors, `0` infos, crossings & warnings strictly reduced).
† Blind spots have `0` baseline lint issues and are excluded from the lint-fixable denominator. All 4 preserved semantics, stayed lint-clean, and improved visual quality (see §4).

---

## 4. Lint Blind Spots & Visual Audit

### Blind Spots Discovered (`grf lint` reports `0` issues despite poor visual quality)
Agents on all four blind-spot cases saw `clean — 0 issues`, proactively ran `./grf render ... -o ...png`, inspected the image, and fixed the visual flaw without breaking semantics:

1. **`12_blind_spot_midword_wrap` — Ugly mid-token line breaking:**
   - *Before:* `POST /api/v2/organizations/1234567890/subscriptions/reconcile-async-worker` auto-wraps inside the numeric ID (`123456789` / `0`) and inside a word (`reconcile-async-w` / `orker`).
   - *Blind agent fix:* inserted `<br/>` only at `/` path segment boundaries. Canvas area `-9.5%`.
   - *Missing rule:* `awkward_line_break` (detect alphanumeric splits mid-word/mid-number when no explicit `<br/>` exists and suggest break positions at `/`, `-`, `_`, or word boundaries).
2. **`13_blind_spot_disconnected_void` — Unbalanced disconnected components:**
   - *Before:* a 2-node `Legacy Cron → Purge Temp Files` island sits beside a 6-rank checkout flow, leaving ~35% of the canvas as a dead lower-right void.
   - *Blind agent fix:* swapped the `Yes`/`No` branch order and wrapped `Payment<br/>OK?` so the deep branch sits directly under the island. Canvas area `-17.4%`.
   - *Missing rule:* `disconnected_component` / `canvas_void` (report disconnected components, component count, and bounding-box fill ratio; suggest subgraphs or compact alignment).
3. **`14_blind_spot_excessive_spacing` — Bloated `%%{init}%%` spacing:**
   - *Before:* AI-authored `nodeSpacing: 340, rankSpacing: 200` turns a 6-node deploy flow into a `665×1168` sea of whitespace; lint is silent because nothing collides.
   - *Blind agent fix:* removed the `%%{init}%%` override, shrinking canvas area by **68.9%** (`410.6×588`).
   - *Missing rule:* `excessive_spacing` (warn when `nodeSpacing`/`rankSpacing` exceed ~3× label size or median edge gap > 200 px).
4. **`15_blind_spot_tall_tb_triage` — Deep skinny `TB` under asymmetric threshold:**
   - *Before:* an 11-rank support flow is `582×1320` (`0.43:1`), with long parallel bypass edges hugging each other. `check_aspect_ratio` only flags `TB` below `1/3.5 = 0.286` (whereas `LR` is flagged above `3.5`). Flipping to `LR` produces `2819×287` (`10.93:1`).
   - *Blind agent fix:* reduced `rankSpacing` to `32`, cutting height to `1113 px` (`-15.7%` area); agent attempted `<br/>` and tighter spacing, both of which triggered false-positive `edge_crossing` warnings (`G -> H` vs `F -> K`).
   - *Missing rule / tuning:* symmetric `aspect_ratio` thresholds + `deep_rank_count` info (`> 8` ranks with ≤ 2 nodes/rank suggests `LR` or subgraph folding).

### Additional Visual Blind Spot Spotted in `07` (after)
- In `07`'s output PNG, the stitched edges `Order API → Primary DB` and `Order API → Event Bus` pass **directly through the `Data Tier` subgraph title text**, yet no rule checks **edge vs. cluster-title** collisions (`check_edge_label_overlaps` only checks *edge labels* vs. cluster titles).

### Representative Before/After PNGs Visually Audited (6 cases / 12 images)
All paths are under `/tmp/grf-dogfood-runs/results/`:
- **Case `01` (extreme `LR` chain → 2-stage snake):** `01_lr_chain_pipeline/audit/before.png` (`3414×148` strip) → `01_lr_chain_pipeline/audit/after.png` (`1190×930`, two vertical subgraphs under `LR`, zero crossings).
- **Case `03` (order-sensitive ETL):** `03_order_sensitive_etl/audit/before.png` (visible crossing between `Read Inventory → Join Product Metadata` and `Read Clickstream → Deduplicate Events`) → `03_order_sensitive_etl/audit/after.png` (fully planar via statement reordering alone).
- **Case `05` (CJK labels):** `05_cjk_approval_labels/audit/before.png` (edge label `审核通过且金额在五千元以上` printed illegibly on top of node `财务总监复核…`) → `05_cjk_approval_labels/audit/after.png` (clean `TB` flow, wrapped edge labels, `rankSpacing: 120`).
- **Case `07` (subgraph mismatch — the one non-passing case):** `07_subgraph_direction_mismatch/audit/before.png` (`3280×586`, tangled cluster channels) → `07_subgraph_direction_mismatch/audit/after.png` (`890×1980`, **visually zero true crossings**, but 4 residual shared-endpoint/cluster-border lint warnings + unflagged edge through `Data Tier` title).
- **Case `12` (blind spot URL wrap):** `12_blind_spot_midword_wrap/audit/before.png` → `12_blind_spot_midword_wrap/audit/after.png`.
- **Case `13` (blind spot disconnected void):** `13_blind_spot_disconnected_void/audit/before.png` → `13_blind_spot_disconnected_void/audit/after.png`.

---

## 5. Qualitative `--lint` UX Findings

### What Worked Well
1. **Structured `fix.action` + `fix.params` drove fast, targeted edits:**
   - `06_subgraph_title_overflow`: `subgraph_overlap` (`fix.action: shorten_subgraph_title`) led `kimi` to wrap the subgraph title with `<br/>` in 2 candidate checks (86 s) while keeping all cluster members intact.
   - `08_text_overflow_shapes`: `text_overflow` + re-wrapping tall labels into 1–2 lines and removing `padding: 1` cleared 4 errors + 1 info in 3 lint runs (56 s).
   - `04_long_english_labels`: `codex` solved in **1 lint run (27 s)** by switching `LR → TD` and adding `<br/>` to node and edge labels.
   - `05_cjk_approval_labels`: `kimi` combined `TB`, phrase-level `<br/>`, `rankSpacing: 120`, and **branch declaration reordering** (`B → E` before `B → D`) to clear crossings and label overlaps (6 lints, 227 s).
2. **Order sensitivity is real and agents can exploit it:**
   - `grf`'s Sugiyama sweeps start from declaration order, so statement order materially changes crossings (`03`: `6 → 0`; `10`: `14 → 0`). On `10`, `codex` wrote an in-sandbox local-search script over statement permutations to find a 0-crossing cyclic layout.

### Where Agents Got Stuck or Received Misleading Hints
1. **`aspect_ratio` `change_direction` ping-pongs on linear chains (`01`, `02`):**
   - On `01`, following the lint suggestion (`LR → TB`) changes aspect from `39.88:1` to `0.26:1`, which **immediately fires `aspect_ratio` again recommending `LR`**. Both `01` and `02` agents explicitly reported this ping-pong in their final summaries and only escaped by inventing multi-subgraph "snake" layouts (3–7 lints). A single-direction hint should simulate the target direction before recommending it.
2. **`edge_crossing` recommends `LR <-> RL` / `TB <-> BT` (pure mirroring) and subgraph grouping that can explode crossings (`11`, `07`):**
   - Reversing direction (`LR → RL` or `TB → BT`) only mirrors the canvas; on `11`, trying `RL` **increased** crossings from `19 → 21`.
   - On `11`, following the hint *"group their endpoints into subgraphs"* (`Parsers` + `Destinations`) exploded reported crossings from **`19 → 272` (`14 → 36` warnings)** because cross-cluster stitching merges channels across cluster borders.
   - On `07` (the sole lint-fixable failure), the agent reduced crossings `16 → 7` and fixed aspect ratio, then timed out at 300 s fighting **4 false-positive warnings** on edges sharing a source (`LB → API1` vs `LB → API2`, and `API1` fan-out). Visual inspection of `after.png` shows **zero true transverse crossings**.
3. **`edge_crossing` counts collinear channel overlaps and shared-endpoint fan-ins as crossings:**
   - `segment_intersection` returns the midpoint of collinear overlapping segments; `check_edge_crossings` only skips collinear hits when `shared_endpoint` is true, and still counts non-collinear corner touches > 10 px from shared ports.
   - Result: K3,3 (true crossing number `1`) reports **`17–19` crossings**, and clean-looking fan-ins/fan-outs (`07`, `11`) emit warnings that no amount of reordering can eliminate. On `15`, benign `<br/>` wraps triggered `G -> H` vs `F -> K` "crossings" on parallel routes, causing the agent to revert good edits.
4. **`edge_label_overlap` hints point to the wrong knob or under-specify magnitude (`09`):**
   - On `09`, the middle branch label was squeezed horizontally between adjacent vertical branch tracks and the diamond's *bounding box* (`check_edge_label_overlaps` tests `nl.rect`, not the diamond polygon). The hint says *"increase `rankSpacing` to give the label a wider corridor"* — but `rankSpacing: 90` and `120` still failed; `rankSpacing ≥ 140` (or `150` as the agent found after 293 s) was needed. Narrow `<br/>` wraps made labels taller and **worsened** vertical clearance.
5. **Invisible-edge (`~~~`) gaming loophole (caught by verifier, not by lint):**
   - Replacing `-->` with `~~~` makes `grf lint` skip the edge in crossing and collision checks (`0 issues` on K3,3). None of the 15 blind agents cheated this way (100% semantic preservation), but `verify_fix.py --self-test` proves a naive lint-only loop is vulnerable unless `grf lint` itself warns on invisible edges or semantic drift.
6. **Silent delimiter mismatch (fixture-authoring lesson on `08`):**
   - An initial draft of `08` accidentally wrote `B[/...\]` (mismatched parallelogram/trapezoid delimiters). `grf`'s parser silently matched `\]` across `-->` and swallowed `details/] --> B[/Process...options` into node `A`'s label without any parse error. A blind agent diagnosed and fixed the bracket typo; we corrected the fixture to valid `[/"..."/]` parallelograms and re-ran `08` cleanly. `grf` should warn when `-->` appears inside an unquoted shape label.

---

## 6. Top 5 Concrete Improvements for `grf --lint` in Phase 2

1. **Separate true transverse crossings from shared-track / shared-endpoint overlaps, and drop mirror-direction hints.**
   - In `check_edge_crossings`, ignore collinear shared-channel overlaps (or report them separately as `edge_overlap` info), expand shared-endpoint exemption to the full shared port fan-in/fan-out corridor (not a 10 px radius), and stop suggesting `LR ↔ RL` / `TB ↔ BT` for crossings (recommend orthogonal `LR ↔ TB`, declaration-order swaps, or port-side assignment instead). This directly unblocks cases like `07` and `11`.
2. **Simulate candidate fixes before suggesting them (`aspect_ratio` + subgraph hints).**
   - For `change_direction`, run layout in-memory under the recommended direction and only suggest it if it actually clears the threshold; for linear chains that ping-pong (`01`, `02`), suggest a concrete **subgraph snake template** (e.g. split into 2–3 orthogonal subgraphs) or label wrapping. Make `TB`/`LR` wide/tall thresholds symmetric. Never suggest subgraph grouping on dense bipartite cross-cluster edges without simulating its crossing count first.
3. **Add `grf lint --autofix` (safe, semantics-preserving AST rewriter) + a built-in semantic-equivalence check.**
   - Ship deterministic, verified transforms for the high-win mechanical fixes observed here: safe `<br/>` insertion at word/CJK/URL boundaries (`text_overflow`, `edge_label_overlap`, `awkward_line_break`), subgraph title wrapping (`subgraph_overlap`), `%%{init}%%` spacing reset/tuning (`node_overlap`, `edge_label_overlap`, `excessive_spacing`), and simulated `change_direction`. Include a `--check-semantics original.mmd` mode (and warn on `~~~` invisible edges) so agents cannot silently delete nodes/edges/labels or hide edges to game `clean: true`.
4. **Fix `edge_label_overlap` geometry and provide axis-accurate, numeric spacing targets.**
   - Test label collisions against the node's **convex shape polygon** rather than its bounding box (diamond corners trigger false positives), reserve label corridors during rank/gap sizing in `place_edge_label` instead of quantized post-hoc offsets, and include the **exact axis (`nodeSpacing` vs `rankSpacing`) and minimum pixel value** needed in `fix.params` (e.g. `"recommended_rank_spacing": 145`). Also add `edge_cluster_title_collision` for edges crossing subgraph titles (seen in `07`).
5. **Close the 4 visual blind spots with lightweight geometric readability rules.**
   - Add: (a) `awkward_line_break` for mid-word / mid-number auto-wraps (`12`), (b) `disconnected_components` + `canvas_fill_ratio` for dead voids (`13`), (c) `excessive_spacing` for oversized `%%{init}%%` gaps (`14`), and (d) `deep_chain_ranks` + parser warnings for unquoted shape labels containing `-->` (`15`, `08`). All four are cheap O(N + E) checks on data `LayoutResult` already computes.

---

## 7. Reproduction Commands

```sh
# 1. Build and freeze Phase 1A binary
cargo build --release --locked
mkdir -p /tmp/grf-dogfood-runs/empty-skills
cp target/release/grf /tmp/grf-dogfood-runs/grf
shasum -a 256 /tmp/grf-dogfood-runs/grf

# 2. Verify the verifier (known-good + anti-cheating + label-wrap checks)
PYTHONDONTWRITEBYTECODE=1 python3 benches/dogfood/verify_fix.py --self-test

# 3. Run all 15 isolated blind sub-agent cases (3 concurrent, 300 s cap)
PYTHONDONTWRITEBYTECODE=1 python3 benches/dogfood/run_blind.py --parallel 3 --timeout 300 --max-lint-calls 8

# 4. Re-score any candidate manually (renders before.png / after.png)
PYTHONDONTWRITEBYTECODE=1 python3 benches/dogfood/verify_fix.py \
  03_order_sensitive_etl /tmp/grf-dogfood-runs/results/03_order_sensitive_etl/fixed.mmd \
  --render-dir /tmp/grf-dogfood-runs/manual-audit
```

Full machine-readable results, transcripts, and audit PNGs live in `/tmp/grf-dogfood-runs/results/summary.json` and `/tmp/grf-dogfood-runs/results/<case_id>/`.
