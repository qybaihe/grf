#!/usr/bin/env python3
"""Fetch the 20 real-world Mermaid flowcharts in `benches/corpus/` from GitHub.

Read-only: uses `gh api` (or raw.githubusercontent.com) to resolve the default-branch
commit SHA, verify the repository license, extract the exact flowchart block, and
write standalone `.mmd` files plus `manifest.json` (with AST counts from `grf`).

Usage:
    python3 benches/collect_corpus.py
"""

from __future__ import annotations

import base64
import json
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent.parent
CORPUS_DIR = ROOT / "benches" / "corpus"
GRF_BIN = ROOT / "target" / "release" / "grf"

# (id, repo, file_path, mermaid_block_index, feature_tags, summary)
SOURCES = [
    (
        "01_otel_demo_ja",
        "open-telemetry/opentelemetry.io",
        "content/ja/docs/demo/architecture.md",
        2,
        ["cjk", "subgraphs", "nested-subgraphs", "mixed-shapes", "dotted-edges", "edge-labels", "hyphenated-ids"],
        "OpenTelemetry demo telemetry dataflow (Japanese): microservices, OTel Collector, Prometheus, Jaeger, OpenSearch, Grafana, OpAMP.",
    ),
    (
        "02_airflow_retry_policies",
        "apache/airflow",
        "airflow-core/adr/lang-sdk/0021-retry-policies-across-lang-sdks.md",
        0,
        ["decision-diamonds", "edge-labels", "cycles", "multi-edges"],
        "Apache Airflow Task SDK retry policy evaluation flow across language SDKs.",
    ),
    (
        "03_fluidframework_tree",
        "microsoft/FluidFramework",
        "packages/dds/tree/README.md",
        5,
        ["subgraphs", "nested-subgraphs", "direction-override", "cycles", "cluster-edges", "hyphenated-ids"],
        "FluidFramework SharedTree package, core libraries, feature libraries, and domain layering.",
    ),
    (
        "04_ragflow_syncer",
        "infiniflow/ragflow",
        "internal/syncer/README.md",
        0,
        ["subgraphs", "cycles", "bidi-edges", "dotted-edges", "edge-labels", "cylinders", "multi-edges"],
        "RAGFlow knowledge-base syncer: scheduler, NATS wake-up, connector layer, SYNC and PRUNE pipelines.",
    ),
    (
        "05_rustc_opaque_types",
        "rust-lang/rustc-dev-guide",
        "src/opaque-types-impl-trait-inference.md",
        2,
        ["subgraphs", "cluster-edges", "decision-diamonds", "edge-labels", "escaped-newlines"],
        "Rust compiler `handle_opaque_type` inference decision flow (rustc-dev-guide).",
    ),
    (
        "06_doris_parquet_scan",
        "apache/doris",
        "docs/file-scanner-v2-parquet-scan-design.md",
        12,
        ["decision-diamonds", "edge-labels", "cycles"],
        "Apache Doris file scanner v2 Parquet page/row-group scan design.",
    ),
    (
        "07_k8s_authorization",
        "kubernetes/website",
        "content/en/docs/reference/access-authn-authz/authorization.md",
        0,
        ["decision-diamonds", "edge-labels", "mixed-shapes", "styles"],
        "Kubernetes CEL/authorization condition evaluation chain (Deny / NoOpinion / Allow).",
    ),
    (
        "08_argo_workflows_tracing",
        "argoproj/argo-workflows",
        "docs/tracing.md",
        3,
        ["edge-labels", "wide-fanout", "multi-edges"],
        "Argo Workflows distributed tracing span hierarchy and propagation.",
    ),
    (
        "09_llama_synthetic_data",
        "meta-llama/synthetic-data-kit",
        "DOCS.md",
        6,
        ["subgraphs", "edge-labels", "wide-fanout"],
        "Meta synthetic-data-kit QA pair batch rating, fallback parsing, and quality filtering pipeline.",
    ),
    (
        "10_roslyn_language_server",
        "dotnet/roslyn",
        "docs/Glossary - C# Language Server Ecosystem.md",
        0,
        ["subgraphs", "nested-subgraphs", "cluster-edges", "bidi-edges", "edge-labels", "styles", "html-tags"],
        "Roslyn C# Language Server, VS Code extensions, and ServiceHub cross-process architecture.",
    ),
    (
        "11_shifu_deviceshifu_bt",
        "Edgenesis/shifu",
        "docs/WOT_technical.md",
        2,
        ["direction-bt", "subgraphs", "direction-override", "bidi-edges", "edge-labels"],
        "Edgenesis Shifu Web-of-Things DeviceShifu northbound/southbound connector topology (bottom-up).",
    ),
    (
        "12_riscv32i_core",
        "elPytel/RISC-V32I_core",
        "mermaid_grafy.md",
        1,
        ["direction-rl", "subgraphs", "cycles", "self-loop", "edge-labels", "cross-cluster"],
        "RISC-V 32I single-cycle core datapath/control interactions across fetch, decode, execute, write-back.",
    ),
    (
        "13_phaser3_rex_layers",
        "rexrainbow/phaser3-rex-notes",
        "docs/docs/layermanager.md",
        0,
        ["direction-rl", "subgraphs", "nested-subgraphs", "wide-fanout", "cross-cluster"],
        "Phaser 3 rexLayerManager mapping game objects to BG/GO/UI layers and cameras (right-to-left).",
    ),
    (
        "14_kestrel_monitoring",
        "aeroteameindhoven/kestrel",
        "ARCH.md",
        0,
        ["subgraphs", "nested-subgraphs", "multiline-unquoted-labels", "inline-edge-labels", "cross-cluster"],
        "Kestrel battery-swap telemetry & Tailscale WireGuard monitoring architecture.",
    ),
    (
        "15_databus_transit",
        "simovilab/databus",
        "MODEL.md",
        0,
        ["subgraphs", "cycles", "bidi-edges", "edge-labels", "mixed-shapes", "hyphenated-ids"],
        "DataBus real-time transit telemetry ingestion, broker fan-out, Redis state, GTFS projection, analytics.",
    ),
    (
        "16_velora_order_fulfillment",
        "sheriby/velora",
        "fixtures/mermaid.md",
        0,
        ["cjk", "subgraphs", "decision-diamonds", "cycles", "edge-labels", "dotted-edges", "cylinders", "classdef"],
        "Chinese e-commerce order, inventory lock, payment retry, fulfillment, and refund workflow.",
    ),
    (
        "17_nacos_agent_endpoints",
        "alibaba/nacos",
        "Codex/design/nacos-3.3-client-ai-api/MODEL_ENDPOINT_PATHS.md",
        1,
        ["cjk", "subgraphs", "dotted-edges", "inline-edge-labels", "cross-cluster"],
        "Nacos 3.3 AI agent definition, discovery, subscription, and runtime endpoint model (Chinese).",
    ),
    (
        "18_scanseq2_pipeline",
        "liuzhenyu-yyy/SCAN-seq2",
        "cn.md",
        1,
        ["cjk", "subgraphs", "inline-classes", "html-br", "init-directive", "classdef"],
        "SCAN-seq2 single-cell RNA-seq transcriptome/genome alignment and downstream QC pipeline (Chinese).",
    ),
    (
        "19_hitcon_badge_menu",
        "john0312/hitcon-pcb-badge",
        "Menu.md",
        0,
        ["subgraphs", "cycles", "cross-cluster", "edge-labels"],
        "HITCON PCB badge firmware menu state machine and UI event flow.",
    ),
    (
        "20_dbt_fuel_prices",
        "gsajko/fuel_prices_qld",
        "dbt.md",
        0,
        ["subgraphs", "nested-subgraphs", "forward-subgraph-ids", "group-edges", "inline-edge-labels"],
        "BigQuery + dbt snapshot/staging/mart/activation data pipeline for Queensland fuel prices.",
    ),
]


def gh_json(endpoint: str) -> dict:
    res = subprocess.run(["gh", "api", endpoint], capture_output=True, text=True, check=True)
    return json.loads(res.stdout)


def extract_blocks(md: str) -> list[str]:
    pattern = re.compile(r"```(?:mermaid)[ \t]*\r?\n(.*?)```", re.DOTALL | re.IGNORECASE)
    return [m.group(1).strip() + "\n" for m in pattern.finditer(md)]


def main() -> None:
    update_counts_only = "--update-counts" in sys.argv
    CORPUS_DIR.mkdir(parents=True, exist_ok=True)
    existing = {}
    manifest_path = CORPUS_DIR / "manifest.json"
    if update_counts_only and manifest_path.exists():
        existing = {e["id"]: e for e in json.loads(manifest_path.read_text(encoding="utf-8"))}
    manifest = []
    for chart_id, repo, path, block_idx, tags, summary in SOURCES:
        mmd_path = CORPUS_DIR / f"{chart_id}.mmd"
        if update_counts_only and chart_id in existing:
            entry = existing[chart_id]
            commit_sha = entry["commit_sha"]
            license_spdx = entry["license"]
            stars = entry["stars_at_collection"]
            direction = entry["direction"]
            raw_url = entry["raw_url"]
        else:
            info = gh_json(f"repos/{repo}")
            branch = info["default_branch"]
            commit_sha = gh_json(f"repos/{repo}/commits/{branch}")["sha"]
            content = gh_json(f"repos/{repo}/contents/{quote(path)}?ref={commit_sha}")
            raw_md = base64.b64decode(content["content"]).decode("utf-8")
            blocks = extract_blocks(raw_md)
            block = blocks[block_idx]
            first_line = next(
                l.strip() for l in block.splitlines() if l.strip() and not l.strip().startswith("%%")
            )
            parts = first_line.split()
            direction = parts[1].rstrip(";") if len(parts) > 1 else "TB"
            if direction.lower() not in {"tb", "td", "bt", "lr", "rl"}:
                direction = "TB (via direction statement)"
            mmd_path.write_text(block, encoding="utf-8")
            license_spdx = (info.get("license") or {}).get("spdx_id", "NOASSERTION")
            stars = info.get("stargazers_count", 0)
            raw_url = f"https://raw.githubusercontent.com/{repo}/{commit_sha}/{quote(path)}"

        counts = {"nodes": None, "edges": None, "subgraphs": None}
        if GRF_BIN.exists():
            res = subprocess.run(
                [str(GRF_BIN), "lint", str(mmd_path), "--format", "json"],
                capture_output=True,
                text=True,
            )
            if res.returncode in (0, 1):
                summary_json = json.loads(res.stdout)["summary"]
                counts = {
                    "nodes": summary_json["nodes"],
                    "edges": summary_json["edges"],
                    "subgraphs": summary_json["clusters"],
                }

        manifest.append(
            {
                "id": chart_id,
                "file": f"{chart_id}.mmd",
                "repo": repo,
                "repo_url": f"https://github.com/{repo}",
                "file_path": path,
                "commit_sha": commit_sha,
                "raw_url": raw_url,
                "blob_url": f"https://github.com/{repo}/blob/{commit_sha}/{quote(path)}",
                "license": license_spdx,
                "stars_at_collection": stars,
                "direction": direction,
                "mermaid_block_index": block_idx,
                "feature_tags": tags,
                "description": summary,
                **counts,
            }
        )
        print(f"{chart_id}: {repo}@{commit_sha[:10]} ({license_spdx}) -> {counts}")

    out_path = CORPUS_DIR / "manifest.json"
    out_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Wrote {len(manifest)} charts + {out_path}")


if __name__ == "__main__":
    sys.exit(main())
