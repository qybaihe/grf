---
name: grf
description: Deterministic pure-Rust Mermaid flowchart renderer, WCAG + geometry linter, and semantics-preserving autofixer. Use when rendering, fixing, or auditing Mermaid flowcharts/graphs (SVG/PNG, 22 built-in themes, CJK support, crossing-free layout) locally without headless Chrome or mermaid-cli.
---

# grf — Deterministic Mermaid Flowchart Engine

Use `grf` whenever you write, render, or repair a Mermaid **flowchart** (`flowchart TD|TB|LR|RL|BT` or `graph ...`). It replaces heavyweight headless-browser `mmdc` with a `< 2 MB` pure-Rust binary: deterministic Sugiyama layout, embedded Latin + CJK fonts, WCAG 2.x contrast checks, geometry lint, and verified `--autofix` that never alters nodes, labels, or directed edges.

## Self-Bootstrap (If `grf` Is Not on `PATH`)

1. Check `"$HOME/.local/bin/grf" --version` first.
2. If absent, install the SHA-256 verified binary and configure MCP + Skill in one shot:
   - **macOS / Linux**:
     ```sh
     curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup
     ```
   - **Windows (PowerShell)**:
     ```powershell
     $env:GRF_SETUP_ARGS="--setup"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex
     ```
3. Verify immediately: `grf doctor --verify-handshake`.

## High-Aesthetic Workflow (Lint -> Autofix -> Render)

1. **Pick an intentional theme** (22 canonical presets via `grf themes`):
   - **Editorial & Minimal**: `editorial` (warm paper, crisp ink — best default for docs), `zinc-light`, `zinc-dark`, `graphite`, `enterprise`, `default` (legacy Mermaid lavender).
   - **Developer IDE**: `tokyo-night`, `catppuccin-mocha`, `github-dark`, `dracula`, `nord`, `one-dark`, `solarized-light`, `solarized-dark`, `monokai`, `gruvbox-dark`.
   - **Material & Sketch**: `sketch` / `sketch-dark` (hand-drawn strokes), `blueprint`, `terminal`.
   - **CJK / Chinese**: `cjk-editorial`, `cjk-ink` (generous CJK line-height and ink-wash palette; embedded Noto Sans SC common-2500 font works offline).
2. **Lint** the source (`grf lint diagram.mmd --format json`) or call `grf_lint`.
3. **Autofix** until clean (`grf lint diagram.mmd --autofix -o diagram.fixed.mmd`) or call `grf_autofix`. Every candidate fix is re-parsed, re-laid-out, re-linted, and accepted **only** if the semantic guard proves identical nodes, labels, and directed edges with no metric regressions.
4. **Render** (`grf render diagram.fixed.mmd --theme editorial -o diagram.svg` or `--format png --scale 2`).

## Writing Clean Mermaid Flowcharts

- **Group with `subgraph`**: give every cluster an explicit ID and quoted title (`subgraph IN["1. Ingest"] ... end`). Connect specific nodes across clusters rather than drawing every arrow to cluster boxes.
- **Wrap long and CJK labels with `<br/>`**: keep lines under ~24 Latin characters or ~12 CJK characters (`A["用户登录<br/>验证凭证"]`). Prefer `<br/>` over raw newlines inside quoted labels.
- **Use semantic shapes**: `([Start])` stadium for terminals, `{Decision?}` diamond for branches, `[(Database)]` cylinder for storage, `[[Subroutine]]` for subprocesses.
- **NEVER use `~~~` invisible edges to game spacing**: `grf`'s semantic guard flags hidden visible edges (`~~~`) as metric gaming. Use real edges, `direction`, or `grf --autofix` instead.
- **Avoid extreme aspect ratios and long linear chains**: prefer balanced `LR` vs `TB`; let `grf_autofix` fold deep chains or switch direction safely.

## CLI Fast Path

```sh
grf themes
grf lint flow.mmd --format json
grf lint flow.mmd --autofix -o flow.fixed.mmd --theme editorial
grf render flow.fixed.mmd --theme editorial -o flow.svg
grf render flow.mmd --theme cjk-ink --format png --scale 2 -o flow.png
```

## MCP Tools (`grf mcp`)

When connected via MCP, prefer these 4 structured tools directly:
- `grf_render(mermaid, theme?, format?, scale?, autofix?)` — Render deterministic `svg` text or `png_base64` image content plus lint summary. Default `theme` is `"default"` (or the diagram's `%%{init}%%` theme); pass `"editorial"`, `"sketch"`, or `"cjk-ink"` for high-aesthetic output.
- `grf_lint(mermaid, theme?)` — Structured JSON report covering `node_overlap`, `text_overflow`, `edge_crossing`, `edge_label_overlap`, `aspect_ratio`, `low_contrast` (WCAG), and actionable `fix` hints.
- `grf_autofix(mermaid, theme?)` — Semantics-preserving verified autofix; returns fixed Mermaid source, applied fixes, and before/after lint summaries.
- `grf_themes()` — All 22 canonical themes grouped by family with aliases and WCAG contrast ratios.
- Resource `grf://skill/SKILL.md` — This playbook via `resources/read`.
