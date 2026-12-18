#!/usr/bin/env python3
"""SVG geometry parser and deterministic edge-crossing counter.

Supports both `mermaid-cli` (v11/v12, `.edgePaths` / `.edges`) and `grf` SVG output.

Methodology:
- Extract visible edge strokes (`<path>`, `<line>`, `<polyline>`) inside the edge group,
  skipping `edge-pattern-invisible`, `stroke="none"`, and `display:none`.
- Parse the full SVG path command grammar (`M/m`, `L/l`, `H/h`, `V/v`, `C/c`, `S/s`,
  `Q/q`, `T/t`, `A/a`, `Z/z`). Cubic and quadratic Bezier segments are subdivided into
  16 polyline segments each (sub-pixel chord error at diagram scale); arcs are sampled
  into 16 segments via endpoint-to-center parameterization (SVG spec F.6.5).
- Determine shared endpoints from `data-id` / nearest node anchor so fan-in/fan-out
  near a common node port (within 12 px) is not counted as a crossing.
- Count transverse segment intersections between distinct edges, deduplicating hits
  within 4 px per edge pair (matching `grf lint`). Collinear overlaps between unrelated
  edges are reported separately (`collinear_overlaps`) and also included in
  `crossings_with_collinear` so merged parallel strokes are visible in diagnostics.
"""

from __future__ import annotations

import math
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

SVG_NS = "{http://www.w3.org/2000/svg}"
BEZIER_STEPS = 16
TOKEN_RE = re.compile(r"[MmLlHhVvCcSsQqTtAaZz]|[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")
NUM_RE = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


def strip_ns(tag: str) -> str:
    return tag.split("}", 1)[-1] if "}" in tag else tag


def parse_transform(tf: str | None) -> tuple[float, float, float, float]:
    """Returns (tx, ty, sx, sy) for translate/scale-only ancestor transforms."""
    if not tf:
        return (0.0, 0.0, 1.0, 1.0)
    tx = ty = 0.0
    sx = sy = 1.0
    for m in re.finditer(r"(translate|scale)\s*\(([^)]*)\)", tf):
        kind, args = m.group(1), [float(v) for v in NUM_RE.findall(m.group(2))]
        if kind == "translate" and args:
            tx += args[0]
            ty += args[1] if len(args) > 1 else 0.0
        elif kind == "scale" and args:
            sx *= args[0]
            sy *= args[1] if len(args) > 1 else args[0]
    return (tx, ty, sx, sy)


def sample_arc(x1, y1, rx, ry, phi_deg, large_arc, sweep, x2, y2, steps=BEZIER_STEPS):
    if rx == 0 or ry == 0 or (abs(x1 - x2) < 1e-9 and abs(y1 - y2) < 1e-9):
        return [(x2, y2)]
    phi = math.radians(phi_deg % 360.0)
    cosp, sinp = math.cos(phi), math.sin(phi)
    dx, dy = (x1 - x2) * 0.5, (y1 - y2) * 0.5
    x1p = cosp * dx + sinp * dy
    y1p = -sinp * dx + cosp * dy
    rx, ry = abs(rx), abs(ry)
    lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry)
    if lam > 1.0:
        s = math.sqrt(lam)
        rx *= s
        ry *= s
    num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p
    den = rx * rx * y1p * y1p + ry * ry * x1p * x1p
    coef = math.sqrt(max(0.0, num / den)) if den > 0 else 0.0
    if large_arc == sweep:
        coef = -coef
    cxp = coef * (rx * y1p / ry)
    cyp = coef * (-ry * x1p / rx)
    cx = cosp * cxp - sinp * cyp + (x1 + x2) * 0.5
    cy = sinp * cxp + cosp * y1p + (y1 + y2) * 0.5
    ux, uy = (x1p - cxp) / rx, (y1p - cyp) / ry
    vx, vy = (-x1p - cxp) / rx, (-y1p - cyp) / ry
    theta1 = math.atan2(uy, ux)
    dtheta = math.atan2(ux * vy - uy * vx, ux * vx + uy * vy)
    if not sweep and dtheta > 0:
        dtheta -= 2.0 * math.pi
    elif sweep and dtheta < 0:
        dtheta += 2.0 * math.pi
    pts = []
    for i in range(1, steps):
        t = theta1 + dtheta * (i / steps)
        xp, yp = rx * math.cos(t), ry * math.sin(t)
        pts.append((cosp * xp - sinp * yp + cx, sinp * xp + cosp * yp + cy))
    pts.append((x2, y2))
    return pts


def parse_path_d(d: str) -> list[tuple[float, float]]:
    tokens = TOKEN_RE.findall(d or "")
    pts: list[tuple[float, float]] = []
    i = 0
    cmd = None
    cx = cy = 0.0
    sx = sy = 0.0
    last_cubic_ctrl = None
    last_quad_ctrl = None

    def read(n):
        nonlocal i
        vals = [float(tokens[i + k]) for k in range(n)]
        i += n
        return vals

    def append_pt(p):
        if not pts or math.hypot(p[0] - pts[-1][0], p[1] - pts[-1][1]) > 1e-5:
            pts.append(p)

    while i < len(tokens):
        tok = tokens[i]
        if tok.isalpha():
            cmd = tok
            i += 1
            if cmd in ("Z", "z"):
                append_pt((sx, sy))
                cx, cy = sx, sy
                last_cubic_ctrl = last_quad_ctrl = None
                continue
        if cmd is None:
            break
        rel = cmd.islower()
        op = cmd.upper()
        if op == "M":
            x, y = read(2)
            if rel:
                x += cx
                y += cy
            cx, cy = x, y
            sx, sy = x, y
            append_pt((cx, cy))
            cmd = "l" if rel else "L"
            last_cubic_ctrl = last_quad_ctrl = None
        elif op == "L":
            x, y = read(2)
            cx, cy = (cx + x, cy + y) if rel else (x, y)
            append_pt((cx, cy))
            last_cubic_ctrl = last_quad_ctrl = None
        elif op == "H":
            (x,) = read(1)
            cx = cx + x if rel else x
            append_pt((cx, cy))
            last_cubic_ctrl = last_quad_ctrl = None
        elif op == "V":
            (y,) = read(1)
            cy = cy + y if rel else y
            append_pt((cx, cy))
            last_cubic_ctrl = last_quad_ctrl = None
        elif op in ("C", "S"):
            if op == "C":
                x1, y1, x2, y2, x, y = read(6)
                if rel:
                    x1, y1, x2, y2, x, y = cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y
            else:
                x2, y2, x, y = read(4)
                if rel:
                    x2, y2, x, y = cx + x2, cy + y2, cx + x, cy + y
                if last_cubic_ctrl is not None:
                    x1, y1 = 2 * cx - last_cubic_ctrl[0], 2 * cy - last_cubic_ctrl[1]
                else:
                    x1, y1 = cx, cy
            p0 = (cx, cy)
            for k in range(1, BEZIER_STEPS + 1):
                t = k / BEZIER_STEPS
                u = 1.0 - t
                bx = u**3 * p0[0] + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t**3 * x
                by = u**3 * p0[1] + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t**3 * y
                append_pt((bx, by))
            cx, cy = x, y
            last_cubic_ctrl = (x2, y2)
            last_quad_ctrl = None
        elif op in ("Q", "T"):
            if op == "Q":
                x1, y1, x, y = read(4)
                if rel:
                    x1, y1, x, y = cx + x1, cy + y1, cx + x, cy + y
            else:
                x, y = read(2)
                if rel:
                    x, y = cx + x, cy + y
                if last_quad_ctrl is not None:
                    x1, y1 = 2 * cx - last_quad_ctrl[0], 2 * cy - last_quad_ctrl[1]
                else:
                    x1, y1 = cx, cy
            p0 = (cx, cy)
            for k in range(1, BEZIER_STEPS + 1):
                t = k / BEZIER_STEPS
                u = 1.0 - t
                bx = u * u * p0[0] + 2 * u * t * x1 + t * t * x
                by = u * u * p0[1] + 2 * u * t * y1 + t * t * y
                append_pt((bx, by))
            cx, cy = x, y
            last_quad_ctrl = (x1, y1)
            last_cubic_ctrl = None
        elif op == "A":
            rx, ry, rot, laf, swf, x, y = read(7)
            if rel:
                x, y = cx + x, cy + y
            for p in sample_arc(cx, cy, rx, ry, rot, int(laf) != 0, int(swf) != 0, x, y):
                append_pt(p)
            cx, cy = x, y
            last_cubic_ctrl = last_quad_ctrl = None
        else:
            i += 1
    return pts


def element_pts(el: ET.Element) -> list[tuple[float, float]]:
    tag = strip_ns(el.tag)
    if tag == "path":
        return parse_path_d(el.attrib.get("d", ""))
    if tag == "line":
        return [
            (float(el.attrib.get("x1", 0)), float(el.attrib.get("y1", 0))),
            (float(el.attrib.get("x2", 0)), float(el.attrib.get("y2", 0))),
        ]
    if tag == "polyline":
        nums = [float(v) for v in NUM_RE.findall(el.attrib.get("points", ""))]
        return list(zip(nums[0::2], nums[1::2]))
    return []


def bbox_of(pts):
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    return (min(xs), min(ys), max(xs), max(ys))


def seg_intersection(a, b, c, d):
    r_x, r_y = b[0] - a[0], b[1] - a[1]
    s_x, s_y = d[0] - c[0], d[1] - c[1]
    denom = r_x * s_y - r_y * s_x
    if abs(denom) < 1e-9:
        return None
    qpx, qpy = c[0] - a[0], c[1] - a[1]
    t = (qpx * s_y - qpy * s_x) / denom
    u = (qpx * r_y - qpy * r_x) / denom
    if 0.0 <= t <= 1.0 and 0.0 <= u <= 1.0:
        return (a[0] + t * r_x, a[1] + t * r_y, t, u)
    return None


def collinear_overlap(a, b, c, d, eps=0.75):
    if abs(a[0] - b[0]) < eps and abs(c[0] - d[0]) < eps and abs(a[0] - c[0]) < eps:
        lo1, hi1 = min(a[1], b[1]), max(a[1], b[1])
        lo2, hi2 = min(c[1], d[1]), max(c[1], d[1])
        return min(hi1, hi2) - max(lo1, lo2) > 2.0
    if abs(a[1] - b[1]) < eps and abs(c[1] - d[1]) < eps and abs(a[1] - c[1]) < eps:
        lo1, hi1 = min(a[0], b[0]), max(a[0], b[0])
        lo2, hi2 = min(c[0], d[0]), max(c[0], d[0])
        return min(hi1, hi2) - max(lo1, lo2) > 2.0
    return False


def analyze_svg(svg_path: str | Path) -> dict:
    root = ET.parse(svg_path).getroot()
    vb = [float(v) for v in NUM_RE.findall(root.attrib.get("viewBox", ""))]
    if len(vb) == 4:
        vx, vy, vw, vh = vb
    else:
        vw = float(NUM_RE.findall(root.attrib.get("width", "100"))[0])
        vh = float(NUM_RE.findall(root.attrib.get("height", "100"))[0])
        vx = vy = 0.0

    node_anchors = []  # (node_id, cx, cy)
    edge_groups = []

    def walk(el, tx=0.0, ty=0.0, sx=1.0, sy=1.0):
        dtx, dty, dsx, dsy = parse_transform(el.attrib.get("transform"))
        ntx, nty = tx + dtx * sx, ty + dty * sy
        nsx, nsy = sx * dsx, sy * dsy
        classes = set(el.attrib.get("class", "").split())
        tag = strip_ns(el.tag)
        if tag == "g" and ("edgePaths" in classes or ("edges" in classes and "edgePaths" not in classes)):
            edge_groups.append((el, ntx, nty, nsx, nsy))
            return
        if tag == "g" and "node" in classes:
            nid = el.attrib.get("id", "")
            m = re.search(r"flowchart-(.+)-\d+$", nid)
            nid = m.group(1) if m else nid
            node_anchors.append((nid, ntx, nty))
            return
        if "node" in classes and el.attrib.get("id"):
            pts = element_pts(el)
            if not pts and tag in ("rect", "ellipse", "circle"):
                x = float(el.attrib.get("x", el.attrib.get("cx", 0)))
                y = float(el.attrib.get("y", el.attrib.get("cy", 0)))
                w = float(el.attrib.get("width", float(el.attrib.get("rx", el.attrib.get("r", 0))) * 2))
                h = float(el.attrib.get("height", float(el.attrib.get("ry", el.attrib.get("r", 0))) * 2))
                cx, cy = (x, y) if tag in ("ellipse", "circle") else (x + w * 0.5, y + h * 0.5)
            elif pts:
                bx0, by0, bx1, by1 = bbox_of(pts)
                cx, cy = (bx0 + bx1) * 0.5, (by0 + by1) * 0.5
            else:
                cx = cy = 0.0
            node_anchors.append((el.attrib["id"], ntx + cx * nsx, nty + cy * nsy))
            return
        for ch in el:
            walk(ch, ntx, nty, nsx, nsy)

    walk(root)

    node_ids = [n[0] for n in node_anchors]
    node_ids_sorted = sorted(node_ids, key=len, reverse=True)

    def nearest_node(pt):
        best = None
        best_d = float("inf")
        for nid, nx, ny in node_anchors:
            dist = math.hypot(pt[0] - nx, pt[1] - ny)
            if dist < best_d:
                best_d = dist
                best = nid
        return best if best_d < 400.0 else None

    def endpoints_from_data_id(data_id: str, start_pt, end_pt):
        # Mermaid IDs look like L_<from>_<to>_<counter>; node IDs may contain underscores.
        if data_id.startswith("L_"):
            body = re.sub(r"_\d+$", "", data_id[2:])
            for cand_from in node_ids_sorted:
                prefix = cand_from + "_"
                if body.startswith(prefix):
                    cand_to = body[len(prefix):]
                    if cand_to in node_ids:
                        return cand_from, cand_to
        return nearest_node(start_pt), nearest_node(end_pt)

    edges = []
    seen_ids = set()
    for grp, tx, ty, sx, sy in edge_groups:
        for el in grp.iter():
            tag = strip_ns(el.tag)
            if tag not in ("path", "line", "polyline"):
                continue
            cls = el.attrib.get("class", "")
            style = el.attrib.get("style", "")
            if "invisible" in cls or "edge-pattern-invisible" in cls:
                continue
            if el.attrib.get("stroke") == "none" or "display:none" in style.replace(" ", ""):
                continue
            # grf cross markers inside <g class="edges"> have no id/class="edge"; skip them.
            eid = el.attrib.get("data-id") or el.attrib.get("id")
            if eid is None and "flowchart-link" not in cls and "edge" not in cls.split():
                continue
            if eid is not None and eid in seen_ids:
                continue
            pts = [(tx + x * sx, ty + y * sy) for (x, y) in element_pts(el)]
            if len(pts) < 2:
                continue
            if eid is not None:
                seen_ids.add(eid)
            src, dst = endpoints_from_data_id(eid or "", pts[0], pts[-1])
            edges.append({"id": eid or f"edge-{len(edges)}", "from": src, "to": dst, "pts": pts, "bbox": bbox_of(pts)})

    total_crossings = 0
    collinear_pairs = 0
    crossing_pairs = []
    for i in range(len(edges)):
        e1 = edges[i]
        b1 = e1["bbox"]
        p1 = e1["pts"]
        segs1 = list(zip(p1[:-1], p1[1:]))
        for j in range(i + 1, len(edges)):
            e2 = edges[j]
            b2 = e2["bbox"]
            if b1[2] < b2[0] - 1 or b2[2] < b1[0] - 1 or b1[3] < b2[1] - 1 or b2[3] < b1[1] - 1:
                continue
            shared = (
                e1["from"] is not None
                and (e1["from"] == e2["from"] or e1["from"] == e2["to"] or e1["to"] == e2["from"] or e1["to"] == e2["to"])
            )
            p2 = e2["pts"]
            segs2 = list(zip(p2[:-1], p2[1:]))
            hits = []
            has_collinear = False
            ports = [p1[0], p1[-1], p2[0], p2[-1]]
            for a, b in segs1:
                for c, d in segs2:
                    rx, ry = b[0] - a[0], b[1] - a[1]
                    sx_, sy_ = d[0] - c[0], d[1] - c[1]
                    if abs(rx * sy_ - ry * sx_) < 1e-6:
                        if not shared and collinear_overlap(a, b, c, d):
                            has_collinear = True
                        continue
                    hit = seg_intersection(a, b, c, d)
                    if hit is None:
                        continue
                    px, py, t1, t2 = hit
                    if shared and any(math.hypot(px - ep[0], py - ep[1]) < 12.0 for ep in ports):
                        continue
                    if not shared:
                        if (t1 < 1e-4 or t1 > 1 - 1e-4) and min(math.hypot(px - p1[0][0], py - p1[0][1]), math.hypot(px - p1[-1][0], py - p1[-1][1])) < 2.0:
                            continue
                        if (t2 < 1e-4 or t2 > 1 - 1e-4) and min(math.hypot(px - p2[0][0], py - p2[0][1]), math.hypot(px - p2[-1][0], py - p2[-1][1])) < 2.0:
                            continue
                    if not any(math.hypot(px - qx, py - qy) < 4.0 for (qx, qy) in hits):
                        hits.append((px, py))
            if has_collinear:
                collinear_pairs += 1
            if hits:
                total_crossings += len(hits)
                crossing_pairs.append({"a": e1["id"], "b": e2["id"], "points": len(hits)})

    return {
        "width": round(vw, 2),
        "height": round(vh, 2),
        "canvas_area": round(vw * vh, 1),
        "aspect_ratio": round(vw / vh, 3) if vh > 0 else 0.0,
        "nodes": len(node_anchors),
        "edges": len(edges),
        "edge_crossings": total_crossings,
        "collinear_overlap_pairs": collinear_pairs,
        "crossing_pairs": crossing_pairs,
    }


if __name__ == "__main__":
    for arg in sys.argv[1:]:
        res = analyze_svg(arg)
        print(f"{Path(arg).name}: nodes={res['nodes']} edges={res['edges']} crossings={res['edge_crossings']} collinear_pairs={res['collinear_overlap_pairs']} size={res['width']}x{res['height']}")
