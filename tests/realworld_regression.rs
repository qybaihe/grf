use grf::ast::{ArrowHead, Direction, EdgeLine, NodeShape};
use grf::{layout, lint, parse, render_png, render_svg, FontSet};
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("failed to read {name}: {e}"))
}

#[test]
fn hyphenated_bare_ids_and_explicit_scope_reparenting() {
    let d = parse(&fixture("14_realworld_hyphen_ids.mmd")).unwrap();
    for id in ["oc-grpc", "oc-http", "telemetry-broker", "schema-view", "schema-stored", "wasp-tests", "wasp", "gtfs-s"] {
        assert!(d.nodes.iter().any(|n| n.id == id), "missing node {id}");
    }
    let grpc = d.nodes.iter().find(|n| n.id == "oc-grpc").unwrap();
    assert_eq!(grpc.parent.as_deref(), Some("oc"));
    assert_eq!(grpc.shape, NodeShape::Parallelogram);
    let http = d.nodes.iter().find(|n| n.id == "oc-http").unwrap();
    assert_eq!(http.parent.as_deref(), Some("oc"));
    let broker = d.nodes.iter().find(|n| n.id == "telemetry-broker").unwrap();
    assert_eq!(broker.shape, NodeShape::Circle);
    let gtfs = d.nodes.iter().find(|n| n.id == "gtfs-s").unwrap();
    assert_eq!(gtfs.shape, NodeShape::Parallelogram);
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    assert!(l.clusters["oc"].rect.contains_rect(&l.nodes["oc-grpc"].rect));
}

#[test]
fn multiline_unquoted_labels_and_compact_inline_links() {
    let d = parse(&fixture("15_realworld_multiline_inline_links.mmd")).unwrap();
    let exporter = d.nodes.iter().find(|n| n.id == "NodeExporterS").unwrap();
    assert_eq!(exporter.label, "Prometheus\nNode-Exporter");
    let uart = d.edges.iter().find(|e| e.from == "Telemetry" && e.to == "SerialAgent").unwrap();
    assert_eq!(uart.label.as_deref(), Some("UART"));
    let rw = d.edges.iter().find(|e| e.from == "backend" && e.to == "database").unwrap();
    assert_eq!(rw.head_start, ArrowHead::Arrow);
    assert_eq!(rw.head_end, ArrowHead::Arrow);
    assert_eq!(rw.label.as_deref(), Some("writes / reads"));
    let retry = d.edges.iter().find(|e| e.from == "worker" && e.to == "queue").unwrap();
    assert_eq!(retry.line, EdgeLine::Dotted);
    assert_eq!(retry.label.as_deref(), Some("retry in 3s"));
}

#[test]
fn inline_classes_html_tags_br_variants_and_escaped_newlines() {
    let d = parse(&fixture("16_realworld_classes_html_labels.mmd")).unwrap();
    let dedup = d.nodes.iter().find(|n| n.id == "dedup").unwrap();
    assert_eq!(dedup.label, "去重后读段\n43,480 /细胞\n(fastq)");
    assert_eq!(d.node_style("dedup").fill.as_deref(), Some("#8dd3c7"));
    assert_eq!(d.node_style("Quant").fill.as_deref(), Some("#8dd3c7"));
    let wf = d.nodes.iter().find(|n| n.id == "Workflow").unwrap();
    assert_eq!(wf.label, "workflow");
    let jps = d.nodes.iter().find(|n| n.id == "JPS").unwrap();
    assert_eq!(jps.label, "JPS\nactive only without C#DK");
    let esc = d.nodes.iter().find(|n| n.id == "Escaped").unwrap();
    assert_eq!(esc.label, "First line\nSecond line");
}

#[test]
fn forward_referenced_subgraph_ids_inherit_scope() {
    let d = parse(&fixture("17_forward_subgraph_scope.mmd")).unwrap();
    for id in ["staging", "snapshot", "mart"] {
        let sg = d.subgraphs.iter().find(|s| s.id == id).unwrap();
        assert_eq!(sg.parent.as_deref(), Some("dbt"), "{id} should nest inside dbt");
        assert!(!d.nodes.iter().any(|n| n.id == id));
    }
    let group_edges: Vec<_> = d.edges.iter().filter(|e| e.to == "up" && (e.from == "p" || e.from == "mp")).collect();
    assert_eq!(group_edges.len(), 2);
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    let dbt = &l.clusters["dbt"].rect;
    assert!(dbt.contains_rect(&l.clusters["staging"].rect));
    assert!(dbt.contains_rect(&l.clusters["snapshot"].rect));
    assert!(dbt.contains_rect(&l.clusters["mart"].rect));
}

#[test]
fn empty_scope_and_self_border_cluster_edges_no_panic() {
    let d = parse(&fixture("18_cluster_edges_empty_scope.mmd")).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    let pkg = &l.clusters["Pkg"];
    let title = grf::Rect::new(
        pkg.title_origin.x,
        pkg.title_origin.y,
        pkg.title_text.width,
        pkg.title_text.height,
    );
    assert!(pkg.rect.contains_rect(&title), "long cluster title must fit inside cluster");
    assert!(l.clusters.contains_key("EmptyScope"));
}

#[test]
fn parallel_and_bidirectional_edges_do_not_braid() {
    let d = parse(&fixture("19_cluster_channel_separation.mmd")).unwrap();
    assert_eq!(d.direction, Direction::RL);
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    for (a, b) in [("RAM", "reg"), ("ROM", "reg")] {
        let pair_crossings: usize = r
            .issues
            .iter()
            .filter(|i| i.rule == "edge_crossing")
            .filter(|i| {
                let msg = &i.message;
                msg.contains(&format!("'{a}' -> '{b}'")) && {
                    let rest = msg.split(" crosses edge ").nth(1).unwrap_or("");
                    rest.contains(&format!("'{a}' -> '{b}'")) || rest.contains(&format!("'{b}' -> '{a}'"))
                }
            })
            .map(|i| i.points.len())
            .sum();
        assert_eq!(pair_crossings, 0, "parallel/bidi edges between {a} and {b} braided: {pair_crossings}");
    }
}

#[test]
fn cycle_backedges_route_outer_ring_without_node_collisions() {
    let d = parse(&fixture("20_cycle_outer_ring.mmd")).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    let edit_to_start = l.edges.iter().find(|e| e.from == "EDIT" && e.to == "START").unwrap();
    assert!(edit_to_start.reversed_for_layout);
    assert!(edit_to_start.points.len() >= 3, "expected orthogonal outer-ring polyline");
    let check_x = l.nodes["CHECK"].rect.center().x;
    let outer_x = edit_to_start.points[1].x;
    assert!(
        (outer_x - check_x).abs() > l.nodes["CHECK"].rect.width * 0.5,
        "backedge should detour around CHECK rather than cutting through it"
    );
}

#[test]
fn cjk_word_aware_wrapping_preserves_compounds_and_kinsoku() {
    let fonts = FontSet::embedded();
    // 80px at 16px font = 5 Han characters per line; naive per-char wrapping would
    // split "认证" across lines ("用户登录认" / "证服务"), word-aware keeps compounds whole.
    let tl = fonts.layout_text("用户登录认证服务", 16.0, 80.0);
    let joined: Vec<&str> = tl.lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(joined, vec!["用户登录", "认证服务"]);

    let mixed = fonts.layout_text("数据降维,聚类分析(实时)", 16.0, 80.0);
    for line in &mixed.lines {
        assert!(!line.text.starts_with(','), "closing comma must not start a line: {}", line.text);
        assert!(!line.text.ends_with('('), "opening paren must not end a line: {}", line.text);
    }
}

#[cfg(feature = "cjk-font")]
#[test]
fn embedded_fonts_cover_realworld_cjk_and_enclosed_numerals() {
    let fonts = FontSet::embedded();
    for ch in "①②③④⑤⑥⑦⑧⑨⑩拣書込リッスン先".chars() {
        let adv = fonts.glyph_advance_em(ch);
        assert!(adv > 0.5, "expected embedded glyph for {ch} (U+{:04X}), got advance {adv}", ch as u32);
    }
}

#[test]
fn benchmark_corpus_charts_parse_layout_and_render_cleanly() {
    let corpus_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("benches/corpus");
    let manifest = corpus_dir.join("manifest.json");
    if !manifest.exists() {
        return;
    }
    let entries: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(manifest).unwrap()).unwrap();
    let charts = entries.as_array().unwrap();
    assert_eq!(charts.len(), 20);
    for chart in charts {
        let file = chart["file"].as_str().unwrap();
        let src = std::fs::read_to_string(corpus_dir.join(file)).unwrap();
        let d = parse(&src).unwrap_or_else(|e| panic!("{file}: {e}"));
        let l = layout(&d);
        let r = lint(&d, &l);
        assert_eq!(r.summary.errors, 0, "{file} lint errors:\n{}", r.to_text());
        let svg = render_svg(&d, &l);
        assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
        let png = render_png(&d, &l, 1.0).unwrap();
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
    }
}
