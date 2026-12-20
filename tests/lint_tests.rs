use grf::geom::{Point, Rect};
use grf::{layout, lint, parse, LintReport};

fn has_rule(report: &LintReport, rule: &str) -> bool {
    report.issues.iter().any(|i| i.rule == rule)
}

#[test]
fn detects_node_overlap_on_broken_scene() {
    let d = parse("flowchart TB\nA[Alpha] --> B[Beta]\nA --> C[Gamma]").unwrap();
    let mut l = layout(&d);
    assert!(!has_rule(&lint(&d, &l), "node_overlap"));
    let a_rect = l.nodes["A"].rect;
    l.nodes.get_mut("B").unwrap().rect = a_rect;
    let r = lint(&d, &l);
    assert!(has_rule(&r, "node_overlap"));
    let issue = r.issues.iter().find(|i| i.rule == "node_overlap").unwrap();
    assert!(issue.elements.contains(&"A".to_string()));
    assert!(issue.elements.contains(&"B".to_string()));
    assert!(issue.location.is_some());
    assert!(!issue.fix.suggestion.is_empty());
}

#[test]
fn detects_text_overflow_on_broken_scene() {
    let d =
        parse("flowchart LR\nA[Short] --> B{Very long decision label that needs room}").unwrap();
    let mut l = layout(&d);
    assert!(!has_rule(&lint(&d, &l), "text_overflow"));
    // Shrink B's shape while keeping its measured label.
    let c = l.nodes["B"].rect.center();
    l.nodes.get_mut("B").unwrap().rect = Rect::from_center(
        c,
        grf::Size {
            width: 40.0,
            height: 24.0,
        },
    );
    let r = lint(&d, &l);
    assert!(has_rule(&r, "text_overflow"));
}

#[test]
fn detects_edge_node_collision_on_broken_scene() {
    let d = parse("flowchart LR\nA[A] --> B[B]\nC[C] --> D[D]").unwrap();
    let mut l = layout(&d);
    assert!(!has_rule(&lint(&d, &l), "edge_node_collision"));
    let b = l.nodes["B"].rect;
    // Force edge C -> D straight through node B.
    let e = l.edges.iter_mut().find(|e| e.from == "C").unwrap();
    e.points = vec![
        Point::new(b.x - 20.0, b.center().y),
        Point::new(b.right() + 20.0, b.center().y),
    ];
    let r = lint(&d, &l);
    assert!(has_rule(&r, "edge_node_collision"));
    let issue = r
        .issues
        .iter()
        .find(|i| i.rule == "edge_node_collision")
        .unwrap();
    assert!(issue.elements.contains(&"B".to_string()));
}

#[test]
fn detects_edge_crossing_with_points_and_count() {
    let d = parse("flowchart LR\nA[A] --> B[B]\nC[C] --> D[D]").unwrap();
    let mut l = layout(&d);
    let e0 = &mut l.edges[0];
    e0.points = vec![Point::new(50.0, 50.0), Point::new(250.0, 250.0)];
    let e1 = &mut l.edges[1];
    e1.points = vec![Point::new(50.0, 250.0), Point::new(250.0, 50.0)];
    let r = lint(&d, &l);
    assert!(has_rule(&r, "edge_crossing"));
    assert_eq!(r.summary.total_edge_crossings, 1);
    let issue = r.issues.iter().find(|i| i.rule == "edge_crossing").unwrap();
    assert_eq!(issue.points.len(), 1);
    assert!((issue.points[0].x - 150.0).abs() < 0.5);
    assert!((issue.points[0].y - 150.0).abs() < 0.5);
}

#[test]
fn detects_edge_label_overlap_on_broken_scene() {
    let d = parse("flowchart TB\nA[Start] -->|my label| B[End]\nC[Other] --> D[Dest]").unwrap();
    let mut l = layout(&d);
    assert!(!has_rule(&lint(&d, &l), "edge_label_overlap"));
    let c_rect = l.nodes["C"].rect;
    l.edges[0].label_rect = Some(c_rect);
    let r = lint(&d, &l);
    assert!(has_rule(&r, "edge_label_overlap"));
}

#[test]
fn detects_subgraph_overlap_and_containment_violation() {
    let d = parse("flowchart TB\nsubgraph S [Box]\nA[Inside]\nend\nB[Outside]").unwrap();
    let mut l = layout(&d);
    assert!(!has_rule(&lint(&d, &l), "subgraph_overlap"));
    let s = l.clusters.get_mut("S").unwrap();
    s.rect.width = 20.0;
    s.rect.height = 20.0;
    let r = lint(&d, &l);
    assert!(has_rule(&r, "subgraph_overlap"));
}

#[test]
fn detects_aspect_ratio_with_direction_hint() {
    let d = parse(
        "flowchart LR\nR[Root] --> A1[Alpha One] --> A2[Alpha Two] --> A3[Alpha Three] --> A4[Alpha Four] --> A5[Alpha Five]\nR --> B1[Beta One] --> B2[Beta Two] --> B3[Beta Three] --> B4[Beta Four] --> B5[Beta Five]",
    )
    .unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    let issue = r
        .issues
        .iter()
        .find(|i| i.rule == "aspect_ratio")
        .expect("aspect_ratio issue");
    assert_eq!(issue.fix.action, "change_direction");
    assert_eq!(
        issue
            .fix
            .params
            .get("recommended_direction")
            .and_then(|v| v.as_str()),
        Some("TB")
    );
    let sim = issue
        .fix
        .params
        .get("simulated_aspect_ratio")
        .and_then(|v| v.as_f64())
        .unwrap();
    assert!(
        (1.0 / 3.5..=3.5).contains(&sim),
        "simulated TB aspect {sim} should clear threshold"
    );
}

#[test]
fn linear_chain_aspect_ratio_avoids_direction_ping_pong() {
    let d = parse(
        "flowchart LR\nA1[A] --> A2[B] --> A3[C] --> A4[D] --> A5[E] --> A6[F] --> A7[G] --> A8[H]",
    )
    .unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    let issue = r
        .issues
        .iter()
        .find(|i| i.rule == "aspect_ratio")
        .expect("aspect_ratio issue");
    assert_eq!(issue.fix.action, "snake_or_fold_layout");
    assert!(issue.fix.suggestion.contains("subgraphs"));
    let sim = issue
        .fix
        .params
        .get("simulated_aspect_ratio")
        .and_then(|v| v.as_f64())
        .unwrap();
    assert!(
        sim < 1.0 / 3.5 || sim > 3.5,
        "linear chain flipped to TB stays extreme: {sim}"
    );
}

#[test]
fn json_report_schema_stable_and_roundtrips() {
    let d = parse("flowchart TB\nA[One] --> B[Two]").unwrap();
    let mut l = layout(&d);
    let a = l.nodes["A"].rect;
    l.nodes.get_mut("B").unwrap().rect = a;
    let r = lint(&d, &l);
    let json_str = r.to_json_pretty();
    let val: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(val["version"], "1.0");
    assert_eq!(val["clean"], false);
    assert!(val["summary"]["errors"].as_u64().unwrap() >= 1);
    assert!(val["summary"]["total_edge_crossings"].is_number());
    assert!(val["summary"]["bounds"]["aspect_ratio"].is_number());
    let issue = &val["issues"][0];
    for key in ["rule", "severity", "message", "elements", "fix"] {
        assert!(issue.get(key).is_some(), "missing key {key}");
    }
    assert!(issue["fix"]["action"].is_string());
    assert!(issue["fix"]["suggestion"].is_string());
    let decoded: LintReport = serde_json::from_str(&json_str).unwrap();
    assert_eq!(decoded.summary.total_issues, r.summary.total_issues);
    // Deterministic JSON serialization.
    assert_eq!(json_str, lint(&d, &l).to_json_pretty());
}
