pub mod report;

use crate::ast::{Diagram, Direction, EdgeLine};
use crate::geom::{
    collinear_overlap_length, convex_polygons_overlap, rect_intersects_polygon, round2,
    segment_intersects_polygon, segment_intersects_rect, transverse_segment_intersection, Point,
    Rect,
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
    check_edge_cluster_title_collisions(diagram, layout, &mut issues);
    check_subgraphs(diagram, layout, &mut issues);
    check_aspect_ratio(diagram, layout, &mut issues);

    // Deterministic ordering: severity (error > warning > info), then rule code, then element IDs.
    issues.sort_unstable_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.elements.cmp(&b.elements))
            .then_with(|| a.message.cmp(&b.message))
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
                        "Increase `flowchart.nodeSpacing` (current {}, try {}) or route an edge between '{}' and '{}' to separate ranks.",
                        layout.config.node_spacing as i64,
                        (layout.config.node_spacing + 25.0) as i64,
                        a.id,
                        b.id
                    )
                } else {
                    let next = (layout.config.rank_spacing + 25.0) as i64;
                    format!(
                        "Increase `flowchart.rankSpacing` (current {}, try {next}) via %%{{init: {{\"flowchart\": {{\"rankSpacing\": {next}}}}}}}%%.",
                        layout.config.rank_spacing as i64,
                    )
                };
                issues.push(LintIssue {
                    rule: "node_overlap".to_string(),
                    severity: Severity::Error,
                    message: format!(
                        "Nodes '{}' ({}) and '{}' ({}) overlap (bbox intersection {} px²).",
                        a.id,
                        a.shape.as_str(),
                        b.id,
                        b.shape.as_str(),
                        crate::geom::fmt_fixed(area, 1)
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
                    "Label ({}x{}) overflows {} node '{}' interior ({}x{}).",
                    crate::geom::fmt_fixed(nl.text.width, 1),
                    crate::geom::fmt_fixed(nl.text.height, 1),
                    nl.shape.as_str(),
                    nl.id,
                    crate::geom::fmt_fixed(nl.rect.width, 1),
                    crate::geom::fmt_fixed(nl.rect.height, 1)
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

/// Arc-length distance along `pts` from its start to the point at `(seg_idx, t)`.
fn arc_distance_to(pts: &[Point], seg_idx: usize, t: f64) -> f64 {
    let mut d = 0.0;
    for w in pts[..seg_idx.min(pts.len().saturating_sub(1))].windows(2) {
        d += w[0].dist(w[1]);
    }
    if seg_idx + 1 < pts.len() {
        d += pts[seg_idx].dist(pts[seg_idx + 1]) * t;
    }
    d
}

/// Shared-port fan-in/fan-out corridor length: the first straight leg out of the
/// shared endpoint plus clearance, so corner touches inside a planar fan are not
/// misreported as transverse crossings.
fn fan_corridor_len(pts: &[Point], from_start: bool) -> f64 {
    if pts.len() < 2 {
        return 20.0;
    }
    let first_leg = if from_start {
        pts[0].dist(pts[1])
    } else {
        pts[pts.len() - 1].dist(pts[pts.len() - 2])
    };
    (first_leg + 8.0).max(20.0)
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
    let mut overlap_pairs: Vec<(usize, usize)> = Vec::new();
    let mut total = 0usize;

    for i in 0..visible.len() {
        for j in (i + 1)..visible.len() {
            let e1 = visible[i];
            let e2 = visible[j];
            let share_from = e1.from == e2.from || e1.to == e2.from;
            let share_to = e1.from == e2.to || e1.to == e2.to;
            let shared_endpoint = share_from || share_to;
            let mut pts = Vec::new();
            let mut has_collinear_overlap = false;
            for (si1, w1) in e1.points.windows(2).enumerate() {
                for (si2, w2) in e2.points.windows(2).enumerate() {
                    if let Some((p, t1, t2)) = transverse_segment_intersection(w1[0], w1[1], w2[0], w2[1]) {
                        if shared_endpoint {
                            // Check every shared node (handles both same-direction fan-out/in
                            // and opposite-direction pairs such as A->B vs B->A).
                            let mut in_corridor = false;
                            if e1.from == e2.from || e1.from == e2.to {
                                let e2_from_start = e1.from == e2.from;
                                let d1 = arc_distance_to(&e1.points, si1, t1);
                                let d2 = if e2_from_start {
                                    arc_distance_to(&e2.points, si2, t2)
                                } else {
                                    arc_distance_to(&e2.points, si2, t2).abs()
                                        - polyline_total_len(&e2.points)
                                }
                                .abs();
                                if d1 <= fan_corridor_len(&e1.points, true)
                                    && d2 <= fan_corridor_len(&e2.points, e2_from_start)
                                {
                                    in_corridor = true;
                                }
                            }
                            if !in_corridor && (e1.to == e2.from || e1.to == e2.to) {
                                let e2_from_start = e1.to == e2.from;
                                let d1 = (polyline_total_len(&e1.points) - arc_distance_to(&e1.points, si1, t1)).abs();
                                let d2 = if e2_from_start {
                                    arc_distance_to(&e2.points, si2, t2)
                                } else {
                                    (polyline_total_len(&e2.points) - arc_distance_to(&e2.points, si2, t2)).abs()
                                };
                                if d1 <= fan_corridor_len(&e1.points, false)
                                    && d2 <= fan_corridor_len(&e2.points, e2_from_start)
                                {
                                    in_corridor = true;
                                }
                            }
                            if in_corridor {
                                continue;
                            }
                        } else {
                            let near_port = p.dist(e1.points[0]) < 4.0
                                || p.dist(*e1.points.last().unwrap()) < 4.0
                                || p.dist(e2.points[0]) < 4.0
                                || p.dist(*e2.points.last().unwrap()) < 4.0;
                            if near_port {
                                continue;
                            }
                        }
                        let rp = Point::new(round2(p.x), round2(p.y));
                        if !pts.iter().any(|q: &Point| q.dist(rp) < 4.0) {
                            pts.push(rp);
                        }
                    } else if !shared_endpoint
                        && collinear_overlap_length(w1[0], w1[1], w2[0], w2[1]) > 6.0
                    {
                        has_collinear_overlap = true;
                    }
                }
            }
            if !pts.is_empty() {
                pts.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then_with(|| a.y.total_cmp(&b.y)));
                total += pts.len();
                pair_hits.push((e1.id, e2.id, pts));
            } else if has_collinear_overlap {
                overlap_pairs.push((e1.id, e2.id));
            }
        }
    }

    let ortho = if diagram.direction.is_horizontal() { "TB" } else { "LR" };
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
                    "Reorder declarations so '{}' -> '{}' is adjacent to '{}' -> '{}', or try orthogonal direction `flowchart {}` and re-check crossings.",
                    e1.from, e1.to, e2.from, e2.to, ortho
                ),
                params: params(vec![
                    ("edge_a", json!(id1)),
                    ("edge_b", json!(id2)),
                    ("orthogonal_direction", json!(ortho)),
                ]),
            },
        });
    }
    for (id1, id2) in overlap_pairs {
        let e1 = &layout.edges[id1];
        let e2 = &layout.edges[id2];
        issues.push(LintIssue {
            rule: "edge_overlap".to_string(),
            severity: Severity::Info,
            message: format!(
                "Edge {} ('{}' -> '{}') shares a collinear channel segment with edge {} ('{}' -> '{}').",
                id1, e1.from, e1.to, id2, e2.from, e2.to
            ),
            elements: vec![format!("edge:{id1}"), format!("edge:{id2}")],
            location: None,
            points: vec![],
            fix: FixHint {
                action: "increase_node_spacing".to_string(),
                suggestion: "Increase `nodeSpacing` or `rankSpacing` to separate parallel routed channels.".to_string(),
                params: params(vec![("edge_a", json!(id1)), ("edge_b", json!(id2))]),
            },
        });
    }
    total
}

fn polyline_total_len(pts: &[Point]) -> f64 {
    pts.windows(2).map(|w| w[0].dist(w[1])).sum()
}

/// Computes an axis-accurate spacing recommendation (`nodeSpacing` vs `rankSpacing`)
/// with a concrete minimum pixel target derived from the label/obstacle overlap.
fn spacing_hint_params(
    diagram: &Diagram,
    layout: &LayoutResult,
    el: &crate::layout::EdgeLayout,
    lr: &Rect,
    obstacle: &Rect,
) -> (&'static str, f64) {
    let horiz = diagram.direction.is_horizontal();
    let same_rank = match (layout.nodes.get(&el.from), layout.nodes.get(&el.to)) {
        (Some(a), Some(b)) => a.rank == b.rank,
        _ => false,
    };
    let overlap_w = (lr.right().min(obstacle.right()) - lr.x.max(obstacle.x)).max(0.0);
    let overlap_h = (lr.bottom().min(obstacle.bottom()) - lr.y.max(obstacle.y)).max(0.0);
    if same_rank {
        let deficit = if horiz { overlap_h } else { overlap_w } + 24.0;
        let target = ((layout.config.node_spacing + deficit) / 5.0).ceil() * 5.0;
        ("nodeSpacing", target.max(layout.config.node_spacing + 20.0))
    } else {
        let deficit = if horiz { overlap_w } else { overlap_h } + 24.0;
        let label_main = if horiz { lr.width } else { lr.height };
        let target = ((layout.config.rank_spacing + deficit) / 5.0).ceil() * 5.0;
        (
            "rankSpacing",
            target.max(label_main + 48.0).max(layout.config.rank_spacing + 20.0),
        )
    }
}

fn spacing_params_json(axis: &str, target: f64) -> Vec<(&'static str, serde_json::Value)> {
    let key = if axis == "rankSpacing" {
        "recommended_rank_spacing"
    } else {
        "recommended_node_spacing"
    };
    vec![("axis", json!(axis)), (key, json!(round2(target)))]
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
    let node_polys: Vec<(&crate::layout::NodeLayout, Vec<Point>)> = layout
        .nodes
        .values()
        .map(|nl| (nl, shape_polygon(nl.shape, &nl.rect)))
        .collect();

    for (idx, (el, lr)) in labels.iter().enumerate() {
        if diagram.edges[el.id].line == EdgeLine::Invisible {
            continue;
        }
        for (nl, poly) in &node_polys {
            if rect_intersects_polygon(lr, poly) {
                let (axis, target) = spacing_hint_params(diagram, layout, el, lr, &nl.rect);
                let mut p = spacing_params_json(axis, target);
                p.push(("edge_id", json!(el.id)));
                p.push(("target", json!(nl.id)));
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Label on edge {} overlaps node '{}'.", el.id, nl.id),
                    elements: vec![format!("edge:{}:label", el.id), nl.id.clone()],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "shorten_edge_label_or_increase_spacing".to_string(),
                        suggestion: format!(
                            "Shorten/wrap the label on '{}' -> '{}', or set `flowchart.{}` >= {}.",
                            el.from, el.to, axis, target as i64
                        ),
                        params: params(p),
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
                let (axis, target) = spacing_hint_params(diagram, layout, el, lr, olr);
                let mut p = spacing_params_json(axis, target);
                p.push(("edge_a", json!(el.id)));
                p.push(("edge_b", json!(other.id)));
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Labels on edges {} and {} overlap.", el.id, other.id),
                    elements: vec![format!("edge:{}:label", el.id), format!("edge:{}:label", other.id)],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "disambiguate_edge_labels".to_string(),
                        suggestion: format!(
                            "Shorten parallel edge labels or set `flowchart.{}` >= {}.",
                            axis, target as i64
                        ),
                        params: params(p),
                    },
                });
            }
        }
        // Label vs unrelated edges.
        for e2 in layout.edges.iter() {
            if e2.id == el.id || diagram.edges[e2.id].line == EdgeLine::Invisible {
                continue;
            }
            if let Some(hit_seg) = e2.points.windows(2).find(|w| segment_intersects_rect(w[0], w[1], lr)) {
                let seg_bbox = Rect::new(
                    hit_seg[0].x.min(hit_seg[1].x),
                    hit_seg[0].y.min(hit_seg[1].y),
                    (hit_seg[0].x - hit_seg[1].x).abs().max(2.0),
                    (hit_seg[0].y - hit_seg[1].y).abs().max(2.0),
                );
                let (axis, target) = spacing_hint_params(diagram, layout, el, lr, &seg_bbox);
                let mut p = spacing_params_json(axis, target);
                p.push(("label_edge", json!(el.id)));
                p.push(("crossing_edge", json!(e2.id)));
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Label on edge {} collides with edge {}.", el.id, e2.id),
                    elements: vec![format!("edge:{}:label", el.id), format!("edge:{}", e2.id)],
                    location: Some(lr.rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "separate_parallel_edges".to_string(),
                        suggestion: format!(
                            "Increase `flowchart.{}` to >= {} or reorder declarations so labels clear adjacent routes.",
                            axis, target as i64
                        ),
                        params: params(p),
                    },
                });
            }
        }
    }
}

fn check_edge_cluster_title_collisions(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    if layout.clusters.is_empty() {
        return;
    }
    let titles: Vec<(&str, Rect)> = layout
        .clusters
        .values()
        .filter(|cl| cl.title_text.width > 0.5)
        .map(|cl| {
            (
                cl.id.as_str(),
                Rect::new(cl.title_origin.x, cl.title_origin.y, cl.title_text.width, cl.title_text.height).expand(1.0),
            )
        })
        .collect();
    for el in &layout.edges {
        if diagram.edges[el.id].line == EdgeLine::Invisible {
            continue;
        }
        for &(cid, ref tr) in &titles {
            if el.points.windows(2).any(|w| segment_intersects_rect(w[0], w[1], tr)) {
                issues.push(LintIssue {
                    rule: "edge_cluster_title_collision".to_string(),
                    severity: Severity::Warning,
                    message: format!("Edge {} ('{}' -> '{}') passes through subgraph '{}' title.", el.id, el.from, el.to, cid),
                    elements: vec![format!("edge:{}", el.id), cid.to_string()],
                    location: Some(tr.rounded()),
                    points: vec![Point::new(round2(tr.center().x), round2(tr.center().y))],
                    fix: FixHint {
                        action: "reroute_around_cluster_title".to_string(),
                        suggestion: format!(
                            "Wrap or shorten subgraph '{cid}' title, or reorder edges entering/leaving '{cid}' so side channels avoid the centered title."
                        ),
                        params: params(vec![("edge_id", json!(el.id)), ("subgraph", json!(cid))]),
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
    let extreme = ratio > threshold || ratio < 1.0 / threshold;
    if !extreme {
        return;
    }
    let target_dir = if dir.is_horizontal() { Direction::TB } else { Direction::LR };

    // Simulate the candidate direction in-memory so linear chains never ping-pong
    // between LR -> TB -> LR.
    let mut sim = diagram.clone();
    sim.direction = target_dir;
    let sim_layout = crate::layout::layout(&sim, &crate::font::FontSet::embedded());
    let spad = sim_layout.config.diagram_padding * 2.0;
    let sw = (sim_layout.bounds.width - spad).max(1.0);
    let sh = (sim_layout.bounds.height - spad).max(1.0);
    let sim_ratio = sw / sh;
    let imbalance = |r: f64| r.max(1.0 / r);
    let sim_clears = (1.0 / threshold..=threshold).contains(&sim_ratio)
        && imbalance(sim_ratio) < imbalance(ratio) * 0.8;

    let (action, suggestion) = if sim_clears {
        (
            "change_direction".to_string(),
            format!(
                "Change header to `flowchart {}` (simulated aspect {}:1 vs current {}:1).",
                target_dir.as_str(),
                crate::geom::fmt_fixed(sim_ratio, 2),
                crate::geom::fmt_fixed(ratio, 2)
            ),
        )
    } else {
        (
            "snake_or_fold_layout".to_string(),
            format!(
                "Switching to `{}` alone yields {}:1 (still extreme); split the chain into 2-3 subgraphs with alternating orthogonal `direction` overrides (snake layout) or wrap long labels.",
                target_dir.as_str(),
                crate::geom::fmt_fixed(sim_ratio, 2)
            ),
        )
    };

    issues.push(LintIssue {
        rule: "aspect_ratio".to_string(),
        severity: Severity::Info,
        message: format!(
            "Extreme aspect ratio {}:1 ({}x{}) under `flowchart {}`.",
            crate::geom::fmt_fixed(ratio, 2),
            w as i64,
            h as i64,
            dir.as_str()
        ),
        elements: vec![],
        location: Some(Rect::new(0.0, 0.0, round2(w), round2(h))),
        points: vec![],
        fix: FixHint {
            action,
            suggestion,
            params: params(vec![
                ("aspect_ratio", json!(round2(ratio))),
                ("current_direction", json!(dir.as_str())),
                ("recommended_direction", json!(if sim_clears { target_dir.as_str() } else { "snake_subgraphs" })),
                ("simulated_direction", json!(target_dir.as_str())),
                ("simulated_aspect_ratio", json!(round2(sim_ratio))),
            ]),
        },
    });
}
