#!/usr/bin/env python3
"""Generate grf README visual assets and the zero-build showcase website.

Every diagram embedded in the composites is rendered by the real release binary
(`target/release/grf`). Requires only the Python 3 standard library.

Usage:
    cargo build --release
    python3 scripts/render_readme_assets.py            # docs/assets/*
    python3 scripts/render_readme_assets.py --website  # also website/index.html
"""

from __future__ import annotations

import argparse
import html
import json
import pathlib
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import render_logo

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "grf"
ASSETS = ROOT / "docs" / "assets"

ACCENT = "#bf4520"
ACCENT_BRIGHT = "#e86a43"
INK = "#242d40"
SLATE = "#4f5d75"

# Helvetica-Bold AFM advance widths (per 1000 units) for dependency-free badge sizing.
AFM_BOLD = {
    " ": 278, "!": 333, '"': 474, "#": 556, "$": 556, "%": 889, "&": 722, "'": 238,
    "(": 333, ")": 333, "*": 389, "+": 584, ",": 278, "-": 333, ".": 278, "/": 278,
    "0": 556, "1": 556, "2": 556, "3": 556, "4": 556, "5": 556, "6": 556, "7": 556,
    "8": 556, "9": 556, ":": 333, ";": 333, "<": 584, "=": 584, ">": 584, "?": 611,
    "@": 975, "A": 722, "B": 722, "C": 722, "D": 722, "E": 667, "F": 611, "G": 778,
    "H": 722, "I": 278, "J": 556, "K": 722, "L": 611, "M": 833, "N": 722, "O": 778,
    "P": 667, "Q": 778, "R": 722, "S": 667, "T": 611, "U": 722, "V": 667, "W": 944,
    "X": 667, "Y": 667, "Z": 611, "[": 333, "\\": 278, "]": 333, "^": 584, "_": 556,
    "`": 333, "a": 556, "b": 611, "c": 556, "d": 611, "e": 556, "f": 333, "g": 611,
    "h": 611, "i": 278, "j": 278, "k": 556, "l": 278, "m": 889, "n": 611, "o": 611,
    "p": 611, "q": 611, "r": 389, "s": 556, "t": 333, "u": 611, "v": 556, "w": 778,
    "x": 556, "y": 556, "z": 500,
}


def text_width(text: str, size: float = 10.0, tracking: float = 1.0) -> float:
    total = 0.0
    for ch in text:
        if ch in AFM_BOLD:
            total += AFM_BOLD[ch] / 1000.0 * size
        elif ord(ch) > 0x2000:
            total += size * 0.72
        else:
            total += size * 0.6
    total += max(0, len(text) - 1) * tracking
    return total


def ensure_binary() -> None:
    if not BIN.exists():
        subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)


def run_grf(args: list[str], check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run([str(BIN), *args], cwd=ROOT, check=check, text=True, capture_output=True)


def render_svg(src: pathlib.Path, theme: str, extra: list[str] | None = None) -> str:
    with tempfile.NamedTemporaryFile(suffix=".svg", delete=False) as tmp:
        out = pathlib.Path(tmp.name)
    try:
        cmd = ["render", str(src), "--theme", theme, "-o", str(out)]
        if extra:
            cmd.extend(extra)
        proc = run_grf(cmd, check=False)
        if proc.returncode not in (0, 1):
            raise RuntimeError(f"grf render failed for {src} ({theme}):\n{proc.stderr}")
        return out.read_text(encoding="utf-8")
    finally:
        out.unlink(missing_ok=True)


def render_mermaid_text(mermaid: str, theme: str) -> str:
    with tempfile.NamedTemporaryFile("w", suffix=".mmd", encoding="utf-8", delete=False) as tmp:
        tmp.write(mermaid)
        src = pathlib.Path(tmp.name)
    try:
        return render_svg(src, theme)
    finally:
        src.unlink(missing_ok=True)


def lint_json(src: pathlib.Path, theme: str = "editorial") -> dict:
    proc = run_grf(["lint", str(src), "--theme", theme, "--format", "json"], check=False)
    if proc.returncode == 2:
        raise RuntimeError(f"grf lint failed for {src}:\n{proc.stderr}")
    return json.loads(proc.stdout)


def parse_svg_dims(svg: str) -> tuple[float, float]:
    m = re.search(r'viewBox="([\d.\-]+)\s+([\d.\-]+)\s+([\d.\-]+)\s+([\d.\-]+)"', svg)
    if m:
        return float(m.group(3)), float(m.group(4))
    w = float(re.search(r'width="([\d.]+)"', svg).group(1))
    h = float(re.search(r'height="([\d.]+)"', svg).group(1))
    return w, h


def inner_svg(svg: str) -> str:
    start = svg.index(">") + 1
    end = svg.rindex("</svg>")
    return svg[start:end].strip()


def strip_root_rect(svg_inner: str) -> str:
    return re.sub(r'^\s*<rect width="100%" height="100%" fill="[^"]+"/>\s*', "", svg_inner, count=1)


def nested_grf_svg(svg: str, x: float, y: float, w: float, h: float, pad_bg: str | None = None,
                   rx: float = 0, clip_id: str | None = None) -> str:
    """Embed a real grf SVG scaled to fit (x, y, w, h) with its authentic theme canvas."""
    vw, vh = parse_svg_dims(svg)
    scale = min(w / vw, h / vh)
    dw, dh = vw * scale, vh * scale
    ox = x + (w - dw) / 2
    oy = y + (h - dh) / 2
    m = re.search(r'<rect width="100%" height="100%" fill="([^"]+)"/>', svg)
    bg = m.group(1) if m else "#ffffff"
    parts = []
    if clip_id:
        parts.append(f'<defs><clipPath id="{clip_id}"><rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="{rx}"/></clipPath></defs>')
        parts.append(f'<g clip-path="url(#{clip_id})">')
    if pad_bg:
        parts.append(f'<rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="{rx}" fill="{pad_bg}"/>')
    parts.append(
        f'<svg x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" '
        f'viewBox="0 0 {vw:g} {vh:g}" preserveAspectRatio="xMidYMid meet">'
        f'{inner_svg(svg)}</svg>'
    )
    if clip_id:
        parts.append("</g>")
    return "\n".join(parts)


# ---------------------------------------------------------------------------
# Logo & badges
# ---------------------------------------------------------------------------

def write_logo() -> None:
    """Delegate all logo*.svg, favicon.svg, and social-preview.svg to render_logo.py."""
    render_logo.main()


def badge_svg(label: str, value: str, value_bg: str = "#dce4f5", value_fg: str = "#242d40") -> str:
    pad = 11.0
    lw = round(text_width(label, 10.0, 1.0) + 2 * pad + 2)
    vw = round(text_width(value, 10.0, 0.6) + 2 * pad + 4)
    total = lw + vw
    title = html.escape(f"{label} {value}")
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total} 28" width="{total}" height="28" role="img" aria-labelledby="title desc">
  <title id="title">{title}</title>
  <desc id="desc">{title}</desc>

  <path fill="{INK}" d="M0 0h{lw}v28H0Z"/>
  <path fill="{value_bg}" d="M{lw} 0h{vw}v28H{lw}Z"/>
  <g font-family="system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif" font-size="10" font-weight="750" text-anchor="middle">
    <text x="{lw / 2:.1f}" y="18" fill="#fff" letter-spacing="1">{html.escape(label)}</text>
    <text x="{lw + vw / 2:.1f}" y="18" fill="{value_fg}" letter-spacing="0.6">{html.escape(value)}</text>
  </g>
</svg>
"""


def write_badges() -> None:
    badges = {
        "badge-release.svg": badge_svg("RELEASE", "v0.1.0", ACCENT, "#ffffff"),
        "badge-engine.svg": badge_svg("ENGINE", "Pure Rust · < 2 MB"),
        "badge-themes.svg": badge_svg("THEMES", "22 WCAG AA"),
        "badge-agents.svg": badge_svg("AGENTS", "CLI + WASM + MCP + Skill"),
        "badge-license.svg": badge_svg("LICENSE", "MIT OR Apache-2.0"),
    }
    for name, content in badges.items():
        (ASSETS / name).write_text(content, encoding="utf-8")


# ---------------------------------------------------------------------------
# Pipeline diagram rendered by grf itself
# ---------------------------------------------------------------------------

PIPELINE_MMD = """flowchart TB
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
"""


def write_pipeline() -> None:
    mmd_path = ASSETS / "pipeline.mmd"
    mmd_path.write_text(PIPELINE_MMD, encoding="utf-8")
    svg = render_svg(mmd_path, "editorial")
    (ASSETS / "pipeline.svg").write_text(svg, encoding="utf-8")
    report = lint_json(mmd_path, "editorial")
    print(f"pipeline.svg lint: errors={report['summary']['errors']} "
          f"warnings={report['summary']['warnings']} infos={report['summary']['infos']} "
          f"crossings={report['summary']['total_edge_crossings']}")


# ---------------------------------------------------------------------------
# Animated hero showcase (editorial -> sketch -> tokyo-night -> cjk-ink)
# ---------------------------------------------------------------------------

HERO_THEMES = [
    ("editorial", "Swiss Editorial", "Hairline ink, warm paper & a single burnt-tangerine accent", "WCAG AA · 6.7:1 text"),
    ("sketch", "Hand-Drawn Sketch", "Deterministic SplitMix64 strokes & soft pastel marker fills", "Native == WASM bytes"),
    ("tokyo-night", "Tokyo Night", "Two-color Theme::from_bg_fg derivation with WCAG floor", "WCAG AA · auto contrast"),
    ("cjk-ink", "CJK Ink Wash", "Rice paper, brush-like strokes & word-aware CJK wrapping", "Embedded OFL CJK"),
]


def write_hero() -> None:
    src = ROOT / "examples" / "themes" / "shape_showcase.mmd"
    W, H = 1200, 660
    layers = []
    tabs = []
    captions = []

    for idx, (theme, title, desc, badge) in enumerate(HERO_THEMES):
        svg = render_svg(src, theme, ["--seed", "42"])
        vw, vh = parse_svg_dims(svg)
        # Stage: x=36..1164 (1128 wide), y=122..548 (426 tall)
        stage_x, stage_y, stage_w, stage_h = 36, 122, 1128, 426
        scale = min(stage_w / vw, stage_h / vh)
        dw, dh = vw * scale, vh * scale
        ox = stage_x + (stage_w - dw) / 2
        oy = stage_y + (stage_h - dh) / 2
        m = re.search(r'<rect width="100%" height="100%" fill="([^"]+)"/>', svg)
        bg = m.group(1) if m else "#ffffff"
        is_dark = theme == "tokyo-night"
        border = "#2f3550" if is_dark else ("#d8d2c4" if theme == "cjk-ink" else "#d6dae2")
        layers.append(f"""    <g class="slide slide-{idx}">
      <rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="14" fill="{bg}" stroke="{border}" stroke-width="1.5"/>
      <svg x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" viewBox="0 0 {vw:g} {vh:g}" preserveAspectRatio="xMidYMid meet">
{strip_root_rect(inner_svg(svg))}
      </svg>
    </g>""")
        tx = 36 + idx * 192
        tabs.append(f"""    <g class="tab tab-{idx}">
      <rect class="tab-bg" x="{tx}" y="74" width="180" height="30" rx="15"/>
      <circle class="tab-dot" cx="{tx + 17}" cy="89" r="4"/>
      <text class="tab-label" x="{tx + 29}" y="93">{html.escape(theme)}</text>
    </g>""")
        captions.append(f"""    <g class="caption caption-{idx}">
      <text x="38" y="590" class="cap-title">{html.escape(title)}</text>
      <text x="38" y="613" class="cap-desc">{html.escape(desc)}</text>
      <rect x="938" y="574" width="224" height="30" rx="15" class="pill-bg"/>
      <text x="1050" y="594" text-anchor="middle" class="pill-text">{html.escape(badge)}</text>
    </g>""")

    css = """
    :root {
      --card: #f7f7f5;
      --card-edge: #d8dce3;
      --ink: #202634;
      --muted: #556074;
      --tab-bg: #e8eaef;
      --tab-active: #242d40;
      --tab-active-fg: #ffffff;
      --tab-idle-fg: #4f5d75;
      --accent: #bf4520;
      --dot-active: #bf4520;
      --pill-bg: rgba(191, 69, 32, 0.10);
      --pill-fg: #9c3516;
      --track: #e2e5eb;
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --card: #141822;
        --card-edge: #2a3244;
        --ink: #eef2fa;
        --muted: #9aa7bf;
        --tab-bg: #1d2331;
        --tab-active: #e86a43;
        --tab-active-fg: #141822;
        --tab-idle-fg: #a4b0c6;
        --accent: #e86a43;
        --dot-active: #141822;
        --pill-bg: rgba(232, 106, 67, 0.15);
        --pill-fg: #f49a7d;
        --track: #252c3c;
      }
    }
    text { font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .head { fill: var(--ink); font-size: 21px; font-weight: 750; letter-spacing: -0.3px; }
    .sub { fill: var(--muted); font-size: 13px; font-weight: 500; }
    .stat { fill: var(--accent); font-size: 13px; font-weight: 700; }
    .tab-bg { fill: var(--tab-bg); }
    .tab-label { fill: var(--tab-idle-fg); font-size: 12.5px; font-weight: 650; }
    .tab-dot { fill: var(--tab-idle-fg); opacity: 0.55; }
    .tab-0 .tab-bg { fill: var(--tab-active); }
    .tab-0 .tab-label { fill: var(--tab-active-fg); }
    .tab-0 .tab-dot { fill: var(--dot-active); opacity: 1; }
    .cap-title { fill: var(--ink); font-size: 15px; font-weight: 700; }
    .cap-desc { fill: var(--muted); font-size: 13px; }
    .pill-bg { fill: var(--pill-bg); }
    .pill-text { fill: var(--pill-fg); font-size: 12px; font-weight: 700; }
    .slide-1, .slide-2, .slide-3, .caption-1, .caption-2, .caption-3 { opacity: 0; }
    .progress-fill { fill: var(--accent); transform-origin: 36px 646px; transform: scaleX(0); }
    @media (prefers-reduced-motion: no-preference) {
      .slide-0 { animation: s0 16s infinite ease-in-out; }
      .slide-1 { animation: s1 16s infinite ease-in-out; }
      .slide-2 { animation: s2 16s infinite ease-in-out; }
      .slide-3 { animation: s3 16s infinite ease-in-out; }
      .caption-0 { animation: s0 16s infinite ease-in-out; }
      .caption-1 { animation: s1 16s infinite ease-in-out; }
      .caption-2 { animation: s2 16s infinite ease-in-out; }
      .caption-3 { animation: s3 16s infinite ease-in-out; }
      .tab-0 .tab-bg { animation: tb0 16s infinite; }
      .tab-1 .tab-bg { animation: tb1 16s infinite; }
      .tab-2 .tab-bg { animation: tb2 16s infinite; }
      .tab-3 .tab-bg { animation: tb3 16s infinite; }
      .tab-0 .tab-label { animation: tl0 16s infinite; }
      .tab-1 .tab-label { animation: tl1 16s infinite; }
      .tab-2 .tab-label { animation: tl2 16s infinite; }
      .tab-3 .tab-label { animation: tl3 16s infinite; }
      .tab-0 .tab-dot { animation: td0 16s infinite; }
      .tab-1 .tab-dot { animation: td1 16s infinite; }
      .tab-2 .tab-dot { animation: td2 16s infinite; }
      .tab-3 .tab-dot { animation: td3 16s infinite; }
      .progress-fill { animation: prog 16s infinite linear; }
    }
    @keyframes s0 { 0%, 21% { opacity: 1; } 25%, 96% { opacity: 0; } 100% { opacity: 1; } }
    @keyframes s1 { 0%, 21% { opacity: 0; } 25%, 46% { opacity: 1; } 50%, 100% { opacity: 0; } }
    @keyframes s2 { 0%, 46% { opacity: 0; } 50%, 71% { opacity: 1; } 75%, 100% { opacity: 0; } }
    @keyframes s3 { 0%, 71% { opacity: 0; } 75%, 96% { opacity: 1; } 100% { opacity: 0; } }
    @keyframes tb0 { 0%, 22%, 99%, 100% { fill: var(--tab-active); } 25%, 96% { fill: var(--tab-bg); } }
    @keyframes tb1 { 0%, 22%, 49%, 100% { fill: var(--tab-bg); } 25%, 46% { fill: var(--tab-active); } }
    @keyframes tb2 { 0%, 47%, 74%, 100% { fill: var(--tab-bg); } 50%, 71% { fill: var(--tab-active); } }
    @keyframes tb3 { 0%, 72%, 99%, 100% { fill: var(--tab-bg); } 75%, 96% { fill: var(--tab-active); } }
    @keyframes tl0 { 0%, 22%, 99%, 100% { fill: var(--tab-active-fg); } 25%, 96% { fill: var(--tab-idle-fg); } }
    @keyframes tl1 { 0%, 22%, 49%, 100% { fill: var(--tab-idle-fg); } 25%, 46% { fill: var(--tab-active-fg); } }
    @keyframes tl2 { 0%, 47%, 74%, 100% { fill: var(--tab-idle-fg); } 50%, 71% { fill: var(--tab-active-fg); } }
    @keyframes tl3 { 0%, 72%, 99%, 100% { fill: var(--tab-idle-fg); } 75%, 96% { fill: var(--tab-active-fg); } }
    @keyframes td0 { 0%, 22%, 99%, 100% { fill: var(--dot-active); opacity: 1; } 25%, 96% { fill: var(--tab-idle-fg); opacity: .55; } }
    @keyframes td1 { 0%, 22%, 49%, 100% { fill: var(--tab-idle-fg); opacity: .55; } 25%, 46% { fill: var(--dot-active); opacity: 1; } }
    @keyframes td2 { 0%, 47%, 74%, 100% { fill: var(--tab-idle-fg); opacity: .55; } 50%, 71% { fill: var(--dot-active); opacity: 1; } }
    @keyframes td3 { 0%, 72%, 99%, 100% { fill: var(--tab-idle-fg); opacity: .55; } 75%, 96% { fill: var(--dot-active); opacity: 1; } }
    @keyframes prog { 0% { transform: scaleX(0); } 100% { transform: scaleX(1); } }
    """

    doc = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title desc">
  <title id="title">grf — One Mermaid source, 22 deterministic WCAG AA themes</title>
  <desc id="desc">Animated showcase cycling the same flowchart rendered by grf through editorial, sketch, tokyo-night, and cjk-ink presets.</desc>
  <style>{css}</style>
  <rect x="1" y="1" width="{W - 2}" height="{H - 2}" rx="20" fill="var(--card)" stroke="var(--card-edge)" stroke-width="1.5"/>
  <text x="36" y="45" class="head">Same Mermaid source. 22 deterministic themes. Zero Chromium.</text>
  <text x="1164" y="44" text-anchor="end" class="stat mono">grf render flow.mmd --theme &lt;name&gt;</text>
  <g>{''.join(tabs)}</g>
  <g>{''.join(layers)}</g>
  <g>{''.join(captions)}</g>
  <rect x="36" y="643" width="1128" height="4" rx="2" fill="var(--track)"/>
  <rect x="36" y="643" width="1128" height="4" rx="2" class="progress-fill"/>
</svg>
"""
    (ASSETS / "grf-hero-showcase.svg").write_text(doc, encoding="utf-8")


# ---------------------------------------------------------------------------
# 4-family theme grid
# ---------------------------------------------------------------------------

def write_theme_grid() -> None:
    W, H = 1200, 920
    cards = [
        {
            "family": "1 · Editorial & Minimal",
            "count": "6 presets",
            "template": "examples/themes/shape_showcase.mmd",
            "theme": "editorial",
            "note": "Swiss paper & ink, Notion/Linear neutrals, print grayscale, semantic pastels",
            "chips": ["default", "editorial", "zinc-light", "zinc-dark", "graphite", "enterprise"],
        },
        {
            "family": "2 · Developer IDE",
            "count": "10 presets",
            "template": "examples/themes/cjk_order_architecture.mmd",
            "theme": "tokyo-night",
            "note": "Two-color Theme::from_bg_fg derivation with automatic WCAG AA floor",
            "chips": ["github-light", "github-dark", "tokyo-night", "tokyo-night-storm", "catppuccin-mocha",
                      "catppuccin-latte", "nord", "dracula", "solarized-light", "solarized-dark"],
        },
        {
            "family": "3 · Material & Sketch",
            "count": "4 presets",
            "template": "examples/themes/decision_tree.mmd",
            "theme": "sketch",
            "note": "Deterministic hand-drawn strokes, chalkboard, engineering blueprint & D2 terminal",
            "chips": ["sketch", "sketch-dark", "blueprint", "terminal"],
        },
        {
            "family": "4 · CJK / Chinese",
            "count": "2 presets",
            "template": "examples/themes/cjk_approval_flow.mmd",
            "theme": "cjk-ink",
            "note": "Word-aware CJK line breaking, generous 1.52×–1.58× leading, rice-paper ink wash",
            "chips": ["cjk-editorial", "cjk-ink"],
        },
    ]

    parts = []
    cw, ch = 556, 370
    positions = [(28, 92), (616, 92), (28, 484), (616, 484)]
    for idx, (card, (x, y)) in enumerate(zip(cards, positions)):
        svg = render_svg(ROOT / card["template"], card["theme"], ["--seed", "42"])
        vw, vh = parse_svg_dims(svg)
        stage_w, stage_h = cw - 32, 208
        scale = min(stage_w / vw, stage_h / vh)
        dw, dh = vw * scale, vh * scale
        ox = x + 16 + (stage_w - dw) / 2
        oy = y + 72 + (stage_h - dh) / 2
        m = re.search(r'<rect width="100%" height="100%" fill="([^"]+)"/>', svg)
        bg = m.group(1) if m else "#ffffff"
        clip = f"tg-clip-{idx}"
        chips = card['chips']
        max_chip_w = cw - 44
        chip_lines: list[str] = []
        cur = ""
        for chip in chips:
            cand = chip if not cur else f"{cur} · {chip}"
            if cur and len(cand) * 7.05 > max_chip_w:
                chip_lines.append(cur)
                cur = chip
            else:
                cur = cand
        if cur:
            chip_lines.append(cur)
        chips_svg = "\n".join(
            f'    <text x="{x + 20}" y="{y + 304 + li * 16}" class="chips">{html.escape(line)}</text>'
            for li, line in enumerate(chip_lines)
        )
        parts.append(f"""  <g>
    <rect x="{x}" y="{y}" width="{cw}" height="{ch}" rx="16" fill="var(--panel)" stroke="var(--panel-edge)" stroke-width="1.5"/>
    <text x="{x + 20}" y="{y + 31}" class="fam">{html.escape(card['family'])}</text>
    <text x="{x + cw - 20}" y="{y + 31}" text-anchor="end" class="count">{html.escape(card['count'])} · WCAG AA</text>
    <text x="{x + 20}" y="{y + 53}" class="note">{html.escape(card['note'])}</text>
    <defs><clipPath id="{clip}"><rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="10"/></clipPath></defs>
    <rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="10" fill="{bg}" stroke="var(--panel-edge)"/>
    <g clip-path="url(#{clip})">
      <svg x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" viewBox="0 0 {vw:g} {vh:g}" preserveAspectRatio="xMidYMid meet">
{strip_root_rect(inner_svg(svg))}
      </svg>
    </g>
{chips_svg}
    <text x="{x + 20}" y="{y + 356}" class="cmd">grf render {card['template'].split('/')[-1]} --theme {card['theme']}</text>
  </g>""")

    css = """
    :root {
      --bg: #f7f7f5; --panel: #ffffff; --panel-edge: #d8dce3;
      --ink: #202634; --muted: #556074; --accent: #bf4520; --chip: #3e4a61;
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --bg: #141822; --panel: #1b2130; --panel-edge: #2d364a;
        --ink: #eef2fa; --muted: #9aa7bf; --accent: #f08a68; --chip: #b7c3da;
      }
    }
    text { font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .head { fill: var(--ink); font-size: 24px; font-weight: 780; letter-spacing: -0.4px; }
    .sub { fill: var(--muted); font-size: 14px; }
    .fam { fill: var(--ink); font-size: 17px; font-weight: 750; }
    .count { fill: var(--accent); font-size: 12.5px; font-weight: 700; }
    .note { fill: var(--muted); font-size: 12.5px; }
    .chips { fill: var(--chip); font-size: 11.5px; font-weight: 600; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .cmd { fill: var(--muted); font-size: 11.5px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    """
    doc = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title desc">
  <title id="title">grf Theme Gallery — 4 families, 22 WCAG AA presets</title>
  <desc id="desc">Four real grf-rendered flowcharts representing Editorial &amp; Minimal, Developer IDE, Material &amp; Sketch, and CJK / Chinese theme families.</desc>
  <style>{css}</style>
  <rect width="{W}" height="{H}" rx="20" fill="var(--bg)"/>
  <text x="28" y="42" class="head">22 Designer-Grade Presets · 4 Families · All WCAG 2.x AA Verified</text>
  <text x="28" y="68" class="sub">Every preset guarantees ≥ 4.5:1 text contrast and ≥ 3.0:1 border/connector contrast. Hand-drawn strokes are byte-identical on Native &amp; WASM.</text>
{''.join(parts)}
</svg>
"""
    (ASSETS / "theme-grid.svg").write_text(doc, encoding="utf-8")


# ---------------------------------------------------------------------------
# Benchmark comparison vs mermaid-cli (real numbers from benches/RESULTS.md)
# ---------------------------------------------------------------------------

def write_benchmark() -> None:
    W, H = 1200, 740

    def bar_row(x: int, y: int, w: int, label: str, value: str, frac: float, kind: str) -> str:
        bw = max(8, round(w * max(0.0, min(1.0, frac))))
        cls = {"bad": "bar-bad", "good": "bar-good", "neutral": "bar-neutral"}[kind]
        lbl_cls = "lbl-good" if kind == "good" else "lbl"
        return f"""    <text x="{x}" y="{y}" class="{lbl_cls}">{html.escape(label)}</text>
    <text x="{x + w}" y="{y}" text-anchor="end" class="val {cls}-txt">{html.escape(value)}</text>
    <rect x="{x}" y="{y + 9}" width="{w}" height="14" rx="7" fill="var(--track)"/>
    <rect x="{x}" y="{y + 9}" width="{bw}" height="14" rx="7" class="{cls}"/>"""

    def card(x: int, y: int, w: int, h: int, title: str, badge: str, rows: str, foot: str) -> str:
        bw = round(text_width(badge, 11.5, 0.2) + 24)
        return f"""  <g>
    <rect x="{x}" y="{y}" width="{w}" height="{h}" rx="16" fill="var(--panel)" stroke="var(--panel-edge)" stroke-width="1.5"/>
    <text x="{x + 20}" y="{y + 32}" class="ctitle">{html.escape(title)}</text>
    <rect x="{x + w - bw - 18}" y="{y + 13}" width="{bw}" height="25" rx="12.5" class="pill-bg"/>
    <text x="{x + w - bw / 2 - 18}" y="{y + 30}" text-anchor="middle" class="pill-txt">{html.escape(badge)}</text>
{rows}
    <text x="{x + 20}" y="{y + h - 18}" class="foot">{html.escape(foot)}</text>
  </g>"""

    # Row 1: 3 cards (width 368, gap 20)
    r1_y, r1_h = 96, 286
    c1_rows = "\n".join([
        bar_row(48, r1_y + 76, 328, "mermaid-cli (Chromium 159)", "1,283.12 ms", 1.0, "bad"),
        bar_row(48, r1_y + 142, 328, "grf (pure Rust)", "6.64 ms", 0.008, "good"),
        f'    <text x="48" y="{r1_y + 208}" class="big mono">188.5× faster</text>',
    ])
    c2_rows = "\n".join([
        bar_row(436, r1_y + 76, 328, "mermaid-cli (node_modules + launcher)", "379.40 MB", 1.0, "bad"),
        bar_row(436, r1_y + 142, 328, "grf (macOS arm64, stripped + CJK)", "1.70 MB", 1698816 / 379395065, "good"),
        f'    <text x="436" y="{r1_y + 208}" class="big mono">192–223× smaller</text>',
    ])
    c3_rows = "\n".join([
        bar_row(824, r1_y + 76, 328, "mermaid-cli (Node + Chrome tree)", "245.72 MB", 1.0, "bad"),
        bar_row(824, r1_y + 142, 328, "grf (zero-GPU CPU)", "5.08 MB", 0.021, "good"),
        f'    <text x="824" y="{r1_y + 208}" class="big mono">48.4× lower</text>',
    ])

    # Row 2: 2 cards (width 568, gap 20)
    r2_y, r2_h = 402, 292
    c4_rows = "\n".join([
        bar_row(48, r2_y + 78, 528, "grf Phase 1B (baseline)", "298 crossings", 1.0, "bad"),
        bar_row(48, r2_y + 140, 528, "grf Phase 2 (compound + perimeter ports)", "60 crossings", 60 / 298, "good"),
        bar_row(48, r2_y + 202, 528, "mermaid-cli (Dagre)", "54 crossings", 54 / 298, "neutral"),
    ])
    c5_rows = "\n".join([
        bar_row(636, r2_y + 78, 528, "grf lint --autofix (semantics guard)", "15 / 15 passed", 1.0, "good"),
        bar_row(636, r2_y + 140, 528, "grf native or autofixed to 0 issues", "14 / 15 clean", 14 / 15, "good"),
        f'    <text x="636" y="{r2_y + 210}" class="lbl">mermaid-cli</text>',
        f'    <text x="1164" y="{r2_y + 210}" text-anchor="end" class="val bar-bad-txt">No lint or autofix engine</text>',
    ])

    css = """
    :root {
      --bg: #f7f7f5; --panel: #ffffff; --panel-edge: #d8dce3; --track: #ebedf2;
      --ink: #202634; --muted: #556074; --accent: #bf4520;
      --good: #1f7a4c; --good-txt: #17623b; --bad: #c43d3d; --bad-txt: #b03030; --neutral: #5b6b84;
      --pill-bg: rgba(31, 122, 76, 0.11); --pill-txt: #17623b;
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --bg: #141822; --panel: #1b2130; --panel-edge: #2d364a; --track: #252d3e;
        --ink: #eef2fa; --muted: #9aa7bf; --accent: #f08a68;
        --good: #34d399; --good-txt: #4ade80; --bad: #f87171; --bad-txt: #fca5a5; --neutral: #7c8fb0;
        --pill-bg: rgba(52, 211, 153, 0.13); --pill-txt: #4ade80;
      }
    }
    text { font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .head { fill: var(--ink); font-size: 24px; font-weight: 780; letter-spacing: -0.4px; }
    .sub { fill: var(--muted); font-size: 13.5px; }
    .ctitle { fill: var(--ink); font-size: 15.5px; font-weight: 750; }
    .pill-bg { fill: var(--pill-bg); }
    .pill-txt { fill: var(--pill-txt); font-size: 11.5px; font-weight: 750; }
    .lbl { fill: var(--muted); font-size: 12.5px; font-weight: 600; }
    .lbl-good { fill: var(--ink); font-size: 12.5px; font-weight: 700; }
    .val { font-size: 13px; font-weight: 750; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .bar-bad { fill: var(--bad); } .bar-bad-txt { fill: var(--bad-txt); }
    .bar-good { fill: var(--good); } .bar-good-txt { fill: var(--good-txt); }
    .bar-neutral { fill: var(--neutral); } .bar-neutral-txt { fill: var(--neutral); }
    .big { fill: var(--good-txt); font-size: 25px; font-weight: 800; letter-spacing: -0.5px; }
    .foot { fill: var(--muted); font-size: 11.8px; }
    """

    doc = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title desc">
  <title id="title">grf vs mermaid-cli — 20 Real-World Open-Source Repositories</title>
  <desc id="desc">grf renders in 6.64 ms vs 1283.12 ms (188.5x faster), installs in &lt; 2 MB (1.70 MB / 1,698,816 B on macOS arm64; 1.98 MB / 1,979,976 B on Linux x86_64) vs 379.40 MB (192x-223x smaller), uses 5.08 MB vs 245.72 MB RSS, scores 60 vs 54 edge crossings, and passes 15/15 verified autofix cases.</desc>
  <style>{css}</style>
  <rect width="{W}" height="{H}" rx="20" fill="var(--bg)"/>
  <text x="28" y="42" class="head">Benchmark: grf vs mermaid-cli (Chromium) on 20 Real-World Repos</text>
  <text x="28" y="68" class="sub">Apple M5 Pro · 7 interleaved cold-start runs/chart (grf) vs 5 (mmdc 12.2.0) · medians of 20 per-chart medians · See benches/RESULTS.md</text>
{card(28, r1_y, 368, r1_h, "1 · Cold-Start SVG Latency", "188.5× faster", c1_rows, "Median of 20 per-chart cold starts; batch: 109 ms / 20 SVGs")}
{card(416, r1_y, 368, r1_h, "2 · Install Footprint", "192–223× smaller", c2_rows, "1.70 MB (1,698,816 B) macOS · 1.98 MB (1,979,976 B) Linux")}
{card(804, r1_y, 368, r1_h, "3 · Peak Memory (RSS)", "48.4× lower", c3_rows, "Median max resident set size (/usr/bin/time -l child tree)")}
{card(28, r2_y, 568, r2_h, "4 · Edge Crossings (20 Repos)", "−80% vs Phase 1B", c4_rows, "12 / 20 charts have 0 SVG crossings · 0 geometry lint errors across all 20")}
{card(616, r2_y, 568, r2_h, "5 · Verified Autofix + Semantics Guard", "15 / 15 (100%)", c5_rows, "Non-planar K3,3 reduced 10 → 2 SVG crossings; exact nodes, labels & edges preserved")}
<text x="28" y="722" class="foot">Corpus: OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, rustc, Apache Doris, Kubernetes, Argo Workflows, Llama, Roslyn, RISC-V, Nacos &amp; 8 more.</text>
</svg>
"""
    (ASSETS / "benchmark-vs-mmdc.svg").write_text(doc, encoding="utf-8")


# ---------------------------------------------------------------------------
# Lint + Autofix Before -> After card (live grf lint + grf lint --autofix)
# ---------------------------------------------------------------------------

def write_lint_autofix() -> dict:
    W, H = 1200, 600
    case = ROOT / "benches" / "dogfood" / "cases" / "08_text_overflow_shapes.mmd"
    before_report = lint_json(case, "editorial")
    before_svg = render_svg(case, "editorial")

    with tempfile.TemporaryDirectory(prefix="grf-autofix-") as tmp:
        fixed = pathlib.Path(tmp) / "fixed.mmd"
        proc = run_grf(["lint", str(case), "--theme", "editorial", "--autofix", "-o", str(fixed), "--format", "json"])
        after_report = json.loads(proc.stdout)["after"]["summary"]
        sem = run_grf(["lint", str(fixed), "--theme", "editorial", "--check-semantics", str(case)], check=False)
        if sem.returncode != 0:
            raise RuntimeError(f"Semantics check failed:\n{sem.stderr}\n{sem.stdout}")
        after_svg = render_svg(fixed, "editorial")
        fixed_mmd = fixed.read_text(encoding="utf-8")

    bs = before_report["summary"]
    as_ = after_report

    def panel(svg: str, x: int, y: int, w: int, h: int, tag: str, issues: list[dict] | None = None) -> str:
        vw, vh = parse_svg_dims(svg)
        scale = min(w / vw, h / vh)
        dw, dh = vw * scale, vh * scale
        ox, oy = x + (w - dw) / 2, y + (h - dh) / 2
        overlays = ""
        if issues:
            for iss in issues:
                if iss.get("severity") != "error":
                    continue
                loc = iss["location"]
                lx = ox + (loc["x"] - 5) * scale
                ly = oy + (loc["y"] - 5) * scale
                lw = (loc["width"] + 10) * scale
                lh = (loc["height"] + 10) * scale
                overlays += f'\n    <rect x="{lx:.2f}" y="{ly:.2f}" width="{lw:.2f}" height="{lh:.2f}" rx="4" fill="rgba(196,61,61,0.10)" stroke="#c43d3d" stroke-width="1.2"/>'
        return f"""    <rect x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" rx="10" fill="#f5f5f5" stroke="{tag}" stroke-width="1.5" stroke-dasharray="5 3"/>
    <svg x="{ox:.2f}" y="{oy:.2f}" width="{dw:.2f}" height="{dh:.2f}" viewBox="0 0 {vw:g} {vh:g}" preserveAspectRatio="xMidYMid meet">
{strip_root_rect(inner_svg(svg))}
    </svg>{overlays}"""

    css = """
    :root {
      --bg: #f7f7f5; --panel: #ffffff; --panel-edge: #d8dce3;
      --ink: #202634; --muted: #556074;
      --bad: #c43d3d; --bad-bg: rgba(196, 61, 61, 0.10);
      --good: #1f7a4c; --good-bg: rgba(31, 122, 76, 0.11);
      --accent: #bf4520; --code-bg: #f1f3f7;
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --bg: #141822; --panel: #1b2130; --panel-edge: #2d364a;
        --ink: #eef2fa; --muted: #9aa7bf;
        --bad: #f87171; --bad-bg: rgba(248, 113, 113, 0.13);
        --good: #34d399; --good-bg: rgba(52, 211, 153, 0.13);
        --accent: #f08a68; --code-bg: #131824;
      }
    }
    text { font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .head { fill: var(--ink); font-size: 23px; font-weight: 780; letter-spacing: -0.4px; }
    .sub { fill: var(--muted); font-size: 13.5px; }
    .ptitle { fill: var(--ink); font-size: 16px; font-weight: 750; }
    .bad-txt { fill: var(--bad); font-size: 12px; font-weight: 750; }
    .good-txt { fill: var(--good); font-size: 12px; font-weight: 750; }
    .step { fill: var(--ink); font-size: 12.5px; font-weight: 650; }
    .foot { fill: var(--muted); font-size: 12px; }
    """
    doc = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title desc">
  <title id="title">grf lint --autofix — Verified Before and After</title>
  <desc id="desc">Before: 4 text_overflow errors and a 0.24:1 aspect ratio. After grf lint --autofix: 0 issues, 1.29:1 aspect ratio, exact semantics preserved.</desc>
  <style>{css}</style>
  <rect width="{W}" height="{H}" rx="20" fill="var(--bg)"/>
  <text x="28" y="42" class="head">Geometry Lint &amp; Verified <tspan class="mono">--autofix</tspan> — Built for AI Agent Loops</text>
  <text x="28" y="67" class="sub">Real dogfood case <tspan class="mono">08_text_overflow_shapes.mmd</tspan> · Every candidate fix is re-laid-out, re-linted &amp; semantics-checked in memory before commit.</text>

  <rect x="28" y="90" width="520" height="468" rx="16" fill="var(--panel)" stroke="var(--panel-edge)" stroke-width="1.5"/>
  <text x="48" y="122" class="ptitle">Before · <tspan class="mono">grf lint</tspan></text>
  <rect x="366" y="103" width="162" height="26" rx="13" fill="var(--bad-bg)"/>
  <text x="447" y="120" text-anchor="middle" class="bad-txt">{bs['errors']} errors · {bs['infos']} info</text>
{panel(before_svg, 52, 140, 472, 348, "var(--bad)", before_report["issues"])}
  <text x="48" y="516" class="mono bad-txt">text_overflow ×{bs['errors']} · aspect_ratio {bs['bounds']['aspect_ratio']:.2f}:1</text>
  <text x="48" y="540" class="foot">padding:1 squeezes labels outside shapes; unfolded chain is 156×559 px.</text>

  <g transform="translate(566, 290)">
    <circle cx="34" cy="0" r="30" fill="var(--panel)" stroke="var(--accent)" stroke-width="2"/>
    <path d="M20 0h26m-8-8 8 8-8 8" fill="none" stroke="var(--accent)" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
    <text x="34" y="52" text-anchor="middle" class="mono step" fill="var(--accent)">--autofix</text>
  </g>

  <rect x="652" y="90" width="520" height="468" rx="16" fill="var(--panel)" stroke="var(--panel-edge)" stroke-width="1.5"/>
  <text x="672" y="122" class="ptitle">After · <tspan class="mono">grf lint --autofix</tspan></text>
  <rect x="1004" y="103" width="148" height="26" rx="13" fill="var(--good-bg)"/>
  <text x="1078" y="120" text-anchor="middle" class="good-txt">0 issues · clean</text>
{panel(after_svg, 676, 140, 472, 348, "var(--good)")}
  <text x="672" y="516" class="mono good-txt">aspect {as_['bounds']['aspect_ratio']:.2f}:1 · semantics_preserved=true</text>
  <text x="672" y="540" class="foot">Restored padding + folded chain into 2-stage orthogonal snake layout.</text>

  <text x="28" y="584" class="foot">Standalone dogfood suite: <tspan class="mono" font-weight="700">15 / 15</tspan> cases preserve exact semantics · <tspan class="mono" font-weight="700">14 / 15</tspan> reach 0 issues natively or after autofix · Reject invisible <tspan class="mono">~~~</tspan> edge gaming.</text>
</svg>
"""
    (ASSETS / "lint-autofix.svg").write_text(doc, encoding="utf-8")
    return {
        "before_mmd": case.read_text(encoding="utf-8"),
        "after_mmd": fixed_mmd,
        "before_svg": before_svg,
        "after_svg": after_svg,
        "before_summary": bs,
        "after_summary": as_,
    }


# ---------------------------------------------------------------------------
# Optional zero-build showcase website with 22 themes x 4 diagrams inline
# ---------------------------------------------------------------------------

WEBSITE_THEMES = [
    ("editorial", "Editorial & Minimal", "light", "Swiss paper & ink · 1-accent rule"),
    ("default", "Editorial & Minimal", "light", "Classic Mermaid lavender"),
    ("zinc-light", "Editorial & Minimal", "light", "Notion / Linear neutral light"),
    ("zinc-dark", "Editorial & Minimal", "dark", "Refined neutral zinc dark"),
    ("graphite", "Editorial & Minimal", "light", "Pure grayscale · print friendly"),
    ("enterprise", "Editorial & Minimal", "light", "Colorblind-safe semantic pastels"),
    ("github-light", "Developer IDE", "light", "GitHub Light + Primer blue"),
    ("github-dark", "Developer IDE", "dark", "GitHub Dark #0d1117"),
    ("tokyo-night", "Developer IDE", "dark", "Tokyo Night #1a1b26"),
    ("tokyo-night-storm", "Developer IDE", "dark", "Tokyo Night Storm slate"),
    ("catppuccin-mocha", "Developer IDE", "dark", "Catppuccin Mocha + mauve"),
    ("catppuccin-latte", "Developer IDE", "light", "Catppuccin Latte + mauve"),
    ("nord", "Developer IDE", "dark", "Nord arctic slate + frost"),
    ("dracula", "Developer IDE", "dark", "Dracula + violet accent"),
    ("solarized-light", "Developer IDE", "light", "Solarized Light warm paper"),
    ("solarized-dark", "Developer IDE", "dark", "Solarized Dark deep teal"),
    ("sketch", "Material & Sketch", "light", "Hand-drawn paper & pastel markers"),
    ("sketch-dark", "Material & Sketch", "dark", "Chalkboard hand-drawn strokes"),
    ("blueprint", "Material & Sketch", "dark", "Navy schematic + cyan grid"),
    ("terminal", "Material & Sketch", "dark", "D2 terminal + phosphor accent"),
    ("cjk-editorial", "CJK / Chinese", "light", "Modern Chinese doc typography"),
    ("cjk-ink", "CJK / Chinese", "light", "Rice paper, brush ink & seal red"),
]

WEBSITE_DIAGRAMS = [
    ("approval", "Chinese Approval", "examples/themes/cjk_approval_flow.mmd", "报销审批流 · Word-aware CJK wrap & compound kinsoku"),
    ("microservices", "Microservices Architecture", "examples/themes/cjk_order_architecture.mmd", "Nested subgraphs, decision diamonds, cylinders & event bus"),
    ("cicd", "CI/CD Pipeline", "examples/themes/cicd_pipeline.mmd", "Canary rollout with rollback cycle & security gate"),
    ("ragflow", "RAGFlow Syncer", "benches/corpus/04_ragflow_syncer.mmd", "Real-world infiniflow/ragflow: 18 nodes, 27 edges, 5 clusters"),
]


def prefix_svg_ids(svg: str, prefix: str) -> str:
    svg = re.sub(r'id="([^"]+)"', rf'id="{prefix}-\1"', svg)
    svg = re.sub(r'url\(#([^)]+)\)', rf'url(#{prefix}-\1)', svg)
    svg = re.sub(
        r'aria-labelledby="([^"]+)"',
        lambda m: 'aria-labelledby="' + " ".join(f"{prefix}-{t}" for t in m.group(1).split()) + '"',
        svg,
    )
    return svg


def scope_svg_css(css: str, scope: str) -> str:
    """Scope every rule in an inlined SVG <style> block to its root SVG container.

    Prevents `:root` custom-property overrides (including inside `@media
    (prefers-color-scheme: dark)`) and shared class names like `.head`/`.mono`
    from leaking onto the host page or sibling inline SVGs.
    """
    out: list[str] = []
    pos = 0
    n = len(css)
    while pos < n:
        brace = css.find("{", pos)
        if brace == -1:
            out.append(css[pos:])
            break
        prelude = css[pos:brace]
        depth = 1
        i = brace + 1
        while i < n and depth > 0:
            if css[i] == "{":
                depth += 1
            elif css[i] == "}":
                depth -= 1
            i += 1
        body = css[brace + 1 : i - 1]
        stripped = prelude.strip()
        if stripped.startswith("@media") or stripped.startswith("@supports"):
            out.append(f"{prelude}{{{scope_svg_css(body, scope)}}}")
        elif stripped.startswith("@"):
            out.append(f"{prelude}{{{body}}}")
        else:
            lead_ws = prelude[: len(prelude) - len(prelude.lstrip())]
            selectors = []
            for sel in stripped.split(","):
                s = sel.strip()
                if not s:
                    continue
                if s == ":root":
                    selectors.append(scope)
                elif s.startswith(":root "):
                    selectors.append(scope + " " + s[len(":root ") :])
                else:
                    selectors.append(f"{scope} {s}")
            out.append(f"{lead_ws}{', '.join(selectors)} {{{body}}}")
        pos = i
    return "".join(out)


def write_website(autofix_data: dict) -> None:
    gallery: dict[str, dict[str, str]] = {}
    stats: dict[str, dict[str, dict]] = {}
    for diag_id, _, rel_path, _ in WEBSITE_DIAGRAMS:
        gallery[diag_id] = {}
        stats[diag_id] = {}
        src = ROOT / rel_path
        for theme, _, _, _ in WEBSITE_THEMES:
            extra = ["--seed", "42"] if "sketch" in theme or theme == "cjk-ink" else []
            svg = render_svg(src, theme, extra)
            vw, vh = parse_svg_dims(svg)
            gallery[diag_id][theme] = svg
            rep = lint_json(src, theme)
            low_contrast = sum(1 for i in rep["issues"] if i["rule"] == "low_contrast")
            stats[diag_id][theme] = {
                "w": round(vw),
                "h": round(vh),
                "nodes": rep["summary"]["nodes"],
                "edges": rep["summary"]["edges"],
                "errors": rep["summary"]["errors"],
                "crossings": rep["summary"]["total_edge_crossings"],
                "lowContrast": low_contrast,
            }

    themes_meta = [
        {"name": n, "family": f, "mode": m, "desc": d}
        for n, f, m, d in WEBSITE_THEMES
    ]
    diagrams_meta = [
        {"id": i, "title": t, "file": p, "desc": d}
        for i, t, p, d in WEBSITE_DIAGRAMS
    ]

    payload = {
        "themes": themes_meta,
        "diagrams": diagrams_meta,
        "gallery": gallery,
        "stats": stats,
    }
    autofix_payload = {
        "beforeMmd": autofix_data["before_mmd"],
        "afterMmd": autofix_data["after_mmd"],
        "beforeSvg": prefix_svg_ids(autofix_data["before_svg"], "af-before"),
        "afterSvg": prefix_svg_ids(autofix_data["after_svg"], "af-after"),
    }

    def inline_asset(name: str, pfx: str) -> str:
        raw = (ASSETS / name).read_text(encoding="utf-8").strip()
        raw = prefix_svg_ids(raw, pfx)
        raw = re.sub(r"<svg\b", f'<svg id="{pfx}-svg"', raw, count=1)
        # Make responsive inside containers while preserving viewBox.
        raw = re.sub(r'width="(\d+)"\s+height="(\d+)"', r'width="100%" height="auto"', raw, count=1)
        raw = re.sub(
            r"(<style[^>]*>)(.*?)(</style>)",
            lambda m: m.group(1) + scope_svg_css(m.group(2), f"#{pfx}-svg") + m.group(3),
            raw,
            flags=re.S,
        )
        return raw

    page = WEBSITE_HTML_TEMPLATE
    page = page.replace("/*__FAVICON_URI__*/", render_logo.favicon_data_uri())
    page = page.replace("/*__LOGO_SVG__*/", render_logo.inline_badge_svg("webnav_"))
    page = page.replace(
        "/*__FOOTER_LOGO_SVG__*/",
        render_logo.inline_badge_svg("webfoot_", 'style="width:32px;height:32px;display:block;margin:0 auto 16px;"'),
    )
    page = page.replace("/*__HERO_SVG__*/", inline_asset("grf-hero-showcase.svg", "web-hero"))
    page = page.replace("/*__BENCH_SVG__*/", inline_asset("benchmark-vs-mmdc.svg", "web-bench"))
    page = page.replace("/*__PIPELINE_SVG__*/", inline_asset("pipeline.svg", "web-pipe"))
    page = page.replace("/*__DATA_JSON__*/", json.dumps(payload, ensure_ascii=False).replace("</", "<\\/"))
    page = page.replace("/*__AUTOFIX_JSON__*/", json.dumps(autofix_payload, ensure_ascii=False).replace("</", "<\\/"))

    out = ROOT / "website" / "index.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(page, encoding="utf-8")
    (ROOT / "website" / ".autofix_cache.json").unlink(missing_ok=True)
    print(f"Wrote {out.relative_to(ROOT)} ({out.stat().st_size:,} bytes, 88 pre-rendered grf SVGs)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--website", action="store_true", help="Also generate website/index.html")
    args = parser.parse_args()

    ensure_binary()
    ASSETS.mkdir(parents=True, exist_ok=True)
    write_logo()
    write_badges()
    write_pipeline()
    write_hero()
    write_theme_grid()
    write_benchmark()
    autofix_data = write_lint_autofix()
    print(f"Wrote visual assets to {ASSETS.relative_to(ROOT)}/")

    if args.website:
        write_website(autofix_data)


WEBSITE_HTML_TEMPLATE = r"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>grf — Pure-Rust Mermaid Layout, Rendering &amp; Lint</title>
  <meta name="description" content="Deterministic, zero-GPU, pure-Rust Mermaid flowchart layout, SVG/PNG renderer &amp; geometry+WCAG lint engine. 188x faster and 192x-223x smaller than mermaid-cli (&lt; 2 MB: 1.70 MB macOS arm64 / 1.98 MB Linux x86_64), with 22 WCAG AA themes and verified --autofix for AI agents." />
  <link rel="icon" type="image/svg+xml" href="/*__FAVICON_URI__*/" />
  <style>
    :root {
      --bg: #f7f7f5;
      --bg-grad: radial-gradient(ellipse 80% 50% at 50% -10%, rgba(191, 69, 32, 0.08), transparent);
      --panel: #ffffff;
      --panel-soft: #f0f1f4;
      --code-bg: #f3f4f7;
      --border: #dcdfe6;
      --border-strong: #c4cad6;
      --ink: #1e2432;
      --muted: #556074;
      --accent: #bf4520;
      --accent-soft: rgba(191, 69, 32, 0.10);
      --accent-ink: #9c3516;
      --good: #1f7a4c;
      --good-soft: rgba(31, 122, 76, 0.11);
      --bad: #c43d3d;
      --bad-soft: rgba(196, 61, 61, 0.11);
      --shadow: 0 8px 30px rgba(20, 26, 40, 0.05);
    }
    html[data-theme="dark"] {
      --bg: #0f131c;
      --bg-grad: radial-gradient(ellipse 80% 50% at 50% -10%, rgba(232, 106, 67, 0.12), transparent);
      --panel: #171d2a;
      --panel-soft: #1e2535;
      --code-bg: #111621;
      --border: #2a3346;
      --border-strong: #3b4760;
      --ink: #edf1f8;
      --muted: #9aa7bf;
      --accent: #e86a43;
      --accent-soft: rgba(232, 106, 67, 0.15);
      --accent-ink: #f49a7d;
      --good: #34d399;
      --good-soft: rgba(52, 211, 153, 0.13);
      --bad: #f87171;
      --bad-soft: rgba(248, 113, 113, 0.13);
      --shadow: 0 8px 30px rgba(0, 0, 0, 0.28);
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html { scroll-behavior: smooth; scroll-padding-top: 80px; }
    @media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } }
    body {
      font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      background: var(--bg); background-image: var(--bg-grad); background-repeat: no-repeat;
      color: var(--ink); line-height: 1.6; min-height: 100vh;
      transition: background-color .2s, color .2s;
    }
    a { color: var(--accent); text-decoration: none; }
    a:hover { text-decoration: underline; }
    code, pre, .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .wrap { max-width: 1180px; margin: 0 auto; padding: 0 22px; }

    header.site-nav {
      position: sticky; top: 0; z-index: 50;
      backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
      background: color-mix(in srgb, var(--bg) 85%, transparent);
      border-bottom: 1px solid var(--border);
    }
    .nav-inner { display: flex; align-items: center; justify-content: space-between; height: 64px; gap: 16px; }
    .brand { display: flex; align-items: center; gap: 10px; font-weight: 800; font-size: 1.2rem; color: var(--ink); text-decoration: none; }
    .brand:hover { text-decoration: none; }
    .brand svg { width: 34px; height: 34px; }
    .ver { font-size: .72rem; font-weight: 700; padding: 2px 8px; border-radius: 999px; background: var(--accent-soft); color: var(--accent-ink); }
    .nav-links { display: flex; gap: 20px; font-size: .9rem; font-weight: 550; flex-wrap: wrap; }
    .nav-links a { color: var(--muted); }
    .nav-links a:hover { color: var(--ink); text-decoration: none; }
    .nav-actions { display: flex; align-items: center; gap: 10px; }
    .btn {
      cursor: pointer; border: 1px solid var(--border); background: var(--panel); color: var(--ink);
      padding: 7px 13px; border-radius: 8px; font-size: .84rem; font-weight: 600;
      display: inline-flex; align-items: center; gap: 6px; transition: border-color .15s, background .15s, transform .1s;
      text-decoration: none;
    }
    .btn:hover { border-color: var(--border-strong); text-decoration: none; }
    .btn:active { transform: translateY(1px); }
    .btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
    html[data-theme="dark"] .btn.primary { color: #141822; }
    .btn.active { background: var(--ink); border-color: var(--ink); color: var(--bg); }

    .hero { text-align: center; padding: 56px 0 36px; }
    .eyebrow { display: inline-flex; align-items: center; gap: 8px; font-size: .8rem; font-weight: 700; color: var(--accent-ink); background: var(--accent-soft); padding: 5px 14px; border-radius: 999px; margin-bottom: 18px; }
    .hero h1 { font-size: clamp(2.1rem, 5vw, 3.5rem); font-weight: 850; letter-spacing: -0.035em; line-height: 1.1; margin-bottom: 18px; }
    .hero h1 span { color: var(--accent); }
    .hero-lead { max-width: 780px; margin: 0 auto 24px; color: var(--muted); font-size: 1.08rem; }
    .hero-lead strong { color: var(--ink); }
    .metric-pills { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; margin-bottom: 30px; }
    .metric-pill { background: var(--panel); border: 1px solid var(--border); border-radius: 10px; padding: 8px 14px; font-size: .84rem; box-shadow: var(--shadow); }
    .metric-pill b { display: block; font-size: 1.08rem; color: var(--ink); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
    .metric-pill span { color: var(--muted); font-size: .76rem; }

    .prompt-card { max-width: 920px; margin: 0 auto 20px; background: var(--panel); border: 1px solid var(--border); border-radius: 14px; box-shadow: var(--shadow); overflow: hidden; text-align: left; }
    .prompt-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 10px 16px; border-bottom: 1px solid var(--border); background: var(--panel-soft); font-size: .82rem; font-weight: 650; }
    .prompt-body { padding: 14px 16px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: .82rem; color: var(--ink); overflow-x: auto; word-break: break-word; }
    .prompt-body .url { color: var(--accent); }
    .install-tabs { max-width: 920px; margin: 0 auto 34px; text-align: left; }
    .tab-row { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
    .tab-row .btn { padding: 5px 11px; font-size: .78rem; }
    .code-line { display: flex; align-items: center; justify-content: space-between; gap: 12px; background: var(--code-bg); border: 1px solid var(--border); border-radius: 10px; padding: 11px 14px; }
    .code-line code { font-size: .81rem; overflow-x: auto; white-space: nowrap; flex: 1; color: var(--ink); }
    .hero-showcase { max-width: 1040px; margin: 0 auto; border-radius: 18px; overflow: hidden; box-shadow: var(--shadow); }
    .hero-showcase svg { display: block; width: 100%; height: auto; }

    section.block { padding: 52px 0; border-top: 1px solid var(--border); margin-top: 28px; }
    .sec-head { margin-bottom: 24px; }
    .sec-head h2 { font-size: clamp(1.5rem, 3vw, 2.1rem); font-weight: 800; letter-spacing: -0.025em; margin-bottom: 8px; }
    .sec-head p { color: var(--muted); max-width: 780px; font-size: .98rem; }

    .explorer { background: var(--panel); border: 1px solid var(--border); border-radius: 16px; box-shadow: var(--shadow); overflow: hidden; }
    .explorer-top { padding: 16px 18px; border-bottom: 1px solid var(--border); display: flex; flex-direction: column; gap: 12px; background: var(--panel-soft); }
    .diag-row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; justify-content: space-between; }
    .diag-btns { display: flex; flex-wrap: wrap; gap: 6px; }
    .fam-row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; font-size: .8rem; color: var(--muted); }
    .explorer-body { display: grid; grid-template-columns: 260px minmax(0, 1fr); min-height: 560px; }
    .theme-rail { border-right: 1px solid var(--border); padding: 12px; overflow-y: auto; max-height: 680px; background: var(--panel); }
    .rail-group { font-size: .72rem; font-weight: 750; text-transform: uppercase; letter-spacing: .06em; color: var(--muted); margin: 12px 8px 6px; }
    .rail-group:first-child { margin-top: 2px; }
    .theme-item {
      width: 100%; display: flex; align-items: center; gap: 9px; text-align: left;
      padding: 7px 10px; border-radius: 8px; border: 1px solid transparent; background: transparent;
      color: var(--ink); cursor: pointer; font-size: .84rem; font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      margin-bottom: 2px;
    }
    .theme-item:hover { background: var(--panel-soft); }
    .theme-item.active { background: var(--accent-soft); border-color: var(--accent); color: var(--accent-ink); font-weight: 700; }
    .theme-item.hidden { display: none; }
    .swatches { display: inline-flex; gap: 2px; flex-shrink: 0; }
    .swatches i { width: 9px; height: 9px; border-radius: 50%; display: block; border: 1px solid rgba(128,128,128,.35); }
    .mode-dot { margin-left: auto; font-size: .68rem; opacity: .6; font-family: system-ui, sans-serif; }

    .stage-col { display: flex; flex-direction: column; min-width: 0; }
    .stage-bar { padding: 12px 18px; border-bottom: 1px solid var(--border); display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
    .stage-title { font-size: 1rem; font-weight: 750; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
    .tag { font-size: .7rem; font-weight: 700; padding: 2px 8px; border-radius: 999px; background: var(--panel-soft); color: var(--muted); border: 1px solid var(--border); }
    .tag.good { background: var(--good-soft); color: var(--good); border-color: transparent; }
    .stage-sub { font-size: .82rem; color: var(--muted); padding: 0 18px 10px; border-bottom: 1px solid var(--border); }
    .stage-view { flex: 1; overflow: auto; max-height: 620px; display: grid; place-items: center; padding: 22px; background: var(--code-bg); }
    .stage-view svg { display: block; border-radius: 10px; box-shadow: 0 4px 18px rgba(0,0,0,.10); }
    .stage-view.zoom-fit svg { max-width: 100%; max-height: 570px; width: auto; height: auto; }
    .stage-view.zoom-100 svg, .stage-view.zoom-150 svg { max-width: none; }
    .stage-foot { padding: 10px 18px; border-top: 1px solid var(--border); display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; font-size: .78rem; color: var(--muted); }
    .cmd-mini { display: flex; align-items: center; gap: 8px; overflow-x: auto; max-width: 100%; }
    .cmd-mini code { font-size: .76rem; color: var(--ink); white-space: nowrap; }

    .autofix-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px; margin-bottom: 20px; }
    .af-card { background: var(--panel); border: 1px solid var(--border); border-radius: 14px; overflow: hidden; box-shadow: var(--shadow); }
    .af-head { padding: 12px 16px; border-bottom: 1px solid var(--border); display: flex; align-items: center; justify-content: space-between; font-weight: 700; font-size: .92rem; background: var(--panel-soft); }
    .badge-bad { color: var(--bad); background: var(--bad-soft); padding: 3px 10px; border-radius: 999px; font-size: .74rem; }
    .badge-good { color: var(--good); background: var(--good-soft); padding: 3px 10px; border-radius: 999px; font-size: .74rem; }
    .af-diagram { height: 340px; display: grid; place-items: center; padding: 16px; background: var(--code-bg); }
    .af-diagram svg { max-width: 100%; max-height: 100%; width: auto; height: auto; border-radius: 8px; }
    .af-meta { padding: 10px 16px; font-size: .78rem; color: var(--muted); border-top: 1px solid var(--border); }
    .af-meta code { color: var(--ink); }
    .af-code-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px; }
    .af-code-grid > div { min-width: 0; }
    pre.code-box { background: var(--code-bg); border: 1px solid var(--border); border-radius: 12px; padding: 14px 16px; font-size: .78rem; overflow-x: auto; line-height: 1.55; }
    .code-label { font-size: .78rem; font-weight: 700; color: var(--muted); margin-bottom: 6px; }

    .bench-svg { background: var(--panel); border: 1px solid var(--border); border-radius: 16px; overflow: hidden; box-shadow: var(--shadow); margin-bottom: 22px; }
    .bench-svg svg { display: block; width: 100%; height: auto; }
    .cards-4 { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 14px; }
    .kpi { background: var(--panel); border: 1px solid var(--border); border-radius: 12px; padding: 18px; }
    .kpi .k-label { font-size: .8rem; color: var(--muted); font-weight: 600; }
    .kpi .k-val { font-size: 1.7rem; font-weight: 800; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; color: var(--good); margin: 4px 0; }
    .kpi .k-sub { font-size: .78rem; color: var(--muted); }

    .arch-grid { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: 24px; align-items: start; }
    .arch-svg { background: #f5f5f5; border: 1px solid var(--border); border-radius: 16px; overflow: hidden; padding: 12px; }
    .arch-svg svg { display: block; width: 100%; height: auto; border-radius: 8px; }
    .feat-list { display: flex; flex-direction: column; gap: 14px; }
    .feat { background: var(--panel); border: 1px solid var(--border); border-radius: 12px; padding: 16px 18px; }
    .feat h3 { font-size: .98rem; margin-bottom: 4px; }
    .feat p { font-size: .86rem; color: var(--muted); }

    footer { border-top: 1px solid var(--border); padding: 32px 0 48px; text-align: center; color: var(--muted); font-size: .84rem; }
    footer .links { display: flex; flex-wrap: wrap; justify-content: center; gap: 16px; margin-bottom: 12px; }

    @media (max-width: 860px) {
      .nav-links { display: none; }
      .metric-pills { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
      .metric-pill { padding: 8px 10px; }
      .hero { padding: 36px 0 24px; }
      .explorer-body { grid-template-columns: 1fr; }
      .theme-rail { border-right: none; border-bottom: 1px solid var(--border); max-height: 200px; display: flex; flex-wrap: wrap; gap: 4px; align-content: flex-start; }
      .rail-group { width: 100%; margin: 6px 4px 2px; }
      .theme-item { width: auto; margin-bottom: 0; padding: 5px 9px; font-size: .78rem; }
      .mode-dot { display: none; }
      .autofix-grid, .af-code-grid, .arch-grid { grid-template-columns: 1fr; }
    }
  </style>
</head>
<body>
  <header class="site-nav">
    <div class="wrap nav-inner">
      <a class="brand" href="#top">/*__LOGO_SVG__*/ <span>grf</span> <span class="ver">v0.1.0</span></a>
      <nav class="nav-links">
        <a href="#themes">Themes (22)</a>
        <a href="#autofix">Lint &amp; Autofix</a>
        <a href="#benchmarks">Benchmarks</a>
        <a href="#architecture">Architecture</a>
        <a href="#install">Install</a>
      </nav>
      <div class="nav-actions">
        <button class="btn" id="themeToggle" type="button" aria-label="Toggle light and dark mode">Dark mode</button>
        <a class="btn primary" href="https://github.com/qybaihe/grf">GitHub</a>
      </div>
    </div>
  </header>

  <main id="top" class="wrap">
    <section class="hero">
      <div class="eyebrow">Pure Rust · Zero Chromium · Zero GPU · &lt; 2 MB</div>
      <h1>Mermaid flowcharts,<br /><span>reimagined in pure Rust.</span></h1>
      <p class="hero-lead">
        Deterministic layout, standalone SVG/PNG rendering, and geometry + WCAG contrast lint in a single
        <strong>&lt; 2 MB</strong> binary (<strong>1.70 MB</strong> macOS arm64 · <strong>1.98 MB</strong> Linux x86_64) — <strong>188× faster</strong> and <strong>192×–223× smaller</strong> than
        <code>mermaid-cli</code>, with <strong>22 designer-grade themes</strong> and verified <code>--autofix</code> for AI agents.
      </p>
      <div class="metric-pills">
        <div class="metric-pill"><b>6.64 ms</b><span>median cold-start SVG</span></div>
        <div class="metric-pill"><b>1.70 MB</b><span>macOS arm64 · 1.98 MB Linux (&lt; 2 MB)</span></div>
        <div class="metric-pill"><b>22 presets</b><span>4 families · all WCAG AA</span></div>
        <div class="metric-pill"><b>15 / 15</b><span>verified --autofix semantics</span></div>
        <div class="metric-pill"><b>Native == WASM</b><span>byte-identical output</span></div>
      </div>

      <div class="prompt-card" id="install">
        <div class="prompt-head">
          <span>1-Sentence Prompt for Your AI Agent (Claude Code · Codex · Cursor · Kimi Code)</span>
          <button class="btn" type="button" data-copy-target="agentPrompt">Copy prompt</button>
        </div>
        <div class="prompt-body" id="agentPrompt">Install and configure grf for both MCP and Skill using https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt (curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup), then run grf doctor --verify-handshake.</div>
      </div>

      <div class="install-tabs">
        <div class="tab-row" id="installTabRow">
          <button class="btn active" type="button" data-install="setup">macOS / Linux · MCP + Skill</button>
          <button class="btn" type="button" data-install="skill">Skill Only</button>
          <button class="btn" type="button" data-install="mcp">MCP Only</button>
          <button class="btn" type="button" data-install="windows">Windows PowerShell</button>
          <button class="btn" type="button" data-install="cargo">Cargo / Source</button>
        </div>
        <div class="code-line">
          <code id="installCmd">curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup</code>
          <button class="btn" type="button" data-copy-target="installCmd">Copy</button>
        </div>
      </div>

      <div class="hero-showcase">/*__HERO_SVG__*/</div>
    </section>

    <section class="block" id="themes">
      <div class="sec-head">
        <h2>Interactive Theme Explorer — 22 Presets, 4 Real Diagrams</h2>
        <p>Every diagram below was pre-rendered by the real <code>grf</code> release binary. Switch presets instantly, inspect live <code>grf lint</code> geometry &amp; WCAG stats, zoom tall compound charts, or download the exact standalone SVG. Use <kbd>←</kbd> / <kbd>→</kbd> to cycle themes.</p>
      </div>
      <div class="explorer">
        <div class="explorer-top">
          <div class="diag-row">
            <div class="diag-btns" id="diagramBtns"></div>
            <div style="display:flex;gap:6px;align-items:center;">
              <button class="btn" type="button" id="prevTheme" title="Previous theme (←)">←</button>
              <button class="btn" type="button" id="nextTheme" title="Next theme (→)">→</button>
              <button class="btn active" type="button" data-zoom="fit">Fit</button>
              <button class="btn" type="button" data-zoom="100">100%</button>
              <button class="btn" type="button" data-zoom="150">150%</button>
            </div>
          </div>
          <div class="fam-row" id="familyBtns">
            <span>Filter family:</span>
            <button class="btn active" type="button" data-family="all">All (22)</button>
            <button class="btn" type="button" data-family="Editorial &amp; Minimal">Editorial &amp; Minimal (6)</button>
            <button class="btn" type="button" data-family="Developer IDE">Developer IDE (10)</button>
            <button class="btn" type="button" data-family="Material &amp; Sketch">Material &amp; Sketch (4)</button>
            <button class="btn" type="button" data-family="CJK / Chinese">CJK / Chinese (2)</button>
          </div>
        </div>
        <div class="explorer-body">
          <aside class="theme-rail" id="themeRail" aria-label="Theme presets"></aside>
          <div class="stage-col">
            <div class="stage-bar">
              <div class="stage-title">
                <span class="mono" id="activeThemeName">cjk-editorial</span>
                <span class="tag" id="activeThemeFamily">CJK / Chinese</span>
                <span class="tag" id="activeThemeMode">light</span>
                <span class="tag good">WCAG AA</span>
              </div>
              <button class="btn" type="button" id="downloadSvg">Download SVG</button>
            </div>
            <div class="stage-sub" id="activeThemeDesc"></div>
            <div class="stage-view zoom-fit" id="stageView"></div>
            <div class="stage-foot">
              <div class="cmd-mini">
                <code id="activeCmd"></code>
                <button class="btn" type="button" data-copy-target="activeCmd">Copy CLI</button>
              </div>
              <span id="activeStats" class="mono"></span>
            </div>
          </div>
        </div>
      </div>
    </section>

    <section class="block" id="autofix">
      <div class="sec-head">
        <h2>Geometry + WCAG Lint &amp; Verified <code>--autofix</code></h2>
        <p>AI agents write valid Mermaid syntax but can't see crushed labels or extreme aspect ratios. <code>grf lint</code> runs 15 deterministic rules and emits structured JSON fixes; <code>--autofix</code> re-lays-out and semantics-checks every candidate in memory before writing.</p>
      </div>
      <div class="autofix-grid">
        <div class="af-card">
          <div class="af-head"><span>Before · <code>grf lint</code></span><span class="badge-bad">4 errors · 1 info</span></div>
          <div class="af-diagram" id="afBefore"></div>
          <div class="af-meta"><code>text_overflow ×4</code> · aspect ratio <code>0.24:1</code> (156×559 px) · <code>padding: 1</code> crushes labels outside shapes.</div>
        </div>
        <div class="af-card">
          <div class="af-head"><span>After · <code>grf lint --autofix</code></span><span class="badge-good">0 issues · semantics OK</span></div>
          <div class="af-diagram" id="afAfter"></div>
          <div class="af-meta">Restored padding + 2-stage orthogonal snake fold · aspect <code>1.29:1</code> (554×437 px) · <code>semantics_preserved=true</code>.</div>
        </div>
      </div>
      <div class="af-code-grid">
        <div>
          <div class="code-label">Original Mermaid (<code>08_text_overflow_shapes.mmd</code>)</div>
          <pre class="code-box"><code id="afBeforeCode"></code></pre>
        </div>
        <div>
          <div class="code-label">Verified <code>--autofix</code> output (exact nodes, labels &amp; directed edges preserved)</div>
          <pre class="code-box"><code id="afAfterCode"></code></pre>
        </div>
      </div>
    </section>

    <section class="block" id="benchmarks">
      <div class="sec-head">
        <h2>Benchmark vs <code>mermaid-cli</code> on 20 Real Open-Source Repos</h2>
        <p>20 verbatim flowcharts from OpenTelemetry, Apache Airflow, FluidFramework, RAGFlow, <code>rustc</code>, Kubernetes, Argo Workflows, Nacos, RISC-V and more. Measured on Apple M5 Pro with interleaved fresh-process runs (<a href="https://github.com/qybaihe/grf/blob/main/benches/RESULTS.md">full methodology</a>).</p>
      </div>
      <div class="bench-svg">/*__BENCH_SVG__*/</div>
      <div class="cards-4">
        <div class="kpi"><div class="k-label">Cold-start speedup</div><div class="k-val">188.5×</div><div class="k-sub">6.64 ms vs 1,283.12 ms median</div></div>
        <div class="kpi"><div class="k-label">Install footprint</div><div class="k-val">192–223×</div><div class="k-sub">&lt; 2 MB (1.70 MB macOS / 1.98 MB Linux) vs 379.40 MB</div></div>
        <div class="kpi"><div class="k-label">Peak memory (RSS)</div><div class="k-val">48.4×</div><div class="k-sub">5.08 MB vs 245.72 MB median</div></div>
        <div class="kpi"><div class="k-label">SVG edge crossings</div><div class="k-val">60 vs 54</div><div class="k-sub">−80% vs Phase 1B (298) · 12/20 zero-crossing</div></div>
      </div>
    </section>

    <section class="block" id="architecture">
      <div class="sec-head">
        <h2>Architecture — Rendered by <code>grf</code> Itself</h2>
        <p>This pipeline diagram is Mermaid source laid out and rendered by <code>grf --theme editorial</code> with <strong>0 lint issues and 0 edge crossings</strong>.</p>
      </div>
      <div class="arch-grid">
        <div class="arch-svg">/*__PIPELINE_SVG__*/</div>
        <div class="feat-list">
          <div class="feat"><h3>Zero C dependencies, zero browser</h3><p>Built on <code>ttf-parser</code>, <code>tiny-skia</code>, <code>fdeflate</code> (direct PNG + const CRC32), <code>serde</code>, and <code>serde_json</code>.</p></div>
          <div class="feat"><h3>One shared Scene Graph</h3><p>SVG, CPU anti-aliased PNG, and SplitMix64 hand-drawn sketch strokes consume the exact same positioned paths and glyphs.</p></div>
          <div class="feat"><h3>Native == WASM byte determinism</h3><p>The library uses zero OS, filesystem, network, or clock APIs. Pass font bytes explicitly and get byte-identical output everywhere.</p></div>
          <div class="feat"><h3>4-tool MCP + Agent Skill</h3><p><code>grf mcp</code> exposes <code>grf_render</code>, <code>grf_lint</code>, <code>grf_autofix</code>, and <code>grf_themes</code> over zero-<code>tokio</code> stdio JSON-RPC 2.0.</p></div>
        </div>
      </div>
    </section>
  </main>

  <footer>
    <div class="wrap">
      /*__FOOTER_LOGO_SVG__*/
      <div class="links">
        <a href="https://github.com/qybaihe/grf">GitHub</a>
        <a href="https://github.com/qybaihe/grf/releases">Releases</a>
        <a href="https://raw.githubusercontent.com/qybaihe/grf/main/llms.txt">llms.txt</a>
        <a href="https://github.com/qybaihe/grf/blob/main/docs/mcp.md">MCP &amp; Agent Guide</a>
        <a href="https://github.com/qybaihe/grf/blob/main/benches/RESULTS.md">Benchmark Report</a>
        <a href="https://github.com/qybaihe/grf/tree/main/docs/readme">23 Languages</a>
      </div>
      <div><strong>grf v0.1.0</strong> · Dual-licensed under MIT OR Apache-2.0 · Bundled Liberation Sans &amp; Noto Sans SC subset under SIL OFL 1.1</div>
    </div>
  </footer>

  <script id="grf-data" type="application/json">/*__DATA_JSON__*/</script>
  <script id="grf-autofix" type="application/json">/*__AUTOFIX_JSON__*/</script>
  <script>
    (function () {
      "use strict";
      const DATA = JSON.parse(document.getElementById("grf-data").textContent);
      const AF = JSON.parse(document.getElementById("grf-autofix").textContent);

      // Light / dark mode
      const root = document.documentElement;
      const toggle = document.getElementById("themeToggle");
      function applyMode(mode) {
        root.setAttribute("data-theme", mode);
        toggle.textContent = mode === "dark" ? "Light mode" : "Dark mode";
        try { localStorage.setItem("grf-theme", mode); } catch (e) {}
      }
      let saved = null;
      try { saved = localStorage.getItem("grf-theme"); } catch (e) {}
      applyMode(saved || (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"));
      toggle.addEventListener("click", function () {
        applyMode(root.getAttribute("data-theme") === "dark" ? "light" : "dark");
      });

      // Copy buttons
      function copyText(text, btn) {
        const done = function () {
          const old = btn.textContent;
          btn.textContent = "Copied!";
          setTimeout(function () { btn.textContent = old; }, 1500);
        };
        if (navigator.clipboard && window.isSecureContext) {
          navigator.clipboard.writeText(text).then(done, function () { fallbackCopy(text, done); });
        } else {
          fallbackCopy(text, done);
        }
      }
      function fallbackCopy(text, done) {
        const ta = document.createElement("textarea");
        ta.value = text; ta.style.position = "fixed"; ta.style.opacity = "0";
        document.body.appendChild(ta); ta.select();
        try { document.execCommand("copy"); done(); } catch (e) {}
        document.body.removeChild(ta);
      }
      document.querySelectorAll("[data-copy-target]").forEach(function (btn) {
        btn.addEventListener("click", function () {
          const el = document.getElementById(btn.getAttribute("data-copy-target"));
          copyText(el.textContent, btn);
        });
      });

      // Install tabs
      const INSTALLS = {
        setup: "curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup",
        skill: "curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --skill   # or: npx skills add qybaihe/grf",
        mcp: "curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --mcp",
        windows: "$env:GRF_SETUP_ARGS=\"--setup\"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex",
        cargo: "cargo install --locked grf"
      };
      const installCmd = document.getElementById("installCmd");
      document.querySelectorAll("[data-install]").forEach(function (btn) {
        btn.addEventListener("click", function () {
          document.querySelectorAll("[data-install]").forEach(function (b) { b.classList.remove("active"); });
          btn.classList.add("active");
          installCmd.textContent = INSTALLS[btn.getAttribute("data-install")];
        });
      });

      // Autofix demo
      document.getElementById("afBefore").innerHTML = AF.beforeSvg;
      document.getElementById("afAfter").innerHTML = AF.afterSvg;
      document.getElementById("afBeforeCode").textContent = AF.beforeMmd;
      document.getElementById("afAfterCode").textContent = AF.afterMmd;

      // Theme explorer
      const PALETTES = {
        "default": ["#ececff", "#9370db", "#ffffff"],
        "editorial": ["#f5f5f5", "#2d3142", "#bf4520"],
        "zinc-light": ["#fafafa", "#18181b", "#2563eb"],
        "zinc-dark": ["#18181b", "#fafafa", "#60a5fa"],
        "graphite": ["#ffffff", "#222222", "#666666"],
        "enterprise": ["#ffffff", "#3b82f6", "#f59e0b"],
        "github-light": ["#ffffff", "#1f2328", "#0969da"],
        "github-dark": ["#0d1117", "#e6edf3", "#4493f8"],
        "tokyo-night": ["#1a1b26", "#a9b1d6", "#7aa2f7"],
        "tokyo-night-storm": ["#24283b", "#a9b1d6", "#7aa2f7"],
        "catppuccin-mocha": ["#1e1e2e", "#cdd6f4", "#cba6f7"],
        "catppuccin-latte": ["#eff1f5", "#4c4f69", "#8839ef"],
        "nord": ["#2e3440", "#d8dee9", "#88c0d0"],
        "dracula": ["#282a36", "#f8f8f2", "#bd93f9"],
        "solarized-light": ["#fdf6e3", "#586e75", "#268bd2"],
        "solarized-dark": ["#002b36", "#93a1a1", "#268bd2"],
        "sketch": ["#fffdf8", "#1e1e1e", "#ffe066"],
        "sketch-dark": ["#1e2028", "#f1f3f5", "#ffd43b"],
        "blueprint": ["#0f2a43", "#e3f2fd", "#ffb300"],
        "terminal": ["#0a0a0a", "#e5e5e5", "#ff5a36"],
        "cjk-editorial": ["#fdfcfa", "#334155", "#b45309"],
        "cjk-ink": ["#faf6ee", "#2b2a26", "#b83b2e"]
      };

      const DEFAULT_THEME = { approval: "cjk-editorial", microservices: "tokyo-night", cicd: "blueprint", ragflow: "editorial" };
      let currentDiagram = "approval";
      let currentTheme = DEFAULT_THEME.approval;
      let currentFamily = "all";

      const diagramBtns = document.getElementById("diagramBtns");
      const themeRail = document.getElementById("themeRail");
      const stageView = document.getElementById("stageView");

      DATA.diagrams.forEach(function (d) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "btn" + (d.id === currentDiagram ? " active" : "");
        b.textContent = d.title;
        b.title = d.desc;
        b.setAttribute("data-diagram", d.id);
        b.addEventListener("click", function () {
          currentDiagram = d.id;
          setTheme(DEFAULT_THEME[d.id] || currentTheme);
          updateDiagramButtons();
        });
        diagramBtns.appendChild(b);
      });

      const themeButtons = {};
      let lastFamily = null;
      DATA.themes.forEach(function (t) {
        if (t.family !== lastFamily) {
          const g = document.createElement("div");
          g.className = "rail-group";
          g.textContent = t.family;
          g.setAttribute("data-group", t.family);
          themeRail.appendChild(g);
          lastFamily = t.family;
        }
        const b = document.createElement("button");
        b.type = "button";
        b.className = "theme-item";
        b.setAttribute("data-theme-name", t.name);
        const colors = (PALETTES[t.name] || ["#fff", "#333", "#999"]).map(function (c) {
          return '<i style="background:' + c + '"></i>';
        }).join("");
        b.innerHTML = '<span class="swatches">' + colors + '</span><span>' + t.name + '</span><span class="mode-dot">' + t.mode + '</span>';
        b.addEventListener("click", function () { setTheme(t.name); });
        themeRail.appendChild(b);
        themeButtons[t.name] = b;
      });

      function updateDiagramButtons() {
        document.querySelectorAll("[data-diagram]").forEach(function (b) {
          b.classList.toggle("active", b.getAttribute("data-diagram") === currentDiagram);
        });
      }

      function getDiag() {
        return DATA.diagrams.find(function (d) { return d.id === currentDiagram; });
      }
      function getTheme() {
        return DATA.themes.find(function (t) { return t.name === currentTheme; });
      }

      function setTheme(name) {
        currentTheme = name;
        Object.keys(themeButtons).forEach(function (k) {
          themeButtons[k].classList.toggle("active", k === name);
        });
        renderStage();
      }

      function renderStage() {
        const svg = DATA.gallery[currentDiagram][currentTheme];
        const t = getTheme();
        const d = getDiag();
        const st = DATA.stats[currentDiagram][currentTheme];
        stageView.innerHTML = svg;
        const inner = stageView.querySelector("svg");
        if (inner) {
          inner.setAttribute("width", st.w);
          inner.setAttribute("height", st.h);
          const z = stageView.className.match(/zoom-(\w+)/);
          if (z && z[1] === "150") {
            inner.setAttribute("width", Math.round(st.w * 1.5));
            inner.setAttribute("height", Math.round(st.h * 1.5));
          }
        }
        document.getElementById("activeThemeName").textContent = t.name;
        document.getElementById("activeThemeFamily").textContent = t.family;
        document.getElementById("activeThemeMode").textContent = t.mode;
        document.getElementById("activeThemeDesc").textContent = d.title + " — " + t.desc;
        const seed = (t.name.indexOf("sketch") !== -1 || t.name === "cjk-ink") ? " --seed 42" : "";
        document.getElementById("activeCmd").textContent = "grf render " + d.file + " --theme " + t.name + seed + " -o out.svg";
        document.getElementById("activeStats").textContent =
          st.nodes + " nodes · " + st.edges + " edges · " + st.crossings + " crossings · " +
          st.lowContrast + " low_contrast · " + st.w + "×" + st.h;
      }

      function visibleThemes() {
        return DATA.themes.filter(function (t) { return currentFamily === "all" || t.family === currentFamily; });
      }
      function stepTheme(delta) {
        const list = visibleThemes();
        let idx = list.findIndex(function (t) { return t.name === currentTheme; });
        if (idx === -1) idx = 0;
        const next = list[(idx + delta + list.length) % list.length];
        setTheme(next.name);
        themeButtons[next.name].scrollIntoView({ block: "nearest" });
      }
      document.getElementById("prevTheme").addEventListener("click", function () { stepTheme(-1); });
      document.getElementById("nextTheme").addEventListener("click", function () { stepTheme(1); });

      document.querySelectorAll("[data-family]").forEach(function (btn) {
        btn.addEventListener("click", function () {
          document.querySelectorAll("[data-family]").forEach(function (b) { b.classList.remove("active"); });
          btn.classList.add("active");
          currentFamily = btn.getAttribute("data-family");
          document.querySelectorAll(".rail-group").forEach(function (g) {
            g.style.display = (currentFamily === "all" || g.getAttribute("data-group") === currentFamily) ? "" : "none";
          });
          DATA.themes.forEach(function (t) {
            const show = currentFamily === "all" || t.family === currentFamily;
            themeButtons[t.name].classList.toggle("hidden", !show);
          });
          const vis = visibleThemes();
          if (!vis.some(function (t) { return t.name === currentTheme; })) {
            setTheme(vis[0].name);
          }
        });
      });

      document.querySelectorAll("[data-zoom]").forEach(function (btn) {
        btn.addEventListener("click", function () {
          document.querySelectorAll("[data-zoom]").forEach(function (b) { b.classList.remove("active"); });
          btn.classList.add("active");
          stageView.className = "stage-view zoom-" + btn.getAttribute("data-zoom");
          renderStage();
        });
      });

      document.getElementById("downloadSvg").addEventListener("click", function () {
        const svg = DATA.gallery[currentDiagram][currentTheme];
        const blob = new Blob([svg], { type: "image/svg+xml;charset=utf-8" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = "grf-" + currentDiagram + "-" + currentTheme + ".svg";
        document.body.appendChild(a); a.click(); document.body.removeChild(a);
        setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
      });

      document.addEventListener("keydown", function (e) {
        const tag = (e.target && e.target.tagName) || "";
        if (tag === "INPUT" || tag === "TEXTAREA" || e.metaKey || e.ctrlKey || e.altKey) return;
        if (e.key === "ArrowRight") { stepTheme(1); e.preventDefault(); }
        if (e.key === "ArrowLeft") { stepTheme(-1); e.preventDefault(); }
      });

      setTheme(currentTheme);
    })();
  </script>
</body>
</html>
"""


if __name__ == "__main__":
    main()
