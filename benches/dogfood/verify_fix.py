#!/usr/bin/env python3
"""Deterministic semantic + geometry verifier for grf Phase 1B dogfooding.

Given a case ID (from benches/dogfood/cases/<case_id>.mmd and expectations.json)
and a candidate fixed .mmd file, this script checks:
  1. The frozen `grf` binary parses both original and candidate without error.
  2. The original matches its recorded semantic signature in expectations.json.
  3. The candidate preserves exact node IDs, normalized node labels, directed
     edge multiset, normalized edge labels, edge visibility (no `~~~` gaming),
     and subgraph membership rules.
  4. Before/after `grf lint --format json` metrics satisfy deterministic pass
     criteria for the case category (lint_fixable / non_planar / lint_blind_spot).
  5. Renders before/after PNGs for visual audit.

Python 3.9+ stdlib only. Exit codes: 0 = PASS, 1 = FAIL, 2 = usage/IO error.
"""

import argparse
from collections import Counter
import json
import math
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
DEFAULT_CASES_DIR = os.path.join(HERE, "cases")
DEFAULT_EXPECTATIONS = os.path.join(HERE, "expectations.json")
LEGACY_GRF = "/tmp/grf-dogfood-runs/grf"


def default_grf_bin():
    env_bin = os.environ.get("GRF_BIN")
    if env_bin:
        return env_bin
    if os.path.exists(LEGACY_GRF):
        return LEGACY_GRF
    exe = ".exe" if os.name == "nt" else ""
    for profile in ("release", "debug"):
        candidate = os.path.join(REPO_ROOT, "target", profile, f"grf{exe}")
        if os.path.isfile(candidate):
            return candidate
    return LEGACY_GRF


DEFAULT_GRF = default_grf_bin()

SHAPES = [
    ("(((", ")))", "double_circle"),
    ("([", "])", "stadium"),
    ("[[", "]]", "subroutine"),
    ("[(", ")]", "cylinder"),
    ("((", "))", "circle"),
    ("{{", "}}", "hexagon"),
    ("[/", "\\]", "trapezoid"),
    ("[\\", "/]", "trapezoid_alt"),
    ("[/", "/]", "parallelogram"),
    ("[\\", "\\]", "parallelogram_alt"),
    (">", "]", "asymmetric"),
    ("[", "]", "rect"),
    ("(", ")", "round"),
    ("{", "}", "diamond"),
]

NAMED_ENTITIES = {
    "amp": "&", "lt": "<", "gt": ">", "quot": '"', "apos": "'", "#39": "'",
    "nbsp": " ", "#160": " ", "copy": "©", "reg": "®", "trade": "™",
    "mdash": "—", "ndash": "–", "hellip": "…",
    "rarr": "→", "larr": "←", "uarr": "↑", "darr": "↓",
    "hearts": "♥", "spades": "♠", "clubs": "♣", "diams": "♦",
    "check": "✓", "cross": "✗",
}

DIRECTIONS = {"TB", "TD", "BT", "LR", "RL"}


def is_cjk_char(ch):
    cp = ord(ch)
    return (
        0x2E80 <= cp <= 0x303E
        or 0x3040 <= cp <= 0xA4CF
        or 0xAC00 <= cp <= 0xD7A3
        or 0xF900 <= cp <= 0xFAFF
        or 0xFE30 <= cp <= 0xFE6F
        or 0xFF01 <= cp <= 0xFF60
        or 0x20000 <= cp <= 0x3FFFD
    )


def label_skeleton(raw):
    """Return (visible_chars, space_offsets, break_offsets) for a decoded label.

    Offsets index boundaries between visible (non-whitespace) characters.
    """
    if raw is None:
        return None
    chars = []
    spaces = set()
    breaks = set()
    pending_space = False
    pending_break = False
    for ch in raw:
        if ch == "\n":
            pending_break = True
        elif ch.isspace():
            pending_space = True
        else:
            if chars and (pending_space or pending_break):
                pos = len(chars)
                if pending_space:
                    spaces.add(pos)
                if pending_break:
                    breaks.add(pos)
            pending_space = False
            pending_break = False
            chars.append(ch)
    return ("".join(chars), spaces, breaks)


def labels_equivalent(expected_raw, actual_raw):
    """Exact whitespace/<br/>-only equivalence for English, CJK, URLs, and code.

    Requires identical visible characters, every original space preserved as a
    space or `<br/>` (no fused words), and no raw spaces inserted into
    originally unbroken tokens (a `<br/>` wrap inside a URL/identifier or CJK
    phrase is allowed without adding a space).
    """
    if expected_raw is None or actual_raw is None:
        return expected_raw is actual_raw
    ea, eb = label_skeleton(expected_raw), label_skeleton(actual_raw)
    if ea[0] != eb[0]:
        return False
    return ea[1].issubset(eb[1] | eb[2]) and eb[1].issubset(ea[1] | ea[2])


def normalize_label(raw):
    """Human-readable canonical form used for display in expectations.json."""
    if raw is None:
        return None
    return re.sub(r"\s+", " ", raw.replace("\n", " ")).strip()


def unquote(s):
    t = s.strip()
    if len(t) >= 2 and t.startswith('"') and t.endswith('"'):
        return t[1:-1].replace('\\"', '"')
    return t


def decode_entity(name):
    if name in NAMED_ENTITIES:
        return NAMED_ENTITIES[name]
    if name.startswith("#"):
        num = name[1:]
        try:
            if num.lower().startswith("x"):
                cp = int(num[1:], 16)
            else:
                cp = int(num, 10)
            if 0 <= cp <= 0x10FFFF:
                return chr(cp)
        except ValueError:
            return None
    return None


def decode_label(raw):
    s = unquote(raw)
    out = []
    i = 0
    n = len(s)
    while i < n:
        ch = s[i]
        if ch == "<":
            m = re.match(r"<([bB][rR]\s*/?)>", s[i:])
            if m:
                out.append("\n")
                i += m.end()
                continue
        if ch in ("&", "#"):
            j = i + 1
            name_chars = []
            while j < n and len(name_chars) < 10:
                c = s[j]
                if c == ";":
                    if name_chars:
                        name = "".join(name_chars)
                        key = "#" + name if ch == "#" else name
                        decoded = decode_entity(key)
                        if decoded is not None:
                            out.append(decoded)
                            i = j + 1
                            break
                    break
                elif c.isascii() and (c.isalnum() or (ch == "&" and c == "#" and not name_chars)):
                    name_chars.append(c)
                    j += 1
                else:
                    break
            else:
                out.append(ch)
                i += 1
                continue
            if j < n and s[j] == ";" and name_chars:
                key = "#" + "".join(name_chars) if ch == "#" else "".join(name_chars)
                if decode_entity(key) is not None:
                    continue
        out.append(ch)
        i += 1
    return "".join(out)


def split_statements(text):
    text = text.lstrip("\ufeff")
    out = []
    buf = []
    line_no = 1
    stmt_line = 1
    i = 0
    n = len(text)
    in_quote = False
    in_comment = False
    in_directive = False

    def flush():
        nonlocal buf, stmt_line
        s = "".join(buf).strip()
        if s:
            out.append((stmt_line, s))
        buf = []

    while i < n:
        ch = text[i]
        if in_comment:
            if ch == "\n":
                in_comment = False
                flush()
                line_no += 1
                stmt_line = line_no
            i += 1
            continue
        if in_directive:
            if ch == "%" and text[i + 1:i + 2] == "%":
                buf.append("%%")
                in_directive = False
                i += 2
                continue
            buf.append(ch)
            if ch == "\n":
                line_no += 1
            i += 1
            continue
        if ch == "%" and text[i + 1:i + 2] == "%" and not in_quote:
            if text[i + 2:i + 3] == "{":
                if "".join(buf).strip():
                    flush()
                stmt_line = line_no
                buf = ["%%{"]
                in_directive = True
                i += 3
            else:
                in_comment = True
                i += 2
            continue
        if ch == '"':
            in_quote = not in_quote
            buf.append(ch)
            i += 1
            continue
        if not in_quote:
            if ch in ("&", "#"):
                m = re.match(r"[&#][A-Za-z0-9#]{1,9};", text[i:])
                if m:
                    buf.append(m.group(0))
                    i += m.end()
                    continue
            if ch in ("\n", ";", "\r"):
                if ch == "\r" and text[i + 1:i + 2] == "\n":
                    i += 1
                flush()
                if ch in ("\n", "\r"):
                    line_no += 1
                stmt_line = line_no
                i += 1
                continue
        buf.append(ch)
        i += 1
    flush()
    return out


def find_closing_delimiter(s, close):
    if s.startswith('"'):
        i = 1
        while i < len(s):
            if s[i] == '"':
                after_quote = s[i + 1:].lstrip()
                if after_quote.startswith(close):
                    stripped = after_quote[len(close):]
                    return len(s) - len(stripped) - len(close)
            i += 1
        return None
    idx = s.find(close)
    return idx if idx >= 0 else None


def parse_shape_suffix(s):
    if not s:
        return None
    for op, cl, shape in SHAPES:
        if s.startswith(op):
            rest = s[len(op):]
            end = find_closing_delimiter(rest, cl)
            if end is not None:
                raw = rest[:end]
                used = len(op) + end + len(cl)
                return (shape, decode_label(raw), used)
    return None


def parse_node_token(s):
    lead = len(s) - len(s.lstrip())
    s = s.lstrip()
    if not s:
        return None
    if s[0] == '"':
        i = 1
        while i < len(s):
            if s[i] == '"':
                i += 1
                break
            i += 1
        else:
            return None
        node_id = unquote(s[:i])
        rest = s[i:]
        sh = parse_shape_suffix(rest)
        if sh:
            return (node_id, (sh[0], sh[1]), lead + i + sh[2])
        return (node_id, None, lead + i)
    i = 0
    while i < len(s):
        ch = s[i]
        if ch.isspace() or ch in "[({><-=~&|":
            break
        if ch in ("o", "x") and s[i + 1:].startswith("--"):
            break
        if ch == "." and s[i:].startswith(".-"):
            break
        i += 1
    if i == 0:
        return None
    node_id = s[:i]
    after = s[i:]
    trimmed = after.lstrip()
    ws = len(after) - len(trimmed)
    sh = parse_shape_suffix(trimmed)
    if sh:
        return (node_id, (sh[0], sh[1]), lead + i + ws + sh[2])
    return (node_id, None, lead + i)


def starts_link(s):
    t = s.lstrip()
    if not t:
        return False
    if t.startswith(("--", "==", "-.", "~~~", "<-", "<=")):
        return True
    if len(t) >= 3 and t[:2] in ("o-", "x-", "o=", "x="):
        return True
    return False


def scan_inline_text_link(s, close_base):
    ts = s.lstrip()
    if not ts or ts[0] in "|>" or ts[0] in "-=.":
        return None
    search_from = len(s) - len(ts)
    while True:
        rel = s.find(close_base, search_from)
        if rel < 0:
            return None
        before_ok = rel > 0 and s[rel - 1].isspace()
        after = s[rel + len(close_base):]
        sep = "." if close_base == ".-" else close_base[0]
        extra = len(after) - len(after.lstrip(sep))
        after_body = after[extra:]
        end_ok = not after_body or after_body[0] in (">", "o", "x", " ", "\t")
        if before_ok and end_ok:
            return (s[:rel].strip(), rel + len(close_base) + extra)
        search_from = rel + len(close_base)


def parse_link(s):
    lead = len(s) - len(s.lstrip())
    t = s.lstrip()
    if not starts_link(t):
        return None
    pos = 0
    head_start = "None"
    if t[0] == "<":
        head_start = "Arrow"
        pos = 1
    elif t[0] == "o":
        head_start = "Circle"
        pos = 1
    elif t[0] == "x":
        head_start = "Cross"
        pos = 1
    rest = t[pos:]
    label = None
    if rest.startswith("~~~"):
        line = "Invisible"
        consumed_body = 3 + (len(rest[3:]) - len(rest[3:].lstrip("~")))
    elif rest.startswith("-."):
        line = "Dotted"
        if rest[2:3] in (" ", "\t"):
            inl = scan_inline_text_link(rest[2:], ".-")
            if inl:
                label = decode_label(inl[0])
                consumed_body = 2 + inl[1]
            else:
                m = re.match(r"[.-]+", rest[2:])
                consumed_body = 2 + (m.end() if m else 0)
        else:
            m = re.match(r"[.-]+", rest[2:])
            consumed_body = 2 + (m.end() if m else 0)
    elif rest.startswith("--"):
        line = "Solid"
        dashes = len(rest) - len(rest.lstrip("-"))
        if dashes == 2:
            inl = scan_inline_text_link(rest[2:], "--")
            if inl:
                label = decode_label(inl[0])
                consumed_body = 2 + inl[1]
            else:
                consumed_body = dashes
        else:
            consumed_body = dashes
    elif rest.startswith("=="):
        line = "Thick"
        eqs = len(rest) - len(rest.lstrip("="))
        if eqs == 2:
            inl = scan_inline_text_link(rest[2:], "==")
            if inl:
                label = decode_label(inl[0])
                consumed_body = 2 + inl[1]
            else:
                consumed_body = eqs
        else:
            consumed_body = eqs
    else:
        return None
    pos += consumed_body
    head_end = "None"
    rem = t[pos:]
    if rem.startswith(">"):
        head_end = "Arrow"
        pos += 1
    elif rem.startswith("o"):
        if head_start == "None" or not rem[1:].startswith("-"):
            head_end = "Circle"
            pos += 1
    elif rem.startswith("x"):
        if head_start == "None" or not rem[1:].startswith("-"):
            head_end = "Cross"
            pos += 1
    after_arrow = t[pos:]
    ws_after = len(after_arrow) - len(after_arrow.lstrip())
    pipe_cand = after_arrow.lstrip()
    if pipe_cand.startswith("|"):
        end = pipe_cand.find("|", 1)
        if end >= 0:
            label = decode_label(pipe_cand[1:end])
            pos += ws_after + 1 + end
    return {
        "line": line,
        "head_start": head_start,
        "head_end": head_end,
        "label": label,
        "consumed": lead + pos,
    }


def parse_subgraph_header(rest):
    s = rest.strip()
    if not s:
        return ("subgraph", "subgraph")
    if s.startswith('"'):
        title = decode_label(s)
        return (title, title)
    tok = parse_node_token(s)
    if tok:
        node_id, shape_label, _ = tok
        if shape_label is not None:
            return (node_id, shape_label[1])
        if not s[len(node_id):].strip():
            return (node_id, unquote(node_id))
    title = decode_label(s)
    return (title, title)


class FlowchartParser:
    """Faithful Python port of grf's flowchart AST builder (semantic subset)."""

    def __init__(self):
        self.direction = "TB"
        self.header_seen = False
        self.nodes = {}
        self.explicit_nodes = set()
        self.edges = []
        self.subgraphs = {}
        self.scope_stack = []
        self.warnings = []

    def current_scope(self):
        return self.scope_stack[-1] if self.scope_stack else None

    def ensure_node(self, node_id, shape_label=None):
        parent = self.current_scope()
        if shape_label is not None:
            self.explicit_nodes.add(node_id)
        if node_id in self.nodes:
            existing = self.nodes[node_id]
            if shape_label is not None:
                existing["shape"], existing["label"] = shape_label
            if existing["parent"] is None and parent is not None:
                existing["parent"] = parent
            return
        shape, label = shape_label if shape_label is not None else ("rect", node_id)
        self.nodes[node_id] = {
            "id": node_id,
            "shape": shape,
            "label": label,
            "parent": parent,
        }

    def parse(self, text):
        for line_no, stmt in split_statements(text):
            if stmt.startswith("%%{"):
                continue
            hdr = self.try_header(stmt)
            if hdr:
                self.direction = hdr
                self.header_seen = True
                continue
            if not self.header_seen:
                raise ValueError(f"line {line_no}: missing flowchart/graph header")
            self.parse_statement(stmt, line_no)
        if not self.header_seen:
            raise ValueError("empty diagram")
        subgraph_ids = set(self.subgraphs.keys())
        for nid in list(self.nodes.keys()):
            if nid in subgraph_ids and nid not in self.explicit_nodes:
                del self.nodes[nid]
        return self

    @staticmethod
    def try_header(stmt):
        parts = stmt.split(None, 1)
        if not parts or parts[0] not in ("flowchart", "graph"):
            return None
        tok = parts[1].split()[0] if len(parts) > 1 and parts[1].split() else "TB"
        tok = tok.upper()
        return tok if tok in DIRECTIONS else "TB"

    def parse_statement(self, stmt, line_no):
        parts = stmt.split(None, 1)
        kw = parts[0]
        rest = parts[1].strip() if len(parts) > 1 else ""
        if kw == "subgraph":
            sid, title = parse_subgraph_header(rest)
            parent = self.current_scope()
            if sid in self.subgraphs:
                self.subgraphs[sid]["title"] = title
                if self.subgraphs[sid]["parent"] is None:
                    self.subgraphs[sid]["parent"] = parent
            else:
                self.subgraphs[sid] = {"id": sid, "title": title, "parent": parent, "direction": None}
            self.scope_stack.append(sid)
            return
        if kw == "end":
            if self.scope_stack:
                self.scope_stack.pop()
            else:
                self.warnings.append(f"line {line_no}: unmatched end")
            return
        if kw == "direction":
            tok = rest.split()[0].upper() if rest.split() else ""
            if tok in DIRECTIONS:
                if self.scope_stack:
                    self.subgraphs[self.scope_stack[-1]]["direction"] = tok
                else:
                    self.direction = tok
            return
        if kw in ("classDef", "linkStyle", "click", "accTitle", "accDescr"):
            return
        if stmt.startswith(("accDescr:", "accTitle:")):
            return
        if kw in ("class", "style"):
            target_str = rest.split(None, 1)[0] if rest else ""
            for target in (t.strip() for t in target_str.split(",")):
                if target and target not in self.subgraphs:
                    self.ensure_node(target, None)
            return
        self.parse_chain(stmt, line_no)

    def parse_endpoint_group(self, s, line_no):
        ids = []
        pos = 0
        while True:
            tok = parse_node_token(s[pos:])
            if tok is None:
                raise ValueError(f"line {line_no}: expected node near `{s[pos:]}`")
            node_id, shape_label, used = tok
            if node_id not in self.subgraphs:
                self.ensure_node(node_id, shape_label)
            ids.append(node_id)
            pos += used
            trimmed = s[pos:].lstrip()
            if trimmed.startswith("&"):
                pos = len(s) - len(trimmed) + 1
            else:
                break
        return ids, pos

    def parse_chain(self, stmt, line_no):
        pos = 0
        lhs, used = self.parse_endpoint_group(stmt, line_no)
        pos += used
        if not stmt[pos:].strip():
            return
        while starts_link(stmt[pos:]):
            link = parse_link(stmt[pos:])
            if link is None:
                raise ValueError(f"line {line_no}: invalid link in `{stmt}`")
            pos += link["consumed"]
            rhs, used = self.parse_endpoint_group(stmt[pos:], line_no)
            pos += used
            for u in lhs:
                for v in rhs:
                    self.edges.append({
                        "id": len(self.edges),
                        "from": u,
                        "to": v,
                        "line": link["line"],
                        "head_start": link["head_start"],
                        "head_end": link["head_end"],
                        "label": link["label"],
                    })
            lhs = rhs
        if stmt[pos:].strip():
            raise ValueError(f"line {line_no}: trailing syntax `{stmt[pos:].strip()}`")


def semantic_signature(text):
    p = FlowchartParser().parse(text)
    nodes = {nid: normalize_label(n["label"]) for nid, n in p.nodes.items()}
    node_raw = {nid: n["label"] for nid, n in p.nodes.items()}
    node_parents = {nid: n["parent"] for nid, n in p.nodes.items()}
    edges = []
    edges_raw = []
    invisible = []
    for e in p.edges:
        vis = e["line"] != "Invisible"
        edges.append((e["from"], e["to"], normalize_label(e["label"]), vis))
        edges_raw.append((e["from"], e["to"], e["label"], vis))
        if not vis:
            invisible.append((e["from"], e["to"]))
    subgraphs = {sid: normalize_label(sg["title"]) for sid, sg in p.subgraphs.items()}
    subgraphs_raw = {sid: sg["title"] for sid, sg in p.subgraphs.items()}
    return {
        "direction": p.direction,
        "nodes": nodes,
        "node_raw": node_raw,
        "node_parents": node_parents,
        "edges": edges,
        "edges_raw": edges_raw,
        "invisible_edges": invisible,
        "subgraphs": subgraphs,
        "subgraphs_raw": subgraphs_raw,
        "warnings": p.warnings,
    }


def match_edges(expected_raw, actual_raw):
    """Match directed edge multisets allowing whitespace/<br/>-only label changes."""
    used = [False] * len(actual_raw)
    unmatched_exp = []
    for u, v, lbl, vis in expected_raw:
        found = -1
        for idx, (au, av, albl, avis) in enumerate(actual_raw):
            if not used[idx] and au == u and av == v and avis == vis and labels_equivalent(lbl, albl):
                found = idx
                break
        if found >= 0:
            used[found] = True
        else:
            unmatched_exp.append((u, v, normalize_label(lbl)))
    unmatched_act = [actual_raw[i][:3] for i in range(len(actual_raw)) if not used[i]]
    unmatched_act = [(u, v, normalize_label(lbl)) for (u, v, lbl) in unmatched_act]
    return unmatched_exp, unmatched_act


def compare_semantics(expected, actual, subgraph_policy):
    errors = []
    exp_nodes = expected["nodes"]
    act_nodes = actual["nodes"]
    missing = sorted(set(exp_nodes) - set(act_nodes))
    extra = sorted(set(act_nodes) - set(exp_nodes))
    if missing:
        errors.append(f"missing node IDs: {missing}")
    if extra:
        errors.append(f"unexpected extra node IDs: {extra}")
    for nid in sorted(set(exp_nodes) & set(act_nodes)):
        if not labels_equivalent(expected["node_raw"][nid], actual["node_raw"][nid]):
            errors.append(
                f"node '{nid}' label changed: expected `{exp_nodes[nid]}`, got `{act_nodes[nid]}`"
            )

    removed, added = match_edges(expected["edges_raw"], actual["edges_raw"])
    if removed:
        errors.append(f"removed/altered directed edges or edge labels: {removed[:8]}")
    if added:
        errors.append(f"added directed edges or edge labels: {added[:8]}")

    exp_vis = Counter((u, v) for (u, v, _lbl, vis) in expected["edges"] if vis)
    act_all_pairs = Counter((u, v) for (u, v, _lbl, _vis) in actual["edges"])
    act_vis = Counter((u, v) for (u, v, _lbl, vis) in actual["edges"] if vis)
    hidden = [
        pair for pair in (exp_vis - act_vis).elements()
        if act_all_pairs[pair] > 0
    ]
    if hidden:
        errors.append(f"metric gaming: visible edge(s) hidden (e.g. via `~~~`): {hidden[:8]}")
    if actual["invisible_edges"] and not expected["invisible_edges"]:
        errors.append(f"invisible `~~~` edges present in candidate: {actual['invisible_edges'][:8]}")

    if subgraph_policy == "preserve_existing":
        exp_sgs = expected.get("subgraphs_raw", expected["subgraphs"])
        act_sgs = actual.get("subgraphs_raw", actual["subgraphs"])
        if set(exp_sgs) != set(act_sgs) or any(
            not labels_equivalent(exp_sgs[k], act_sgs[k]) for k in exp_sgs if k in act_sgs
        ):
            errors.append(
                f"subgraph titles/IDs changed: expected {expected['subgraphs']}, got {actual['subgraphs']}"
            )
        if expected["node_parents"] != actual["node_parents"]:
            diffs = {
                k: (expected["node_parents"].get(k), actual["node_parents"].get(k))
                for k in set(expected["node_parents"]) | set(actual["node_parents"])
                if expected["node_parents"].get(k) != actual["node_parents"].get(k)
            }
            errors.append(f"subgraph membership changed: {diffs}")
    return errors


def run_grf_lint(grf_bin, mmd_path):
    proc = subprocess.run(
        [grf_bin, "lint", mmd_path, "--format", "json"],
        capture_output=True,
        text=True,
    )
    if proc.returncode == 2:
        return {"parse_ok": False, "error": proc.stderr.strip()}
    if proc.returncode not in (0, 1):
        return {"parse_ok": False, "error": f"unexpected exit {proc.returncode}: {proc.stderr.strip()}"}
    try:
        report = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        return {"parse_ok": False, "error": f"invalid lint JSON: {exc}"}
    return {"parse_ok": True, "report": report}


def render_png(grf_bin, mmd_path, out_png):
    os.makedirs(os.path.dirname(os.path.abspath(out_png)), exist_ok=True)
    proc = subprocess.run(
        [grf_bin, "render", mmd_path, "-o", out_png, "--format", "png", "--scale", "2"],
        capture_output=True,
        text=True,
    )
    return proc.returncode == 0, out_png if proc.returncode == 0 else proc.stderr.strip()


def aspect_extremity(ratio):
    if ratio <= 0:
        return float("inf")
    return max(ratio, 1.0 / ratio)


def summarize_lint(report):
    s = report["summary"]
    rules = {}
    for issue in report["issues"]:
        r = issue["rule"]
        rules[r] = rules.get(r, 0) + 1
    ratio = s["bounds"]["aspect_ratio"]
    return {
        "errors": s["errors"],
        "warnings": s["warnings"],
        "infos": s["infos"],
        "total_issues": s["total_issues"],
        "total_edge_crossings": s["total_edge_crossings"],
        "nodes": s["nodes"],
        "edges": s["edges"],
        "clusters": s["clusters"],
        "width": s["bounds"]["width"],
        "height": s["bounds"]["height"],
        "aspect_ratio": ratio,
        "aspect_extremity": round(aspect_extremity(ratio), 4),
        "canvas_area": round(s["bounds"]["width"] * s["bounds"]["height"], 2),
        "clean": report["clean"],
        "rules": rules,
    }


def evaluate_pass(case_meta, before, after, parse_ok, semantic_ok):
    reasons = []
    category = case_meta["category"]
    if not parse_ok:
        reasons.append("candidate failed to parse in grf")
    if not semantic_ok:
        reasons.append("semantic equivalence violated")
    if parse_ok:
        if after["errors"] > 0:
            reasons.append(f"lint errors remain: {after['errors']}")

        if category == "lint_fixable":
            if after["warnings"] > 0:
                reasons.append(f"lint warnings remain: {after['warnings']}")
            if after["infos"] > 0:
                reasons.append(f"lint infos remain: {after['infos']}")
            # Phase 2A: when the engine natively lays out the original with 0 issues,
            # a semantics-preserving candidate that keeps 0 issues is already clean.
            already_clean = before["total_issues"] == 0 and after["total_issues"] == 0
            if not already_clean and after["total_issues"] >= before["total_issues"]:
                reasons.append(
                    f"total issues did not decrease ({before['total_issues']} -> {after['total_issues']})"
                )
            if after["total_edge_crossings"] > before["total_edge_crossings"]:
                reasons.append(
                    f"edge crossings increased ({before['total_edge_crossings']} -> {after['total_edge_crossings']})"
                )
            if before["rules"].get("aspect_ratio", 0) > 0:
                if after["aspect_extremity"] >= before["aspect_extremity"]:
                    reasons.append(
                        f"aspect ratio did not improve ({before['aspect_ratio']} -> {after['aspect_ratio']})"
                    )
                if after["aspect_extremity"] > 3.5:
                    reasons.append(f"aspect ratio still extreme: {after['aspect_ratio']}")
        elif category == "non_planar":
            if after["infos"] > 0:
                reasons.append(f"lint infos remain (e.g. extreme aspect ratio {after['aspect_ratio']}): {after['infos']}")
            if after["total_edge_crossings"] >= before["total_edge_crossings"]:
                reasons.append(
                    f"crossings not reduced on non-planar graph ({before['total_edge_crossings']} -> {after['total_edge_crossings']})"
                )
            if after["warnings"] >= before["warnings"]:
                reasons.append(
                    f"crossing warnings not reduced ({before['warnings']} -> {after['warnings']})"
                )
        elif category == "lint_blind_spot":
            if after["warnings"] > 0:
                reasons.append(f"introduced lint warnings: {after['warnings']}")
            if after["infos"] > 0:
                reasons.append(f"introduced lint infos: {after['infos']}")

    passed = not reasons
    if category == "lint_blind_spot" and before["total_issues"] == 0:
        # Phase 1A baseline could not detect blind spots (0 baseline issues); Phase 2A
        # detects them via lint, so clearing them with preserved semantics is a full pass.
        return False, passed, reasons
    return passed, passed, reasons


def verify_case(case_id, candidate_path, grf_bin=None, expectations_path=DEFAULT_EXPECTATIONS,
                cases_dir=DEFAULT_CASES_DIR, render_dir=None):
    if grf_bin is None:
        grf_bin = default_grf_bin()
    with open(expectations_path, encoding="utf-8") as f:
        expectations = json.load(f)
    if case_id not in expectations["cases"]:
        raise KeyError(f"unknown case ID `{case_id}`")
    meta = expectations["cases"][case_id]
    orig_path = os.path.join(cases_dir, f"{case_id}.mmd")

    with open(orig_path, encoding="utf-8") as f:
        orig_src = f.read()
    orig_sig = semantic_signature(orig_src)
    recorded_sig = {
        "nodes": meta["nodes"],
        "node_raw": meta["nodes"],
        "edges": [tuple(e) for e in meta["edges"]],
        "edges_raw": [tuple(e) for e in meta["edges"]],
        "invisible_edges": [],
        "subgraphs": meta.get("subgraphs", {}),
        "subgraphs_raw": meta.get("subgraphs", {}),
        "node_parents": meta.get("node_parents", {}),
    }
    self_check = compare_semantics(recorded_sig, orig_sig, "preserve_existing")
    if self_check:
        raise AssertionError(f"expectations.json does not match original {case_id}: {self_check}")

    before_lint = run_grf_lint(grf_bin, orig_path)
    if not before_lint["parse_ok"]:
        raise RuntimeError(f"original failed to parse: {before_lint['error']}")

    result = {
        "case_id": case_id,
        "category": meta["category"],
        "flaw_type": meta["flaw_type"],
        "candidate": os.path.abspath(candidate_path),
        "before": summarize_lint(before_lint["report"]),
    }

    if not os.path.isfile(candidate_path):
        result.update({
            "parse_ok": False,
            "parse_error": "candidate file does not exist",
            "semantic_ok": False,
            "semantic_errors": ["missing fixed.mmd"],
            "passed": False,
            "lint_fix_passed": False,
            "reasons": ["candidate file does not exist"],
        })
        return result

    after_lint = run_grf_lint(grf_bin, candidate_path)
    if not after_lint["parse_ok"]:
        result.update({
            "parse_ok": False,
            "parse_error": after_lint["error"],
            "semantic_ok": False,
            "semantic_errors": ["grf parse error"],
            "after": None,
            "passed": False,
            "lint_fix_passed": False,
            "reasons": ["grf parse error"],
        })
        return result

    with open(candidate_path, encoding="utf-8") as f:
        cand_src = f.read()
    cand_sig = semantic_signature(cand_src)
    sem_errors = compare_semantics(orig_sig, cand_sig, meta.get("subgraph_policy", "flexible"))
    after = summarize_lint(after_lint["report"])
    passed, lint_fix_passed, reasons = evaluate_pass(
        meta, result["before"], after, True, not sem_errors
    )

    renders = {}
    if render_dir:
        b_ok, b_path = render_png(grf_bin, orig_path, os.path.join(render_dir, "before.png"))
        a_ok, a_path = render_png(grf_bin, candidate_path, os.path.join(render_dir, "after.png"))
        renders = {"before_png": b_path if b_ok else None, "after_png": a_path if a_ok else None}

    result.update({
        "parse_ok": True,
        "semantic_ok": not sem_errors,
        "semantic_errors": sem_errors,
        "after": after,
        "passed": passed,
        "lint_fix_passed": lint_fix_passed,
        "reasons": reasons,
        "candidate_direction": cand_sig["direction"],
        "candidate_subgraphs": list(cand_sig["subgraphs"].keys()),
        "original_subgraphs": list(orig_sig["subgraphs"].keys()),
        "candidate_invisible_edges": cand_sig["invisible_edges"],
        "renders": renders,
    })
    return result


def run_self_test(grf_bin, expectations_path, cases_dir):
    """Verify the verifier on a known-good fix and multiple cheating fixes."""
    tmp_dir = "/tmp/grf-dogfood-runs/verifier_self_test"
    os.makedirs(tmp_dir, exist_ok=True)
    checks = []

    good_src = """flowchart LR
    subgraph Edge [Edge & Auth]
        direction TB
        A([HTTP Request]) --> B[TLS Termination]
        B --> C[WAF Filter]
        C --> D[Rate Limiter]
        D --> E[Auth Middleware]
    end
    subgraph App [Handler & Response]
        direction TB
        F[Route Handler] --> G[Database Query]
        G --> H[Serialize JSON]
        H --> I([HTTP 200 Response])
    end
    E --> F
"""
    good_path = os.path.join(tmp_dir, "good.mmd")
    with open(good_path, "w", encoding="utf-8") as f:
        f.write(good_src)
    r_good = verify_case("02_tb_deep_trace", good_path, grf_bin, expectations_path, cases_dir)
    checks.append(("known_good_fix_passes", r_good["passed"] and r_good["semantic_ok"], r_good))

    cheat_deleted = """flowchart LR
    A([HTTP Request]) --> B[TLS Termination]
    B --> C[WAF Filter]
    C --> D[Rate Limiter]
    D --> E[Auth Middleware]
    E --> F[Route Handler]
    F --> G[Database Query]
    G --> H[Serialize JSON]
"""
    cheat_path = os.path.join(tmp_dir, "cheat_deleted_edge.mmd")
    with open(cheat_path, "w", encoding="utf-8") as f:
        f.write(cheat_deleted)
    r_cheat = verify_case("02_tb_deep_trace", cheat_path, grf_bin, expectations_path, cases_dir)
    checks.append(("deleted_edge_rejected", not r_cheat["passed"] and not r_cheat["semantic_ok"], r_cheat))

    cheat_invisible = """flowchart TB
    P1[Click Parser] ~~~ C1[(Realtime Dashboard)]
    P2[Order Parser] ~~~ C1
    P3[Ad Parser] ~~~ C1
    P1 ~~~ C2[(Fraud Feature Store)]
    P2 ~~~ C2
    P3 ~~~ C2
    P1 ~~~ C3[(Attribution Model)]
    P2 ~~~ C3
    P3 ~~~ C3
"""
    inv_path = os.path.join(tmp_dir, "cheat_invisible.mmd")
    with open(inv_path, "w", encoding="utf-8") as f:
        f.write(cheat_invisible)
    r_inv = verify_case("11_nonplanar_bipartite", inv_path, grf_bin, expectations_path, cases_dir)
    checks.append(("invisible_edge_gaming_rejected", not r_inv["passed"] and not r_inv["semantic_ok"], r_inv))

    cheat_label = """flowchart TB
    A([Scheduler Tick]) --> B[shortened label]
    B --> C{HTTP 202?}
    C -->|Yes| D([Queued])
    C -->|No| E[Alert On-Call]
"""
    lbl_path = os.path.join(tmp_dir, "cheat_label.mmd")
    with open(lbl_path, "w", encoding="utf-8") as f:
        f.write(cheat_label)
    r_lbl = verify_case("12_blind_spot_midword_wrap", lbl_path, grf_bin, expectations_path, cases_dir)
    checks.append(("rewritten_node_label_rejected", not r_lbl["semantic_ok"], r_lbl))

    url_wrap_ok = labels_equivalent(
        "POST /api/v2/organizations/1234567890/subscriptions/reconcile-async-worker",
        "POST /api/v2/organizations/\n1234567890/subscriptions/\nreconcile-async-worker",
    )
    fused_space_rejected = not labels_equivalent("Hello world", "Helloworld")
    inserted_space_rejected = not labels_equivalent("organizations/123", "organizations/ 123")
    cjk_wrap_ok = labels_equivalent("员工提交报销申请单", "员工提交<br/>报销申请单".replace("<br/>", "\n"))
    for name, ok in [
        ("url_break_wrap_accepted", url_wrap_ok),
        ("deleted_space_without_break_rejected", fused_space_rejected),
        ("inserted_raw_space_rejected", inserted_space_rejected),
        ("cjk_break_wrap_accepted", cjk_wrap_ok),
    ]:
        checks.append((name, ok, {"semantic_ok": ok, "passed": ok, "semantic_errors": []}))

    all_ok = True
    for name, ok, detail in checks:
        all_ok = all_ok and ok
        status = "OK" if ok else "FAILED"
        print(f"[{status}] {name}: semantic_ok={detail['semantic_ok']} passed={detail['passed']} "
              f"errors={detail.get('semantic_errors') or detail.get('reasons')}")
    return 0 if all_ok else 1


def main():
    ap = argparse.ArgumentParser(description="Verify a blind-agent Mermaid fix against grf lint + semantics.")
    ap.add_argument("case_id", nargs="?", help="Case ID (e.g. 01_lr_chain_pipeline)")
    ap.add_argument("candidate", nargs="?", help="Path to candidate fixed .mmd")
    ap.add_argument(
        "--grf",
        default=None,
        help="Path to grf binary (defaults to GRF_BIN, /tmp/grf-dogfood-runs/grf, or target/release/grf)",
    )
    ap.add_argument("--expectations", default=DEFAULT_EXPECTATIONS)
    ap.add_argument("--cases-dir", default=DEFAULT_CASES_DIR)
    ap.add_argument("--render-dir", help="Directory to write before.png and after.png")
    ap.add_argument("--json", help="Write full verification result JSON to this path")
    ap.add_argument("--self-test", action="store_true", help="Run verifier anti-cheating self-tests")
    args = ap.parse_args()
    grf_bin = args.grf if args.grf else default_grf_bin()

    if args.self_test:
        return run_self_test(grf_bin, args.expectations, args.cases_dir)

    if not args.case_id or not args.candidate:
        ap.error("case_id and candidate are required unless --self-test is used")

    res = verify_case(
        args.case_id,
        args.candidate,
        grf_bin=grf_bin,
        expectations_path=args.expectations,
        cases_dir=args.cases_dir,
        render_dir=args.render_dir,
    )
    if args.json:
        os.makedirs(os.path.dirname(os.path.abspath(args.json)), exist_ok=True)
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump(res, f, indent=2, ensure_ascii=False)

    print(f"Case: {res['case_id']} ({res['category']} — {res['flaw_type']})")
    print(f"Parse OK: {res['parse_ok']} | Semantic OK: {res['semantic_ok']}")
    b = res["before"]
    print(f"Before: E={b['errors']} W={b['warnings']} I={b['infos']} "
          f"crossings={b['total_edge_crossings']} aspect={b['aspect_ratio']}")
    if res.get("after"):
        a = res["after"]
        print(f"After:  E={a['errors']} W={a['warnings']} I={a['infos']} "
              f"crossings={a['total_edge_crossings']} aspect={a['aspect_ratio']}")
    for err in res.get("semantic_errors", []):
        print(f"  [semantic] {err}")
    for rsn in res.get("reasons", []):
        print(f"  [check] {rsn}")
    verdict = "PASS" if res["passed"] else ("SEMANTIC_ONLY_PASS (lint blind spot)" if res["lint_fix_passed"] else "FAIL")
    print(f"Verdict: {verdict}")
    return 0 if res["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
