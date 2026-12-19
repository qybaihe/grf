#!/usr/bin/env python3
"""Render grf built-in theme showcase composites (PNG) and a self-contained HTML gallery.

Usage:
    cargo build --release
    python3 benches/render_themes_gallery.py

Requires Pillow (`pip install pillow`) for PNG card composition. Uses only the
embedded OFL fonts; no proprietary system fonts are copied or required.
"""

from __future__ import annotations

import html
import json
import pathlib
import subprocess
import tempfile

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "grf"
RESULTS = ROOT / "benches" / "results"
TEMPLATES_DIR = ROOT / "examples" / "themes"

THEMES = [
    ("default", "mermaid", "Mermaid-compatible lavender", "经典 Mermaid 薰衣草"),
    ("sketch", "hand-drawn", "Hand-drawn ink & pastel markers", "手绘笔触 + 马克笔淡彩"),
    ("minimal", "notion / linear", "Neutral off-white & crisp zinc", "Notion / Linear 极简中性"),
    ("dark", "midnight", "GitHub-dark slate, indigo & teal", "GitHub Dark 高对比深色"),
    ("blueprint", "engineering", "Navy schematic & cyan drafting grid", "工程蓝图 + 青色制图网格"),
    ("enterprise", "colorful", "Colorblind-safe semantic pastels", "色盲友好语义化架构配色"),
    ("cjk-editorial", "zh-clean", "1.52x line height & generous padding", "现代中文文档排版"),
    ("cjk-ink", "shuimo", "Rice paper, brush ink & seal red", "水墨宣纸 + 朱砂印章红"),
]

TEMPLATES = [
    ("shape_showcase.mmd", "Shape & Role Showcase", "节点形状与语义角色总览", "sketch"),
    ("cjk_approval_flow.mmd", "Expense Approval Flow", "中文报销审批流", "cjk-editorial"),
    ("cjk_order_architecture.mmd", "E-Commerce Order Microservices", "电商订单微服务架构", "enterprise"),
    ("cicd_pipeline.mmd", "CI/CD Release Pipeline", "CI/CD 构建发布流水线", "blueprint"),
    ("user_auth_flow.mmd", "User Login & MFA Auth", "用户登录与二次鉴权", "dark"),
    ("decision_tree.mmd", "Incident Triage Decision Tree", "故障应急决策树", "cjk-ink"),
]


def load_font(size: int, bold: bool = False):
    candidates = [
        ("/System/Library/Fonts/HelveticaNeue.ttc", 1 if bold else 0),
        ("/System/Library/Fonts/Supplemental/Arial.ttf", 0),
    ]
    for path, idx in candidates:
        if pathlib.Path(path).exists():
            try:
                return ImageFont.truetype(path, size, index=idx)
            except Exception:
                pass
    return ImageFont.load_default()


def load_cjk_font(size: int):
    for path in [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
    ]:
        if pathlib.Path(path).exists():
            try:
                return ImageFont.truetype(path, size)
            except Exception:
                pass
    return load_font(size)


def render(template: str, theme: str, fmt: str, out: pathlib.Path, theme_file: pathlib.Path | None = None, scale: float = 2.0):
    cmd = [str(BIN), "render", str(TEMPLATES_DIR / template), "--scale", str(scale), "-o", str(out)]
    if theme_file is not None:
        cmd += ["--theme-file", str(theme_file)]
    else:
        cmd += ["--theme", theme]
    subprocess.run(cmd, check=True)


def draw_card(canvas: Image.Image, box, img_path: pathlib.Path, title: str, subtitle_en: str, subtitle_zh: str):
    x0, y0, cw, ch = box
    im = Image.open(img_path).convert("RGB")
    bg = im.getpixel((3, 3))
    is_dark = (bg[0] * 0.299 + bg[1] * 0.587 + bg[2] * 0.114) < 110

    shadow = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([x0 + 3, y0 + 5, x0 + cw + 3, y0 + ch + 5], radius=16, fill=(15, 23, 42, 28))
    canvas.paste(Image.alpha_composite(canvas.crop((0, 0, *canvas.size)).convert("RGBA"), shadow.filter(ImageFilter.GaussianBlur(6))).convert("RGB"), (0, 0))

    d = ImageDraw.Draw(canvas)
    border = (56, 68, 86) if is_dark else (214, 218, 226)
    d.rounded_rectangle([x0, y0, x0 + cw, y0 + ch], radius=16, fill=bg, outline=border, width=1)

    fg = (238, 243, 250) if is_dark else (24, 28, 36)
    sub = (168, 180, 196) if is_dark else (100, 108, 122)
    d.text((x0 + 22, y0 + 14), title, fill=fg, font=load_font(22, bold=True))
    sub_text = f"{subtitle_en}  ·  {subtitle_zh}"
    d.text((x0 + 22, y0 + 42), sub_text, fill=sub, font=load_cjk_font(14))

    header_h = 72
    scale = min((cw - 36) / im.width, (ch - header_h - 22) / im.height)
    nw, nh = max(1, int(im.width * scale)), max(1, int(im.height * scale))
    resized = im.resize((nw, nh), Image.Resampling.LANCZOS)
    px = x0 + (cw - nw) // 2
    py = y0 + header_h + (ch - header_h - 14 - nh) // 2
    canvas.paste(resized, (px, py))


def draw_mixed_text(draw: ImageDraw.ImageDraw, xy, text: str, fill, latin_font, cjk_font):
    x, y = xy
    buf = ""
    buf_cjk = None
    for ch in text:
        is_cjk = ord(ch) > 0x2E7F
        if buf_cjk is not None and is_cjk != buf_cjk:
            f = cjk_font if buf_cjk else latin_font
            draw.text((x, y), buf, fill=fill, font=f)
            x += draw.textlength(buf, font=f)
            buf = ""
        buf += ch
        buf_cjk = is_cjk
    if buf:
        f = cjk_font if buf_cjk else latin_font
        draw.text((x, y), buf, fill=fill, font=f)


def compose(title: str, cards, cols: int, cell_w: int, cell_h: int, out_name: str):
    rows = (len(cards) + cols - 1) // cols
    pad = 26
    top_h = 86
    w = cols * cell_w + (cols + 1) * pad
    h = top_h + rows * cell_h + (rows + 1) * pad
    canvas = Image.new("RGB", (w, h), (240, 242, 246))
    d = ImageDraw.Draw(canvas)
    draw_mixed_text(d, (pad + 4, 18), title, (17, 24, 39), load_font(30, bold=True), load_cjk_font(27))
    d.text(
        (pad + 4, 56),
        "Generated deterministically by grf (pure Rust, zero GPU)  ·  grf render <file.mmd> --theme <name>",
        fill=(100, 116, 139),
        font=load_font(15),
    )
    for idx, (img_path, card_title, sub_en, sub_zh) in enumerate(cards):
        col, row = idx % cols, idx // cols
        x0 = pad + col * (cell_w + pad)
        y0 = top_h + pad + row * (cell_h + pad)
        draw_card(canvas, (x0, y0, cell_w, cell_h), img_path, card_title, sub_en, sub_zh)
    out_path = RESULTS / out_name
    canvas.save(out_path, optimize=True)
    print(f"wrote {out_path.relative_to(ROOT)} ({w}x{h})")


def build_html(work: pathlib.Path):
    parts = [
        """<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width, initial-scale=1"/>
<title>grf Themes Gallery · 内置主题与手绘渲染画廊</title>
<style>
  :root { color-scheme: light; }
  body { margin: 0; padding: 40px 28px 72px; background: #f4f5f8; color: #18181b;
         font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Hiragino Sans GB", "Segoe UI", sans-serif; }
  header { max-width: 1440px; margin: 0 auto 32px; }
  h1 { margin: 0 0 8px; font-size: 32px; letter-spacing: -0.02em; }
  h2 { margin: 36px 0 16px; font-size: 22px; }
  p.lead { margin: 0; color: #52525b; font-size: 15px; line-height: 1.6; }
  code, pre { font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace; }
  pre { background: #18181b; color: #e4e4e7; padding: 14px 18px; border-radius: 10px; overflow-x: auto; font-size: 13px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(520px, 1fr)); gap: 24px; max-width: 1440px; margin: 0 auto; }
  .card { border-radius: 14px; border: 1px solid #dfe3ea; overflow: hidden; box-shadow: 0 4px 16px rgba(15,23,42,.06); }
  .card-head { padding: 14px 18px; border-bottom: 1px solid rgba(128,128,128,.16); display: flex; flex-direction: column; gap: 4px; }
  .card-title { font-weight: 650; font-size: 17px; display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .badge { font-size: 11px; font-weight: 600; padding: 2px 8px; border-radius: 999px; background: rgba(99,102,241,.14); color: #4f46e5; }
  .card.dark .badge { background: rgba(125,211,252,.16); color: #7dd3fc; }
  .desc { font-size: 13px; opacity: .78; line-height: 1.5; }
  .swatches { display: flex; gap: 6px; margin-top: 4px; }
  .sw { width: 18px; height: 18px; border-radius: 5px; border: 1px solid rgba(128,128,128,.35); }
  .svg-wrap { padding: 18px; display: flex; justify-content: center; align-items: center; }
  .svg-wrap svg { max-width: 100%; height: auto; max-height: 620px; }
  nav { max-width: 1440px; margin: 18px auto 8px; display: flex; gap: 10px; flex-wrap: wrap; }
  nav a { text-decoration: none; color: #3f3f46; background: #fff; border: 1px solid #e4e4e7; padding: 6px 12px; border-radius: 8px; font-size: 13px; }
</style>
</head>
<body>
<header>
  <h1>grf Theme &amp; Hand-Drawn Renderer Gallery</h1>
  <p class="lead">8 built-in presets · deterministic SplitMix64 hand-drawn strokes (SVG == PNG) · Mermaid <code>%%{init}%%</code> compatibility · CJK-tuned line height &amp; padding.<br/>
  8 套内置主题 · 纯 Rust 确定性手绘笔触 · 兼容 Mermaid <code>themeVariables</code> · 专为中英混排优化行高与留白。</p>
  <pre>grf themes
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-editorial -o approval.svg
grf render examples/themes/shape_showcase.mmd --theme sketch --seed 42 --scale 2 -o sketch.png
grf render examples/themes/user_auth_flow.mmd --theme cjk-ink --font /path/to/LXGWWenKai-Regular.ttf -o ink.png</pre>
</header>
<nav>
"""
    ]
    for fname, en, zh, _ in TEMPLATES:
        parts.append(f'  <a href="#{fname}">{html.escape(en)} · {html.escape(zh)}</a>\n')
    parts.append("</nav>\n")

    for fname, en, zh, _ in TEMPLATES:
        parts.append(f'<h2 id="{fname}" style="max-width:1440px;margin-left:auto;margin-right:auto;">{html.escape(en)} · {html.escape(zh)} <code style="font-size:13px;opacity:.6">examples/themes/{fname}</code></h2>\n')
        parts.append('<div class="grid">\n')
        for tname, alias, ten, tzh in THEMES:
            svg_path = work / f"{pathlib.Path(fname).stem}__{tname}.svg"
            svg = svg_path.read_text(encoding="utf-8")
            # Extract background color from the first background rect.
            is_dark = tname in ("dark", "blueprint")
            head_bg = "#161b22" if tname == "dark" else ("#12314e" if tname == "blueprint" else "#ffffff")
            fg = "#e6edf3" if is_dark else "#18181b"
            cls = "card dark" if is_dark else "card"
            kind = "hand-drawn" if tname in ("sketch", "cjk-ink") else "crisp"
            parts.append(
                f'<div class="{cls}" style="background:{head_bg};color:{fg}">'
                f'<div class="card-head"><div class="card-title">{tname} <span class="badge">{kind}</span>'
                f'<span style="font-size:12px;font-weight:400;opacity:.65">{html.escape(alias)}</span></div>'
                f'<div class="desc">{html.escape(ten)}<br/>{html.escape(tzh)}</div></div>'
                f'<div class="svg-wrap">{svg}</div></div>\n'
            )
        parts.append("</div>\n")
    parts.append("</body>\n</html>\n")
    out = ROOT / "benches" / "themes_gallery.html"
    out.write_text("".join(parts), encoding="utf-8")
    print(f"wrote {out.relative_to(ROOT)} ({out.stat().st_size:,} bytes)")


def main():
    if not BIN.exists():
        raise SystemExit("Build release binary first: cargo build --release")
    RESULTS.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="grf-themes-") as tmp:
        work = pathlib.Path(tmp)

        # 1. Same representative mixed CJK+Latin shape showcase across all 8 themes.
        overview_cards = []
        for tname, alias, ten, tzh in THEMES:
            png = work / f"showcase_{tname}.png"
            render("shape_showcase.mmd", tname, "png", png)
            overview_cards.append((png, tname, ten, tzh))
        compose(
            "grf Built-in Themes · Same Diagram, 8 Presets (内置主题全景对比)",
            overview_cards,
            cols=2,
            cell_w=920,
            cell_h=450,
            out_name="theme_overview.png",
        )

        # 2. Chinese approval flow across all 8 themes.
        approval_cards = []
        for tname, alias, ten, tzh in THEMES:
            png = work / f"approval_{tname}.png"
            render("cjk_approval_flow.mmd", tname, "png", png)
            approval_cards.append((png, tname, ten, tzh))
        compose(
            "中文报销审批流 · CJK Typography Across All Themes",
            approval_cards,
            cols=4,
            cell_w=470,
            cell_h=860,
            out_name="theme_cjk_approval.png",
        )

        # 3. Microservice architecture on semantic & dark presets.
        arch_cards = []
        for tname in ["enterprise", "dark", "blueprint", "cjk-editorial"]:
            _, alias, ten, tzh = next(t for t in THEMES if t[0] == tname)
            png = work / f"arch_{tname}.png"
            render("cjk_order_architecture.mmd", tname, "png", png)
            arch_cards.append((png, tname, ten, tzh))
        compose(
            "电商订单微服务架构 · Architecture & Dark Presets",
            arch_cards,
            cols=2,
            cell_w=760,
            cell_h=840,
            out_name="theme_architecture.png",
        )

        # 4. Hand-drawn fill modes: solid, hachure, zigzag, and cjk-ink.
        fill_cards = []
        for label, mode, ten, tzh in [
            ("sketch · solid", "solid", "Soft pastel marker fill (default)", "柔和马克笔实色填充（默认）"),
            ("sketch · hachure", "hachure", "Clipped -41° parallel pen strokes", "裁剪平行排线填充"),
            ("sketch · zigzag", "zigzag", "Continuous hand-drawn zigzag fill", "连续折线手绘填充"),
        ]:
            tf = work / f"{mode}.json"
            tf.write_text(json.dumps({"extends": "sketch", "fillStyle": mode, "roughness": 0.95}))
            png = work / f"fill_{mode}.png"
            render("shape_showcase.mmd", "sketch", "png", png, theme_file=tf)
            fill_cards.append((png, label, ten, tzh))
        ink_png = work / "fill_ink.png"
        render("shape_showcase.mmd", "cjk-ink", "png", ink_png)
        fill_cards.append((ink_png, "cjk-ink · shuimo", "Rice paper & cinnabar seal red", "水墨宣纸 + 朱砂点缀"))
        compose(
            "Deterministic Hand-Drawn Renderer · Fill Modes & Ink Style (手绘填充与水墨风)",
            fill_cards,
            cols=2,
            cell_w=920,
            cell_h=450,
            out_name="theme_sketch_fills.png",
        )

        # 5. All 6 ready-to-use templates in their signature themes.
        tpl_cards = []
        for fname, en, zh, sig in TEMPLATES:
            png = work / f"tpl_{pathlib.Path(fname).stem}.png"
            render(fname, sig, "png", png)
            tpl_cards.append((png, f"{en} · {sig}", f"examples/themes/{fname}", zh))
        compose(
            "Ready-to-Use Flowchart Templates · 开箱即用的中文与架构模板",
            tpl_cards,
            cols=3,
            cell_w=620,
            cell_h=640,
            out_name="theme_templates.png",
        )

        # 6. Self-contained inline-SVG HTML gallery (all 6 templates x 8 themes).
        for fname, _, _, _ in TEMPLATES:
            for tname, _, _, _ in THEMES:
                svg_out = work / f"{pathlib.Path(fname).stem}__{tname}.svg"
                render(fname, tname, "svg", svg_out, scale=1.0)
        build_html(work)


if __name__ == "__main__":
    main()
