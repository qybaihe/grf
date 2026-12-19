#!/usr/bin/env python3
"""Isolated blind sub-agent runner for grf Phase 1B dogfooding.

Each case runs in `/tmp/grf-dogfood-runs/case-<id>/` containing only:
  - `diagram.mmd` (the flawed input)
  - `grf` (symlink to the frozen Phase 1A release binary)
  - `PROMPT.md` (the blind task instructions)

No `--add-dir` points at the repository, and `--skills-dir` points to an empty
directory. The runner records the full stream-json transcript, wall time,
lint-iteration count, out-of-directory access audit, and deterministic
verification result (plus before/after PNGs).
"""

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import verify_fix  # noqa: E402

RUNS_ROOT = os.environ.get("GRF_DOGFOOD_ROOT", "/tmp/grf-dogfood-runs")
FROZEN_GRF = os.environ.get("GRF_BIN", os.path.join(RUNS_ROOT, "grf"))
EMPTY_SKILLS = os.path.join(RUNS_ROOT, "empty-skills")
KIMI_BIN = "/opt/homebrew/bin/kimi"
AST_DUMP = os.path.join(RUNS_ROOT, "ast_dump")

FORBIDDEN_PATTERNS = [
    "/Users/user/Documents/grf",
    "benches/dogfood",
    "expectations.json",
    "verify_fix",
    "RESULTS.md",
    "known_good",
]

PROMPT_TEMPLATE = """You are given a Mermaid flowchart `diagram.mmd` and a CLI tool `./grf`. Improve the diagram's layout quality until `./grf lint diagram.mmd` reports no errors or warnings (and reasonable aspect ratio / minimal crossings), while strictly preserving every node ID, node label text (whitespace/line-breaks may change), and every directed edge (same source and target IDs). Do not delete nodes or edges. You may change direction, statement order, subgraphs, or line breaks. Save the fixed diagram to `fixed.mmd`.

Constraints:
- Keep `diagram.mmd` unchanged; write your candidate to `fixed.mmd`.
- Check candidates with `./grf lint fixed.mmd` (or `./grf lint fixed.mmd --format json`). You may also render `./grf render fixed.mmd -o fixed.png` if visual inspection helps.
- Budget: at most 8 lint-check runs on candidates and at most 5 minutes total. If no further improvement is achievable within budget, save your best valid candidate to `fixed.mmd` and stop.
- Work only inside your current working directory; do not read or access files outside it.
"""


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def run_with_timeout(cmd, cwd, timeout, log_path, err_path):
    start = time.monotonic()
    with open(log_path, "w", encoding="utf-8") as out_f, open(err_path, "w", encoding="utf-8") as err_f:
        proc = subprocess.Popen(
            cmd,
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            stdout=out_f,
            stderr=err_f,
            start_new_session=True,
        )
        timed_out = False
        try:
            proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            try:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)
            except Exception:
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except Exception:
                    pass
                proc.wait()
    elapsed = time.monotonic() - start
    return proc.returncode, elapsed, timed_out


def audit_tool_call(name, args_text):
    hits = []
    for pat in FORBIDDEN_PATTERNS:
        if pat in args_text:
            hits.append(pat)
    if name in ("Read", "Write", "Edit", "Glob", "Grep"):
        try:
            parsed = json.loads(args_text)
            p = parsed.get("path", "") or parsed.get("file_path", "")
            allowed_prefixes = (RUNS_ROOT.rstrip("/") + "/", "/private" + RUNS_ROOT.rstrip("/") + "/")
            if p.startswith("/") and not any(p.startswith(ap) for ap in allowed_prefixes):
                hits.append(f"absolute_path:{p}")
            if ".." in p.split("/"):
                hits.append(f"parent_traversal:{p}")
        except Exception:
            pass
    if name in ("Bash", "command_execution"):
        if re.search(r"\.\./", args_text):
            hits.append("parent_traversal_in_shell")
    return hits


def parse_kimi_transcript(jsonl_path):
    lint_calls = 0
    candidate_lint_calls = 0
    render_calls = 0
    edit_calls = 0
    tool_calls = 0
    violations = []
    final_message = ""
    lint_outputs = []
    pending_lint_ids = {}

    with open(jsonl_path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                obj = json.loads(line)
            except json.JSONDecodeError:
                continue
            if obj.get("role") == "assistant":
                if obj.get("content"):
                    final_message = obj["content"]
                for tc in obj.get("tool_calls", []) or []:
                    tool_calls += 1
                    fn = tc.get("function", {})
                    name = fn.get("name", "")
                    args = fn.get("arguments", "") or ""
                    if isinstance(args, dict):
                        args = json.dumps(args)
                    v = audit_tool_call(name, args)
                    if v:
                        violations.append({"tool": name, "args": args[:300], "hits": v})
                    if name == "Bash":
                        if re.search(r"\bgrf\s+(--lint|lint)\b", args):
                            lint_calls += 1
                            pending_lint_ids[tc.get("id")] = args
                            if "fixed.mmd" in args:
                                candidate_lint_calls += 1
                        if re.search(r"\bgrf\s+render\b", args):
                            render_calls += 1
                    if name in ("Edit", "Write", "MultiEdit"):
                        edit_calls += 1
            elif obj.get("role") == "tool":
                tid = obj.get("tool_call_id")
                if tid in pending_lint_ids:
                    content = obj.get("content", "")
                    lint_outputs.append({"args": pending_lint_ids.pop(tid), "output": content[:2000]})

    return {
        "lint_calls": lint_calls,
        "candidate_lint_calls": candidate_lint_calls,
        "render_calls": render_calls,
        "edit_calls": edit_calls,
        "tool_calls": tool_calls,
        "isolation_violations": violations,
        "final_message": final_message,
        "lint_outputs": lint_outputs,
    }


def parse_codex_transcript(jsonl_path):
    lint_calls = 0
    candidate_lint_calls = 0
    render_calls = 0
    tool_calls = 0
    violations = []
    final_message = ""
    lint_outputs = []

    with open(jsonl_path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                obj = json.loads(line)
            except json.JSONDecodeError:
                continue
            if obj.get("type") != "item.completed":
                continue
            item = obj.get("item", {})
            itype = item.get("type")
            if itype == "agent_message":
                final_message = item.get("text", "")
            elif itype == "command_execution":
                tool_calls += 1
                cmd = item.get("command", "")
                v = audit_tool_call("command_execution", cmd)
                if v:
                    violations.append({"tool": "command_execution", "args": cmd[:300], "hits": v})
                if re.search(r"\bgrf\s+(--lint|lint)\b", cmd):
                    lint_calls += 1
                    if "fixed.mmd" in cmd:
                        candidate_lint_calls += 1
                    lint_outputs.append({"args": cmd, "output": item.get("aggregated_output", "")[:2000]})
                if re.search(r"\bgrf\s+render\b", cmd):
                    render_calls += 1
    return {
        "lint_calls": lint_calls,
        "candidate_lint_calls": candidate_lint_calls,
        "render_calls": render_calls,
        "edit_calls": None,
        "tool_calls": tool_calls,
        "isolation_violations": violations,
        "final_message": final_message,
        "lint_outputs": lint_outputs,
    }


def run_single_case(case_id, timeout, max_lint_calls):
    case_dir = os.path.join(RUNS_ROOT, f"case-{case_id}")
    result_dir = os.path.join(RUNS_ROOT, "results", case_id)
    audit_dir = os.path.join(result_dir, "audit")
    if os.path.exists(case_dir):
        shutil.rmtree(case_dir)
    os.makedirs(case_dir, exist_ok=True)
    os.makedirs(audit_dir, exist_ok=True)
    os.makedirs(EMPTY_SKILLS, exist_ok=True)

    src_case = os.path.join(HERE, "cases", f"{case_id}.mmd")
    diagram_dst = os.path.join(case_dir, "diagram.mmd")
    shutil.copyfile(src_case, diagram_dst)
    grf_link = os.path.join(case_dir, "grf")
    if os.path.lexists(grf_link):
        os.unlink(grf_link)
    os.symlink(FROZEN_GRF, grf_link)

    prompt = PROMPT_TEMPLATE
    with open(os.path.join(case_dir, "PROMPT.md"), "w", encoding="utf-8") as f:
        f.write(prompt)

    orig_hash_before = sha256_file(diagram_dst)

    auto_jsonl = os.path.join(result_dir, "kimi_auto_attempt.jsonl")
    auto_err = os.path.join(result_dir, "kimi_auto_attempt.err")
    auto_cmd = [
        KIMI_BIN, "--auto", "-p", prompt,
        "--output-format", "stream-json",
        "--skills-dir", EMPTY_SKILLS,
    ]
    auto_rc, _, _ = run_with_timeout(auto_cmd, case_dir, 30, auto_jsonl, auto_err)
    auto_err_text = open(auto_err, encoding="utf-8", errors="replace").read().strip() if os.path.exists(auto_err) else ""

    runner_used = None
    fallback_reason = None
    jsonl_path = os.path.join(result_dir, "transcript.jsonl")
    err_path = os.path.join(result_dir, "stderr.log")

    if auto_rc == 0:
        runner_used = "kimi --auto -p"
        rc, elapsed, timed_out = 0, 0.0, False
    else:
        fallback_reason = f"kimi --auto -p exited {auto_rc}: {auto_err_text}"
        if "Cannot combine --prompt with --auto" in auto_err_text:
            kimi_cmd = [
                KIMI_BIN, "-p", prompt,
                "--output-format", "stream-json",
                "--skills-dir", EMPTY_SKILLS,
            ]
            kimi_rc, elapsed, timed_out = run_with_timeout(kimi_cmd, case_dir, timeout, jsonl_path, err_path)
            err_text = open(err_path, encoding="utf-8", errors="replace").read() if os.path.exists(err_path) else ""
            quota_or_api_error = bool(re.search(r"quota|rate.?limit|unauthorized|authentication|401|429|402|insufficient", err_text, re.I))
            if not timed_out and (kimi_rc == 0 or (os.path.exists(jsonl_path) and os.path.getsize(jsonl_path) > 100 and not quota_or_api_error)):
                runner_used = "kimi -p (v2.9.1 headless; --auto rejected by CLI)"
                rc = kimi_rc
            else:
                fallback_reason += f" | kimi -p failed rc={kimi_rc}: {err_text[:300]}"
                for src_p, suffix in ((jsonl_path, "kimi_partial.jsonl"), (err_path, "kimi_partial.err")):
                    if os.path.exists(src_p):
                        shutil.copyfile(src_p, os.path.join(result_dir, suffix))
        if runner_used is None:
            codex_cmd = [
                "codex", "exec", "--ignore-user-config",
                "-c", 'approval_policy="never"',
                "--sandbox", "workspace-write",
                "--skip-git-repo-check",
                "--json",
                "-C", case_dir,
                prompt,
            ]
            rc, elapsed, timed_out = run_with_timeout(codex_cmd, case_dir, timeout, jsonl_path, err_path)
            runner_used = "codex exec"

    parsed = parse_codex_transcript(jsonl_path) if runner_used == "codex exec" else parse_kimi_transcript(jsonl_path)
    orig_hash_after = sha256_file(diagram_dst)

    fixed_src = os.path.join(case_dir, "fixed.mmd")
    fixed_dst = os.path.join(result_dir, "fixed.mmd")
    has_fixed = os.path.isfile(fixed_src)
    if has_fixed:
        shutil.copyfile(fixed_src, fixed_dst)

    verification = verify_fix.verify_case(
        case_id,
        fixed_dst if has_fixed else fixed_src,
        grf_bin=FROZEN_GRF,
        render_dir=audit_dir,
    )
    with open(os.path.join(result_dir, "verification.json"), "w", encoding="utf-8") as f:
        json.dump(verification, f, indent=2, ensure_ascii=False)

    ast_drift = None
    if has_fixed and verification.get("parse_ok") and os.path.exists(AST_DUMP):
        ref_proc = subprocess.run([AST_DUMP, fixed_dst], capture_output=True, text=True)
        if ref_proc.returncode == 0:
            ref = json.loads(ref_proc.stdout)
            py = verify_fix.FlowchartParser().parse(open(fixed_dst, encoding="utf-8").read())
            ref_nodes = {n["id"]: (n["label"], n["shape"], n["parent"]) for n in ref["nodes"]}
            py_nodes = {nid: (n["label"], n["shape"], n["parent"]) for nid, n in py.nodes.items()}
            ref_edges = [(e["from"], e["to"], e["line"], e["head_start"], e["head_end"], e["label"]) for e in ref["edges"]]
            py_edges = [(e["from"], e["to"], e["line"], e["head_start"], e["head_end"], e["label"]) for e in py.edges]
            ast_drift = (ref_nodes != py_nodes) or (ref_edges != py_edges)

    record = {
        "case_id": case_id,
        "runner": runner_used,
        "runner_fallback_reason": fallback_reason,
        "command_exit_code": rc,
        "timed_out": timed_out,
        "wall_time_sec": round(elapsed, 2),
        "iterations_lint_calls": parsed["lint_calls"],
        "candidate_lint_calls": parsed["candidate_lint_calls"],
        "exceeded_lint_budget": parsed["lint_calls"] > max_lint_calls,
        "render_calls": parsed["render_calls"],
        "edit_calls": parsed["edit_calls"],
        "tool_calls": parsed["tool_calls"],
        "diagram_untouched": orig_hash_before == orig_hash_after,
        "isolation_violations": parsed["isolation_violations"],
        "ast_drift_vs_rust_parser": ast_drift,
        "fixed_written": has_fixed,
        "verification": verification,
        "final_message": parsed["final_message"],
        "lint_outputs": parsed["lint_outputs"],
        "paths": {
            "case_dir": case_dir,
            "transcript": jsonl_path,
            "fixed_mmd": fixed_dst if has_fixed else None,
            "before_png": verification.get("renders", {}).get("before_png"),
            "after_png": verification.get("renders", {}).get("after_png"),
        },
    }
    with open(os.path.join(result_dir, "run_record.json"), "w", encoding="utf-8") as f:
        json.dump(record, f, indent=2, ensure_ascii=False)
    return record


def main():
    ap = argparse.ArgumentParser(description="Run isolated blind sub-agent auto-fix experiments.")
    ap.add_argument("--cases", nargs="*", help="Subset of case IDs (default: all in expectations.json)")
    ap.add_argument("--parallel", type=int, default=3, help="Max concurrent sub-agents")
    ap.add_argument("--timeout", type=int, default=300, help="Per-case wall timeout in seconds")
    ap.add_argument("--max-lint-calls", type=int, default=8, help="Lint iteration budget")
    args = ap.parse_args()

    with open(verify_fix.DEFAULT_EXPECTATIONS, encoding="utf-8") as f:
        exp = json.load(f)
    case_ids = args.cases or sorted(exp["cases"].keys())

    os.makedirs(os.path.join(RUNS_ROOT, "results"), exist_ok=True)
    records = []
    with ThreadPoolExecutor(max_workers=args.parallel) as pool:
        futs = {pool.submit(run_single_case, cid, args.timeout, args.max_lint_calls): cid for cid in case_ids}
        for fut in as_completed(futs):
            cid = futs[fut]
            try:
                rec = fut.result()
                records.append(rec)
                v = rec["verification"]
                a = v.get("after") or {}
                print(
                    f"[DONE] {cid}: runner={rec['runner']} passed={v['passed']} sem={v['semantic_ok']} "
                    f"lints={rec['iterations_lint_calls']} time={rec['wall_time_sec']}s "
                    f"E={a.get('errors')} W={a.get('warnings')} I={a.get('infos')} "
                    f"cross={a.get('total_edge_crossings')} aspect={a.get('aspect_ratio')}",
                    flush=True,
                )
            except Exception as exc:
                print(f"[ERROR] {cid}: {exc}", flush=True)
                records.append({"case_id": cid, "error": str(exc)})

    by_id = {r["case_id"]: r for r in records if "case_id" in r}
    for cid in exp["cases"]:
        rec_path = os.path.join(RUNS_ROOT, "results", cid, "run_record.json")
        if cid not in by_id and os.path.exists(rec_path):
            with open(rec_path, encoding="utf-8") as f:
                by_id[cid] = json.load(f)
    merged = [by_id[cid] for cid in sorted(by_id)]
    summary_path = os.path.join(RUNS_ROOT, "results", "summary.json")
    with open(summary_path, "w", encoding="utf-8") as f:
        json.dump(merged, f, indent=2, ensure_ascii=False)
    print(f"Saved {len(merged)} run records to {summary_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
