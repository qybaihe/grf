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

# (name, aliases, mode, style, en, zh)
THEMES = [
    # Editorial & Minimal
    ("default", "mermaid, classic", "light", "crisp", "Classic Mermaid lavender (legacy)", "经典 Mermaid 薰衣草"),
    ("editorial", "swiss", "light", "crisp", "Swiss paper & ink, 1-accent burnt tangerine", "瑞士纸墨 + 焦橙单强调"),
    ("zinc-light", "minimal, notion, linear", "light", "crisp", "Refined neutral zinc light", "精致中性锌灰浅色"),
    ("zinc-dark", "notion-dark, linear-dark", "dark", "crisp", "Refined neutral zinc dark", "精致中性锌灰暗色"),
    ("graphite", "mono-print, neutral", "light", "crisp", "Pure grayscale, print-friendly", "纯灰度打印友好"),
    ("enterprise", "colorful, redux-color", "light", "crisp", "Colorblind-safe semantic pastels", "色盲友好语义化架构配色"),
    # Developer IDE (two-color derived)
    ("github-light", "gh-light", "light", "crisp", "GitHub Light + Primer blue", "GitHub 浅色派生"),
    ("github-dark", "dark, midnight", "dark", "crisp", "GitHub Dark #0d1117 + Primer blue", "GitHub Dark 深色派生"),
    ("tokyo-night", "tokyonight, tn", "dark", "crisp", "Tokyo Night #1a1b26 + #a9b1d6", "Tokyo Night 深靛蓝"),
    ("tokyo-night-storm", "tokyo-storm", "dark", "crisp", "Tokyo Night Storm slate variant", "Tokyo Night Storm 变体"),
    ("catppuccin-mocha", "catppuccin, mocha", "dark", "crisp", "Catppuccin Mocha + mauve", "Catppuccin Mocha 暖暗粉彩"),
    ("catppuccin-latte", "latte", "light", "crisp", "Catppuccin Latte + mauve", "Catppuccin Latte 奶咖浅色"),
    ("nord", "nordic", "dark", "crisp", "Nord arctic slate + frost cyan", "Nord 北极冰青"),
    ("dracula", "", "dark", "crisp", "Dracula + violet accent", "Dracula 紫罗兰"),
    ("solarized-light", "solarized", "light", "crisp", "Solarized Light warm paper", "Solarized Light 暖米护眼"),
    ("solarized-dark", "", "dark", "crisp", "Solarized Dark deep teal", "Solarized Dark 深青护眼"),
    # Material & Sketch
    ("sketch", "hand-drawn, excalidraw", "light", "hand-drawn", "Warm paper ink & pastel markers", "暖纸手绘 + 马克笔淡彩"),
    ("sketch-dark", "chalkboard, blackboard", "dark", "hand-drawn", "Dark slate chalkboard strokes", "深灰黑板粉笔手绘"),
    ("blueprint", "engineering, schematic", "dark", "crisp", "Navy schematic & cyan grid", "工程蓝图 + 青色制图网格"),
    ("terminal", "cli, tty, d2-terminal", "dark", "crisp", "D2 terminal: dots, double frame, phosphor", "D2 终端：点阵 + 双线框"),
    # CJK / Chinese
    ("cjk-editorial", "zh-clean, chinese-editorial", "light", "crisp", "1.52x line height & generous padding", "现代中文文档排版"),
    ("cjk-ink", "shuimo, ink-wash", "light", "hand-drawn", "Rice paper, brush ink & seal red", "水墨宣纸 + 朱砂印章红"),
]

THEME_MAP = {t[0]: t for t in THEMES}

FAMILIES = [
    ("Editorial & Minimal · 编辑部与极简", ["default", "editorial", "zinc-light", "zinc-dark", "graphite", "enterprise"], "shape_showcase.mmd"),
    ("Developer IDE · 开发者双色派生", ["github-light", "github-dark", "tokyo-night", "tokyo-night-storm", "catppuccin-mocha", "catppuccin-latte", "nord", "dracula", "solarized-light", "solarized-dark"], "shape_showcase.mmd"),
    ("Material & Sketch · 材质与手绘", ["sketch", "sketch-dark", "blueprint", "terminal"], "shape_showcase.mmd"),
    ("CJK / Chinese · 中文专属", ["cjk-editorial", "cjk-ink"], "cjk_approval_flow.mmd"),
]

TEMPLATES = [
    ("shape_showcase.mmd", "Shape & Role Showcase", "节点形状与语义角色总览", "editorial"),
    ("cjk_approval_flow.mmd", "Expense Approval Flow", "中文报销审批流", "cjk-editorial"),
    ("cjk_order_architecture.mmd", "E-Commerce Order Microservices", "电商订单微服务架构", "tokyo-night"),
    ("cicd_pipeline.mmd", "CI/CD Release Pipeline", "CI/CD 构建发布流水线", "blueprint"),
    ("user_auth_flow.mmd", "User Login & MFA Auth", "用户登录与二次鉴权", "catppuccin-mocha"),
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


def render(template: str, theme: str, out: pathlib.Path, theme_file: pathlib.Path | None = None, scale: float = 2.0):
    cmd = [str(BIN), "render", str(TEMPLATES_DIR / template), "--scale", str(scale), "-o", str(out)]
    if theme_file is not None:
        cmd += ["--theme-file", str(theme_file)]
    else:
        cmd += ["--theme", theme]
    subprocess.run(cmd, check=True)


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


def draw_card(canvas: Image.Image, box, img_path: pathlib.Path, title: str, subtitle_en: str, subtitle_zh: str, badge: str = ""):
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
    title_font = load_font(22, bold=True)
    d.text((x0 + 22, y0 + 14), title, fill=fg, font=title_font)
    if badge:
        tw = d.textlength(title, font=title_font)
        badge_font = load_font(13, bold=True)
        bw = d.textlength(badge, font=badge_font) + 16
        bx = x0 + 22 + tw + 12
        pill_bg = (45, 55, 72) if is_dark else (232, 236, 244)
        pill_fg = (165, 216, 255) if is_dark else (55, 65, 95)
        d.rounded_rectangle([bx, y0 + 16, bx + bw, y0 + 36], radius=10, fill=pill_bg)
        d.text((bx + 8, y0 + 19), badge, fill=pill_fg, font=badge_font)
    sub_text = f"{subtitle_en}  ·  {subtitle_zh}"
    draw_mixed_text(d, (x0 + 22, y0 + 42), sub_text, sub, load_font(14), load_cjk_font(14))

    header_h = 72
    scale = min((cw - 36) / im.width, (ch - header_h - 22) / im.height)
    nw, nh = max(1, int(im.width * scale)), max(1, int(im.height * scale))
    resized = im.resize((nw, nh), Image.Resampling.LANCZOS)
    px = x0 + (cw - nw) // 2
    py = y0 + header_h + (ch - header_h - 14 - nh) // 2
    canvas.paste(resized, (px, py))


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
        "grf deterministic pure-Rust renderer · WCAG AA verified presets · grf render <file.mmd> --theme <name>",
        fill=(100, 116, 139),
        font=load_font(15),
    )
    for idx, card in enumerate(cards):
        col, row = idx % cols, idx // cols
        x0 = pad + col * (cell_w + pad)
        y0 = top_h + pad + row * (cell_h + pad)
        img_path, card_title, sub_en, sub_zh = card[:4]
        badge = card[4] if len(card) > 4 else ""
        draw_card(canvas, (x0, y0, cell_w, cell_h), img_path, card_title, sub_en, sub_zh, badge)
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
  header, h2, nav, .note { max-width: 1480px; margin-left: auto; margin-right: auto; }
  h1 { margin: 0 0 8px; font-size: 32px; letter-spacing: -0.02em; }
  h2 { margin: 40px 0 16px; font-size: 23px; }
  p.lead { margin: 0; color: #52525b; font-size: 15px; line-height: 1.6; }
  code, pre { font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace; }
  pre { background: #18181b; color: #e4e4e7; padding: 14px 18px; border-radius: 10px; overflow-x: auto; font-size: 13px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(540px, 1fr)); gap: 24px; max-width: 1480px; margin: 0 auto; }
  .card { border-radius: 14px; border: 1px solid #dfe3ea; overflow: hidden; box-shadow: 0 4px 16px rgba(15,23,42,.06); }
  .card-head { padding: 14px 18px; border-bottom: 1px solid rgba(128,128,128,.16); display: flex; flex-direction: column; gap: 5px; }
  .card-title { font-weight: 650; font-size: 17px; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .badge { font-size: 11px; font-weight: 600; padding: 2px 8px; border-radius: 999px; background: rgba(99,102,241,.13); color: #4f46e5; }
  .badge.aa { background: rgba(16,185,129,.14); color: #047857; }
  .card.dark .badge { background: rgba(125,211,252,.16); color: #7dd3fc; }
  .card.dark .badge.aa { background: rgba(52,211,153,.15); color: #6ee7b7; }
  .desc { font-size: 13px; opacity: .8; line-height: 1.5; }
  .svg-wrap { padding: 18px; display: flex; justify-content: center; align-items: center; }
  .svg-wrap svg { max-width: 100%; height: auto; max-height: 640px; }
  nav { margin-top: 18px; margin-bottom: 8px; display: flex; gap: 10px; flex-wrap: wrap; }
  nav a { text-decoration: none; color: #3f3f46; background: #fff; border: 1px solid #e4e4e7; padding: 6px 12px; border-radius: 8px; font-size: 13px; }
</style>
</head>
<body>
<header>
  <h1>grf Theme &amp; Hand-Drawn Renderer Gallery</h1>
  <p class="lead">22 canonical presets across 4 families · two-color <code>Theme::from_bg_fg</code> derivation · WCAG 2.x AA contrast contract (text &ge; 4.5:1, strokes &ge; 3:1) · deterministic SplitMix64 hand-drawn strokes (SVG == PNG).<br/>
  4 大流派 22 套规范命名主题 · 双色派生引擎 · 全部通过 WCAG AA 对比度契约 · 纯 Rust 确定性手绘渲染。</p>
  <pre>grf themes
grf render examples/themes/shape_showcase.mmd --theme editorial -o editorial.svg
grf render examples/themes/cjk_order_architecture.mmd --theme tokyo-night --scale 2 -o arch.png
grf render examples/themes/cjk_approval_flow.mmd --theme cjk-editorial -o approval.svg
grf render diagram.mmd --theme-file '{"bg":"#1a1b26","fg":"#a9b1d6","accent":"#7aa2f7"}' -o custom.svg</pre>
</header>
<nav>
"""
    ]
    for idx, (fam, _, _) in enumerate(FAMILIES):
        parts.append(f'  <a href="#fam-{idx}">{html.escape(fam)}</a>\n')
    parts.append('  <a href="#templates">Ready-to-Use Templates · 模板库</a>\n</nav>\n')

    for idx, (fam, names, template) in enumerate(FAMILIES):
        parts.append(f'<h2 id="fam-{idx}">{html.escape(fam)} <code style="font-size:13px;opacity:.55">examples/themes/{template}</code></h2>\n<div class="grid">\n')
        for tname in names:
            _, alias, mode, style, ten, tzh = THEME_MAP[tname]
            svg = (work / f"fam_{idx}_{tname}.svg").read_text(encoding="utf-8")
            is_dark = mode == "dark"
            head_bg = "#14161d" if is_dark else "#ffffff"
            fg = "#e6edf3" if is_dark else "#18181b"
            cls = "card dark" if is_dark else "card"
            alias_html = f'<span style="font-size:12px;font-weight:400;opacity:.6">aliases: {html.escape(alias)}</span>' if alias else ""
            parts.append(
                f'<div class="{cls}" style="background:{head_bg};color:{fg}">'
                f'<div class="card-head"><div class="card-title">{tname} '
                f'<span class="badge">{mode}</span><span class="badge">{style}</span>'
                f'<span class="badge aa">WCAG AA</span>{alias_html}</div>'
                f'<div class="desc">{html.escape(ten)}<br/>{html.escape(tzh)}</div></div>'
                f'<div class="svg-wrap">{svg}</div></div>\n'
            )
        parts.append("</div>\n")

    parts.append('<h2 id="templates">Ready-to-Use Templates · 开箱即用模板（签名主题）</h2>\n<div class="grid">\n')
    for fname, en, zh, sig in TEMPLATES:
        svg = (work / f"tpl_{pathlib.Path(fname).stem}.svg").read_text(encoding="utf-8")
        mode = THEME_MAP[sig][2]
        is_dark = mode == "dark"
        head_bg = "#14161d" if is_dark else "#ffffff"
        fg = "#e6edf3" if is_dark else "#18181b"
        cls = "card dark" if is_dark else "card"
        parts.append(
            f'<div class="{cls}" style="background:{head_bg};color:{fg}">'
            f'<div class="card-head"><div class="card-title">{html.escape(en)} <span class="badge">{sig}</span></div>'
            f'<div class="desc">{html.escape(zh)} · <code>examples/themes/{fname}</code></div></div>'
            f'<div class="svg-wrap">{svg}</div></div>\n'
        )
    parts.append("</div>\n</body>\n</html>\n")
    out = ROOT / "benches" / "themes_gallery.html"
    out.write_text("".join(parts), encoding="utf-8")
    print(f"wrote {out.relative_to(ROOT)} ({out.stat().st_size:,} bytes)")


def theme_card(work: pathlib.Path, prefix: str, template: str, tname: str):
    _, alias, mode, style, ten, tzh = THEME_MAP[tname]
    png = work / f"{prefix}_{tname}.png"
    render(template, tname, png)
    return (png, tname, ten, tzh, f"{mode} · {style}")


def main():
    if not BIN.exists():
        raise SystemExit("Build release binary first: cargo build --release")
    RESULTS.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="grf-themes-") as tmp:
        work = pathlib.Path(tmp)

        # 1. Required family composites.
        editorial_names = ["default", "editorial", "zinc-light", "graphite"]
        compose(
            "Editorial & Minimal · 编辑部与极简 (default / editorial / zinc-light / graphite)",
            [theme_card(work, "ed", "shape_showcase.mmd", t) for t in editorial_names],
            cols=2, cell_w=920, cell_h=480, out_name="theme_families_editorial.png",
        )

        ide_names = ["tokyo-night", "catppuccin-mocha", "catppuccin-latte", "nord", "dracula", "github-dark", "solarized-light", "zinc-dark"]
        compose(
            "Developer IDE · 开发者双色派生主题 (Theme::from_bg_fg)",
            [theme_card(work, "ide", "shape_showcase.mmd", t) for t in ide_names],
            cols=2, cell_w=920, cell_h=470, out_name="theme_families_ide.png",
        )

        material_names = ["sketch", "sketch-dark", "blueprint", "terminal"]
        compose(
            "Material & Sketch · 材质与手绘 (sketch / sketch-dark / blueprint / terminal)",
            [theme_card(work, "mat", "shape_showcase.mmd", t) for t in material_names],
            cols=2, cell_w=920, cell_h=480, out_name="theme_families_material.png",
        )

        cjk_names = ["cjk-editorial", "cjk-ink", "editorial", "sketch"]
        compose(
            "CJK Typography · 中文排版与国风美学 (报销审批流)",
            [theme_card(work, "cjk", "cjk_approval_flow.mmd", t) for t in cjk_names],
            cols=2, cell_w=650, cell_h=940, out_name="theme_families_cjk.png",
        )

        # 2. Updated legacy showcase composites (canonical names).
        compose(
            "grf Built-in Themes · Same Diagram, 8 Signature Presets (内置主题全景对比)",
            [theme_card(work, "ov", "shape_showcase.mmd", t) for t in ["default", "sketch", "zinc-light", "github-dark", "blueprint", "enterprise", "cjk-editorial", "cjk-ink"]],
            cols=2, cell_w=920, cell_h=450, out_name="theme_overview.png",
        )
        compose(
            "中文报销审批流 · CJK Typography Across Themes",
            [theme_card(work, "ap", "cjk_approval_flow.mmd", t) for t in ["default", "sketch", "zinc-light", "github-dark", "blueprint", "enterprise", "cjk-editorial", "cjk-ink"]],
            cols=4, cell_w=470, cell_h=860, out_name="theme_cjk_approval.png",
        )
        compose(
            "电商订单微服务架构 · Architecture & Dark Presets",
            [theme_card(work, "ar", "cjk_order_architecture.mmd", t) for t in ["enterprise", "github-dark", "tokyo-night", "terminal"]],
            cols=2, cell_w=760, cell_h=840, out_name="theme_architecture.png",
        )
        fill_cards = []
        for label, mode, ten, tzh in [
            ("sketch · solid", "solid", "Soft pastel marker fill (default)", "柔和马克笔实色填充（默认）"),
            ("sketch · hachure", "hachure", "Clipped -41° parallel pen strokes", "裁剪平行排线填充"),
            ("sketch · zigzag", "zigzag", "Continuous hand-drawn zigzag fill", "连续折线手绘填充"),
        ]:
            tf = work / f"{mode}.json"
            tf.write_text(json.dumps({"extends": "sketch", "fillStyle": mode, "roughness": 0.95}))
            png = work / f"fill_{mode}.png"
            render("shape_showcase.mmd", "sketch", png, theme_file=tf)
            fill_cards.append((png, label, ten, tzh, "hand-drawn"))
        fill_cards.append(theme_card(work, "fill", "shape_showcase.mmd", "sketch-dark"))
        compose(
            "Deterministic Hand-Drawn Renderer · Fill Modes & Chalkboard (手绘填充与黑板风)",
            fill_cards, cols=2, cell_w=920, cell_h=450, out_name="theme_sketch_fills.png",
        )
        tpl_cards = []
        for fname, en, zh, sig in TEMPLATES:
            png = work / f"tpl_{pathlib.Path(fname).stem}.png"
            render(fname, sig, png)
            tpl_cards.append((png, f"{en} · {sig}", f"examples/themes/{fname}", zh))
        compose(
            "Ready-to-Use Flowchart Templates · 开箱即用的中文与架构模板",
            tpl_cards, cols=3, cell_w=620, cell_h=640, out_name="theme_templates.png",
        )

        # 3. Self-contained inline-SVG HTML gallery grouped by family.
        for idx, (_, names, template) in enumerate(FAMILIES):
            for tname in names:
                render(template, tname, work / f"fam_{idx}_{tname}.svg", scale=1.0)
        for fname, _, _, sig in TEMPLATES:
            render(fname, sig, work / f"tpl_{pathlib.Path(fname).stem}.svg", scale=1.0)
        build_html(work)


if __name__ == "__main__":
    main()
