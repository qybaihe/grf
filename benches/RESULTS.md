# Benchmark: `grf` vs `mermaid-cli` (Chromium) on 20 Real-World Mermaid Flowcharts

> **Phase 2 Final (Merged 2A + 2B + WCAG Contrast Lint)**: compound border-dummy crossing minimization, N/S/E/W perimeter-port candidate routing, chain-weighted cycle sifting, compact diamond sizing, and `grf lint --autofix` cut total SVG crossings from **298 → 60** (**−79.9%**, target ≤ 70, vs Dagre's **54**) with **0 geometry lint errors** across all 20 charts. Merging the 22-preset theme engine, hand-drawn sketch renderer, two-color `%%{init}%%` derivation, and WCAG `low_contrast` lint kept crossings identical (**58 lint / 60 SVG**) and the stripped binary at **1,894,032 bytes** (`< 2,000,000` B). The Phase 1B report is preserved below for comparison.

---

## Phase 2 Comparison (Compound Ordering + Perimeter Ports + Verified `--autofix` + 22 Themes + WCAG Lint)

**Branch:** `main` (merged `phase-2-compound-autofix` + `qybaihe/phase-2b-themes`) · **Methodology:** `python3 benches/run_benchmark.py --reuse-mmdc` (7 fresh cold-start `grf` runs/chart + `/usr/bin/time -l` RSS; cached Phase 1B `mermaid-cli` SVGs/timings reused verbatim so only `grf` changed).

### Headline Phase 2 Metrics

| Metric | Phase 1B `grf` | **Phase 2 Merged `grf`** | `mermaid-cli` (Dagre) |
| --- | ---: | ---: | ---: |
| **Total edge crossings (`grf lint` / SVG parser)** | 302 / 298 | **58 / 60** | **54** |
| Geometry lint errors (20 charts) | 0 | **0** | n/a |
| Charts with 0 SVG crossings | 4 / 20 | **12 / 20** | 11 / 20 |
| **Stripped release binary (with embedded Latin + CJK)** | 1,992,256 B | **1,894,032 B** (`< 2,000,000` B) | 379,395,065 B |
| **Median cold-start SVG (20-chart medians)** | 8.19 ms | **6.64 ms** (sum 189.2 ms) | 1,283.12 ms (25,572.9 ms) |
| Cold-start speedup (median of per-chart ratios) | 159.8× | **188.5×** | 1× |
| Peak RSS (median / max) | 5.21 / 5.42 MB | **5.08 / 5.26 MB** | 245.72 / 253.43 MB |
| `grf batch` (20 SVGs, single process) | 52.7 ms | **109.1 ms** (compound + perimeter sweeps) | 9,151.2 ms (warm Chrome) |
| Tests / clippy | 55 passing / clean | **90 passing / clean** | — |
| Built-in theme presets (WCAG AA) | 1 (default) | **22 presets in 4 families + two-color derivation** | 4 Mermaid themes |
| Lint rules | 8 geometry/readability | **14 rules** (incl. 4 blind-spot rules + WCAG `low_contrast`) | none |

### Per-Chart Phase 2 Results

| Chart | `grf` med (p95) ms | `mmdc` med ms | Speedup | `grf` RSS MB | 1B Cross (lint/SVG) | **2 Cross (lint/SVG)** | `mmdc` SVG | `grf` Area kpx² (AR) | `mmdc` Area kpx² (AR) |
| --- | ---: | ---: | ---: | ---: | :-: | :-: | :-: | ---: | ---: |
| `01_otel_demo_ja` | 7.14 (14.98) | 1350.7 | 189.3× | 5.26 | 12 / 18 | **2 / 2** | 0 | 5931 (1.92) | 3093 (0.73) |
| `02_airflow_retry_policies` | 10.33 (11.92) | 1401.4 | 135.7× | 5.13 | 7 / 7 | **3 / 3** | 1 | 2857 (1.51) | 2683 (0.64) |
| `03_fluidframework_tree` | 5.51 (7.45) | 1182.2 | 214.7× | 5.05 | 0 / 0 | **0 / 0** | 0 | 2628 (0.86) | 1849 (0.60) |
| `04_ragflow_syncer` | 15.67 (16.85) | 1225.4 | 78.2× | 5.11 | 111 / 102 | **1 / 1** | 0 | 6266 (0.54) | 2568 (8.23) |
| `05_rustc_opaque_types` | 5.37 (8.24) | 1377.1 | 256.5× | 4.80 | 0 / 0 | **0 / 0** | 0 | 645 (1.08) | 798 (0.52) |
| `06_doris_parquet_scan` | 6.06 (7.45) | 1429.7 | 236.1× | 4.90 | 0 / 0 | **0 / 0** | 0 | 1927 (1.14) | 1184 (0.42) |
| `07_k8s_authorization` | 4.50 (7.15) | 1312.1 | 291.5× | 4.90 | 1 / 1 | **0 / 0** | 0 | 1274 (4.25) | 1034 (4.13) |
| `08_argo_workflows_tracing` | 6.17 (6.74) | 1368.8 | 222.0× | 5.16 | 39 / 39 | **39 / 39** | 36 | 1614 (3.75) | 1917 (2.31) |
| `09_llama_synthetic_data` | 5.17 (7.53) | 1379.3 | 266.6× | 4.98 | 2 / 5 | **0 / 0** | 0 | 2362 (1.71) | 1732 (0.76) |
| `10_roslyn_language_server` | 4.92 (7.37) | 1254.1 | 255.0× | 4.73 | 2 / 2 | **0 / 0** | 1 | 2292 (3.35) | 838 (0.53) |
| `11_shifu_deviceshifu_bt` | 4.54 (8.07) | 1185.5 | 261.1× | 4.75 | 4 / 4 | **0 / 0** | 0 | 373 (2.64) | 350 (1.00) |
| `12_riscv32i_core` | 9.43 (9.60) | 1330.7 | 141.1× | 5.03 | 47 / 45 | **4 / 5** | 2 | 474 (1.44) | 806 (6.75) |
| `13_phaser3_rex_layers` | 5.30 (7.51) | 1235.8 | 233.1× | 4.96 | 3 / 2 | **0 / 0** | 0 | 1183 (0.29) | 1179 (0.95) |
| `14_kestrel_monitoring` | 8.28 (8.89) | 1228.3 | 148.3× | 5.14 | 15 / 15 | **0 / 0** | 0 | 1910 (1.22) | 1833 (5.59) |
| `15_databus_transit` | 20.63 (23.51) | 1318.3 | 63.9× | 5.19 | 11 / 13 | **1 / 1** | 1 | 1423 (0.71) | 2415 (0.33) |
| `16_velora_order_fulfillment` | 18.61 (19.54) | 1314.0 | 70.6× | 5.11 | 9 / 10 | **0 / 0** | 1 | 3972 (0.87) | 2929 (0.30) |
| `17_nacos_agent_endpoints` | 17.69 (19.61) | 1022.2 | 57.8× | 5.19 | 15 / 13 | **7 / 7** | 10 | 2844 (1.88) | 4658 (0.61) |
| `18_scanseq2_pipeline` | 6.99 (8.73) | 1230.2 | 176.1× | 5.13 | 6 / 7 | **1 / 2** | 0 | 5122 (0.98) | 4080 (0.25) |
| `19_hitcon_badge_menu` | 20.57 (22.40) | 1246.0 | 60.6× | 5.11 | 8 / 8 | **0 / 0** | 2 | 720 (2.80) | 1945 (1.23) |
| `20_dbt_fuel_prices` | 6.29 (8.68) | 1181.2 | 187.7× | 4.80 | 10 / 7 | **0 / 0** | 0 | 748 (2.13) | 643 (4.12) |
| **Total / Median** | **6.64 med** | **1283.1 med** | **188.5× med** | **5.08 med** | **302 / 298** | **58 / 60** | **54** | — | — |

### Key Engine Changes in Phase 2A
1. **Flattened compound layout with border/spacer dummies (`src/layout/compound.rs`)**: same-direction subgraph trees are laid out in a single unified Sugiyama graph instead of contracting each subgraph into one opaque vertex. Cluster border/spacer dummies keep each cluster contiguous across its rank span; laminar barycenter/median sweeps + block/dummy-chain sifting (`src/layout/order.rs`) order inter-cluster edges jointly; an exact sibling-disjointness solver guarantees **0 `subgraph_overlap`**.
2. **N/S/E/W perimeter-port candidate router (`src/layout/route.rs`)**: cycles, long bypasses, dense fan-outs, and self-loops evaluate orthogonal perimeter candidates (direct side-port U-routes + gap-assisted routes with outer terminal bands) scored against node polygons, cluster titles, and committed edges, replacing the blind outer-ring fallback. Cluster-title grazes use tiny local segment jogs rather than full perimeter detours.
3. **Chain-weighted FAS + vertex-insertion sifting (`src/layout/dag.rs`)**: sole-exit merge/trunk edges and pass-through pipeline links are weighted higher than hub feedback edges, then refined by exact O(passes·n·E) vertex-insertion sifting.
4. **Compact diamonds & binary-size engineering**: rhombus-exact diamond sizing (`src/shape.rs`) cut `06_doris` area by 19% and `07_k8s` by 30% with zero `text_overflow`. A single built-in `fdeflate` + const-CRC32 PNG encoder, compact `%%{init}%%` JSON reader (now also powering `theme`, `themeVariables`, and two-color `bg`/`fg`/`accent` derivation), `parse_decimal`, `SortedMap`, `compact_sort`, and the Noto Sans SC Common-2500 subset (2,525 Han + 794 symbols/kana/punctuation, covering every corpus/dogfood/example/theme/test glyph, `~812 KB`) kept the merged stripped binary at **1,894,032 bytes** (`< 2,000,000` B) even with 22 themes, the sketch renderer, `--autofix`, `semantics.rs`, and 14 lint rules.
5. **Verified `grf lint --autofix` + `--check-semantics` + 4 blind-spot rules**: see [`benches/dogfood/RESULTS.md`](dogfood/RESULTS.md) for the 15/15 standalone `--autofix` and 6/6 fresh blind sub-agent results.
6. **22 built-in themes + hand-drawn sketch engine + WCAG `low_contrast` lint (`src/theme.rs`, `src/render/sketch.rs`, `src/lint/mod.rs`)**: 22 canonical presets across Editorial & Minimal, Developer IDE, Material & Sketch, and CJK families (all aliases preserved), deterministic SplitMix64 hand-drawn strokes, and a theme-aware WCAG 2.x AA `low_contrast` warning rule evaluating active theme + `NodeRole` + inline `style`/`classDef`/`linkStyle` overrides (text `< 4.5:1`, borders/connectors `< 3.0:1`, hue-preserving `suggested_color` + `recommended_theme`). All **132** combinations of `examples/themes/*.mmd` × 22 themes have **0 errors, 0 `text_overflow`, and 0 `low_contrast` warnings**. Across the 20 corpus charts on default settings, 18 have **0** `low_contrast` warnings and the only 2 flagged are genuine upstream WCAG failures in verbatim custom styles: `01_otel_demo_ja`'s OpenSearch cluster title (`#000000` on `#005eb8`, **3.29:1** < 4.5:1) and `16_velora_order_fulfillment`'s 6 decision node borders (`#f9a825` on `#ffffff`, **1.97:1** < 3.0:1). See [`benches/themes_gallery.html`](themes_gallery.html) and `benches/results/theme_families_*.png`.

### Remaining Gaps After Phase 2A
- **Dense bipartite fan-out (`08_argo_workflows_tracing`)**: 39 SVG crossings vs Dagre's 36 (bipartite optimum ~33); adjacent-rank 5×10 fans still route primarily through shared gap tracks.
- **Staircase aspect on multi-stage rank-sharing clusters (`04_ragflow_syncer`, `01_otel_demo_ja`)**: enforcing strict sibling-cluster disjointness when sibling rank spans interleave produces a taller/narrower staircase (`0.54:1` on `04_ragflow`) than Dagre's `8.23:1` ribbon, though with only 1–2 crossings and 0 collisions.
- **Visual audit**: regenerated cards `benches/results/compare_{01_otel_demo_ja,02_airflow_retry_policies,04_ragflow_syncer,08_argo_workflows_tracing,12_riscv32i_core,13_phaser3_rex_layers,16_velora_order_fulfillment}.png` and `benches/gallery.html` were visually inspected (`04`, `12`, `01`, `16`, plus dogfood `05` and `07` audit PNGs).

---

# Phase 1B Baseline Report (Archived)

**Branch:** `phase-1b-bench` · **Final engine commit:** `b4dd444` (benchmarked binary SHA `b4dd444`)
**Corpus:** 20 complex Mermaid `flowchart` / `graph` diagrams extracted verbatim from 20 distinct permissively licensed open-source repositories (`benches/corpus/*.mmd`, pinned commit SHAs in `benches/corpus/manifest.json`).
**Interactive visual gallery:** [`benches/gallery.html`](gallery.html) (self-contained inline SVG pairs for all 20 charts, `grf` left / `mermaid-cli` right).
**Side-by-side PNG cards:** `benches/results/compare_{01_otel_demo_ja,02_airflow_retry_policies,04_ragflow_syncer,08_argo_workflows_tracing,13_phaser3_rex_layers,16_velora_order_fulfillment}.png`.
**Raw metrics + per-run samples:** [`benches/results/metrics.json`](results/metrics.json).

---

## 1. Headline Comparison

| Metric | `grf` (pure Rust) | `mermaid-cli` (Chromium) | Ratio / Delta |
| --- | ---: | ---: | ---: |
| **Stripped binary / install footprint** | **1,992,256 B (1.992 MB)** | **379,395,065 B (379.40 MB)**¹ | **`grf` 190.4× smaller** |
| Full browser `.app` bundle (if counted) | 0 B (no browser) | 1,574,502,772 B (1.57 GB) | — |
| **Cold-start SVG wall time (median of 20 chart medians)** | **8.19 ms** | **1,283.12 ms** | **`grf` 156.6× faster** |
| Cold-start speedup (median of per-chart ratios) | — | — | **159.8×** (154.1× ratio of sums) |
| Cold-start SVG range across 20 charts | 5.52 – 11.76 ms | 1,022.19 – 1,429.68 ms | — |
| Sum of 20 per-chart median cold-starts | **166.0 ms** | **25,572.9 ms** | **154.1×** |
| **Peak RSS (median across 20 charts)** | **5.21 MB** (max 5.42 MB) | **245.72 MB** (max 253.43 MB) | **`grf` 47.2× lower** |
| **Batch: 20 SVGs, single warm process** | **52.7 ms** (`grf batch`, **2.64 ms/chart**) | **9,151.2 ms** (`renderMermaid` persistent Chrome, **457.6 ms/chart**) | **`grf` 173.6× faster** |
| Batch: 20 SVGs, sequential CLI invocations | 177.3 ms (8.87 ms/chart) | 40,261.1 ms median (23.1 – 57.4 s) | **`grf` 227× faster** |
| Batch: 20 charts, SVG + 2× PNG in one process | **1,669.7 ms** (83.5 ms/chart) | n/a (PNG not timed for `mmdc`) | — |
| **Parse + render compatibility (before fixes)** | **14 / 20 (70%)**² | 20 / 20 (100%) | — |
| **Parse + render compatibility (after fixes)** | **20 / 20 SVG + 20 / 20 PNG** | **20 / 20 SVG + 20 / 20 PNG** | **100% parity** |
| Geometry lint errors (`node_overlap`, `edge_node_collision`, `text_overflow`, `subgraph_overlap`) | **0 across 20 charts** (20 before fixes) | n/a (no lint engine) | — |
| **Total edge crossings (SVG geometry parser, 20 charts)** | **298** (302 via `grf lint`) | **54** | Dagre has fewer on dense cyclic clusters |
| `grf lint` crossings before Phase 1B fixes | 2,064 (on 14 parsed charts) | — | **−85.4%** after fixes |

¹ `benches/mmdc/node_modules` (379,045,913 B) + Google Chrome executable binary (349,152 B launcher). Puppeteer's default Chromium download was skipped (`PUPPETEER_SKIP_DOWNLOAD=true`) because `googleapis` download stalled; `puppeteer-config.json` points to `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`.
² Phase 1A (`4f77785`): 5 parse errors (`01`, `03`, `14`, `15`, `18`) + 1 layout panic (`20`), plus 20 `edge_node_collision` / `subgraph_overlap` lint errors and 2,064 reported crossings on the 14 charts that parsed.

---

## 2. Environment & Versions

| Component | Version / Value |
| --- | --- |
| Machine | Apple M5 Pro, 15 logical CPU cores, 24 GiB RAM (`25,769,803,776` B) |
| OS | macOS 27.2.1 (`arm64`) |
| Rust toolchain | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1` |
| `grf` release profile | `lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = "z"`, `panic = "abort"`, default `cjk-font` feature |
| `grf` stripped binary | `target/release/grf` — **1,992,256 bytes** (7,744 B under the 2,000,000-byte cap) |
| `@mermaid-js/mermaid-cli` | **12.2.0** |
| `mermaid` | **12.4.1** (`flowchart-v2` / Dagre) |
| `puppeteer` | **25.19.0** |
| Node.js | **v26.15.1** |
| Browser | **Google Chrome 159.0.8154.108** (`--no-sandbox`, anti-background-throttling flags) |
| Tests & lints | `cargo test`: **55 / 55 passing** · `cargo clippy --all-targets -- -D warnings`: **clean** |

---

## 3. Methodology

1. **Build & setup:** `cargo build --release` builds the stripped binary. `benches/run_benchmark.py` installs `@mermaid-js/mermaid-cli` into gitignored `benches/mmdc/` if absent and writes `benches/mmdc/puppeteer-config.json`.
2. **Cold-start per-process SVG timing:**
   - One untimed warmup per engine (warms dyld / file caches, matching typical CLI usage).
   - **7 timed runs per chart for `grf`** and **5 timed runs per chart for `mmdc`** (exceeds the ≥5 / ≥3 requirement), **interleaved in a deterministic seeded shuffle per chart** to cancel thermal or background-load drift.
   - Each sample spawns a fresh OS process writing a real `.svg` file, measured with `time.perf_counter()`. Reports median, p95, min, max, and mean per chart.
3. **Peak RSS memory:**
   - Measured per chart with macOS `/usr/bin/time -l` (`maximum resident set size`, bytes), which captures the high-water mark of the process and its waited-for child tree (for `mmdc`: Node.js + Chrome browser/renderer/GPU/utility helpers). `resource.getrusage(RUSAGE_CHILDREN)` is also recorded in `metrics.json`.
4. **Batch throughput:**
   - `grf` sequential CLI (`grf render` × 20) vs **`grf batch <dir> *.mmd --format svg`** (single process, embedded fonts parsed once), plus `grf batch --format both --scale 2` (SVG + 2× PNG for all 20 charts).
   - `mmdc` sequential CLI (`mmdc` × 20) vs **warm persistent-browser batch** (`benches/mmdc_batch.mjs` calling `@mermaid-js/mermaid-cli`'s `renderMermaid` API in a single Node + Chrome process).
5. **Edge crossing count (both engines):**
   - **`grf`:** `grf lint --format json` → `summary.total_edge_crossings`, which counts **true transverse segment intersections** between distinct visible routed edges, exempting shared-endpoint fan-in/fan-out corridors (by arc length along the first leg) and reporting collinear shared-channel overlaps separately as `edge_overlap` info.
   - **`mermaid-cli`:** `benches/svg_geometry.py` parses `.edgePaths` / `.edges` `<path>` / `<line>` / `<polyline>` elements, samples the full SVG path grammar (`M/L/H/V/C/S/Q/T/A/Z`; cubic & quadratic Béziers subdivided into 16 polyline segments; elliptical arcs parameterized per SVG F.6.5), resolves shared endpoints from `data-id` + nearest node anchor, excludes intersections within 12 px of shared ports, and deduplicates hits within 4 px per edge pair.
   - **Cross-validation:** running the *same* `svg_geometry.py` counter on `grf`'s own SVGs yields **298** crossings vs `grf lint`'s **302** (98.7% agreement; small differences are arrowhead path trimming near shared ports).
   - **Limitations:** polyline sampling approximates smooth Bézier crossings to ~0.1 px; Mermaid's smooth splines can separate nearly overlapping parallel curves by 1–2 px where orthogonal lanes require explicit spacing; crossings inside text/foreignObject glyphs are out of scope.
6. **Canvas & aspect metrics:** extracted from SVG `viewBox` (`width × height`, `width / height`). `grf` and `mmdc` node/edge counts match exactly on **20 / 20 charts** (semantic parity).

---

## 4. Real-World Corpus (20 Open-Source Repositories)

All 20 charts are genuine `flowchart` / `graph` diagrams (no sequence/state/ER diagrams), spanning `TB`/`TD`, `LR`, `RL`, and `BT`, with nested subgraphs, decision diamonds, cycles/backedges, mixed shapes, styling, and Chinese/Japanese mixed-language labels.

| # | Chart ID | Repository | License | Dir | Nodes | Edges | Subgraphs | Key Real-World Features |
| :-: | --- | --- | --- | :-: | :-: | :-: | :-: | --- |
| 1 | `01_otel_demo_ja` | `open-telemetry/opentelemetry.io` | CC-BY-4.0 | TB | 25 | 27 | 9 | Japanese CJK, nested subgraphs, hexagon/parallelogram/cylinder/stadium, dotted edges, hyphenated IDs, explicit-definition scoping |
| 2 | `02_airflow_retry_policies` | `apache/airflow` | Apache-2.0 | TD | 17 | 22 | 0 | 6 decision diamonds, multi-rank bypass edges, labeled branches |
| 3 | `03_fluidframework_tree` | `microsoft/FluidFramework` | MIT | TB | 32 | 31 | 4 | `direction` statement, nested subgraphs, cycles, cluster-ID edges, hyphenated IDs |
| 4 | `04_ragflow_syncer` | `infiniflow/ragflow` | Apache-2.0 | LR | 18 | 27 | 5 | Multi-cluster cycles, `<-->`, dotted retry, multi-edges, long edge labels, cylinders |
| 5 | `05_rustc_opaque_types` | `rust-lang/rustc-dev-guide` | Apache-2.0 | TD | 10 | 8 | 2 | Subgraph-to-internal-node edge, `\n` escapes, compiler decision flow |
| 6 | `06_doris_parquet_scan` | `apache/doris` | Apache-2.0 | TD | 11 | 11 | 0 | 4 diamonds, Parquet scan loop |
| 7 | `07_k8s_authorization` | `kubernetes/website` | CC-BY-4.0 | LR | 9 | 11 | 0 | 5-diamond chain, stadium/circle terminals, node styles |
| 8 | `08_argo_workflows_tracing` | `argoproj/argo-workflows` | Apache-2.0 | TD | 31 | 43 | 0 | Dense 5×8 container/artifact fan-out, `<a href>` labels |
| 9 | `09_llama_synthetic_data` | `meta-llama/synthetic-data-kit` | MIT | TD | 17 | 18 | 1 | Quoted subgraph title, 5-way parser fan-out, fallback merge |
| 10 | `10_roslyn_language_server` | `dotnet/roslyn` | MIT | TB | 10 | 7 | 5 | Nested VS Code/Roslyn subgraphs, bidirectional cluster edge, `<i>` HTML |
| 11 | `11_shifu_deviceshifu_bt` | `Edgenesis/shifu` | Apache-2.0 | BT | 7 | 6 | 2 | Bottom-up `graph BT`, `direction LR` overrides, `<--"label"-->` |
| 12 | `12_riscv32i_core` | `elPytel/RISC-V32I_core` | MIT | RL | 6 | 18 | 4 | Right-to-left CPU datapath, cross-subgraph cycles, `pc` self-loop, empty subgraph |
| 13 | `13_phaser3_rex_layers` | `rexrainbow/phaser3-rex-notes` | MIT | RL | 21 | 18 | 6 | Right-to-left nested BG/GO/UI layers, 9-edge inter-cluster fans |
| 14 | `14_kestrel_monitoring` | `aeroteameindhoven/kestrel` | MPL-2.0 | LR | 17 | 21 | 6 | Multiline unquoted labels, compact `--UART-->`, nested Tailscale clusters |
| 15 | `15_databus_transit` | `simovilab/databus` | Apache-2.0 | TD | 13 | 19 | 6 | Broker cycles, `<--"writes / reads"-->`, circles/stadiums/parallelograms |
| 16 | `16_velora_order_fulfillment` | `sheriby/velora` | Apache-2.0 | TD | 23 | 28 | 2 | Chinese e-commerce flow, 6 diamonds, 3 retry/refund cycles, audit cylinder |
| 17 | `17_nacos_agent_endpoints` | `alibaba/nacos` | Apache-2.0 | TB | 20 | 26 | 2 | Chinese + enclosed numerals `①–⑥`, dotted inline labels `-. "..." .->` |
| 18 | `18_scanseq2_pipeline` | `liuzhenyu-yyy/SCAN-seq2` | MIT | TD | 15 | 14 | 3 | Chinese bioinformatics, `:::class`, `</br>`, `%%{init}%%`, hyphenated CLI flags in labels |
| 19 | `19_hitcon_badge_menu` | `john0312/hitcon-pcb-badge` | BSD-3-Clause | TD | 18 | 25 | 3 | Firmware menu state machine, cross-subgraph cycles |
| 20 | `20_dbt_fuel_prices` | `gsajko/fuel_prices_qld` | MIT | LR | 9 | 9 | 6 | Forward-referenced nested subgraph IDs (`dbt`), `p & mp --> up` groups |

Exact file paths, commit SHAs, raw URLs, and feature tags are in [`benches/corpus/manifest.json`](corpus/manifest.json). Re-fetch or update counts with `python3 benches/collect_corpus.py` (`--update-counts` keeps pinned SHAs).

---

## 5. Per-Chart Benchmark Results

Cold-start SVG times are medians of 7 (`grf`) and 5 (`mmdc`) interleaved fresh-process runs. `p95` is the 95th percentile sample. `Cross (lint / SVG)` compares `grf lint` transverse crossings and `svg_geometry.py` on `grf` SVG; `mmdc SVG` is `svg_geometry.py` on `mermaid-cli` SVG. Canvas area is in kpx² (`viewBox` px² ÷ 1,000).

| Chart | `grf` med (p95) ms | `mmdc` med (p95) ms | Speedup | `grf` RSS MB | `mmdc` RSS MB | `grf` Cross (lint / SVG) | `mmdc` SVG Cross | `grf` Area kpx² (AR) | `mmdc` Area kpx² (AR) |
| --- | ---: | ---: | ---: | ---: | ---: | :-: | :-: | ---: | ---: |
| `01_otel_demo_ja` | 8.39 (27.10) | 1350.7 (1497.4) | 160.9× | 5.34 | 253.4 | 12 / 18 | 0 | 3964 (0.92) | 3093 (0.74) |
| `02_airflow_retry_policies` | 8.96 (12.64) | 1401.4 (1510.3) | 156.5× | 5.26 | 246.7 | 7 / 7 | 1 | 2998 (1.33) | 2683 (0.64) |
| `03_fluidframework_tree` | 7.02 (22.85) | 1182.2 (1211.9) | 168.5× | 5.24 | 245.8 | 0 / 0 | 0 | 2628 (0.86) | 1849 (0.60) |
| `04_ragflow_syncer` | 7.71 (11.78) | 1225.4 (1407.7) | 158.9× | 5.34 | 246.0 | 111 / 102 | 0 | 3963 (3.69) | 2568 (8.23) |
| `05_rustc_opaque_types` | 8.56 (16.23) | 1377.1 (1401.4) | 160.8× | 5.03 | 245.5 | 0 / 0 | 0 | 632 (0.90) | 798 (0.52) |
| `06_doris_parquet_scan` | 9.30 (23.81) | 1429.7 (1708.0) | 153.7× | 5.11 | 246.0 | 0 / 0 | 0 | 2382 (1.04) | 1184 (0.42) |
| `07_k8s_authorization` | 7.30 (18.66) | 1312.1 (1631.8) | 179.7× | 5.08 | 248.2 | 1 / 1 | 0 | 1825 (4.00) | 1034 (4.13) |
| `08_argo_workflows_tracing` | 8.67 (23.04) | 1368.8 (1410.4) | 157.9× | 5.28 | 245.7 | 39 / 39 | 36 | 1614 (3.75) | 1917 (2.31) |
| `09_llama_synthetic_data` | 7.99 (12.43) | 1379.3 (1774.3) | 172.6× | 5.21 | 245.4 | 2 / 5 | 0 | 2118 (1.12) | 1732 (0.76) |
| `10_roslyn_language_server` | 7.79 (19.88) | 1254.1 (2305.3) | 160.9× | 5.01 | 247.6 | 2 / 2 | 1 | 813 (0.72) | 838 (0.53) |
| `11_shifu_deviceshifu_bt` | 5.52 (19.50) | 1185.5 (1242.7) | 214.7× | 4.93 | 245.9 | 4 / 4 | 0 | 373 (2.64) | 350 (1.00) |
| `12_riscv32i_core` | 7.97 (13.97) | 1330.7 (1423.5) | 166.9× | 5.16 | 249.6 | 47 / 45 | 2 | 492 (3.62) | 806 (6.75) |
| `13_phaser3_rex_layers` | 11.76 (12.25) | 1235.8 (1256.6) | 105.1× | 5.21 | 245.7 | 3 / 2 | 0 | 1368 (0.70) | 1179 (0.95) |
| `14_kestrel_monitoring` | 7.61 (10.81) | 1228.3 (1294.7) | 161.3× | 5.32 | 245.4 | 15 / 15 | 0 | 2010 (3.33) | 1833 (5.59) |
| `15_databus_transit` | 8.97 (21.94) | 1318.3 (1475.5) | 146.9× | 5.42 | 245.7 | 11 / 13 | 1 | 1712 (0.40) | 2415 (0.33) |
| `16_velora_order_fulfillment` | 7.43 (12.59) | 1314.0 (1415.9) | 176.9× | 5.29 | 245.4 | 9 / 10 | 1 | 4251 (0.51) | 2929 (0.30) |
| `17_nacos_agent_endpoints` | 10.16 (12.15) | 1022.2 (1154.5) | 100.6× | 5.36 | 245.7 | 15 / 13 | 10 | 2390 (0.68) | 4658 (0.61) |
| `18_scanseq2_pipeline` | 8.52 (15.98) | 1230.2 (1390.2) | 144.5× | 5.16 | 245.6 | 6 / 7 | 0 | 3454 (0.65) | 4080 (0.25) |
| `19_hitcon_badge_menu` | 8.77 (47.04) | 1246.0 (1347.5) | 142.2× | 5.21 | 245.5 | 8 / 8 | 2 | 1231 (2.84) | 1945 (1.23) |
| `20_dbt_fuel_prices` | 7.59 (10.60) | 1181.2 (1205.0) | 155.6× | 4.98 | 245.3 | 10 / 7 | 0 | 860 (3.07) | 643 (4.12) |
| **Total / Median** | **8.19 med / 166.0 sum** | **1283.1 med / 25572.9 sum** | **159.8× med** | **5.21 med** | **245.7 med** | **302 / 298** | **54** | — | — |

---

## 6. Engine Fixes Driven by the Corpus & Dogfood Audit

### Parser & Real-World Mermaid Compatibility
1. **Hyphenated bare node IDs** (`oc-grpc`, `schema-view`, `wasp-tests`, `telemetry-broker`, `gtfs-s`): single `-` no longer terminates a bare ID unless it starts `--` or `-.`.
2. **Multiline unquoted shape labels** (`NodeExporterS[\n Prometheus\n Node-Exporter\n]`): bracket-aware statement splitting + per-line indentation trimming (matching Mermaid).
3. **Compact & bidirectional inline edge labels:** `--UART-->`, `<--"writes / reads"-->`, `-.retry in 3s.->`.
4. **Inline `:::class` shorthand, `</br>`, quoted `\n`, and HTML tags:** `dedup(...):::sc`, `</br>` line breaks, `\n` inside quoted labels, and stripping of `<a href=...>`, `<i>`, `<b>`, `<span>`, etc. (`08_argo`, `10_roslyn`, `18_scanseq2`).
5. **Forward-referenced subgraph scoping:** bare subgraph IDs mentioned inside an outer `subgraph` inherit that parent scope when later defined (`20_dbt_fuel_prices`).
6. **Explicit-definition subgraph re-parenting:** implicit edge-referenced nodes move into the subgraph where they first receive an explicit shape/label, matching Mermaid (`01_otel_demo_ja`).
7. **Delimiter-safety parse error:** unquoted shape labels containing `-->` (e.g. mismatched `[/...\]`) now produce a clear line-numbered `ParseError` instead of silently swallowing edges.

### Layout, Compound Cluster Routing & Cycles
8. **Crash & containment fixes:** empty-scope layer guard (`coord.rs`), zero-size `SelfBorder` clamp guard (`route.rs`), minimum cluster width for long titles (`layout/mod.rs`), and rank-aware `SelfBorder` routing (`BaseTypes --> TI` no longer cuts through sibling `TISO`).
9. **Cross-aware cluster border ports & corridor stitching:** cluster ports align with internal endpoint/gap coordinates using a unified deterministic sort key; direct terminal-rank stubs, orthogonal gap-corridor entries, side-channel detours, leaf-aligned nested cluster port offsets, and top-border title clearance detours.
10. **Rank-nested planar gap tracks & monotonic multi-edge ports:** gap tracks are assigned directly by bend-direction target-cross rank (`c2`), eliminating shared-source/sink double-crossings and multi-edge braiding (`08_argo`: 75 → 39 crossings; K3,3: 17 → 10; `13_phaser3`: 1,251 → 3 lint / 2 SVG crossings).
11. **Outer-ring cycle backedge routing:** multi-rank and unpaired cycle backedges route around the scope's outer margin (left/right or top/bottom scored against obstacles and routed edges), with reserved margin padding (`07`, `16_velora`, `19_hitcon`).

### CJK Typography & Bundled Fonts
12. **Word-aware CJK wrapping:** zero-copy token slices + maximal-munch matching over a compact 1.2 KB sorted UTF-8 bigram/trigram lexicon (`用户`, `认证`, `订单`, `转录组`, `微服务`, …), plus expanded CJK/ASCII kinsoku punctuation rules.
13. **Embedded OFL Noto Sans SC subset:** added corpus-uncovered glyphs `①–⑩`, `拣`, `書`, `込` (+2,460 B) so all 20 charts rasterize with zero tofu boxes.

### `--lint` Accuracy (from Phase 1B Dogfood Blind Test)
14. **Transverse-only `edge_crossing`:** collinear shared-channel overlaps moved to `edge_overlap` (info); shared-port fan-in/fan-out corridors exempted by arc length; mirror-direction (`LR ↔ RL` / `TB ↔ BT`) and unverified subgraph hints removed.
15. **Simulated `aspect_ratio` hints:** symmetric 3.5× thresholds; candidate direction is laid out in-memory and only recommended if it clears the threshold without ping-ponging (linear chains get a concrete snake/fold subgraph hint).
16. **Polygon-accurate `edge_label_overlap` + `edge_cluster_title_collision`:** label-vs-node tests use convex shape polygons (fixing Diamond bbox false positives) and emit exact axis (`nodeSpacing`/`rankSpacing`) + numeric pixel targets; routed edges crossing subgraph titles are flagged.

### Binary Size Optimization
17. **Staying under 2 MB:** replaced stable `sort_by` (dual `drift` + `quicksort` instantiations) with deterministic `sort_unstable_by` (strict total tie-breakers) and replaced `std` float formatting with integer-based `fmt_fixed`, keeping the stripped release binary at **1,992,256 bytes**.

Regression coverage: 7 new `.mmd` fixtures (`tests/fixtures/14_*.mmd` – `20_*.mmd`) + 16 new Rust tests in `tests/realworld_regression.rs`, `tests/lint_tests.rs`, and `tests/cli_tests.rs` (55/55 passing).

---

## 7. Visual Quality Audit (Side-by-Side Inspection)

Six labeled composite PNGs are saved in `benches/results/compare_*.png`, and all 20 inline SVG pairs are in `benches/gallery.html`. Four+ composites (`01`, `08`, `13`, `16`, plus `04` and `05`) were visually inspected at native resolution.

### Where `grf` looks better than `mermaid-cli`
- **Separated parallel channels vs merged strokes (`13_phaser3_rex_layers`):** `grf` spreads the 4 `GameObject -> GO` and 3 `BG -> cameraBG` edges into distinct, traceable parallel lanes with planar nesting; Mermaid's smooth splines compress them into near-overlapping thick black bundles that are hard to trace individually.
- **Readable edge labels (`04_ragflow_syncer`, `01_otel_demo_ja`):** Mermaid stacks opaque gray edge-label boxes directly on top of each other near `Scheduler` (`startup ListScheduledTasks`, `RecoverRunning`, `SubscribeSyncerTasks`); `grf`'s collision-aware label placer offsets labels clear of nodes and other labels.
- **Balanced aspect ratio on wide/cyclic charts (`04_ragflow_syncer`, `12_riscv32i_core`, `14_kestrel_monitoring`, `19_hitcon_badge_menu`):** `grf` achieves aspect ratios of 2.6–3.7 where Mermaid produces 6.7–8.2:1 horizontal ribbons, and `grf` uses **39–49% less canvas area** on `12_riscv32i_core` and `17_nacos_agent_endpoints`.
- **Larger, legible CJK typography at default zoom (`16_velora`, `17_nacos`, `18_scanseq2`):** `grf`'s embedded 16 px metrics keep Chinese compounds intact (`地址、商品和优惠券`), whereas Mermaid wraps mid-word (`优惠` / `券`, `限` / `度`).
- **More compact flat DAGs (`05_rustc_opaque_types`, `08_argo_workflows_tracing`, `18_scanseq2`, `19_hitcon_badge_menu`):** `grf` uses 15–37% less canvas area while matching or nearly matching crossing counts (`08_argo`: 39 vs 36).

### Where `mermaid-cli` (Dagre) still looks better
- **Dense cyclic multi-cluster graphs (`04_ragflow_syncer`, `12_riscv32i_core`):** Dagre achieves **0 and 2** SVG crossings vs `grf`'s **102 and 45**. Dagre's compound border-dummy crossing minimization and arbitrary-side port assignment route inter-cluster cycles without forcing all edges through upstream/downstream cluster faces.
- **Tighter global rank/cross compaction on sparse trees (`06_doris_parquet_scan`, `07_k8s_authorization`):** Mermaid's 14 px font and smaller default padding yield ~50% smaller canvases; `grf`'s diamond sizing (`2×` text width + height slack) is roomier than Dagre's.
- **Smoother curve aesthetics:** Mermaid's basis/rounded splines have fewer visible corners on long bypass edges than `grf`'s 8 px rounded orthogonal polylines.

### Honest Remaining Gaps
1. **Compound crossing minimization:** `grf` contracts each subgraph to a single vertex during parent-scope ordering; full compound border-dummy ordering (as in Dagre) is needed to approach 0–2 crossings on `04_ragflow_syncer` and `12_riscv32i_core`.
2. **Arbitrary-side node ports:** `grf` primarily uses upstream/downstream shape faces plus outer-ring cycle lanes; true port-side assignment would reduce detours on dense bipartite fan-outs (`08_argo`).
3. **Extended Mermaid features:** `flowchart-elk`, markdown string labels, interactive `click` links in SVG output, full `themeVariables` palettes, and rare CJK ideographs outside the embedded subset (requires `--font`) remain future work.
4. **Label corridor reservation:** `place_edge_label` places labels after routing; reserving label corridors during rank-gap sizing would eliminate residual `edge_label_overlap` warnings on very dense charts.

---

## 8. Reproducing the Benchmark

```sh
# 1. Build, test, lint, and verify binary size (< 2,000,000 bytes)
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
wc -c < target/release/grf   # 1,992,256 bytes

# 2. Install mermaid-cli baseline (gitignored benches/mmdc/)
cd benches/mmdc && npm init -y && PUPPETEER_SKIP_DOWNLOAD=true npm install @mermaid-js/mermaid-cli && cd ../..

# 3. Full end-to-end benchmark (build + timing + RSS + crossings + batch + gallery + composites)
#    On macOS laptops, prefix with `caffeinate -i` to prevent system sleep from freezing Chrome CDP.
caffeinate -i python3 benches/run_benchmark.py

# 4. Optional: re-render only untimed PNG pairs and update compatibility counts
caffeinate -i python3 benches/run_benchmark.py --refresh-pngs
```
