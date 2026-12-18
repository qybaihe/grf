pub mod report;

use crate::ast::{Diagram, Direction, EdgeLine};
use crate::geom::{
    convex_polygons_overlap, round2, segment_intersection, segment_intersects_polygon,
    segment_intersects_rect, Point, Rect,
};
use crate::layout::LayoutResult;
use crate::lint::report::{
    BoundsSummary, FixHint, LintIssue, LintReport, LintSummary, Severity,
};
use crate::shape::{shape_polygon, text_fits_shape};
use serde_json::json;
use std::collections::BTreeMap;

pub fn lint(diagram: &Diagram, layout: &LayoutResult) -> LintReport {
    let mut issues = Vec::new();

    check_node_overlaps(layout, &mut issues);
    check_text_overflow(layout, &mut issues);
    let total_crossings = check_edge_crossings(diagram, layout, &mut issues);
    check_edge_node_collisions(diagram, layout, &mut issues);
    check_edge_label_overlaps(diagram, layout, &mut issues);
    check_subgraphs(diagram, layout, &mut issues);
    check_aspect_ratio(diagram, layout, &mut issues);

    // Deterministic ordering: severity (error > warning > info), then rule code, then element IDs.
    issues.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.elements.cmp(&b.elements))
    });

    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.iter().filter(|i| i.severity == Severity::Warning).count();
    let infos = issues.iter().filter(|i| i.severity == Severity::Info).count();
    let pad = layout.config.diagram_padding * 2.0;
    let cw = (layout.bounds.width - pad).max(1.0);
    let ch = (layout.bounds.height - pad).max(1.0);

    LintReport {
        version: "1.0".to_string(),
        clean: issues.is_empty(),
        summary: LintSummary {
            errors,
            warnings,
            infos,
            total_issues: issues.len(),
            total_edge_crossings: total_crossings,
            nodes: layout.nodes.len(),
            edges: layout.edges.len(),
            clusters: layout.clusters.len(),
            bounds: BoundsSummary {
                width: round2(layout.bounds.width),
                height: round2(layout.bounds.height),
                aspect_ratio: round2(cw / ch),
            },
        },
        issues,
    }
}

fn params(pairs: Vec<(&str, serde_json::Value)>) -> BTreeMap<String, serde_json::Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn check_node_overlaps(layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    let nodes: Vec<_> = layout.nodes.values().collect();
    let polys: Vec<Vec<Point>> = nodes.iter().map(|n| shape_polygon(n.shape, &n.rect)).collect();
    for i in 0..nodes.len() {
        for j in (i + 1)..nodes.len() {
            let a = nodes[i];
            let b = nodes[j];
            if !a.rect.intersects(&b.rect) {
                continue;
            }
            if convex_polygons_overlap(&polys[i], &polys[j]) {
                let area = a.rect.intersection_area(&b.rect);
                let inter = Rect::new(
                    a.rect.x.max(b.rect.x),
                    a.rect.y.max(b.rect.y),
                    (a.rect.right().min(b.rect.right()) - a.rect.x.max(b.rect.x)).max(0.0),
                    (a.rect.bottom().min(b.rect.bottom()) - a.rect.y.max(b.rect.y)).max(0.0),
                );
                let same_rank = a.rank == b.rank;
                let suggestion = if same_rank {
                    format!(
                        "Increase `flowchart.nodeSpacing` (current {:.0}, try {:.0}) or route an edge between '{}' and '{}' to separate ranks.",
                        layout.config.node_spacing,
                        layout.config.node_spacing + 25.0,
                        a.id,
                        b.id
                    )
                } else {
                    let next = layout.config.rank_spacing + 25.0;
                    format!(
                        "Increase `flowchart.rankSpacing` (current {:.0}, try {next:.0}) via ",
                        layout.config.rank_spacing
                    ) + &format!(
                        "%%{{init: {{\"flowchart\": {{\"rankSpacing\": {next:.0}}}}}}}%%."
                    )
                };
                issues.push(LintIssue {
                    rule: "node_overlap".to_string(),
                    severity: Severity::Error,
                    message: format!(
                        "Nodes '{}' ({}) and '{}' ({}) overlap (bbox intersection {:.1} px²).",
                        a.id,
                        a.shape.as_str(),
                        b.id,
                        b.shape.as_str(),
                        area
                    ),
                    elements: vec![a.id.clone(), b.id.clone()],
                    location: Some(inter.rounded()),
                    points: vec![Point::new(round2(inter.center().x), round2(inter.center().y))],
                    fix: FixHint {
                        action: if same_rank { "increase_node_spacing" } else { "increase_rank_spacing" }.to_string(),
                        suggestion,
                        params: params(vec![
                            ("same_rank", json!(same_rank)),
                            ("bbox_overlap_area", json!(round2(area))),
                        ]),
                    },
                });
            }
        }
    }
}

fn check_text_overflow(layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    for nl in layout.nodes.values() {
        let text_rect = Rect::new(
            nl.text_origin.x,
            nl.text_origin.y,
            nl.text.width,
            nl.text.height,
        );
        if !text_fits_shape(nl.shape, &nl.rect, &text_rect, 1.0) {
            issues.push(LintIssue {
                rule: "text_overflow".to_string(),
                severity: Severity::Error,
                message: format!(
                    "Label ({:.1}x{:.1}) overflows {} node '{}' interior ({:.1}x{:.1}).",
                    nl.text.width,
                    nl.text.height,
                    nl.shape.as_str(),
                    nl.id,
                    nl.rect.width,
                    nl.rect.height
                ),
                elements: vec![nl.id.clone()],
                location: Some(text_rect.rounded()),
                points: vec![],
                fix: FixHint {
                    action: "shorten_label_or_wrap".to_string(),
                    suggestion: format!(
                        "Insert `<br/>` in '{}' to wrap long text, shorten the label, or switch from {} to a roomier shape (e.g. `[rect]`).",
                        nl.id,
                        nl.shape.as_str()
                    ),
                    params: params(vec![
                        ("text_width", json!(round2(nl.text.width))),
                        ("text_height", json!(round2(nl.text.height))),
                        ("shape", json!(nl.shape.as_str())),
                    ]),
                },
            });
        }
    }
}

fn check_edge_node_collisions(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    let nodes: Vec<_> = layout.nodes.values().collect();
    let polys: Vec<Vec<Point>> = nodes.iter().map(|n| shape_polygon(n.shape, &n.rect)).collect();
    for el in &layout.edges {
        let edge = &diagram.edges[el.id];
        if edge.line == EdgeLine::Invisible {
            continue;
        }
        for (ni, nl) in nodes.iter().enumerate() {
            if nl.id == el.from || nl.id == el.to {
                continue;
            }
            let bbox = nl.rect.expand(1.0);
            for w in el.points.windows(2) {
                let seg_min_x = w[0].x.min(w[1].x);
                let seg_max_x = w[0].x.max(w[1].x);
                let seg_min_y = w[0].y.min(w[1].y);
                let seg_max_y = w[0].y.max(w[1].y);
                if seg_max_x < bbox.x || seg_min_x > bbox.right() || seg_max_y < bbox.y || seg_min_y > bbox.bottom() {
                    continue;
                }
                if segment_intersects_polygon(w[0], w[1], &polys[ni]) {
                    issues.push(LintIssue {
                        rule: "edge_node_collision".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Edge {} ('{}' -> '{}') passes through unrelated node '{}'.",
                            el.id, el.from, el.to, nl.id
                        ),
                        elements: vec![format!("edge:{}", el.id), el.from.clone(), el.to.clone(), nl.id.clone()],
                        location: Some(nl.rect.rounded()),
                        points: vec![Point::new(round2(nl.rect.center().x), round2(nl.rect.center().y))],
                        fix: FixHint {
                            action: "reroute_or_reorder".to_string(),
                            suggestion: format!(
                                "Connect '{}' explicitly to '{}' (or a shared intermediate rank) so the router reserves a corridor, or group related nodes in a subgraph.",
                                el.from, nl.id
                            ),
                            params: params(vec![
                                ("edge_id", json!(el.id)),
                                ("obstacle_node", json!(nl.id)),
                            ]),
                        },
                    });
                    break;
                }
            }
        }
    }
}

fn check_edge_crossings(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) -> usize {
    let visible: Vec<_> = layout
        .edges
        .iter()
        .filter(|e| diagram.edges[e.id].line != EdgeLine::Invisible)
        .collect();
    let mut pair_hits: Vec<(usize, usize, Vec<Point>)> = Vec::new();
    let mut total = 0usize;

    for i in 0..visible.len() {
        for j in (i + 1)..visible.len() {
            let e1 = visible[i];
            let e2 = visible[j];
            let shared_endpoint = e1.from == e2.from
                || e1.from == e2.to
                || e1.to == e2.from
                || e1.to == e2.to;
            let mut pts = Vec::new();
            for w1 in e1.points.windows(2) {
                for w2 in e2.points.windows(2) {
                    let collinear = ((w1[1].x - w1[0].x) * (w2[1].y - w2[0].y)
                        - (w1[1].y - w1[0].y) * (w2[1].x - w2[0].x))
                        .abs()
                        < 1e-6;
                    if collinear && shared_endpoint {
                        continue;
                    }
                    if let Some((p, t1, t2)) = segment_intersection(w1[0], w1[1], w2[0], w2[1]) {
                        if shared_endpoint {
                            let near_shared = [e1.points[0], *e1.points.last().unwrap(), e2.points[0], *e2.points.last().unwrap()]
                                .iter()
                                .any(|&ep| {
                                    let is_shared_port = (e1.from == e2.from && ep.dist(e1.points[0]) < 1.0)
                                        || (e1.to == e2.to && ep.dist(*e1.points.last().unwrap()) < 1.0)
                                        || (e1.from == e2.to && ep.dist(e1.points[0]) < 1.0)
                                        || (e1.to == e2.from && ep.dist(*e1.points.last().unwrap()) < 1.0);
                                    is_shared_port && p.dist(ep) < 10.0
                                });
                            if near_shared {
                                continue;
                            }
                        }
                        if (t1 < 1e-4 || t1 > 1.0 - 1e-4)
                            && !shared_endpoint
                            && (p.dist(e1.points[0]) < 2.0 || p.dist(*e1.points.last().unwrap()) < 2.0)
                        {
                            continue;
                        }
                        if (t2 < 1e-4 || t2 > 1.0 - 1e-4)
                            && !shared_endpoint
                            && (p.dist(e2.points[0]) < 2.0 || p.dist(*e2.points.last().unwrap()) < 2.0)
                        {
                            continue;
                        }
                        let rp = Point::new(round2(p.x), round2(p.y));
                        if !pts.iter().any(|q: &Point| q.dist(rp) < 4.0) {
                            pts.push(rp);
                        }
                    }
                }
            }
            if !pts.is_empty() {
                pts.sort_by(|a, b| {
                    a.x.partial_cmp(&b.x)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
                });
                total += pts.len();
                pair_hits.push((e1.id, e2.id, pts));
            }
        }
    }

    for (id1, id2, pts) in pair_hits {
        let e1 = &layout.edges[id1];
        let e2 = &layout.edges[id2];
        issues.push(LintIssue {
            rule: "edge_crossing".to_string(),
            severity: Severity::Warning,
            message: format!(
                "Edge {} ('{}' -> '{}') crosses edge {} ('{}' -> '{}') at {} point(s).",
                id1, e1.from, e1.to, id2, e2.from, e2.to, pts.len()
            ),
            elements: vec![format!("edge:{id1}"), format!("edge:{id2}")],
            location: None,
            points: pts,
            fix: FixHint {
                action: "reorder_or_reverse_edge".to_string(),
                suggestion: format!(
                    "Declare '{}' -> '{}' adjacent to '{}' -> '{}', group their endpoints into subgraphs, or try switching flowchart direction ({} <-> {}).",
                    e1.from, e1.to, e2.from, e2.to,
                    diagram.direction.as_str(), diagram.direction.opposite().as_str()
                ),
                params: params(vec![
                    ("edge_a", json!(id1)),
                    ("edge_b", json!(id2)),
                ]),
            },
        });
    }
    total
}

fn check_edge_label_overlaps(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    let labels: Vec<_> = layout
        .edges
        .iter()
        .filter_map(|e| e.label_rect.map(|r| (e, r)))
        .collect();

    for (idx, (el, lr)) in labels.iter().enumerate() {
        if diagram.edges[el.id].line == EdgeLine::Invisible {
            continue;
        }
        for nl in layout.nodes.values() {
            if lr.intersects(&nl.rect) {
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Label on edge {} overlaps node '{}'.", el.id, nl.id),
                    elements: vec![format!("edge:{}:label", el.id), nl.id.clone()],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "shorten_edge_label_or_increase_rank_spacing".to_string(),
                        suggestion: format!(
                            "Shorten the label on '{}' -> '{}', or increase `rankSpacing` to give the label a wider corridor.",
                            el.from, el.to
                        ),
                        params: params(vec![("edge_id", json!(el.id)), ("target", json!(nl.id))]),
                    },
                });
            }
        }
        for cl in layout.clusters.values() {
            let tr = Rect::new(cl.title_origin.x, cl.title_origin.y, cl.title_text.width, cl.title_text.height);
            if lr.intersects(&tr) {
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Label on edge {} overlaps subgraph '{}' title.", el.id, cl.id),
                    elements: vec![format!("edge:{}:label", el.id), cl.id.clone()],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "move_edge_label".to_string(),
                        suggestion: format!("Shorten subgraph '{}' title or reroute edge {} away from the cluster header.", cl.id, el.id),
                        params: params(vec![("edge_id", json!(el.id))]),
                    },
                });
            }
        }
        for (other, olr) in &labels[idx + 1..] {
            if lr.intersects(olr) {
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Labels on edges {} and {} overlap.", el.id, other.id),
                    elements: vec![format!("edge:{}:label", el.id), format!("edge:{}:label", other.id)],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "disambiguate_edge_labels".to_string(),
                        suggestion: "Shorten parallel edge labels or increase `nodeSpacing`/`rankSpacing`.".to_string(),
                        params: params(vec![("edge_a", json!(el.id)), ("edge_b", json!(other.id))]),
                    },
                });
            }
        }
        // Label vs unrelated edges.
        for e2 in layout.edges.iter() {
            if e2.id == el.id || diagram.edges[e2.id].line == EdgeLine::Invisible {
                continue;
            }
            let hit = e2.points.windows(2).any(|w| segment_intersects_rect(w[0], w[1], lr));
            if hit {
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Label on edge {} collides with edge {}.", el.id, e2.id),
                    elements: vec![format!("edge:{}:label", el.id), format!("edge:{}", e2.id)],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "separate_parallel_edges".to_string(),
                        suggestion: "Increase `nodeSpacing` or reorder declarations so labels do not sit on adjacent routes.".to_string(),
                        params: params(vec![("label_edge", json!(el.id)), ("crossing_edge", json!(e2.id))]),
                    },
                });
            }
        }
    }
}

fn check_subgraphs(diagram: &Diagram, layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    for sg in &diagram.subgraphs {
        let Some(cl) = layout.clusters.get(&sg.id) else {
            continue;
        };
        let title_rect = Rect::new(
            cl.title_origin.x,
            cl.title_origin.y,
            cl.title_text.width,
            cl.title_text.height,
        );
        if !cl.rect.contains_rect(&title_rect) {
            issues.push(LintIssue {
                rule: "subgraph_overlap".to_string(),
                severity: Severity::Error,
                message: format!("Subgraph '{}' title extends outside its cluster bounds.", sg.id),
                elements: vec![sg.id.clone()],
                location: Some(title_rect.rounded()),
                points: vec![],
                fix: FixHint {
                    action: "shorten_subgraph_title".to_string(),
                    suggestion: format!("Shorten title of subgraph '{}' or widen its contents.", sg.id),
                    params: params(vec![]),
                },
            });
        }

        // Direct children containment + title clearance.
        for nl in layout.nodes.values() {
            if nl.scope.as_deref() == Some(sg.id.as_str()) {
                if !cl.rect.contains_rect(&nl.rect) {
                    issues.push(LintIssue {
                        rule: "subgraph_overlap".to_string(),
                        severity: Severity::Error,
                        message: format!("Node '{}' lies outside its parent subgraph '{}'.", nl.id, sg.id),
                        elements: vec![sg.id.clone(), nl.id.clone()],
                        location: Some(nl.rect.rounded()),
                        points: vec![],
                        fix: FixHint {
                            action: "expand_cluster_padding".to_string(),
                            suggestion: format!("Ensure '{}' is declared inside subgraph '{}' before `end`.", nl.id, sg.id),
                            params: params(vec![]),
                        },
                    });
                }
                if title_rect.intersects(&nl.rect) {
                    issues.push(LintIssue {
                        rule: "subgraph_overlap".to_string(),
                        severity: Severity::Error,
                        message: format!("Subgraph '{}' title overlaps child node '{}'.", sg.id, nl.id),
                        elements: vec![sg.id.clone(), nl.id.clone()],
                        location: Some(title_rect.rounded()),
                        points: vec![],
                        fix: FixHint {
                            action: "increase_title_clearance".to_string(),
                            suggestion: format!("Increase top padding or shorten subgraph '{}' title.", sg.id),
                            params: params(vec![]),
                        },
                    });
                }
            }
        }
        for child in &diagram.subgraphs {
            if child.parent.as_deref() == Some(sg.id.as_str()) {
                if let Some(ccl) = layout.clusters.get(&child.id) {
                    if !cl.rect.contains_rect(&ccl.rect) {
                        issues.push(LintIssue {
                            rule: "subgraph_overlap".to_string(),
                            severity: Severity::Error,
                            message: format!("Nested subgraph '{}' extends outside parent '{}'.", child.id, sg.id),
                            elements: vec![sg.id.clone(), child.id.clone()],
                            location: Some(ccl.rect.rounded()),
                            points: vec![],
                            fix: FixHint {
                                action: "fix_nesting".to_string(),
                                suggestion: "Check `subgraph` / `end` nesting order.".to_string(),
                                params: params(vec![]),
                            },
                        });
                    }
                    if title_rect.intersects(&ccl.rect) {
                        issues.push(LintIssue {
                            rule: "subgraph_overlap".to_string(),
                            severity: Severity::Error,
                            message: format!("Subgraph '{}' title overlaps nested subgraph '{}'.", sg.id, child.id),
                            elements: vec![sg.id.clone(), child.id.clone()],
                            location: Some(title_rect.rounded()),
                            points: vec![],
                            fix: FixHint {
                                action: "increase_title_clearance".to_string(),
                                suggestion: format!("Shorten title of '{}'.", sg.id),
                                params: params(vec![]),
                            },
                        });
                    }
                }
            }
        }

        // Sibling cluster overlap.
        for other in &diagram.subgraphs {
            if other.id <= sg.id || other.parent != sg.parent {
                continue;
            }
            if let Some(ocl) = layout.clusters.get(&other.id) {
                if cl.rect.intersects(&ocl.rect) {
                    issues.push(LintIssue {
                        rule: "subgraph_overlap".to_string(),
                        severity: Severity::Error,
                        message: format!("Sibling subgraphs '{}' and '{}' overlap.", sg.id, other.id),
                        elements: vec![sg.id.clone(), other.id.clone()],
                        location: Some(cl.rect.rounded()),
                        points: vec![],
                        fix: FixHint {
                            action: "increase_node_spacing".to_string(),
                            suggestion: "Increase `flowchart.nodeSpacing` or `rankSpacing` to separate clusters.".to_string(),
                            params: params(vec![]),
                        },
                    });
                }
            }
        }
    }
}

fn check_aspect_ratio(diagram: &Diagram, layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    if layout.nodes.len() < 4 {
        return;
    }
    let pad = layout.config.diagram_padding * 2.0;
    let w = (layout.bounds.width - pad).max(1.0);
    let h = (layout.bounds.height - pad).max(1.0);
    let ratio = w / h;
    let dir = diagram.direction.normalized();
    let threshold = 3.5;
    let (extreme, target_dir) = match dir {
        Direction::TB | Direction::TD | Direction::BT => (ratio < 1.0 / threshold || ratio > threshold * 1.5, Direction::LR),
        Direction::LR | Direction::RL => (ratio > threshold || ratio < 1.0 / (threshold * 1.5), Direction::TB),
    };
    if extreme {
        issues.push(LintIssue {
            rule: "aspect_ratio".to_string(),
            severity: Severity::Info,
            message: format!(
                "Extreme aspect ratio {:.2}:1 ({:.0}x{:.0}) under `flowchart {}`.",
                ratio, w, h, dir.as_str()
            ),
            elements: vec![],
            location: Some(Rect::new(0.0, 0.0, round2(w), round2(h))),
            points: vec![],
            fix: FixHint {
                action: "change_direction".to_string(),
                suggestion: format!(
                    "Change header to `flowchart {}` for a more balanced diagram aspect ratio.",
                    target_dir.as_str()
                ),
                params: params(vec![
                    ("aspect_ratio", json!(round2(ratio))),
                    ("current_direction", json!(dir.as_str())),
                    ("recommended_direction", json!(target_dir.as_str())),
                ]),
            },
        });
    }
}
