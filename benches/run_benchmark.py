#!/usr/bin/env python3
"""Reproducible Phase 1B benchmark: `grf` vs `@mermaid-js/mermaid-cli` (Chromium).

Usage:
    python3 benches/run_benchmark.py                 # full run (grf x7, mmdc x5 per chart)
    python3 benches/run_benchmark.py --grf-runs 5 --mmdc-runs 3
    python3 benches/run_benchmark.py --skip-composites

Outputs:
    benches/out/bench/{grf,mmdc}/<id>.{svg,png}   Gitignored rendered pairs
    benches/results/metrics.json                 Raw samples + summary statistics
    benches/results/compare_<id>.png             Labeled side-by-side PNG cards (6 charts)
    benches/gallery.html                         Self-contained inline-SVG visual gallery
"""

from __future__ import annotations

import argparse
import html
import json
import math
import os
import platform
import random
import re
import resource
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BENCHES = ROOT / "benches"
sys.path.insert(0, str(BENCHES))
from svg_geometry import analyze_svg  # noqa: E402

CORPUS_DIR = BENCHES / "corpus"
MMDC_DIR = BENCHES / "mmdc"
MMDC_BIN = MMDC_DIR / "node_modules" / ".bin" / "mmdc"
PUPPETEER_CFG = MMDC_DIR / "puppeteer-config.json"
GRF_BIN = ROOT / "target" / "release" / "grf"
OUT_DIR = BENCHES / "out" / "bench"
RESULTS_DIR = BENCHES / "results"
CHROME_BIN = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
CHROME_APP = Path("/Applications/Google Chrome.app")

REPRESENTATIVE = [
    "01_otel_demo_ja",
    "02_airflow_retry_policies",
    "04_ragflow_syncer",
    "08_argo_workflows_tracing",
    "12_riscv32i_core",
    "13_phaser3_rex_layers",
    "16_velora_order_fulfillment",
]


def run_cmd(cmd: list[str], env: dict | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, env=env)


def dir_bytes(p: Path) -> int:
    if not p.exists():
        return 0
    if p.is_file():
        return p.stat().st_size
    total = 0
    for root, _dirs, files in os.walk(p):
        for f in files:
            fp = Path(root) / f
            if not fp.is_symlink():
                try:
                    total += fp.stat().st_size
                except OSError:
                    pass
    return total


def pkg_version(path: Path) -> str:
    try:
        return json.loads(path.read_text())["version"]
    except Exception:
        return "unknown"


def setup_mmdc() -> dict:
    if not MMDC_BIN.exists():
        MMDC_DIR.mkdir(parents=True, exist_ok=True)
        if not (MMDC_DIR / "package.json").exists():
            subprocess.run(["npm", "init", "-y"], cwd=MMDC_DIR, check=True, capture_output=True)
        env = os.environ.copy()
        if CHROME_BIN.exists():
            env["PUPPETEER_SKIP_DOWNLOAD"] = "true"
        print("Installing @mermaid-js/mermaid-cli in benches/mmdc ...", flush=True)
        subprocess.run(
            ["npm", "install", "@mermaid-js/mermaid-cli", "--no-audit", "--no-fund"],
            cwd=MMDC_DIR,
            env=env,
            check=True,
        )
    cfg = {
        "args": [
            "--no-sandbox",
            "--disable-background-timer-throttling",
            "--disable-backgrounding-occluded-windows",
            "--disable-renderer-backgrounding",
        ],
        "protocolTimeout": 45000,
    }
    if CHROME_BIN.exists():
        cfg["executablePath"] = str(CHROME_BIN)
    PUPPETEER_CFG.write_text(json.dumps(cfg, indent=2) + "\n")

    nm = MMDC_DIR / "node_modules"
    chrome_ver = (
        run_cmd([str(CHROME_BIN), "--version"]).stdout.strip() if CHROME_BIN.exists() else "puppeteer-bundled"
    )
    puppeteer_cache = Path.home() / ".cache" / "puppeteer"
    browser_bytes = CHROME_BIN.stat().st_size if CHROME_BIN.exists() else 0
    nm_bytes = dir_bytes(nm)
    return {
        "mermaid_cli_version": pkg_version(nm / "@mermaid-js" / "mermaid-cli" / "package.json"),
        "mermaid_version": pkg_version(nm / "mermaid" / "package.json"),
        "puppeteer_version": pkg_version(nm / "puppeteer" / "package.json"),
        "node_version": run_cmd(["node", "--version"]).stdout.strip(),
        "browser": chrome_ver,
        "browser_binary_path": str(CHROME_BIN) if CHROME_BIN.exists() else "puppeteer-cache",
        "node_modules_bytes": nm_bytes,
        "browser_binary_bytes": browser_bytes,
        "chrome_app_bundle_bytes": dir_bytes(CHROME_APP) if CHROME_APP.exists() else 0,
        "puppeteer_cache_bytes": dir_bytes(puppeteer_cache),
        "install_footprint_bytes": nm_bytes + browser_bytes,
    }


def stats(samples: list[float]) -> dict:
    s = sorted(samples)
    n = len(s)
    p95_idx = max(0, math.ceil(0.95 * n) - 1)
    return {
        "runs": n,
        "median_ms": round(statistics.median(s) * 1000.0, 3),
        "p95_ms": round(s[p95_idx] * 1000.0, 3),
        "min_ms": round(s[0] * 1000.0, 3),
        "max_ms": round(s[-1] * 1000.0, 3),
        "mean_ms": round(statistics.mean(s) * 1000.0, 3),
    }


def timed(cmd: list[str]) -> tuple[float, int]:
    t0 = time.perf_counter()
    p = subprocess.run(cmd, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    dt = time.perf_counter() - t0
    return dt, p.returncode


def peak_rss_bytes(cmd: list[str]) -> int | None:
    """macOS `/usr/bin/time -l` reports `maximum resident set size` (bytes) for the
    process and waited-for children (for mmdc this includes the Chrome helper tree)."""
    time_bin = Path("/usr/bin/time")
    if not time_bin.exists():
        return None
    p = subprocess.run([str(time_bin), "-l", *cmd], cwd=ROOT, capture_output=True, text=True)
    m = re.search(r"^\s*(\d+)\s+maximum resident set size", p.stderr, re.MULTILINE)
    if m:
        return int(m.group(1))
    m = re.search(r"^\s*(\d+)\s+Maximum resident set size \(kbytes\)", p.stderr, re.MULTILINE)
    return int(m.group(1)) * 1024 if m else None


def svg_intrinsic_size(svg_path: Path) -> tuple[int, int]:
    head = svg_path.read_text(encoding="utf-8")[:2048]
    vb = re.search(r'viewBox="([^"]+)"', head)
    if vb:
        nums = [float(x) for x in re.findall(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?", vb.group(1))]
        if len(nums) == 4:
            return max(1, math.ceil(nums[2])), max(1, math.ceil(nums[3]))
    return 1200, 800


def percentile_agg(medians: list[float]) -> dict:
    return {
        "median_of_chart_medians_ms": round(statistics.median(medians), 3),
        "mean_of_chart_medians_ms": round(statistics.mean(medians), 3),
        "min_chart_median_ms": round(min(medians), 3),
        "max_chart_median_ms": round(max(medians), 3),
        "sum_of_chart_medians_ms": round(sum(medians), 3),
    }


def build_gallery(charts: list[dict], summary: dict, out_svg_dir: Path) -> None:
    def inline_svg(p: Path) -> str:
        s = p.read_text(encoding="utf-8")
        return re.sub(
            r"<svg\b([^>]*)>",
            lambda m: '<svg'
            + re.sub(r'\swidth="[^"]*"|\sheight="[^"]*"', "", m.group(1))
            + ' width="100%" height="100%" preserveAspectRatio="xMidYMid meet" style="display:block">',
            s,
            count=1,
        )

    cards_html = []
    for c in charts:
        cid = c["id"]
        g_svg = out_svg_dir / "grf" / f"{cid}.svg"
        m_svg = out_svg_dir / "mmdc" / f"{cid}.svg"
        g_ok = g_svg.exists()
        m_ok = m_svg.exists()
        g_body = inline_svg(g_svg) if g_ok else "<p class='fail'>render failed</p>"
        m_body = inline_svg(m_svg) if m_ok else "<p class='fail'>render failed</p>"
        cards_html.append(
            f"""<section class="card" id="{cid}">
  <header>
    <div><h2>{html.escape(cid)}</h2>
      <div class="sub"><a href="{html.escape(c['repo_url'])}">{html.escape(c['repo'])}</a> &middot;
      <code>{html.escape(c['file_path'])}</code> &middot; License: {html.escape(c['license'])} &middot; Dir: {html.escape(str(c['direction']))}</div>
    </div>
    <div class="chips">
      <span>{c['nodes']} nodes</span><span>{c['edges']} edges</span><span>{c['subgraphs']} subgraphs</span>
      <span>grf: {c['grf']['svg_stats']['median_ms']:.2f} ms</span><span>mmdc: {c['mmdc']['svg_stats']['median_ms']:.1f} ms</span>
    </div>
  </header>
  <div class="pair">
    <div class="pane">
      <div class="bar grf">grf &mdash; {c['grf_crossings_svg']} SVG crossings ({c['grf_crossings_lint']} lint), {c['grf_svg_geom']['width']:.0f}&times;{c['grf_svg_geom']['height']:.0f}px, {c['grf_lint_errors']} lint errors</div>
      <div class="viewport">{g_body}</div>
    </div>
    <div class="pane">
      <div class="bar mmdc">mermaid-cli &mdash; {c['mmdc_crossings_svg']} SVG crossings, {c.get('mmdc_svg_geom', {}).get('width', 0):.0f}&times;{c.get('mmdc_svg_geom', {}).get('height', 0):.0f}px</div>
      <div class="viewport">{m_body}</div>
    </div>
  </div>
</section>"""
        )

    doc = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>grf vs mermaid-cli &mdash; Phase 1B Visual Gallery</title>
<style>
  body {{ margin: 0; padding: 28px; background: #f6f8fa; color: #1f2328; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }}
  h1 {{ margin: 0 0 8px; font-size: 26px; }}
  .lead {{ color: #57606a; margin-bottom: 20px; line-height: 1.5; }}
  .kpis {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; margin-bottom: 24px; }}
  .kpi {{ background: #fff; border: 1px solid #d0d7de; border-radius: 8px; padding: 12px 14px; }}
  .kpi b {{ display: block; font-size: 20px; margin-top: 4px; }}
  .kpi span {{ font-size: 12px; color: #57606a; }}
  .card {{ background: #fff; border: 1px solid #d0d7de; border-radius: 10px; padding: 16px; margin-bottom: 24px; }}
  .card header {{ display: flex; flex-wrap: wrap; justify-content: space-between; gap: 8px; margin-bottom: 12px; }}
  .card h2 {{ margin: 0; font-size: 18px; }}
  .sub {{ font-size: 12px; color: #57606a; margin-top: 4px; }}
  .chips span {{ display: inline-block; background: #eef1f4; border-radius: 12px; padding: 3px 9px; font-size: 12px; margin-left: 4px; }}
  .pair {{ display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }}
  .pane {{ border: 1px solid #d0d7de; border-radius: 8px; overflow: hidden; }}
  .bar {{ padding: 7px 10px; font-size: 12px; font-weight: 600; border-bottom: 1px solid #eaeef2; background: #fbfcfd; }}
  .bar.grf {{ color: #0a5c36; }} .bar.mmdc {{ color: #5a32a3; }}
  .viewport {{ height: 640px; padding: 8px; background: #fff; }}
  .fail {{ color: #cf222e; padding: 20px; }}
  a {{ color: #0969da; text-decoration: none; }}
</style></head><body>
<h1>grf vs mermaid-cli &mdash; 20 Real-World Mermaid Flowcharts</h1>
<div class="lead">Left: <b>grf</b> (pure Rust, zero-GPU, deterministic Sugiyama + geometry lint). Right: <b>mermaid-cli {summary['environment']['mmdc']['mermaid_cli_version']}</b> (Mermaid {summary['environment']['mmdc']['mermaid_version']} on {html.escape(summary['environment']['mmdc']['browser'])}). All SVGs are embedded inline; click zoom in browser to inspect full vector detail.</div>
<div class="kpis">
  <div class="kpi"><span>grf stripped binary</span><b>{summary['environment']['grf_binary_bytes'] / 1e6:.3f} MB</b></div>
  <div class="kpi"><span>mmdc install + Chrome bin</span><b>{summary['environment']['mmdc']['install_footprint_bytes'] / 1e6:.1f} MB</b></div>
  <div class="kpi"><span>Median cold-start (sum of 20)</span><b>{summary['grf_cold_start']['sum_of_chart_medians_ms']:.1f} ms vs {summary['mmdc_cold_start']['sum_of_chart_medians_ms']:.0f} ms</b></div>
  <div class="kpi"><span>Speedup (per-chart medians)</span><b>{summary['speedup_median_of_ratios']:.1f}&times;</b></div>
  <div class="kpi"><span>Peak RSS median (grf vs mmdc)</span><b>{summary['grf_peak_rss_median_mb']:.1f} MB vs {summary['mmdc_peak_rss_median_mb']:.0f} MB</b></div>
  <div class="kpi"><span>SVG edge crossings (20 charts)</span><b>{summary['grf_total_svg_crossings']} vs {summary['mmdc_total_svg_crossings']}</b></div>
</div>
{''.join(cards_html)}
</body></html>"""
    (BENCHES / "gallery.html").write_text(doc, encoding="utf-8")


def refresh_pngs_only() -> None:
    """Re-render untimed PNG pairs and update compatibility counts in metrics.json."""
    metrics_path = RESULTS_DIR / "metrics.json"
    data = json.loads(metrics_path.read_text(encoding="utf-8"))
    setup_mmdc()
    manifest = json.loads((CORPUS_DIR / "manifest.json").read_text(encoding="utf-8"))
    g_pass = m_pass = 0
    for entry in manifest:
        cid = entry["id"]
        mmd = str(CORPUS_DIR / entry["file"])
        g_png = OUT_DIR / "grf" / f"{cid}.png"
        m_svg = OUT_DIR / "mmdc" / f"{cid}.svg"
        m_png = OUT_DIR / "mmdc" / f"{cid}.png"
        g_rc = subprocess.run(
            [str(GRF_BIN), "render", mmd, "-o", str(g_png), "--scale", "2"],
            cwd=ROOT, capture_output=True,
        ).returncode
        mw, mh = svg_intrinsic_size(m_svg) if m_svg.exists() else (1200, 800)
        max_dim = min(max(mw, mh), 1800)
        if sys.platform == "darwin":
            subprocess.run(["pkill", "-f", "Google Chrome.*--headless"], capture_output=True)
            time.sleep(0.3)
        try:
            m_rc = subprocess.run(
                [str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", mmd, "-o", str(m_png), "-b", "white", "--size", str(max_dim), "--scale", "1"],
                cwd=ROOT, capture_output=True, timeout=60,
            ).returncode
        except subprocess.TimeoutExpired:
            m_rc = 124
        g_pass += int(g_rc == 0 and g_png.exists())
        m_pass += int(m_rc == 0 and m_png.exists())
        for c in data["charts"]:
            if c["id"] == cid:
                c["grf"]["png_ok"] = g_rc == 0
                c["mmdc"]["png_ok"] = m_rc == 0
        print(f"PNG {cid}: grf={'ok' if g_rc == 0 else 'fail'} mmdc={'ok' if m_rc == 0 else 'fail'}", flush=True)
    data["summary"]["compatibility"]["grf_png_pass"] = g_pass
    data["summary"]["compatibility"]["mmdc_png_pass"] = m_pass
    metrics_path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Updated PNG pass counts: grf={g_pass}/20, mmdc={m_pass}/20", flush=True)


def build_composites_pillow(charts: list[dict]) -> None:
    """Chrome-free side-by-side PNG cards using `grf` PNG + `qlmanage` SVG rasterization + Pillow."""
    from PIL import Image, ImageDraw, ImageFont

    mmdc_png_dir = OUT_DIR / "mmdc_png"
    mmdc_png_dir.mkdir(parents=True, exist_ok=True)
    font_path = None
    for cand in [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
    ]:
        if Path(cand).exists():
            font_path = cand
            break

    def get_font(sz: int):
        if font_path:
            try:
                return ImageFont.truetype(font_path, sz)
            except Exception:
                pass
        return ImageFont.load_default()

    f_title = get_font(22)
    f_meta = get_font(15)
    f_tag = get_font(16)

    for cid in REPRESENTATIVE:
        c = next(x for x in charts if x["id"] == cid)
        gg = c["grf_svg_geom"]
        mg = c.get("mmdc_svg_geom", {"width": 1200, "height": 800})
        aspect = max(gg["width"] / max(gg["height"], 1), mg["width"] / max(mg["height"], 1))
        pw = 900 if aspect < 1.6 else 1050
        ph = int(min(1100, max(420, pw / max(aspect, 0.35))))
        m_svg = OUT_DIR / "mmdc" / f"{cid}.svg"
        m_png = mmdc_png_dir / f"{cid}.png"
        subprocess.run(
            ["qlmanage", "-t", "-s", str(max(pw, ph) * 2), "-o", str(mmdc_png_dir), str(m_svg)],
            capture_output=True,
        )
        generated = mmdc_png_dir / f"{cid}.svg.png"
        if generated.exists():
            generated.replace(m_png)
        g_png = OUT_DIR / "grf" / f"{cid}.png"
        card_w = pw * 2 + 36
        card_h = ph + 108
        card = Image.new("RGB", (card_w, card_h), "#f6f8fa")
        draw = ImageDraw.Draw(card)
        draw.text((16, 12), f"{cid} — {c['repo']}", fill="#1f2328", font=f_title)
        meta = f"{c['nodes']} nodes · {c['edges']} edges · {c['subgraphs']} subgraphs · {c['license']}"
        mw_text = draw.textlength(meta, font=f_meta)
        draw.text((card_w - mw_text - 16, 16), meta, fill="#57606a", font=f_meta)
        for idx, (img_path, label, badge, color) in enumerate([
            (g_png, "grf (pure Rust)", f"{c['grf']['svg_stats']['median_ms']:.2f} ms · {c['grf_crossings_svg']} crossings", "#0a5c36"),
            (m_png, "mermaid-cli (Chromium)", f"{c['mmdc']['svg_stats']['median_ms']:.0f} ms · {c['mmdc_crossings_svg']} crossings", "#5a32a3"),
        ]):
            x0 = 12 + idx * (pw + 12)
            y0 = 48
            draw.rounded_rectangle([x0, y0, x0 + pw, y0 + ph + 36], radius=8, fill="#ffffff", outline="#d0d7de")
            draw.rectangle([x0 + 1, y0 + 1, x0 + pw - 1, y0 + 32], fill="#fbfcfd")
            draw.text((x0 + 10, y0 + 8), label, fill=color, font=f_tag)
            bw = draw.textlength(badge, font=f_tag)
            draw.text((x0 + pw - bw - 10, y0 + 8), badge, fill=color, font=f_tag)
            if img_path.exists():
                im = Image.open(img_path).convert("RGB")
                im.thumbnail((pw - 16, ph - 14), Image.Resampling.LANCZOS)
                card.paste(im, (x0 + (pw - im.width) // 2, y0 + 36 + (ph - im.height) // 2))
        card.save(RESULTS_DIR / f"compare_{cid}.png")


def run_reuse_mmdc(args: argparse.Namespace) -> None:
    """Phase 2A refresh: re-render/re-time only `grf`, reusing cached Phase 1B mmdc SVGs & timings."""
    metrics_path = RESULTS_DIR / "metrics.json"
    prev = json.loads(metrics_path.read_text(encoding="utf-8"))
    prev_charts = {c["id"]: c for c in prev["charts"]}

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    (OUT_DIR / "grf").mkdir(exist_ok=True)
    (OUT_DIR / "mmdc").mkdir(exist_ok=True)
    (OUT_DIR / "timing").mkdir(exist_ok=True)
    if not args.skip_build:
        subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)
    grf_bytes = GRF_BIN.stat().st_size
    print(f"grf Phase 2A stripped release binary: {grf_bytes:,} bytes", flush=True)

    env_info = dict(prev["summary"]["environment"])
    env_info.update({
        "date_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "grf_binary_bytes": grf_bytes,
        "grf_git_sha": run_cmd(["git", "rev-parse", "--short", "HEAD"]).stdout.strip(),
        "phase": "2A",
    })
    manifest = json.loads((CORPUS_DIR / "manifest.json").read_text(encoding="utf-8"))
    warmup_mmd = str(CORPUS_DIR / manifest[0]["file"])
    timed([str(GRF_BIN), "render", warmup_mmd, "-o", str(OUT_DIR / "timing" / "warmup_grf.svg")])

    charts = []
    for idx, entry in enumerate(manifest):
        cid = entry["id"]
        old = prev_charts[cid]
        mmd = str(CORPUS_DIR / entry["file"])
        g_tmp = str(OUT_DIR / "timing" / f"{cid}_grf.svg")
        g_cmd = [str(GRF_BIN), "render", mmd, "-o", g_tmp]
        g_samples = []
        for _ in range(args.grf_runs):
            dt, rc = timed(g_cmd)
            if rc == 0:
                g_samples.append(dt)
        g_rss = peak_rss_bytes(g_cmd)
        g_svg = OUT_DIR / "grf" / f"{cid}.svg"
        g_png = OUT_DIR / "grf" / f"{cid}.png"
        m_svg = OUT_DIR / "mmdc" / f"{cid}.svg"
        g_svg_rc = subprocess.run([str(GRF_BIN), "render", mmd, "-o", str(g_svg)], cwd=ROOT, capture_output=True).returncode
        g_png_rc = subprocess.run([str(GRF_BIN), "render", mmd, "-o", str(g_png), "--scale", "2"], cwd=ROOT, capture_output=True).returncode
        lint_proc = run_cmd([str(GRF_BIN), "lint", mmd, "--format", "json"])
        lint = json.loads(lint_proc.stdout) if lint_proc.returncode in (0, 1) else {"summary": {}}
        ls = lint.get("summary", {})
        g_geom = analyze_svg(g_svg)
        m_geom = old.get("mmdc_svg_geom") or (analyze_svg(m_svg) if m_svg.exists() else {})
        m_med = old["mmdc"]["svg_stats"]["median_ms"]
        g_med = statistics.median(g_samples) * 1000.0
        rec = {
            **entry,
            "nodes": ls.get("nodes", entry.get("nodes")),
            "edges": ls.get("edges", entry.get("edges")),
            "subgraphs": ls.get("clusters", entry.get("subgraphs")),
            "grf": {
                "svg_ok": g_svg_rc == 0,
                "png_ok": g_png_rc == 0,
                "timed_failures": 0,
                "svg_samples_ms": [round(x * 1000, 3) for x in g_samples],
                "svg_stats": stats(g_samples),
                "peak_rss_bytes": g_rss,
            },
            "mmdc": old["mmdc"],
            "grf_lint_errors": ls.get("errors", -1),
            "grf_lint_warnings": ls.get("warnings", -1),
            "grf_lint_infos": ls.get("infos", -1),
            "grf_crossings_lint": ls.get("total_edge_crossings", -1),
            "grf_crossings_svg": g_geom.get("edge_crossings", -1),
            "grf_svg_geom": g_geom,
            "mmdc_crossings_svg": m_geom.get("edge_crossings", old["mmdc_crossings_svg"]),
            "mmdc_svg_geom": m_geom,
            "phase1b_grf_crossings_lint": old.get("phase1b_grf_crossings_lint", old["grf_crossings_lint"]),
            "phase1b_grf_crossings_svg": old.get("phase1b_grf_crossings_svg", old["grf_crossings_svg"]),
            "speedup": round(m_med / g_med, 2),
        }
        charts.append(rec)
        print(
            f"[{idx+1:2d}/20] {cid:30s} grf={g_med:6.2f}ms (rss={g_rss/1e6:4.1f}MB) "
            f"cross={rec['grf_crossings_lint']}/{rec['grf_crossings_svg']} (1B:{old['grf_crossings_lint']}/{old['grf_crossings_svg']}) "
            f"vs mmdc={rec['mmdc_crossings_svg']}",
            flush=True,
        )

    all_mmds = [str(CORPUS_DIR / e["file"]) for e in manifest]
    batch_grf_single, batch_grf_both, batch_grf_seq = [], [], []
    for rep in range(3):
        dt, _ = timed([str(GRF_BIN), "batch", str(OUT_DIR / "timing" / "grf_batch"), *all_mmds, "--format", "svg"])
        batch_grf_single.append(dt)
        if rep < 2:
            dt, _ = timed([str(GRF_BIN), "batch", str(OUT_DIR / "timing" / "grf_batch_both"), *all_mmds, "--format", "both", "--scale", "2"])
            batch_grf_both.append(dt)
            t0 = time.perf_counter()
            for i, m in enumerate(all_mmds):
                subprocess.run([str(GRF_BIN), "render", m, "-o", str(OUT_DIR / "timing" / f"seq_g_{i}.svg")], cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            batch_grf_seq.append(time.perf_counter() - t0)

    g_meds = [c["grf"]["svg_stats"]["median_ms"] for c in charts]
    m_meds = [c["mmdc"]["svg_stats"]["median_ms"] for c in charts]
    ratios = [c["speedup"] for c in charts]
    g_rsss = [c["grf"]["peak_rss_bytes"] for c in charts]
    old_summary = prev["summary"]
    summary = {
        "environment": env_info,
        "methodology": {
            "grf_runs_per_chart": args.grf_runs,
            "mmdc_runs_per_chart": "reused from Phase 1B (5 interleaved runs/chart)",
            "crossings": "grf: `grf lint` + svg_geometry.py on grf SVG; mmdc: cached Phase 1B svg_geometry.py",
        },
        "compatibility": {
            "grf_svg_pass": sum(1 for c in charts if c["grf"]["svg_ok"]),
            "grf_png_pass": sum(1 for c in charts if c["grf"]["png_ok"]),
            "mmdc_svg_pass": old_summary["compatibility"]["mmdc_svg_pass"],
            "mmdc_png_pass": old_summary["compatibility"]["mmdc_png_pass"],
            "total": len(charts),
        },
        "grf_cold_start": percentile_agg(g_meds),
        "mmdc_cold_start": old_summary["mmdc_cold_start"],
        "speedup_median_of_ratios": round(statistics.median(ratios), 2),
        "speedup_ratio_of_sums": round(sum(m_meds) / sum(g_meds), 2),
        "grf_peak_rss_median_mb": round(statistics.median(g_rsss) / 1e6, 2),
        "grf_peak_rss_max_mb": round(max(g_rsss) / 1e6, 2),
        "mmdc_peak_rss_median_mb": old_summary["mmdc_peak_rss_median_mb"],
        "mmdc_peak_rss_max_mb": old_summary["mmdc_peak_rss_max_mb"],
        "grf_total_lint_crossings": sum(c["grf_crossings_lint"] for c in charts),
        "grf_total_svg_crossings": sum(c["grf_crossings_svg"] for c in charts),
        "mmdc_total_svg_crossings": old_summary["mmdc_total_svg_crossings"],
        "grf_total_lint_errors": sum(c["grf_lint_errors"] for c in charts),
        "phase1b_grf_total_lint_crossings": old_summary.get("phase1b_grf_total_lint_crossings", old_summary["grf_total_lint_crossings"]),
        "phase1b_grf_total_svg_crossings": old_summary.get("phase1b_grf_total_svg_crossings", old_summary["grf_total_svg_crossings"]),
        "batch_20_charts": {
            "grf_sequential_processes_svg": stats(batch_grf_seq),
            "grf_single_process_batch_svg": stats(batch_grf_single),
            "grf_single_process_batch_svg_and_png2x": stats(batch_grf_both),
            "mmdc_sequential_processes_svg": old_summary["batch_20_charts"]["mmdc_sequential_processes_svg"],
            "mmdc_warm_browser_batch_svg": old_summary["batch_20_charts"]["mmdc_warm_browser_batch_svg"],
        },
    }
    metrics_path.write_text(
        json.dumps({"summary": summary, "charts": charts}, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    build_gallery(charts, summary, OUT_DIR)
    print(f"Wrote {metrics_path} and {BENCHES / 'gallery.html'}", flush=True)
    if not args.skip_composites:
        build_composites_pillow(charts)
        print(f"Wrote side-by-side PNGs to {RESULTS_DIR}", flush=True)
    print(json.dumps({k: v for k, v in summary.items() if k not in ("environment", "methodology")}, indent=2))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--grf-runs", type=int, default=7)
    ap.add_argument("--mmdc-runs", type=int, default=5)
    ap.add_argument("--skip-build", action="store_true")
    ap.add_argument("--skip-composites", action="store_true")
    ap.add_argument("--reuse-mmdc", action="store_true", help="Reuse cached mmdc SVGs and metrics; re-time only grf")
    ap.add_argument("--refresh-pngs", action="store_true", help="Only re-render untimed PNGs and update metrics.json")
    args = ap.parse_args()

    if args.refresh_pngs:
        refresh_pngs_only()
        return
    if args.reuse_mmdc:
        run_reuse_mmdc(args)
        return

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    RESULTS_DIR.mkdir(parents=True, exist_ok=True)
    (OUT_DIR / "grf").mkdir(exist_ok=True)
    (OUT_DIR / "mmdc").mkdir(exist_ok=True)
    (OUT_DIR / "timing").mkdir(exist_ok=True)

    if not args.skip_build:
        print("Building grf --release ...", flush=True)
        subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)
    grf_bytes = GRF_BIN.stat().st_size
    print(f"grf stripped release binary: {grf_bytes:,} bytes", flush=True)

    mmdc_env = setup_mmdc()
    cpu = run_cmd(["sysctl", "-n", "machdep.cpu.brand_string"]).stdout.strip()
    mem_bytes = int(run_cmd(["sysctl", "-n", "hw.memsize"]).stdout.strip() or "0")
    env_info = {
        "date_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "platform": platform.platform(),
        "cpu": cpu,
        "logical_cpus": os.cpu_count(),
        "ram_bytes": mem_bytes,
        "rustc_version": run_cmd(["rustc", "--version"]).stdout.strip(),
        "cargo_version": run_cmd(["cargo", "--version"]).stdout.strip(),
        "grf_binary_bytes": grf_bytes,
        "grf_git_sha": run_cmd(["git", "rev-parse", "--short", "HEAD"]).stdout.strip(),
        "mmdc": mmdc_env,
    }
    print(f"mmdc {mmdc_env['mermaid_cli_version']} (mermaid {mmdc_env['mermaid_version']}), footprint={mmdc_env['install_footprint_bytes']:,} bytes", flush=True)

    manifest = json.loads((CORPUS_DIR / "manifest.json").read_text(encoding="utf-8"))
    warmup_mmd = str(CORPUS_DIR / manifest[0]["file"])
    timed([str(GRF_BIN), "render", warmup_mmd, "-o", str(OUT_DIR / "timing" / "warmup_grf.svg")])
    timed([str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", warmup_mmd, "-o", str(OUT_DIR / "timing" / "warmup_mmdc.svg"), "-b", "white"])

    charts = []
    for idx, entry in enumerate(manifest):
        cid = entry["id"]
        mmd = str(CORPUS_DIR / entry["file"])
        g_tmp = str(OUT_DIR / "timing" / f"{cid}_grf.svg")
        m_tmp = str(OUT_DIR / "timing" / f"{cid}_mmdc.svg")
        g_cmd = [str(GRF_BIN), "render", mmd, "-o", g_tmp]
        m_cmd = [str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", mmd, "-o", m_tmp, "-b", "white"]

        # Interleave grf and mmdc runs in a deterministic shuffled schedule to cancel drift.
        schedule = ["grf"] * args.grf_runs + ["mmdc"] * args.mmdc_runs
        random.Random(1000 + idx).shuffle(schedule)
        g_samples, m_samples = [], []
        g_fail = m_fail = 0
        for tool in schedule:
            if tool == "grf":
                dt, rc = timed(g_cmd)
                if rc == 0:
                    g_samples.append(dt)
                else:
                    g_fail += 1
            else:
                dt, rc = timed(m_cmd)
                if rc == 0:
                    m_samples.append(dt)
                else:
                    m_fail += 1

        g_rss = peak_rss_bytes(g_cmd)
        m_rss = peak_rss_bytes(m_cmd)

        # Final SVG + PNG outputs for both engines.
        g_svg = OUT_DIR / "grf" / f"{cid}.svg"
        g_png = OUT_DIR / "grf" / f"{cid}.png"
        m_svg = OUT_DIR / "mmdc" / f"{cid}.svg"
        m_png = OUT_DIR / "mmdc" / f"{cid}.png"
        g_svg_rc = subprocess.run([str(GRF_BIN), "render", mmd, "-o", str(g_svg)], cwd=ROOT, capture_output=True).returncode
        g_png_rc = subprocess.run([str(GRF_BIN), "render", mmd, "-o", str(g_png), "--scale", "2"], cwd=ROOT, capture_output=True).returncode
        m_svg_rc = subprocess.run([str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", mmd, "-o", str(m_svg), "-b", "white"], cwd=ROOT, capture_output=True).returncode
        mw, mh = svg_intrinsic_size(m_svg) if m_svg.exists() else (1200, 800)
        max_dim = min(max(mw, mh), 1800)
        if sys.platform == "darwin":
            subprocess.run(["pkill", "-f", "Google Chrome.*--headless"], capture_output=True)
            time.sleep(0.3)
        try:
            m_png_rc = subprocess.run(
                [str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", mmd, "-o", str(m_png), "-b", "white", "--size", str(max_dim), "--scale", "1"],
                cwd=ROOT,
                capture_output=True,
                timeout=60,
            ).returncode
        except subprocess.TimeoutExpired:
            m_png_rc = 124

        lint_proc = run_cmd([str(GRF_BIN), "lint", mmd, "--format", "json"])
        lint = json.loads(lint_proc.stdout) if lint_proc.returncode in (0, 1) else {"summary": {}}
        ls = lint.get("summary", {})
        g_geom = analyze_svg(g_svg) if g_svg.exists() else {}
        m_geom = analyze_svg(m_svg) if m_svg.exists() else {}

        # Update manifest counts in-memory from mmdc AST-equivalent SVG node count if grf had failed (not the case now).
        rec = {
            **entry,
            "nodes": ls.get("nodes", entry.get("nodes")),
            "edges": ls.get("edges", entry.get("edges")),
            "subgraphs": ls.get("clusters", entry.get("subgraphs")),
            "grf": {
                "svg_ok": g_svg_rc == 0,
                "png_ok": g_png_rc == 0,
                "timed_failures": g_fail,
                "svg_samples_ms": [round(x * 1000, 3) for x in g_samples],
                "svg_stats": stats(g_samples) if g_samples else None,
                "peak_rss_bytes": g_rss,
            },
            "mmdc": {
                "svg_ok": m_svg_rc == 0,
                "png_ok": m_png_rc == 0,
                "timed_failures": m_fail,
                "svg_samples_ms": [round(x * 1000, 3) for x in m_samples],
                "svg_stats": stats(m_samples) if m_samples else None,
                "peak_rss_bytes": m_rss,
            },
            "grf_lint_errors": ls.get("errors", -1),
            "grf_lint_warnings": ls.get("warnings", -1),
            "grf_crossings_lint": ls.get("total_edge_crossings", -1),
            "grf_crossings_svg": g_geom.get("edge_crossings", -1),
            "grf_svg_geom": g_geom,
            "mmdc_crossings_svg": m_geom.get("edge_crossings", -1),
            "mmdc_svg_geom": m_geom,
            "speedup": round(m_samples and statistics.median(m_samples) / statistics.median(g_samples), 2) if g_samples and m_samples else None,
        }
        charts.append(rec)
        print(
            f"[{idx+1:2d}/20] {cid:30s} grf={rec['grf']['svg_stats']['median_ms']:6.2f}ms (rss={g_rss/1e6 if g_rss else 0:4.1f}MB) "
            f"mmdc={rec['mmdc']['svg_stats']['median_ms']:7.1f}ms (rss={m_rss/1e6 if m_rss else 0:4.1f}MB) "
            f"cross={rec['grf_crossings_lint']}/{rec['grf_crossings_svg']} vs {rec['mmdc_crossings_svg']}",
            flush=True,
        )

    # Batch throughput measurements.
    print("Measuring batch throughput ...", flush=True)
    all_mmds = [str(CORPUS_DIR / e["file"]) for e in manifest]
    batch_grf_seq, batch_grf_single, batch_grf_both, batch_mmdc_seq, batch_mmdc_warm = [], [], [], [], []
    for rep in range(3):
        dt, _ = timed([str(GRF_BIN), "batch", str(OUT_DIR / "timing" / "grf_batch"), *all_mmds, "--format", "svg"])
        batch_grf_single.append(dt)
        if rep < 2:
            dt, _ = timed([str(GRF_BIN), "batch", str(OUT_DIR / "timing" / "grf_batch_both"), *all_mmds, "--format", "both", "--scale", "2"])
            batch_grf_both.append(dt)
            dt, _ = timed(["node", str(BENCHES / "mmdc_batch.mjs"), str(PUPPETEER_CFG), str(OUT_DIR / "timing" / "mmdc_warm"), *all_mmds])
            batch_mmdc_warm.append(dt)
            t0 = time.perf_counter()
            for i, m in enumerate(all_mmds):
                subprocess.run(
                    [str(GRF_BIN), "render", m, "-o", str(OUT_DIR / "timing" / f"seq_g_{i}.svg")],
                    cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                )
            batch_grf_seq.append(time.perf_counter() - t0)
            t0 = time.perf_counter()
            for i, m in enumerate(all_mmds):
                subprocess.run(
                    [str(MMDC_BIN), "-q", "-p", str(PUPPETEER_CFG), "-i", m, "-o", str(OUT_DIR / "timing" / f"seq_m_{i}.svg"), "-b", "white"],
                    cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                )
            batch_mmdc_seq.append(time.perf_counter() - t0)

    g_meds = [c["grf"]["svg_stats"]["median_ms"] for c in charts if c["grf"]["svg_stats"]]
    m_meds = [c["mmdc"]["svg_stats"]["median_ms"] for c in charts if c["mmdc"]["svg_stats"]]
    ratios = [c["speedup"] for c in charts if c["speedup"]]
    g_rsss = [c["grf"]["peak_rss_bytes"] for c in charts if c["grf"]["peak_rss_bytes"]]
    m_rsss = [c["mmdc"]["peak_rss_bytes"] for c in charts if c["mmdc"]["peak_rss_bytes"]]

    summary = {
        "environment": env_info,
        "methodology": {
            "grf_runs_per_chart": args.grf_runs,
            "mmdc_runs_per_chart": args.mmdc_runs,
            "schedule": "1 warmup per tool, then interleaved shuffled per-process SVG renders (time.perf_counter)",
            "peak_rss": "macOS /usr/bin/time -l 'maximum resident set size' (bytes) per process tree (mmdc includes Node + Chrome helpers)",
            "rusage_children_maxrss_bytes": resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
            "crossings": "grf: `grf lint --format json` summary.total_edge_crossings AND svg_geometry.py on grf SVG; mmdc: svg_geometry.py Bezier-sampled SVG path intersections",
        },
        "compatibility": {
            "grf_svg_pass": sum(1 for c in charts if c["grf"]["svg_ok"]),
            "grf_png_pass": sum(1 for c in charts if c["grf"]["png_ok"]),
            "mmdc_svg_pass": sum(1 for c in charts if c["mmdc"]["svg_ok"]),
            "mmdc_png_pass": sum(1 for c in charts if c["mmdc"]["png_ok"]),
            "total": len(charts),
        },
        "grf_cold_start": percentile_agg(g_meds),
        "mmdc_cold_start": percentile_agg(m_meds),
        "speedup_median_of_ratios": round(statistics.median(ratios), 2),
        "speedup_ratio_of_sums": round(sum(m_meds) / sum(g_meds), 2),
        "grf_peak_rss_median_mb": round(statistics.median(g_rsss) / 1e6, 2),
        "grf_peak_rss_max_mb": round(max(g_rsss) / 1e6, 2),
        "mmdc_peak_rss_median_mb": round(statistics.median(m_rsss) / 1e6, 2),
        "mmdc_peak_rss_max_mb": round(max(m_rsss) / 1e6, 2),
        "grf_total_lint_crossings": sum(c["grf_crossings_lint"] for c in charts),
        "grf_total_svg_crossings": sum(c["grf_crossings_svg"] for c in charts),
        "mmdc_total_svg_crossings": sum(c["mmdc_crossings_svg"] for c in charts),
        "grf_total_lint_errors": sum(c["grf_lint_errors"] for c in charts),
        "batch_20_charts": {
            "grf_sequential_processes_svg": stats(batch_grf_seq),
            "grf_single_process_batch_svg": stats(batch_grf_single),
            "grf_single_process_batch_svg_and_png2x": stats(batch_grf_both),
            "mmdc_sequential_processes_svg": stats(batch_mmdc_seq),
            "mmdc_warm_browser_batch_svg": stats(batch_mmdc_warm),
        },
    }
    (RESULTS_DIR / "metrics.json").write_text(
        json.dumps({"summary": summary, "charts": charts}, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    build_gallery(charts, summary, OUT_DIR)
    print(f"Wrote {RESULTS_DIR / 'metrics.json'} and {BENCHES / 'gallery.html'}", flush=True)

    if not args.skip_composites:
        cards = []
        for cid in REPRESENTATIVE:
            c = next(x for x in charts if x["id"] == cid)
            gg = c["grf_svg_geom"]
            mg = c["mmdc_svg_geom"]
            aspect = max(gg["width"] / max(gg["height"], 1), mg["width"] / max(mg["height"], 1))
            pw = 900 if aspect < 1.6 else 1050
            ph = int(min(1100, max(420, pw / max(aspect, 0.35))))
            cards.append({
                "title": f"{cid} — {c['repo']}",
                "meta": f"{c['nodes']} nodes · {c['edges']} edges · {c['subgraphs']} subgraphs · {c['license']}",
                "grf_svg": str(OUT_DIR / "grf" / f"{cid}.svg"),
                "mmdc_svg": str(OUT_DIR / "mmdc" / f"{cid}.svg"),
                "grf_badge": f"{c['grf']['svg_stats']['median_ms']:.2f} ms · {c['grf_crossings_svg']} crossings",
                "mmdc_badge": f"{c['mmdc']['svg_stats']['median_ms']:.0f} ms · {c['mmdc_crossings_svg']} crossings",
                "panel_width": pw,
                "panel_height": ph,
                "out_png": str(RESULTS_DIR / f"compare_{cid}.png"),
            })
        spec_path = OUT_DIR / "composite_spec.json"
        spec_path.write_text(json.dumps(cards, indent=2))
        subprocess.run(["node", str(BENCHES / "composite_shot.mjs"), str(PUPPETEER_CFG), str(spec_path)], cwd=ROOT, check=True)
        print(f"Wrote {len(cards)} side-by-side PNGs to {RESULTS_DIR}", flush=True)

    print("\n=== HEADLINE ===")
    print(json.dumps({k: v for k, v in summary.items() if k not in ("environment", "methodology")}, indent=2))


if __name__ == "__main__":
    main()
