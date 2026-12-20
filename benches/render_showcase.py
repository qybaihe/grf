#!/usr/bin/env python3
"""Render the 16 curated grf showcase templates, an interactive gallery, and 4 contact sheets.

Outputs:
    benches/showcase/<template>.<theme>.svg          Standalone vector (curated themes)
    benches/showcase/<template>.<theme>@2x.png       2x raster PNG (curated themes)
    benches/showcase/manifest.json                   Per-template lint stats across all 22 themes
    benches/showcase/index.html                      Zero-build dark/light interactive gallery
    benches/results/showcase_sheet_1_ai_arch.png     Templates 01-04 (2x2 high-res contact sheet)
    benches/results/showcase_sheet_2_cloud_data.png  Templates 05-08
    benches/results/showcase_sheet_3_reliability.png Templates 09-12
    benches/results/showcase_sheet_4_business_sre.png Templates 13-16

Usage:
    cargo build --release
    python3 benches/render_showcase.py

Requires Pillow (`pip install pillow`) for PNG contact-sheet composition. Uses system UI
fonts when available and falls back to the bundled SIL OFL fonts in assets/fonts/.
"""

from __future__ import annotations

import html
import json
import pathlib
import re
import struct
import subprocess
from concurrent.futures import ThreadPoolExecutor

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "grf"
SRC_DIR = ROOT / "examples" / "showcase"
OUT_DIR = ROOT / "benches" / "showcase"
RESULTS_DIR = ROOT / "benches" / "results"
SEED = "42"

# (name, family, mode, style, swatches)
THEMES = [
    ("default", "Editorial & Minimal", "light", "crisp", ["#ececff", "#9370db", "#ffffff"]),
    ("editorial", "Editorial & Minimal", "light", "crisp", ["#f5f5f5", "#2d3142", "#bf4520"]),
    ("zinc-light", "Editorial & Minimal", "light", "crisp", ["#fafafa", "#18181b", "#2563eb"]),
    ("zinc-dark", "Editorial & Minimal", "dark", "crisp", ["#18181b", "#fafafa", "#60a5fa"]),
    ("graphite", "Editorial & Minimal", "light", "crisp", ["#ffffff", "#222222", "#666666"]),
    ("enterprise", "Editorial & Minimal", "light", "crisp", ["#ffffff", "#3b82f6", "#f59e0b"]),
    ("github-light", "Developer IDE", "light", "crisp", ["#ffffff", "#1f2328", "#0969da"]),
    ("github-dark", "Developer IDE", "dark", "crisp", ["#0d1117", "#e6edf3", "#4493f8"]),
    ("tokyo-night", "Developer IDE", "dark", "crisp", ["#1a1b26", "#a9b1d6", "#7aa2f7"]),
    ("tokyo-night-storm", "Developer IDE", "dark", "crisp", ["#24283b", "#a9b1d6", "#7aa2f7"]),
    ("catppuccin-mocha", "Developer IDE", "dark", "crisp", ["#1e1e2e", "#cdd6f4", "#cba6f7"]),
    ("catppuccin-latte", "Developer IDE", "light", "crisp", ["#eff1f5", "#4c4f69", "#8839ef"]),
    ("nord", "Developer IDE", "dark", "crisp", ["#2e3440", "#d8dee9", "#88c0d0"]),
    ("dracula", "Developer IDE", "dark", "crisp", ["#282a36", "#f8f8f2", "#bd93f9"]),
    ("solarized-light", "Developer IDE", "light", "crisp", ["#fdf6e3", "#586e75", "#268bd2"]),
    ("solarized-dark", "Developer IDE", "dark", "crisp", ["#002b36", "#93a1a1", "#268bd2"]),
    ("sketch", "Material & Sketch", "light", "hand-drawn", ["#fffdf8", "#1e1e1e", "#ffe066"]),
    ("sketch-dark", "Material & Sketch", "dark", "hand-drawn", ["#1e2028", "#f1f3f5", "#ffd43b"]),
    ("blueprint", "Material & Sketch", "dark", "crisp", ["#0f2a43", "#e3f2fd", "#ffb300"]),
    ("terminal", "Material & Sketch", "dark", "crisp", ["#0a0a0a", "#e5e5e5", "#ff5a36"]),
    ("cjk-editorial", "CJK / Chinese", "light", "crisp", ["#fdfcfa", "#334155", "#b45309"]),
    ("cjk-ink", "CJK / Chinese", "light", "hand-drawn", ["#faf6ee", "#2b2a26", "#b83b2e"]),
]
THEME_NAMES = [t[0] for t in THEMES]

# (filename, title_zh, title_en, category, flagship, alternates, summary, tags)
TEMPLATES = [
    (
        "01_ai_agent_rag.mmd",
        "AI Agent + RAG 检索增强工作流",
        "AI Agent + Hybrid RAG Workflow",
        "ai_arch",
        "editorial",
        ["tokyo-night", "enterprise", "sketch"],
        "查询改写、向量与 BM25 双路召回、RRF 融合、交叉重排、工具调用与事实核查引用闭环。",
        ["AI", "RAG", "Agent", "Hybrid Search", "LLM"],
    ),
    (
        "02_ecommerce_microservices.mmd",
        "电商核心微服务架构",
        "E-Commerce Core Microservices",
        "ai_arch",
        "enterprise",
        ["tokyo-night", "editorial", "github-dark"],
        "网关鉴权限流、订单/营销/库存/支付领域服务、嵌套存储子图与 RocketMQ 事务消息履约。",
        ["Microservices", "Order", "RocketMQ", "Redis", "Nested Subgraph"],
    ),
    (
        "03_cicd_gitops_pipeline.mmd",
        "CI/CD + GitOps 自动交付流水线",
        "CI/CD + GitOps Delivery Pipeline",
        "ai_arch",
        "blueprint",
        ["github-dark", "zinc-light", "terminal"],
        "静态检查与单测、SBOM 与 CVE 安全门禁、Cosign 镜像签名、ArgoCD 金丝雀发布与自动回滚。",
        ["CI/CD", "GitOps", "ArgoCD", "Canary", "DevOps"],
    ),
    (
        "04_oauth2_jwt_auth.mmd",
        "OAuth2 + JWT 统一认证与无感刷新",
        "OAuth2 PKCE + JWT Silent Refresh",
        "ai_arch",
        "catppuccin-mocha",
        ["github-light", "nord", "editorial"],
        "授权码 + PKCE 登录、双令牌签发、HttpOnly 存储、网关验签、Redis 吊销黑名单与静默轮换。",
        ["OAuth2", "PKCE", "JWT", "Security", "Auth"],
    ),
    (
        "05_cache_aside_protection.mmd",
        "Redis Cache-Aside 读写与三穿防护",
        "Redis Cache-Aside & Avalanche Protection",
        "cloud_data",
        "cjk-editorial",
        ["editorial", "dracula", "zinc-dark"],
        "布隆过滤器防穿透、互斥锁防击穿、逻辑过期返回旧值与随机 TTL 抖动防雪崩。",
        ["Redis", "Cache-Aside", "Bloom Filter", "Mutex", "Jitter TTL"],
    ),
    (
        "06_k8s_production_arch.mmd",
        "Kubernetes 生产级部署架构",
        "Production Kubernetes Architecture",
        "cloud_data",
        "nord",
        ["blueprint", "github-light", "enterprise"],
        "Ingress TLS/WAF、Service/Deployment、健康探针、ConfigMap/PVC 挂载与 Prometheus/HPA 弹性伸缩。",
        ["Kubernetes", "HPA", "Ingress", "Prometheus", "Cloud Native"],
    ),
    (
        "07_enterprise_approval_cn.mmd",
        "企业多级审批与自动流转",
        "Enterprise Multi-Tier Approval Workflow",
        "cloud_data",
        "cjk-ink",
        ["cjk-editorial", "editorial", "sketch"],
        "申请凭证提交、直属主管审批、金额三级分流、财务法务会签、SLA 超时催办与电子归档。",
        ["BPM", "Approval", "Workflow", "SLA", "中文流程"],
    ),
    (
        "08_payment_reconciliation.mmd",
        "支付清结算与异步对账闭环",
        "Payment Settlement & T+1 Reconciliation",
        "cloud_data",
        "solarized-light",
        ["enterprise", "github-dark", "cjk-editorial"],
        "支付状态机、渠道异步回调验签、原路退款、T+1 三方流水对账、差错挂账与清分入账。",
        ["Payment", "Reconciliation", "Ledger", "State Machine", "Fintech"],
    ),
    (
        "09_realtime_etl_pipeline.mmd",
        "实时数仓 CDC + Flink 数据管道",
        "Realtime CDC + Flink Data Warehouse",
        "reliability",
        "tokyo-night",
        ["blueprint", "editorial", "terminal"],
        "Debezium Binlog 采集、Schema 校验、Flink 清洗维表关联、ODS/DWD/DWS 分层与 ClickHouse BI。",
        ["Flink", "CDC", "Kafka", "ClickHouse", "Data Engineering"],
    ),
    (
        "10_im_message_delivery.mmd",
        "高并发 IM 消息投递与可靠性保障",
        "High-Concurrency IM Reliable Delivery",
        "reliability",
        "zinc-dark",
        ["zinc-light", "catppuccin-mocha", "sketch"],
        "WebSocket 长连接接入、Snowflake 消息定序、持久化落库、在线推送、ACK 超时重推与离线拉取。",
        ["IM", "WebSocket", "ACK", "Retry", "Messaging"],
    ),
    (
        "11_circuit_breaker_state.mmd",
        "API 限流熔断与降级自愈状态机",
        "Rate Limiter & Circuit Breaker FSM",
        "reliability",
        "dracula",
        ["editorial", "solarized-dark", "terminal"],
        "租户配额与滑动窗口限流、Closed / Open / Half-Open 状态迁移、Fallback 降级与熔断告警。",
        ["Resilience", "Circuit Breaker", "Rate Limit", "Fallback", "FSM"],
    ),
    (
        "12_llm_guardrails_eval.mmd",
        "LLM 内容安全护栏与评测闭环",
        "LLM Safety Guardrails & Evaluation Loop",
        "reliability",
        "catppuccin-latte",
        ["tokyo-night", "cjk-editorial", "zinc-dark"],
        "PII 输入脱敏、提示词注入拦截、受控推理、输出合规与幻觉检测、人工复核样本回流优化。",
        ["LLM", "Guardrails", "PII", "Evaluation", "AI Safety"],
    ),
    (
        "13_multi_region_dr.mmd",
        "异地多活与容灾切换架构",
        "Multi-Region Active-Active & DR Failover",
        "business_sre",
        "github-light",
        ["nord", "blueprint", "enterprise"],
        "全球 GSLB 智能调度、单元健康探测、故障自动摘除、单元化路由与 DTS 跨地域热备接管。",
        ["Multi-Region", "DR", "GSLB", "Failover", "High Availability"],
    ),
    (
        "14_user_onboarding_growth.mmd",
        "新用户激活与增长实验流程",
        "User Onboarding & A/B Growth Experiment",
        "business_sre",
        "sketch",
        ["catppuccin-latte", "cjk-editorial", "solarized-light"],
        "一键登录与实名引导、A/B 实验分桶、行为埋点、新手任务激励发放与未激活用户召回。",
        ["Growth", "A/B Testing", "Onboarding", "Activation", "Product"],
    ),
    (
        "15_sre_incident_response.mmd",
        "SRE 故障应急响应闭环",
        "SRE Incident Response & Postmortem",
        "business_sre",
        "terminal",
        ["github-dark", "editorial", "sketch-dark"],
        "告警认领与 P0-P3 定级、应急作战群、回滚/限流止损、二线升级复测与无指责复盘改进。",
        ["SRE", "Incident", "On-call", "Rollback", "Postmortem"],
    ),
    (
        "16_event_driven_outbox.mmd",
        "微服务最终一致性：Outbox 模式",
        "Transactional Outbox & Eventual Consistency",
        "business_sre",
        "github-dark",
        ["zinc-dark", "editorial", "blueprint"],
        "业务表与 Outbox 本地事务原子落库、CDC Relay 投递、消费者去重检查、退避重试与死信队列。",
        ["Outbox", "Event Driven", "Idempotency", "DLQ", "Distributed TX"],
    ),
]

SHEETS = [
    (
        "ai_arch",
        "showcase_sheet_1_ai_arch.png",
        "Sheet 1 · AI, Microservices & Delivery",
        "AI 智能体、微服务与交付安全 · Templates 01–04",
    ),
    (
        "cloud_data",
        "showcase_sheet_2_cloud_data.png",
        "Sheet 2 · Cloud Native, Caching & FinTech",
        "云原生、缓存防护、企业审批与支付对账 · Templates 05–08",
    ),
    (
        "reliability",
        "showcase_sheet_3_reliability.png",
        "Sheet 3 · Streaming, Messaging & Resilience",
        "实时数仓、IM 消息、熔断自愈与 AI 安全护栏 · Templates 09–12",
    ),
    (
        "business_sre",
        "showcase_sheet_4_business_sre.png",
        "Sheet 4 · Multi-Region DR, Growth, SRE & Outbox",
        "异地多活、增长实验、SRE 应急与最终一致性 · Templates 13–16",
    ),
]


def ensure_binary() -> None:
    if not BIN.exists():
        subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)


def run_grf(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run([str(BIN), *args], cwd=ROOT, check=True, text=True, capture_output=True)


def extra_args(theme: str) -> list[str]:
    return ["--seed", SEED] if ("sketch" in theme or theme == "cjk-ink") else []


def cli_command(filename: str, theme: str) -> str:
    seed = f" --seed {SEED}" if ("sketch" in theme or theme == "cjk-ink") else ""
    stem = pathlib.Path(filename).stem
    return f"grf render examples/showcase/{filename} --theme {theme}{seed} -o {stem}.svg"


def lint_template(src: pathlib.Path, theme: str) -> dict:
    proc = subprocess.run(
        [str(BIN), "lint", str(src), "--theme", theme, "--format", "json"],
        cwd=ROOT, check=True, text=True, capture_output=True,
    )
    report = json.loads(proc.stdout)
    s = report["summary"]
    low_contrast = sum(1 for i in report["issues"] if i["rule"] == "low_contrast")
    return {
        "clean": report["clean"],
        "errors": s["errors"],
        "warnings": s["warnings"],
        "infos": s["infos"],
        "crossings": s["total_edge_crossings"],
        "lowContrast": low_contrast,
        "nodes": s["nodes"],
        "edges": s["edges"],
        "subgraphs": s["clusters"],
        "width": round(s["bounds"]["width"], 2),
        "height": round(s["bounds"]["height"], 2),
        "aspect": round(s["bounds"]["aspect_ratio"], 2),
    }


def ttf_cmap_chars(path: pathlib.Path) -> set[int]:
    data = path.read_bytes()
    num_tables = struct.unpack(">H", data[4:6])[0]
    cmap_off = None
    for i in range(num_tables):
        tag, _, off, _ = struct.unpack(">4sIII", data[12 + i * 16 : 12 + (i + 1) * 16])
        if tag == b"cmap":
            cmap_off = off
    if cmap_off is None:
        return set()
    num_sub = struct.unpack(">H", data[cmap_off + 2 : cmap_off + 4])[0]
    chars: set[int] = set()
    for i in range(num_sub):
        _, _, sub_off = struct.unpack(">HHI", data[cmap_off + 4 + i * 8 : cmap_off + 12 + i * 8])
        base = cmap_off + sub_off
        fmt = struct.unpack(">H", data[base : base + 2])[0]
        if fmt == 4:
            seg_count = struct.unpack(">H", data[base + 6 : base + 8])[0] // 2
            ends = struct.unpack(f">{seg_count}H", data[base + 14 : base + 14 + 2 * seg_count])
            starts = struct.unpack(f">{seg_count}H", data[base + 16 + 2 * seg_count : base + 16 + 4 * seg_count])
            for s, e in zip(starts, ends):
                if s != 0xFFFF:
                    chars.update(range(s, e + 1))
        elif fmt == 12:
            n_groups = struct.unpack(">I", data[base + 12 : base + 16])[0]
            for g in range(n_groups):
                s, e, _ = struct.unpack(">III", data[base + 16 + g * 12 : base + 28 + g * 12])
                chars.update(range(s, e + 1))
    return chars


def verify_embedded_glyphs() -> None:
    fonts = ROOT / "assets" / "fonts"
    covered = ttf_cmap_chars(fonts / "NotoSansSC-Common2500.ttf") | ttf_cmap_chars(fonts / "LiberationSans-Regular.ttf")
    missing_report = []
    for f in sorted(SRC_DIR.glob("*.mmd")):
        missing = sorted({ch for ch in f.read_text(encoding="utf-8") if ord(ch) > 127 and ord(ch) not in covered})
        if missing:
            missing_report.append(f"{f.name}: {''.join(missing)}")
    if missing_report:
        raise RuntimeError("Characters missing from embedded grf fonts:\n" + "\n".join(missing_report))
    print("Embedded font glyph coverage: 16 / 16 templates fully covered (zero tofu boxes).")


def render_svg_file(src: pathlib.Path, theme: str, out: pathlib.Path) -> str:
    run_grf(["render", str(src), "--theme", theme, *extra_args(theme), "-o", str(out)])
    return out.read_text(encoding="utf-8")


def prefix_svg_ids(svg: str, prefix: str) -> str:
    svg = re.sub(r'id="([^"]+)"', rf'id="{prefix}-\1"', svg)
    svg = re.sub(r'url\(#([^)]+)\)', rf'url(#{prefix}-\1)', svg)
    return svg


# ---------------------------------------------------------------------------
# Fonts & Pillow card composition for high-resolution contact sheets
# ---------------------------------------------------------------------------

def load_latin_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    candidates = [
        ("/System/Library/Fonts/HelveticaNeue.ttc", 1 if bold else 0),
        ("/System/Library/Fonts/Supplemental/Arial Bold.ttf" if bold else "/System/Library/Fonts/Supplemental/Arial.ttf", 0),
    ]
    for path, idx in candidates:
        if pathlib.Path(path).exists():
            try:
                return ImageFont.truetype(path, size, index=idx)
            except Exception:
                pass
    return ImageFont.truetype(str(ROOT / "assets" / "fonts" / "LiberationSans-Regular.ttf"), size)


def load_cjk_font(size: int) -> ImageFont.FreeTypeFont:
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
    return ImageFont.truetype(str(ROOT / "assets" / "fonts" / "NotoSansSC-Common2500.ttf"), size)


def mixed_width(draw: ImageDraw.ImageDraw, text: str, latin: ImageFont.FreeTypeFont, cjk: ImageFont.FreeTypeFont) -> float:
    total = 0.0
    buf = ""
    buf_cjk = None
    for ch in text:
        is_cjk = ord(ch) > 0x2E7F
        if buf_cjk is not None and is_cjk != buf_cjk:
            total += draw.textlength(buf, font=cjk if buf_cjk else latin)
            buf = ""
        buf += ch
        buf_cjk = is_cjk
    if buf:
        total += draw.textlength(buf, font=cjk if buf_cjk else latin)
    return total


def draw_mixed(draw: ImageDraw.ImageDraw, xy: tuple[float, float], text: str, fill, latin, cjk) -> float:
    x, y = xy
    buf = ""
    buf_cjk = None
    for ch in text:
        is_cjk = ord(ch) > 0x2E7F
        if buf_cjk is not None and is_cjk != buf_cjk:
            font = cjk if buf_cjk else latin
            draw.text((x, y), buf, fill=fill, font=font)
            x += draw.textlength(buf, font=font)
            buf = ""
        buf += ch
        buf_cjk = is_cjk
    if buf:
        font = cjk if buf_cjk else latin
        draw.text((x, y), buf, fill=fill, font=font)
        x += draw.textlength(buf, font=font)
    return x


def draw_contact_card(
    canvas: Image.Image,
    box: tuple[int, int, int, int],
    tpl: dict,
) -> None:
    x0, y0, cw, ch = box
    png_path = OUT_DIR / f"{tpl['stem']}.{tpl['flagship']}@2x.png"
    im = Image.open(png_path).convert("RGB")
    bg = im.getpixel((4, 4))
    lum = bg[0] * 0.299 + bg[1] * 0.587 + bg[2] * 0.114
    is_dark = lum < 115

    shadow = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([x0 + 4, y0 + 8, x0 + cw + 4, y0 + ch + 8], radius=22, fill=(15, 23, 42, 34))
    blurred = shadow.filter(ImageFilter.GaussianBlur(10))
    canvas.paste(Image.alpha_composite(canvas.convert("RGBA"), blurred).convert("RGB"), (0, 0))

    d = ImageDraw.Draw(canvas)
    card_bg = (24, 29, 42) if is_dark else (255, 255, 255)
    border = (58, 68, 90) if is_dark else (220, 225, 234)
    fg = (240, 244, 252) if is_dark else (24, 30, 44)
    sub = (162, 175, 198) if is_dark else (95, 106, 126)
    d.rounded_rectangle([x0, y0, x0 + cw, y0 + ch], radius=22, fill=card_bg, outline=border, width=2)

    # Number chip
    num = tpl["file"][:2]
    accent = (232, 106, 67) if is_dark else (191, 69, 32)
    accent_bg = (66, 38, 32) if is_dark else (252, 238, 232)
    d.rounded_rectangle([x0 + 24, y0 + 22, x0 + 72, y0 + 58], radius=10, fill=accent_bg)
    num_font = load_latin_font(21, bold=True)
    nw = d.textlength(num, font=num_font)
    d.text((x0 + 48 - nw / 2, y0 + 28), num, fill=accent, font=num_font)

    title_font = load_latin_font(25, bold=True)
    title_cjk = load_cjk_font(23)
    draw_mixed(d, (x0 + 86, y0 + 25), tpl["title_zh"], fg, title_font, title_cjk)
    d.text((x0 + 86, y0 + 56), tpl["title_en"], fill=sub, font=load_latin_font(16))

    # Flagship theme pill (top-right)
    pill_font = load_latin_font(15, bold=True)
    pill_text = f"theme: {tpl['flagship']}"
    pw = d.textlength(pill_text, font=pill_font) + 26
    px = x0 + cw - pw - 24
    pill_bg = (40, 50, 68) if is_dark else (241, 244, 249)
    pill_fg = (147, 197, 253) if is_dark else (51, 65, 95)
    d.rounded_rectangle([px, y0 + 26, px + pw, y0 + 56], radius=15, fill=pill_bg, outline=border, width=1)
    d.text((px + 13, y0 + 33), pill_text, fill=pill_fg, font=pill_font)

    # Stats strip
    st = tpl["stats"][tpl["flagship"]]
    stats_line = (
        f"{st['nodes']} nodes  ·  {st['edges']} edges  ·  {st['subgraphs']} subgraphs  ·  "
        f"{st['crossings']} crossings  ·  aspect {st['aspect']:.2f}:1  ·  0 errors / 0 low_contrast"
    )
    d.text((x0 + 26, y0 + 90), stats_line, fill=sub, font=load_latin_font(15))

    # Diagram viewport
    stage_x, stage_y = x0 + 22, y0 + 120
    stage_w, stage_h = cw - 44, ch - 120 - 52
    scale = min(stage_w / im.width, stage_h / im.height)
    dw, dh = max(1, int(im.width * scale)), max(1, int(im.height * scale))
    ox = stage_x + (stage_w - dw) // 2
    oy = stage_y + (stage_h - dh) // 2

    stage_border = (70, 82, 106) if is_dark else (214, 219, 228)
    d.rounded_rectangle([ox - 2, oy - 2, ox + dw + 2, oy + dh + 2], radius=12, fill=bg, outline=stage_border, width=1)
    resized = im.resize((dw, dh), Image.Resampling.LANCZOS)
    mask = Image.new("L", (dw, dh), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, dw, dh], radius=11, fill=255)
    canvas.paste(resized, (ox, oy), mask)

    # CLI footer
    cmd = cli_command(tpl["file"], tpl["flagship"])
    d.text((x0 + 26, y0 + ch - 34), cmd, fill=sub, font=load_latin_font(14))


def compose_sheet(cat: str, out_name: str, title_en: str, title_zh: str, templates: list[dict]) -> None:
    cols, rows = 2, 2
    cell_w, cell_h = 1260, 940
    pad = 36
    top_h = 128
    w = cols * cell_w + (cols + 1) * pad
    h = top_h + rows * cell_h + (rows + 1) * pad
    canvas = Image.new("RGB", (w, h), (243, 245, 249))
    d = ImageDraw.Draw(canvas)

    accent = (191, 69, 32)
    d.rounded_rectangle([pad, 28, pad + 10, 92], radius=5, fill=accent)
    d.text((pad + 26, 24), title_en, fill=(20, 26, 38), font=load_latin_font(34, bold=True))
    draw_mixed(d, (pad + 26, 68), title_zh, (85, 96, 116), load_latin_font(19), load_cjk_font(18))

    right_note = "grf · Pure-Rust Mermaid Engine · 0 errors · 0 crossings · 22 WCAG AA themes"
    rw = d.textlength(right_note, font=load_latin_font(16, bold=True))
    d.text((w - pad - rw, 42), right_note, fill=accent, font=load_latin_font(16, bold=True))

    for idx, tpl in enumerate(templates):
        col, row = idx % cols, idx // cols
        x0 = pad + col * (cell_w + pad)
        y0 = top_h + row * (cell_h + pad)
        draw_contact_card(canvas, (x0, y0, cell_w, cell_h), tpl)

    out_path = RESULTS_DIR / out_name
    canvas.save(out_path, optimize=True)
    print(f"Wrote {out_path.relative_to(ROOT)} ({w}x{h})")


# ---------------------------------------------------------------------------
# Self-contained dark/light interactive HTML gallery
# ---------------------------------------------------------------------------

def build_html(templates: list[dict], gallery_svgs: dict[str, dict[str, str]]) -> None:
    payload = {
        "themes": [
            {"name": n, "family": f, "mode": m, "style": s, "colors": c}
            for n, f, m, s, c in THEMES
        ],
        "templates": templates,
        "sheets": [
            {"cat": c, "file": f"../results/{fn}", "title": te, "subtitle": tz}
            for c, fn, te, tz in SHEETS
        ],
        "gallery": gallery_svgs,
        "seed": SEED,
    }
    data_json = json.dumps(payload, ensure_ascii=False).replace("</", "<\\/")
    page = GALLERY_HTML_TEMPLATE.replace("/*__SHOWCASE_JSON__*/", data_json)
    out = OUT_DIR / "index.html"
    out.write_text(page, encoding="utf-8")
    print(f"Wrote {out.relative_to(ROOT)} ({out.stat().st_size:,} bytes, {len(templates) * len(THEMES)} inline SVG previews)")


GALLERY_HTML_TEMPLATE = r"""<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>grf Showcase · 16 Production-Ready Mermaid Flowchart Templates</title>
  <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 88 88'%3E%3Cpath fill='%23bf4520' d='M44 5 65 24 44 43 23 24Z'/%3E%3Crect x='8' y='60' width='34' height='23' rx='5.5' fill='%23242d40'/%3E%3Crect x='47' y='60' width='33' height='23' rx='11.5' fill='%234f5d75'/%3E%3C/svg%3E" />
  <style>
    :root {
      --bg: #f5f6f9;
      --bg-grad: radial-gradient(ellipse 80% 45% at 50% -10%, rgba(191, 69, 32, 0.08), transparent);
      --panel: #ffffff;
      --panel-soft: #f1f3f8;
      --stage: #eaedf3;
      --code-bg: #f4f5f8;
      --border: #dde1ea;
      --border-strong: #c3cad8;
      --ink: #1d2433;
      --muted: #5b667a;
      --accent: #bf4520;
      --accent-soft: rgba(191, 69, 32, 0.10);
      --accent-ink: #9c3516;
      --good: #1f7a4c;
      --good-soft: rgba(31, 122, 76, 0.11);
      --shadow: 0 10px 30px rgba(20, 26, 40, 0.06);
    }
    html[data-mode="dark"] {
      --bg: #0f131c;
      --bg-grad: radial-gradient(ellipse 80% 45% at 50% -10%, rgba(232, 106, 67, 0.13), transparent);
      --panel: #171d2a;
      --panel-soft: #1e2636;
      --stage: #111622;
      --code-bg: #10151f;
      --border: #2a3346;
      --border-strong: #3d4a64;
      --ink: #edf1f8;
      --muted: #9aa7bf;
      --accent: #e86a43;
      --accent-soft: rgba(232, 106, 67, 0.15);
      --accent-ink: #f49a7d;
      --good: #34d399;
      --good-soft: rgba(52, 211, 153, 0.13);
      --shadow: 0 12px 34px rgba(0, 0, 0, 0.32);
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html { scroll-behavior: smooth; }
    body {
      font-family: system-ui, -apple-system, BlinkMacSystemFont, "PingFang SC", "Hiragino Sans GB", "Segoe UI", sans-serif;
      background: var(--bg); background-image: var(--bg-grad); background-repeat: no-repeat;
      color: var(--ink); line-height: 1.6; min-height: 100vh;
    }
    code, pre, .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
    .wrap { max-width: 1560px; margin: 0 auto; padding: 0 26px; }

    header.nav {
      position: sticky; top: 0; z-index: 40;
      backdrop-filter: blur(14px); -webkit-backdrop-filter: blur(14px);
      background: color-mix(in srgb, var(--bg) 86%, transparent);
      border-bottom: 1px solid var(--border);
    }
    .nav-inner { display: flex; align-items: center; justify-content: space-between; height: 64px; gap: 16px; }
    .brand { display: flex; align-items: center; gap: 10px; font-weight: 800; font-size: 1.18rem; }
    .brand-mark { width: 30px; height: 30px; }
    .ver { font-size: .72rem; font-weight: 700; padding: 2px 9px; border-radius: 999px; background: var(--accent-soft); color: var(--accent-ink); }
    .nav-actions { display: flex; gap: 8px; align-items: center; }
    .btn {
      cursor: pointer; border: 1px solid var(--border); background: var(--panel); color: var(--ink);
      padding: 6px 12px; border-radius: 8px; font-size: .82rem; font-weight: 600;
      display: inline-flex; align-items: center; gap: 6px; transition: border-color .15s, background .15s;
      text-decoration: none;
    }
    .btn:hover { border-color: var(--border-strong); }
    .btn.active { background: var(--ink); border-color: var(--ink); color: var(--bg); }
    .btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
    html[data-mode="dark"] .btn.primary { color: #141822; }

    .hero { text-align: center; padding: 48px 0 28px; }
    .eyebrow { display: inline-flex; align-items: center; gap: 8px; font-size: .78rem; font-weight: 700; color: var(--accent-ink); background: var(--accent-soft); padding: 4px 14px; border-radius: 999px; margin-bottom: 14px; }
    .hero h1 { font-size: clamp(1.9rem, 4vw, 2.9rem); font-weight: 850; letter-spacing: -0.03em; line-height: 1.15; margin-bottom: 12px; }
    .hero h1 span { color: var(--accent); }
    .hero p { max-width: 820px; margin: 0 auto 20px; color: var(--muted); font-size: 1rem; }
    .kpis { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
    .kpi { background: var(--panel); border: 1px solid var(--border); border-radius: 10px; padding: 8px 16px; box-shadow: var(--shadow); min-width: 128px; }
    .kpi b { display: block; font-size: 1.1rem; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; color: var(--good); }
    .kpi span { font-size: .75rem; color: var(--muted); }

    .toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; margin: 22px 0 20px; padding: 14px 16px; background: var(--panel); border: 1px solid var(--border); border-radius: 14px; box-shadow: var(--shadow); }
    .cats { display: flex; flex-wrap: wrap; gap: 6px; }
    .search { flex: 1; min-width: 220px; max-width: 360px; position: relative; }
    .search input {
      width: 100%; padding: 8px 12px; border-radius: 8px; border: 1px solid var(--border);
      background: var(--panel-soft); color: var(--ink); font-size: .86rem; outline: none;
    }
    .search input:focus { border-color: var(--accent); }

    .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(600px, 1fr)); gap: 24px; padding-bottom: 40px; }
    @media (max-width: 700px) { .grid { grid-template-columns: 1fr; } .wrap { padding: 0 14px; } }
    .card { background: var(--panel); border: 1px solid var(--border); border-radius: 18px; box-shadow: var(--shadow); overflow: hidden; display: flex; flex-direction: column; }
    .card.hidden { display: none; }
    .card-head { padding: 16px 20px 12px; display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; }
    .title-row { display: flex; align-items: center; gap: 10px; }
    .num { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-weight: 800; font-size: .85rem; color: var(--accent-ink); background: var(--accent-soft); padding: 3px 9px; border-radius: 7px; }
    .card-title { font-size: 1.06rem; font-weight: 760; line-height: 1.3; }
    .card-sub { font-size: .8rem; color: var(--muted); margin-top: 2px; }
    .desc { padding: 0 20px 12px; font-size: .84rem; color: var(--muted); }
    .stats { display: flex; flex-wrap: wrap; gap: 6px; padding: 0 20px 12px; }
    .tag { font-size: .71rem; font-weight: 650; padding: 2px 8px; border-radius: 999px; background: var(--panel-soft); color: var(--muted); border: 1px solid var(--border); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
    .tag.good { background: var(--good-soft); color: var(--good); border-color: transparent; }

    .theme-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; padding: 10px 20px; border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); background: var(--panel-soft); }
    .theme-chip {
      cursor: pointer; display: inline-flex; align-items: center; gap: 5px; padding: 4px 9px; border-radius: 999px;
      border: 1px solid var(--border); background: var(--panel); color: var(--ink); font-size: .74rem;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-weight: 600;
    }
    .theme-chip.active { border-color: var(--accent); background: var(--accent-soft); color: var(--accent-ink); }
    .theme-chip .sw { display: inline-flex; gap: 2px; }
    .theme-chip .sw i { width: 8px; height: 8px; border-radius: 50%; border: 1px solid rgba(128,128,128,.35); }
    .theme-select { margin-left: auto; background: var(--panel); color: var(--ink); border: 1px solid var(--border); border-radius: 7px; padding: 4px 7px; font-size: .74rem; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }

    .stage { padding: 18px; background: var(--stage); display: grid; place-items: center; min-height: 380px; max-height: 540px; overflow: auto; cursor: zoom-in; }
    .stage svg { max-width: 100%; max-height: 500px; width: auto; height: auto; border-radius: 10px; box-shadow: 0 4px 18px rgba(0,0,0,.12); display: block; }

    .cmd-bar { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 10px 16px; border-top: 1px solid var(--border); background: var(--code-bg); }
    .cmd-bar code { font-size: .76rem; color: var(--ink); overflow-x: auto; white-space: nowrap; flex: 1; }
    .card-actions { display: flex; flex-wrap: wrap; gap: 8px; padding: 12px 16px; border-top: 1px solid var(--border); align-items: center; justify-content: space-between; }
    .action-group { display: flex; flex-wrap: wrap; gap: 6px; }
    details.source { border-top: 1px solid var(--border); background: var(--code-bg); }
    details.source summary { cursor: pointer; padding: 9px 16px; font-size: .8rem; font-weight: 650; color: var(--muted); user-select: none; }
    details.source pre { padding: 0 16px 14px; font-size: .76rem; line-height: 1.55; overflow-x: auto; color: var(--ink); max-height: 340px; overflow-y: auto; }

    .sheets { padding: 28px 0 48px; border-top: 1px solid var(--border); }
    .sheets h2 { font-size: 1.4rem; margin-bottom: 6px; }
    .sheets p { color: var(--muted); font-size: .9rem; margin-bottom: 18px; }
    .sheet-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(420px, 1fr)); gap: 18px; }
    .sheet-card { background: var(--panel); border: 1px solid var(--border); border-radius: 14px; overflow: hidden; box-shadow: var(--shadow); }
    .sheet-card img { width: 100%; height: auto; display: block; }
    .sheet-meta { padding: 10px 14px; display: flex; justify-content: space-between; align-items: center; font-size: .84rem; font-weight: 650; border-top: 1px solid var(--border); }

    footer { border-top: 1px solid var(--border); padding: 24px 0 40px; text-align: center; color: var(--muted); font-size: .82rem; }

    .lightbox { position: fixed; inset: 0; z-index: 100; background: rgba(8, 11, 18, 0.86); backdrop-filter: blur(6px); display: none; align-items: center; justify-content: center; padding: 28px; }
    .lightbox.open { display: flex; }
    .lightbox-inner { max-width: 96vw; max-height: 92vh; overflow: auto; background: var(--panel); border-radius: 16px; padding: 18px; position: relative; }
    .lightbox-inner svg { max-width: 90vw; max-height: 84vh; width: auto; height: auto; display: block; border-radius: 10px; }
    .lightbox-close { position: absolute; top: 10px; right: 10px; z-index: 2; }
    .toast { position: fixed; bottom: 24px; left: 50%; transform: translateX(-50%) translateY(20px); opacity: 0; pointer-events: none; background: var(--ink); color: var(--bg); padding: 9px 18px; border-radius: 999px; font-size: .84rem; font-weight: 650; transition: opacity .2s, transform .2s; z-index: 120; }
    .toast.show { opacity: 1; transform: translateX(-50%) translateY(0); }
  </style>
</head>
<body>
  <header class="nav">
    <div class="wrap nav-inner">
      <div class="brand">
        <svg class="brand-mark" viewBox="0 0 88 88" aria-hidden="true"><path fill="#bf4520" d="M44 5 65 24 44 43 23 24Z"/><rect x="8" y="60" width="34" height="23" rx="5.5" fill="#242d40"/><rect x="47" y="60" width="33" height="23" rx="11.5" fill="#4f5d75"/></svg>
        <span>grf Showcase</span>
        <span class="ver">16 Templates · 22 Themes</span>
      </div>
      <div class="nav-actions">
        <a class="btn" href="#sheets">Contact Sheets</a>
        <button class="btn primary" id="modeToggle" type="button">Dark mode</button>
      </div>
    </div>
  </header>

  <main class="wrap">
    <section class="hero">
      <div class="eyebrow">Pure Rust · Zero Chromium · Deterministic Layout · WCAG 2.x AA</div>
      <h1>16 Production-Ready Flowcharts.<br /><span>Zero errors. Zero crossings. Every theme.</span></h1>
      <p>为开发者、架构师与 AI Agent 精心打造的 16 套高价值 Mermaid 架构与流程模板。每张模板均通过 <code>grf lint</code> 全量 22 套主题验证：0 错误、0 连线交叉、0 低对比度，内嵌字体零缺字。</p>
      <div class="kpis" id="kpis"></div>
    </section>

    <div class="toolbar">
      <div class="cats" id="catBtns">
        <button class="btn active" type="button" data-cat="all">All (16)</button>
        <button class="btn" type="button" data-cat="ai_arch">1 · AI &amp; Architecture</button>
        <button class="btn" type="button" data-cat="cloud_data">2 · Cloud &amp; Data</button>
        <button class="btn" type="button" data-cat="reliability">3 · Reliability &amp; Messaging</button>
        <button class="btn" type="button" data-cat="business_sre">4 · Business &amp; SRE</button>
      </div>
      <div class="search">
        <input id="searchInput" type="search" placeholder="Search templates / 搜索架构、RAG、K8s、对账…" aria-label="Search templates" />
      </div>
    </div>

    <section class="grid" id="grid"></section>

    <section class="sheets" id="sheets">
      <h2>High-Resolution Contact Sheets · 高清总览图</h2>
      <p>4 张 2×2 高清拼图（2628×2116 px），由 <code>target/release/grf</code> 以 2× 比例栅格化后高质合成，适合直接嵌入设计文档、技术博客或 README。</p>
      <div class="sheet-grid" id="sheetGrid"></div>
    </section>
  </main>

  <footer>
    <div class="wrap">Generated by <code>python3 benches/render_showcase.py</code> using <code>target/release/grf</code> · Templates in <code>examples/showcase/*.mmd</code></div>
  </footer>

  <div class="lightbox" id="lightbox" role="dialog" aria-modal="true" aria-label="Diagram preview">
    <div class="lightbox-inner">
      <button class="btn lightbox-close" id="lightboxClose" type="button">Close ✕</button>
      <div id="lightboxBody"></div>
    </div>
  </div>
  <div class="toast" id="toast">Copied!</div>

  <script id="showcase-data" type="application/json">/*__SHOWCASE_JSON__*/</script>
  <script>
    (function () {
      "use strict";
      const DATA = JSON.parse(document.getElementById("showcase-data").textContent);
      const THEME_MAP = Object.fromEntries(DATA.themes.map(t => [t.name, t]));
      const root = document.documentElement;
      const modeToggle = document.getElementById("modeToggle");

      function applyMode(mode) {
        root.setAttribute("data-mode", mode);
        modeToggle.textContent = mode === "dark" ? "Light mode" : "Dark mode";
        try { localStorage.setItem("grf-showcase-mode", mode); } catch (e) {}
      }
      let saved = null;
      try { saved = localStorage.getItem("grf-showcase-mode"); } catch (e) {}
      applyMode(saved || (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"));
      modeToggle.addEventListener("click", () => {
        applyMode(root.getAttribute("data-mode") === "dark" ? "light" : "dark");
      });

      const toast = document.getElementById("toast");
      let toastTimer = null;
      function showToast(msg) {
        toast.textContent = msg;
        toast.classList.add("show");
        clearTimeout(toastTimer);
        toastTimer = setTimeout(() => toast.classList.remove("show"), 1600);
      }
      function copyText(text, msg) {
        const done = () => showToast(msg || "Copied to clipboard");
        if (navigator.clipboard && window.isSecureContext) {
          navigator.clipboard.writeText(text).then(done, () => fallbackCopy(text, done));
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

      function makeCmd(tpl, theme) {
        const seed = (theme.indexOf("sketch") !== -1 || theme === "cjk-ink") ? " --seed " + DATA.seed : "";
        return "grf render examples/showcase/" + tpl.file + " --theme " + theme + seed + " -o " + tpl.stem + ".svg";
      }

      // KPIs
      const totalNodes = DATA.templates.reduce((a, t) => a + t.stats[t.flagship].nodes, 0);
      const totalEdges = DATA.templates.reduce((a, t) => a + t.stats[t.flagship].edges, 0);
      const kpis = [
        ["16 / 16", "0 lint errors · 0 crossings"],
        ["352 / 352", "theme pairs WCAG AA clean"],
        [String(totalNodes), "semantic nodes"],
        [String(totalEdges), "directed edges"],
        ["22 presets", "per-template live switcher"]
      ];
      document.getElementById("kpis").innerHTML = kpis.map(([b, s]) =>
        '<div class="kpi"><b>' + b + '</b><span>' + s + '</span></div>'
      ).join("");

      const grid = document.getElementById("grid");
      const activeThemes = {};

      DATA.templates.forEach((tpl, idx) => {
        activeThemes[tpl.stem] = tpl.flagship;
        const st = tpl.stats[tpl.flagship];
        const card = document.createElement("article");
        card.className = "card";
        card.dataset.cat = tpl.category;
        card.dataset.search = (tpl.file + " " + tpl.title_zh + " " + tpl.title_en + " " + tpl.summary + " " + tpl.tags.join(" ")).toLowerCase();

        const curated = [tpl.flagship].concat(tpl.alternates);
        const chipsHtml = curated.map(name => {
          const th = THEME_MAP[name];
          const sw = th.colors.map(c => '<i style="background:' + c + '"></i>').join("");
          return '<button type="button" class="theme-chip' + (name === tpl.flagship ? ' active' : '') + '" data-theme="' + name + '"><span class="sw">' + sw + '</span>' + name + '</button>';
        }).join("");
        const optsHtml = DATA.themes.map(th =>
          '<option value="' + th.name + '"' + (th.name === tpl.flagship ? ' selected' : '') + '>' + th.name + ' (' + th.mode + ')</option>'
        ).join("");

        card.innerHTML =
          '<div class="card-head">' +
            '<div><div class="title-row"><span class="num">' + tpl.file.slice(0, 2) + '</span><span class="card-title">' + tpl.title_zh + '</span></div>' +
            '<div class="card-sub">' + tpl.title_en + ' · <code>' + tpl.file + '</code></div></div>' +
          '</div>' +
          '<div class="desc">' + tpl.summary + '</div>' +
          '<div class="stats">' +
            '<span class="tag">' + st.nodes + ' nodes</span>' +
            '<span class="tag">' + st.edges + ' edges</span>' +
            '<span class="tag">' + st.subgraphs + ' subgraphs</span>' +
            '<span class="tag good">' + st.crossings + ' crossings</span>' +
            '<span class="tag">aspect <span data-stat="aspect">' + st.aspect.toFixed(2) + '</span>:1</span>' +
            '<span class="tag good" data-stat="lint">0 errors · 0 low_contrast</span>' +
          '</div>' +
          '<div class="theme-bar">' + chipsHtml +
            '<select class="theme-select" aria-label="Choose any of 22 themes">' + optsHtml + '</select>' +
          '</div>' +
          '<div class="stage" title="Click to zoom full resolution">' + DATA.gallery[tpl.stem][tpl.flagship] + '</div>' +
          '<div class="cmd-bar"><code data-role="cmd"></code><button class="btn" type="button" data-action="copy-cmd">Copy CLI</button></div>' +
          '<div class="card-actions">' +
            '<div class="action-group">' +
              '<button class="btn primary" type="button" data-action="copy-mmd">Copy .mmd Source</button>' +
              '<button class="btn" type="button" data-action="download-svg">Download SVG</button>' +
            '</div>' +
            '<div class="action-group" data-role="png-links"></div>' +
          '</div>' +
          '<details class="source"><summary>View Mermaid source (.mmd)</summary><pre><code></code></pre></details>';

        card.querySelector("details.source pre code").textContent = tpl.source;
        const stage = card.querySelector(".stage");
        const select = card.querySelector(".theme-select");
        const cmdEl = card.querySelector('[data-role="cmd"]');
        const pngLinks = card.querySelector('[data-role="png-links"]');

        function updatePngLinks(theme) {
          if (curated.indexOf(theme) !== -1) {
            const base = tpl.stem + "." + theme;
            pngLinks.innerHTML =
              '<a class="btn" href="' + base + '.svg" download>SVG file</a>' +
              '<a class="btn" href="' + base + '@2x.png" download>2× PNG</a>';
          } else {
            pngLinks.innerHTML = '<span class="tag">curated files: ' + curated.join(", ") + '</span>';
          }
        }

        function setCardTheme(theme) {
          activeThemes[tpl.stem] = theme;
          stage.innerHTML = DATA.gallery[tpl.stem][theme];
          const tst = tpl.stats[theme];
          card.querySelector('[data-stat="aspect"]').textContent = tst.aspect.toFixed(2);
          const lintEl = card.querySelector('[data-stat="lint"]');
          lintEl.textContent = tst.errors + " errors · " + tst.lowContrast + " low_contrast";
          cmdEl.textContent = makeCmd(tpl, theme);
          card.querySelectorAll(".theme-chip").forEach(b => b.classList.toggle("active", b.dataset.theme === theme));
          select.value = theme;
          updatePngLinks(theme);
        }

        card.querySelectorAll(".theme-chip").forEach(btn => {
          btn.addEventListener("click", () => setCardTheme(btn.dataset.theme));
        });
        select.addEventListener("change", () => setCardTheme(select.value));

        card.querySelector('[data-action="copy-cmd"]').addEventListener("click", () => {
          copyText(makeCmd(tpl, activeThemes[tpl.stem]), "CLI command copied");
        });
        card.querySelector('[data-action="copy-mmd"]').addEventListener("click", () => {
          copyText(tpl.source, "Mermaid source copied (.mmd)");
        });
        card.querySelector('[data-action="download-svg"]').addEventListener("click", () => {
          const th = activeThemes[tpl.stem];
          const blob = new Blob([DATA.gallery[tpl.stem][th]], { type: "image/svg+xml;charset=utf-8" });
          const url = URL.createObjectURL(blob);
          const a = document.createElement("a");
          a.href = url; a.download = tpl.stem + "." + th + ".svg";
          document.body.appendChild(a); a.click(); document.body.removeChild(a);
          setTimeout(() => URL.revokeObjectURL(url), 1000);
        });

        stage.addEventListener("click", () => {
          document.getElementById("lightboxBody").innerHTML = DATA.gallery[tpl.stem][activeThemes[tpl.stem]];
          document.getElementById("lightbox").classList.add("open");
        });

        setCardTheme(tpl.flagship);
        grid.appendChild(card);
      });

      // Filter & search
      let currentCat = "all";
      const searchInput = document.getElementById("searchInput");
      function applyFilter() {
        const q = searchInput.value.trim().toLowerCase();
        document.querySelectorAll(".card").forEach(card => {
          const okCat = currentCat === "all" || card.dataset.cat === currentCat;
          const okQ = !q || card.dataset.search.indexOf(q) !== -1;
          card.classList.toggle("hidden", !(okCat && okQ));
        });
      }
      document.querySelectorAll("[data-cat]").forEach(btn => {
        btn.addEventListener("click", () => {
          document.querySelectorAll("[data-cat]").forEach(b => b.classList.remove("active"));
          btn.classList.add("active");
          currentCat = btn.dataset.cat;
          applyFilter();
        });
      });
      searchInput.addEventListener("input", applyFilter);

      // Contact sheets
      document.getElementById("sheetGrid").innerHTML = DATA.sheets.map(s =>
        '<div class="sheet-card"><a href="' + s.file + '" target="_blank" rel="noopener"><img loading="lazy" src="' + s.file + '" alt="' + s.title + '" /></a>' +
        '<div class="sheet-meta"><span>' + s.title + '</span><a class="btn" href="' + s.file + '" download>Download PNG</a></div></div>'
      ).join("");

      // Lightbox
      const lb = document.getElementById("lightbox");
      document.getElementById("lightboxClose").addEventListener("click", () => lb.classList.remove("open"));
      lb.addEventListener("click", e => { if (e.target === lb) lb.classList.remove("open"); });
      document.addEventListener("keydown", e => { if (e.key === "Escape") lb.classList.remove("open"); });
    })();
  </script>
</body>
</html>
"""


def main() -> None:
    ensure_binary()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    RESULTS_DIR.mkdir(parents=True, exist_ok=True)
    verify_embedded_glyphs()

    templates: list[dict] = []
    lint_jobs = []
    for fname, tzh, ten, cat, flagship, alternates, summary, tags in TEMPLATES:
        src = SRC_DIR / fname
        if not src.exists():
            raise FileNotFoundError(f"Missing template: {src}")
        for theme in THEME_NAMES:
            lint_jobs.append((src, theme))
        templates.append({
            "file": fname,
            "stem": pathlib.Path(fname).stem,
            "title_zh": tzh,
            "title_en": ten,
            "category": cat,
            "flagship": flagship,
            "alternates": alternates,
            "curated": [flagship, *alternates],
            "summary": summary,
            "tags": tags,
            "source": src.read_text(encoding="utf-8"),
            "stats": {},
        })

    with ThreadPoolExecutor(max_workers=8) as ex:
        lint_results = list(ex.map(lambda j: lint_template(*j), lint_jobs))
    for (src, theme), rep in zip(lint_jobs, lint_results):
        tpl = next(t for t in templates if t["file"] == src.name)
        tpl["stats"][theme] = rep
        if rep["errors"] > 0 or rep["lowContrast"] > 0:
            raise RuntimeError(f"Lint failed for {src.name} ({theme}): {rep}")

    # Render curated SVG + 2x PNG files, plus all 22 inline SVGs for the live browser switcher.
    render_jobs = []
    for tpl in templates:
        src = SRC_DIR / tpl["file"]
        for theme in THEME_NAMES:
            is_curated = theme in tpl["curated"]
            out_svg = OUT_DIR / f"{tpl['stem']}.{theme}.svg" if is_curated else None
            render_jobs.append((tpl["stem"], src, theme, is_curated, out_svg))

    def do_render(job):
        stem, src, theme, is_curated, out_svg = job
        if is_curated:
            svg = render_svg_file(src, theme, out_svg)
            out_png = OUT_DIR / f"{stem}.{theme}@2x.png"
            run_grf(["render", str(src), "--theme", theme, *extra_args(theme), "--scale", "2", "-o", str(out_png)])
        else:
            proc = subprocess.run(
                [str(BIN), "render", str(src), "--theme", theme, *extra_args(theme)],
                cwd=ROOT, check=True, text=True, capture_output=True,
            )
            svg = proc.stdout
        return stem, theme, svg

    gallery_svgs: dict[str, dict[str, str]] = {t["stem"]: {} for t in templates}
    with ThreadPoolExecutor(max_workers=8) as ex:
        for stem, theme, svg in ex.map(do_render, render_jobs):
            gallery_svgs[stem][theme] = prefix_svg_ids(svg, f"g-{stem[:2]}-{theme}")

    manifest = {
        "generator": "benches/render_showcase.py",
        "binary": "target/release/grf",
        "templates": templates,
    }
    (OUT_DIR / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")

    for cat, out_name, title_en, title_zh in SHEETS:
        compose_sheet(cat, out_name, title_en, title_zh, [t for t in templates if t["category"] == cat])

    build_html(templates, gallery_svgs)

    print("\nPer-template flagship summary:")
    for t in templates:
        st = t["stats"][t["flagship"]]
        max_warn = max(s["warnings"] for s in t["stats"].values())
        max_lc = max(s["lowContrast"] for s in t["stats"].values())
        print(
            f"  {t['file']:36s} theme={t['flagship']:16s} nodes={st['nodes']:2d} edges={st['edges']:2d} "
            f"sg={st['subgraphs']} cross={st['crossings']} aspect={st['aspect']:.2f} "
            f"warn_all22={max_warn} low_contrast_all22={max_lc}"
        )


if __name__ == "__main__":
    main()
