use grf::semantics::{check_semantics_str, compare_semantics, labels_equivalent, SubgraphPolicy};
use grf::{autofix, layout, lint, parse, render_svg, Engine};
use std::path::PathBuf;
use std::process::Command;

fn corpus_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benches/corpus")
        .join(name)
}

fn dogfood_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benches/dogfood/cases")
        .join(name)
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_grf")
}

#[test]
fn compound_cyclic_multi_cluster_charts_have_minimal_crossings_and_zero_errors() {
    for (file, max_crossings) in [
        ("04_ragflow_syncer.mmd", 4),
        ("12_riscv32i_core.mmd", 5),
        ("01_otel_demo_ja.mmd", 3),
        ("14_kestrel_monitoring.mmd", 2),
        ("15_databus_transit.mmd", 3),
        ("20_dbt_fuel_prices.mmd", 1),
    ] {
        let src = std::fs::read_to_string(corpus_path(file)).unwrap();
        let d = parse(&src).unwrap();
        let l = layout(&d);
        let r = lint(&d, &l);
        assert_eq!(r.summary.errors, 0, "{file} errors:\n{}", r.to_text());
        assert!(
            r.summary.total_edge_crossings <= max_crossings,
            "{file} crossings {} > {max_crossings}:\n{}",
            r.summary.total_edge_crossings,
            r.to_text()
        );
        for nl in l.nodes.values() {
            if let Some(scope) = &nl.scope {
                assert!(
                    l.clusters[scope].rect.contains_rect(&nl.rect),
                    "{file}: node {} outside parent cluster {scope}",
                    nl.id
                );
            }
        }
        let svg1 = render_svg(&d, &l);
        let d2 = parse(&src).unwrap();
        assert_eq!(
            svg1,
            render_svg(&d2, &layout(&d2)),
            "{file} nondeterministic SVG"
        );
    }
}

#[test]
fn compound_nested_cluster_contiguity_and_sibling_disjointness() {
    let src = "flowchart LR\nsubgraph Outer[Outer Layer]\nsubgraph A[Cluster A]\na1[Alpha One]\na2[Alpha Two]\nend\nsubgraph B[Cluster B]\nb1[Beta One]\nb2[Beta Two]\nend\na1 --> a2\nb1 --> b2\nend\nsrc1[Source] --> a1\nsrc1 --> b1\na2 --> sink1[Sink]\nb2 --> sink1\na2 --> b2";
    let d = parse(src).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    assert_eq!(r.summary.total_edge_crossings, 0, "{}", r.to_text());
    let outer = &l.clusters["Outer"].rect;
    assert!(outer.contains_rect(&l.clusters["A"].rect));
    assert!(outer.contains_rect(&l.clusters["B"].rect));
    assert!(!l.clusters["A"].rect.intersects(&l.clusters["B"].rect));
}

#[test]
fn perimeter_ports_self_loop_and_bidirectional_edges_are_clean() {
    let src = "graph RL\nsubgraph Fetch[Instruction Fetch]\npc[pc] --> ROM[ROM]\npc -->|pc + 4| pc\nend\nCU[Control Unit] -->|enable| ROM\nROM -->|instruction| CU\nALU[ALU] -->|result| pc\nROM -->|imm| ALU\nConnector <--> Source";
    let d = parse(src).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    assert!(r.summary.total_edge_crossings <= 2, "{}", r.to_text());
    let self_loop = l
        .edges
        .iter()
        .find(|e| e.from == "pc" && e.to == "pc")
        .unwrap();
    assert!(
        self_loop.points.len() >= 3,
        "self-loop should form an orthogonal loop"
    );
    assert!(
        self_loop.label_rect.is_some(),
        "self-loop label `pc + 4` must be placed"
    );
    let pc_rect = l.nodes["pc"].rect;
    assert!(
        self_loop.points.iter().any(|p| !pc_rect.contains_point(*p)),
        "self-loop should use a clean perimeter channel outside the node box"
    );
    assert!(
        !r.issues
            .iter()
            .any(|i| i.rule == "edge_crossing"
                && i.elements.contains(&format!("edge:{}", self_loop.id))),
        "self-loop should not cross other edges:\n{}",
        r.to_text()
    );
    let bidi = l
        .edges
        .iter()
        .find(|e| e.from == "Connector" && e.to == "Source")
        .unwrap();
    assert!(bidi.points.len() >= 2);
}

#[test]
fn nonplanar_k33_uses_perimeter_channels_to_cut_crossings() {
    let src = "flowchart TB\nP1[Click Parser] --> C1[(Dashboard)]\nP2[Order Parser] --> C1\nP3[Ad Parser] --> C1\nP1 --> C2[(Feature Store)]\nP2 --> C2\nP3 --> C2\nP1 --> C3[(Model)]\nP2 --> C3\nP3 --> C3";
    let d = parse(src).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0);
    assert!(
        r.summary.total_edge_crossings <= 6,
        "expected perimeter ports to reduce K3,3 Z-routing crossings <= 6, got {}",
        r.summary.total_edge_crossings
    );
}

#[test]
fn autofix_snake_fold_and_direction_change_preserve_semantics() {
    let engine = Engine::new();
    let chain = "flowchart LR\nA([Commit]) --> B[Install]\nB --> C[Compile]\nC --> D[Test]\nD --> E[Build]\nE --> F[Push]\nF --> G[Deploy]\nG --> H([Smoke])";
    let res = autofix(&engine, chain).unwrap();
    assert!(res.changed);
    assert!(res.semantics_preserved);
    assert_eq!(res.after.summary.errors, 0);
    assert_eq!(res.after.summary.warnings, 0);
    assert_eq!(res.after.summary.infos, 0, "{}", res.after.to_text());
    assert!(res.after.summary.bounds.aspect_ratio < 3.5);
    assert!(check_semantics_str(chain, &res.fixed_source, SubgraphPolicy::Flexible).is_ok());

    let wide = "flowchart LR\nR[Root] --> A1[Alpha One] --> A2[Alpha Two] --> A3[Alpha Three]\nR --> B1[Beta One] --> B2[Beta Two] --> B3[Beta Three]";
    let res2 = autofix(&engine, wide).unwrap();
    assert!(res2.changed && res2.semantics_preserved);
    assert!(res2.after.clean, "{}", res2.after.to_text());
}

#[test]
fn autofix_url_cjk_wrap_padding_title_and_spacing_transforms() {
    let engine = Engine::new();
    let cases_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("benches/dogfood/cases");
    let expectations: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("benches/dogfood/expectations.json"),
        )
        .unwrap(),
    )
    .unwrap();
    for (cid, policy) in expectations["cases"].as_object().unwrap() {
        let src = std::fs::read_to_string(cases_dir.join(format!("{cid}.mmd"))).unwrap();
        let res = autofix(&engine, &src).unwrap();
        assert!(res.semantics_preserved, "{cid} semantics broken");
        let pol = if policy["subgraph_policy"].as_str() == Some("preserve_existing") {
            SubgraphPolicy::PreserveExisting
        } else {
            SubgraphPolicy::Flexible
        };
        assert!(
            check_semantics_str(&src, &res.fixed_source, pol).is_ok(),
            "{cid} failed semantic guard"
        );
        assert_eq!(
            res.after.summary.errors,
            0,
            "{cid} errors:\n{}",
            res.after.to_text()
        );
        if pol == SubgraphPolicy::Flexible || res.before.summary.total_issues > 0 {
            assert!(
                res.after.summary.warnings == 0
                    || res.after.summary.total_edge_crossings
                        < res.before.summary.total_edge_crossings,
                "{cid} left warnings without reducing crossings:\n{}",
                res.after.to_text()
            );
        }
    }
}

#[test]
fn semantic_guard_rejects_cheating_and_label_drift() {
    let orig = "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/123/items]\nB --> C[Done]";
    // URL break after `/` is allowed without adding spaces.
    let ok_url =
        "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/<br/>123/items]\nB --> C[Done]";
    assert!(check_semantics_str(orig, ok_url, SubgraphPolicy::Flexible).is_ok());
    // Inserted raw space inside unbroken URL token is rejected.
    let bad_space =
        "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/ 123/items]\nB --> C[Done]";
    assert!(check_semantics_str(orig, bad_space, SubgraphPolicy::Flexible).is_err());
    assert!(!labels_equivalent(
        Some("organizations/123"),
        Some("organizations/ 123")
    ));
    // Deleted edge, invisible `~~~` edge, deleted node, and rewritten label are rejected.
    let del_edge = "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/123/items]";
    assert!(check_semantics_str(orig, del_edge, SubgraphPolicy::Flexible).is_err());
    let inv = "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/123/items]\nB ~~~ C[Done]";
    assert!(check_semantics_str(orig, inv, SubgraphPolicy::Flexible).is_err());
    let del_node = "flowchart TB\nA[Start] --> B[POST /api/v2/organizations/123/items]\nB --> C";
    assert!(check_semantics_str(orig, del_node, SubgraphPolicy::Flexible).is_err());
    let renamed = "flowchart TB\nA[Start] --> B[short label]\nB --> C[Done]";
    let d_orig = parse(orig).unwrap();
    let d_ren = parse(renamed).unwrap();
    assert!(!compare_semantics(&d_orig, &d_ren, SubgraphPolicy::Flexible).is_empty());
}

#[test]
fn four_blind_spot_lint_rules_detect_flaws_without_clean_false_positives() {
    let cases: &[(&str, &[&str])] = &[
        ("12_blind_spot_midword_wrap.mmd", &["awkward_line_break"]),
        (
            "13_blind_spot_disconnected_void.mmd",
            &["disconnected_components", "canvas_void"],
        ),
        (
            "14_blind_spot_excessive_spacing.mmd",
            &["excessive_spacing"],
        ),
        ("15_blind_spot_tall_tb_triage.mmd", &["deep_chain_ranks"]),
    ];
    for (file, expected_rules) in cases {
        let d = parse(&std::fs::read_to_string(dogfood_path(file)).unwrap()).unwrap();
        let r = lint(&d, &layout(&d));
        for rule in *expected_rules {
            assert!(
                r.issues.iter().any(|i| i.rule == *rule),
                "{file} did not emit {rule}: {}",
                r.to_text()
            );
        }
    }
    let clean =
        parse("flowchart TB\nA[Start] --> B{OK?}\nB -->|Yes| C[Done]\nB -->|No| D[Retry]\nD --> B")
            .unwrap();
    let r = lint(&clean, &layout(&clean));
    assert!(r.clean, "clean chart false positive:\n{}", r.to_text());
}

#[test]
fn cli_autofix_dry_run_render_autofix_and_check_semantics() {
    let dir = std::env::temp_dir().join(format!("grf-phase2-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("chain.mmd");
    let src = "flowchart LR\nA[One] --> B[Two] --> C[Three] --> D[Four] --> E[Five] --> F[Six] --> G[Seven] --> H[Eight]";
    std::fs::write(&input, src).unwrap();

    // --dry-run writes no file.
    let out = Command::new(bin())
        .args([
            "lint",
            input.to_str().unwrap(),
            "--autofix",
            "--dry-run",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["changed"], true);
    assert_eq!(v["semantics_preserved"], true);
    assert!(v["output"].is_null());
    assert!(!dir.join("chain.fixed.mmd").exists());

    // Default -o writes <input>.fixed.mmd.
    let status = Command::new(bin())
        .args(["lint", input.to_str().unwrap(), "--autofix"])
        .status()
        .unwrap();
    assert!(status.success());
    let fixed = dir.join("chain.fixed.mmd");
    assert!(fixed.exists());

    // --check-semantics accepts the autofix output and rejects cheating.
    let ok = Command::new(bin())
        .args([
            "lint",
            fixed.to_str().unwrap(),
            "--check-semantics",
            input.to_str().unwrap(),
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(ok.status.success());
    let v: serde_json::Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(v["semantics_ok"], true);

    let cheat = dir.join("cheat.mmd");
    std::fs::write(&cheat, "flowchart LR\nA[One] --> B[Two]\n").unwrap();
    let bad = Command::new(bin())
        .args([
            "lint",
            cheat.to_str().unwrap(),
            "--check-semantics",
            input.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));

    // render --autofix renders the in-memory fixed diagram.
    let svg_out = dir.join("chain.svg");
    let status = Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "--autofix",
            "-o",
            svg_out.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(std::fs::read_to_string(&svg_out).unwrap().contains("<svg"));
    let _ = std::fs::remove_dir_all(&dir);
}
