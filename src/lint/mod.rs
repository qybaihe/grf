pub mod report;

use crate::ast::{Diagram, Direction, EdgeLine};
use crate::geom::{
    collinear_overlap_length, convex_polygons_overlap, rect_intersects_polygon, round2,
    segment_intersects_polygon, segment_intersects_rect, transverse_segment_intersection, Point,
    Rect,
};
use crate::layout::LayoutResult;
use crate::lint::report::{BoundsSummary, FixHint, LintIssue, LintReport, LintSummary, Severity};
use crate::scene::Color;
use crate::shape::{shape_polygon, text_fits_shape};
use crate::sorted_map::SortedMap;
use crate::theme::{composite_over, contrast_ratio, suggest_contrast_color, NodeRole, Theme};
use std::collections::BTreeMap;

macro_rules! jv {
    ($e:expr) => {
        serde_json::Value::from($e)
    };
}

pub fn lint(diagram: &Diagram, layout: &LayoutResult) -> LintReport {
    let theme = crate::theme::resolve_theme(
        diagram.config.theme.as_deref(),
        &diagram.config.theme_variables,
        None,
    );
    lint_with_theme(diagram, layout, &theme)
}

pub fn lint_with_theme(diagram: &Diagram, layout: &LayoutResult, theme: &Theme) -> LintReport {
    let mut issues = Vec::new();

    check_node_overlaps(layout, &mut issues);
    check_text_overflow(layout, &mut issues);
    let total_crossings = check_edge_crossings(diagram, layout, &mut issues);
    check_edge_node_collisions(diagram, layout, &mut issues);
    check_edge_label_overlaps(diagram, layout, &mut issues);
    check_edge_cluster_title_collisions(diagram, layout, &mut issues);
    check_subgraphs(diagram, layout, &mut issues);
    check_aspect_ratio(diagram, layout, &mut issues);
    check_awkward_line_breaks(diagram, layout, &mut issues);
    check_disconnected_components_and_void(diagram, layout, &mut issues);
    check_excessive_spacing(diagram, layout, &mut issues);
    check_deep_chain_ranks(layout, &mut issues);
    check_low_contrast(diagram, layout, theme, &mut issues);

    // Deterministic ordering: severity (error > warning > info), then rule code, then element IDs.
    crate::geom::compact_sort(&mut issues, |a, b| {
        b.severity
            .cmp(&a.severity)
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.elements.cmp(&b.elements))
            .then_with(|| a.message.cmp(&b.message))
    });

    let errors = issues
        .iter()
        .filter(|i| i.severity == Severity::Error)
        .count();
    let warnings = issues
        .iter()
        .filter(|i| i.severity == Severity::Warning)
        .count();
    let infos = issues
        .iter()
        .filter(|i| i.severity == Severity::Info)
        .count();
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

#[inline(never)]
fn params(pairs: Vec<(&str, serde_json::Value)>) -> BTreeMap<String, serde_json::Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[inline(never)]
fn check_node_overlaps(layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    let nodes: Vec<_> = layout.nodes.values().collect();
    let polys: Vec<Vec<Point>> = nodes
        .iter()
        .map(|n| shape_polygon(n.shape, &n.rect))
        .collect();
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
                    points: vec![Point::new(
                        round2(inter.center().x),
                        round2(inter.center().y),
                    )],
                    fix: FixHint {
                        action: if same_rank {
                            "increase_node_spacing"
                        } else {
                            "increase_rank_spacing"
                        }
                        .to_string(),
                        suggestion,
                        params: params(vec![
                            ("same_rank", jv!(same_rank)),
                            ("bbox_overlap_area", jv!(round2(area))),
                        ]),
                    },
                });
            }
        }
    }
}

#[inline(never)]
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
                        ("text_width", jv!(round2(nl.text.width))),
                        ("text_height", jv!(round2(nl.text.height))),
                        ("shape", jv!(nl.shape.as_str())),
                    ]),
                },
            });
        }
    }
}

#[inline(never)]
fn check_edge_node_collisions(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    let nodes: Vec<_> = layout.nodes.values().collect();
    let polys: Vec<Vec<Point>> = nodes
        .iter()
        .map(|n| shape_polygon(n.shape, &n.rect))
        .collect();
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
                if seg_max_x < bbox.x
                    || seg_min_x > bbox.right()
                    || seg_max_y < bbox.y
                    || seg_min_y > bbox.bottom()
                {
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
                                ("edge_id", jv!(el.id)),
                                ("obstacle_node", jv!(nl.id.as_str())),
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

#[inline(never)]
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
                    if let Some((p, t1, t2)) =
                        transverse_segment_intersection(w1[0], w1[1], w2[0], w2[1])
                    {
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
                                let d1 = (polyline_total_len(&e1.points)
                                    - arc_distance_to(&e1.points, si1, t1))
                                .abs();
                                let d2 = if e2_from_start {
                                    arc_distance_to(&e2.points, si2, t2)
                                } else {
                                    (polyline_total_len(&e2.points)
                                        - arc_distance_to(&e2.points, si2, t2))
                                    .abs()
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
                crate::geom::compact_sort(&mut pts, |a, b| {
                    a.x.total_cmp(&b.x).then_with(|| a.y.total_cmp(&b.y))
                });
                total += pts.len();
                pair_hits.push((e1.id, e2.id, pts));
            } else if has_collinear_overlap {
                overlap_pairs.push((e1.id, e2.id));
            }
        }
    }

    let ortho = if diagram.direction.is_horizontal() {
        "TB"
    } else {
        "LR"
    };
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
                    ("edge_a", jv!(id1)),
                    ("edge_b", jv!(id2)),
                    ("orthogonal_direction", jv!(ortho)),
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
                params: params(vec![("edge_a", jv!(id1)), ("edge_b", jv!(id2))]),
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
#[inline(never)]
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
            target
                .max(label_main + 48.0)
                .max(layout.config.rank_spacing + 20.0),
        )
    }
}

fn spacing_params_json(axis: &str, target: f64) -> Vec<(&'static str, serde_json::Value)> {
    let key = if axis == "rankSpacing" {
        "recommended_rank_spacing"
    } else {
        "recommended_node_spacing"
    };
    vec![("axis", jv!(axis)), (key, jv!(round2(target)))]
}

#[inline(never)]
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
                p.push(("edge_id", jv!(el.id)));
                p.push(("target", jv!(nl.id.as_str())));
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
            let tr = Rect::new(
                cl.title_origin.x,
                cl.title_origin.y,
                cl.title_text.width,
                cl.title_text.height,
            );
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
                        params: params(vec![("edge_id", jv!(el.id))]),
                    },
                });
            }
        }
        for (other, olr) in &labels[idx + 1..] {
            if lr.intersects(olr) {
                let (axis, target) = spacing_hint_params(diagram, layout, el, lr, olr);
                let mut p = spacing_params_json(axis, target);
                p.push(("edge_a", jv!(el.id)));
                p.push(("edge_b", jv!(other.id)));
                issues.push(LintIssue {
                    rule: "edge_label_overlap".to_string(),
                    severity: Severity::Warning,
                    message: format!("Labels on edges {} and {} overlap.", el.id, other.id),
                    elements: vec![
                        format!("edge:{}:label", el.id),
                        format!("edge:{}:label", other.id),
                    ],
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
            if let Some(hit_seg) = e2
                .points
                .windows(2)
                .find(|w| segment_intersects_rect(w[0], w[1], lr))
            {
                let seg_bbox = Rect::new(
                    hit_seg[0].x.min(hit_seg[1].x),
                    hit_seg[0].y.min(hit_seg[1].y),
                    (hit_seg[0].x - hit_seg[1].x).abs().max(2.0),
                    (hit_seg[0].y - hit_seg[1].y).abs().max(2.0),
                );
                let (axis, target) = spacing_hint_params(diagram, layout, el, lr, &seg_bbox);
                let mut p = spacing_params_json(axis, target);
                p.push(("label_edge", jv!(el.id)));
                p.push(("crossing_edge", jv!(e2.id)));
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

#[inline(never)]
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
                Rect::new(
                    cl.title_origin.x,
                    cl.title_origin.y,
                    cl.title_text.width,
                    cl.title_text.height,
                )
                .expand(1.0),
            )
        })
        .collect();
    for el in &layout.edges {
        if diagram.edges[el.id].line == EdgeLine::Invisible {
            continue;
        }
        for &(cid, ref tr) in &titles {
            if el
                .points
                .windows(2)
                .any(|w| segment_intersects_rect(w[0], w[1], tr))
            {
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
                        params: params(vec![("edge_id", jv!(el.id)), ("subgraph", jv!(cid))]),
                    },
                });
            }
        }
    }
}

#[inline(never)]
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
                message: format!(
                    "Subgraph '{}' title extends outside its cluster bounds.",
                    sg.id
                ),
                elements: vec![sg.id.clone()],
                location: Some(title_rect.rounded()),
                points: vec![],
                fix: FixHint {
                    action: "shorten_subgraph_title".to_string(),
                    suggestion: format!(
                        "Shorten title of subgraph '{}' or widen its contents.",
                        sg.id
                    ),
                    params: params(vec![]),
                },
            });
        } else if cl.title_text.width > 240.0 && cl.title_text.width > cl.children_rect.width * 1.8
        {
            issues.push(LintIssue {
                rule: "subgraph_overlap".to_string(),
                severity: Severity::Info,
                message: format!(
                    "Subgraph '{}' title ({} px) stretches its cluster much wider than its contents ({} px).",
                    sg.id,
                    cl.title_text.width as i64,
                    cl.children_rect.width as i64
                ),
                elements: vec![sg.id.clone()],
                location: Some(title_rect.rounded()),
                points: vec![],
                fix: FixHint {
                    action: "shorten_subgraph_title".to_string(),
                    suggestion: format!("Insert `<br/>` in subgraph '{}' title to wrap it onto 2-3 compact lines.", sg.id),
                    params: params(vec![
                        ("title_width", jv!(round2(cl.title_text.width))),
                        ("children_width", jv!(round2(cl.children_rect.width))),
                    ]),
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
                        message: format!(
                            "Node '{}' lies outside its parent subgraph '{}'.",
                            nl.id, sg.id
                        ),
                        elements: vec![sg.id.clone(), nl.id.clone()],
                        location: Some(nl.rect.rounded()),
                        points: vec![],
                        fix: FixHint {
                            action: "expand_cluster_padding".to_string(),
                            suggestion: format!(
                                "Ensure '{}' is declared inside subgraph '{}' before `end`.",
                                nl.id, sg.id
                            ),
                            params: params(vec![]),
                        },
                    });
                }
                if title_rect.intersects(&nl.rect) {
                    issues.push(LintIssue {
                        rule: "subgraph_overlap".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Subgraph '{}' title overlaps child node '{}'.",
                            sg.id, nl.id
                        ),
                        elements: vec![sg.id.clone(), nl.id.clone()],
                        location: Some(title_rect.rounded()),
                        points: vec![],
                        fix: FixHint {
                            action: "increase_title_clearance".to_string(),
                            suggestion: format!(
                                "Increase top padding or shorten subgraph '{}' title.",
                                sg.id
                            ),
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
                            message: format!(
                                "Nested subgraph '{}' extends outside parent '{}'.",
                                child.id, sg.id
                            ),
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
                            message: format!(
                                "Subgraph '{}' title overlaps nested subgraph '{}'.",
                                sg.id, child.id
                            ),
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

#[inline(never)]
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
    let target_dir = if dir.is_horizontal() {
        Direction::TB
    } else {
        Direction::LR
    };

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
                ("aspect_ratio", jv!(round2(ratio))),
                ("current_direction", jv!(dir.as_str())),
                (
                    "recommended_direction",
                    jv!(if sim_clears {
                        target_dir.as_str()
                    } else {
                        "snake_subgraphs"
                    }),
                ),
                ("simulated_direction", jv!(target_dir.as_str())),
                ("simulated_aspect_ratio", jv!(round2(sim_ratio))),
            ]),
        },
    });
}

/// Detects automatic line wraps that split an unbroken ASCII word, number, URL,
/// or identifier mid-token instead of breaking at whitespace or `/`, `-`, `_`.
#[inline(never)]
fn check_awkward_line_breaks(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    for node in &diagram.nodes {
        let Some(nl) = layout.nodes.get(&node.id) else {
            continue;
        };
        if nl.text.lines.len() <= 1 || !node.label.is_ascii() {
            continue;
        }
        let orig: Vec<char> = node.label.chars().collect();
        let mut idx = 0usize;
        for (li, line) in nl.text.lines.iter().enumerate() {
            for ch in line.text.chars() {
                if ch.is_whitespace() {
                    continue;
                }
                while idx < orig.len() && orig[idx].is_whitespace() {
                    idx += 1;
                }
                if idx < orig.len() && orig[idx] == ch {
                    idx += 1;
                }
            }
            if li + 1 >= nl.text.lines.len() || idx == 0 || idx >= orig.len() {
                continue;
            }
            if orig[idx].is_whitespace() {
                while idx < orig.len() && orig[idx].is_whitespace() {
                    idx += 1;
                }
                continue;
            }
            let prev = orig[idx - 1];
            let next = orig[idx];
            if prev.is_ascii_alphanumeric() && next.is_ascii_alphanumeric() {
                issues.push(LintIssue {
                    rule: "awkward_line_break".to_string(),
                    severity: Severity::Info,
                    message: format!(
                        "Node '{}' auto-wraps mid-token between '{}' and '{}' (line {} -> {}).",
                        node.id,
                        prev,
                        next,
                        li + 1,
                        li + 2
                    ),
                    elements: vec![node.id.clone()],
                    location: Some(Rect::new(nl.text_origin.x, nl.text_origin.y, nl.text.width, nl.text.height).rounded()),
                    points: vec![],
                    fix: FixHint {
                        action: "wrap_at_token_boundary".to_string(),
                        suggestion: format!(
                            "Insert `<br/>` in '{}' at word spaces or URL/identifier delimiters (`/`, `-`, `_`) instead of splitting mid-token.",
                            node.id
                        ),
                        params: params(vec![
                            ("node", jv!(node.id.as_str())),
                            ("line_index", jv!(li)),
                            ("split_before", jv!(next.to_string())),
                        ]),
                    },
                });
                break;
            }
        }
    }
}

/// Reports disconnected island components and dead canvas voids caused by a
/// small island sitting beside a much deeper main flow.
#[inline(never)]
fn check_disconnected_components_and_void(
    diagram: &Diagram,
    layout: &LayoutResult,
    issues: &mut Vec<LintIssue>,
) {
    let n = diagram.nodes.len();
    if n < 4 {
        return;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            r = p[r];
        }
        let mut cur = x;
        while p[cur] != cur {
            let next = p[cur];
            p[cur] = r;
            cur = next;
        }
        r
    }
    let idx_of: SortedMap<&str, usize> = diagram
        .nodes
        .iter()
        .enumerate()
        .map(|(i, nd)| (nd.id.as_str(), i))
        .collect();
    let mut sg_members: SortedMap<&str, Vec<usize>> = SortedMap::new();
    for (i, nd) in diagram.nodes.iter().enumerate() {
        if let Some(p) = &nd.parent {
            sg_members.entry(p.as_str()).or_default().push(i);
        }
    }
    let endpoint_nodes = |id: &str, sg_members: &SortedMap<&str, Vec<usize>>| -> Vec<usize> {
        if let Some(&i) = idx_of.get(id) {
            vec![i]
        } else {
            sg_members.get(id).cloned().unwrap_or_default()
        }
    };
    for e in &diagram.edges {
        let us = endpoint_nodes(&e.from, &sg_members);
        let vs = endpoint_nodes(&e.to, &sg_members);
        for group in [&us, &vs] {
            if let Some((&first, rest)) = group.split_first() {
                let rf = find(&mut parent, first);
                for &w in rest {
                    let rw = find(&mut parent, w);
                    if rf != rw {
                        parent[rw] = rf;
                    }
                }
            }
        }
        if let (Some(&u), Some(&v)) = (us.first(), vs.first()) {
            let ru = find(&mut parent, u);
            let rv = find(&mut parent, v);
            if ru != rv {
                parent[rv] = ru;
            }
        }
    }
    let mut groups: SortedMap<usize, (Vec<String>, Rect)> = SortedMap::new();
    for (i, nd) in diagram.nodes.iter().enumerate() {
        let r = find(&mut parent, i);
        let nl = &layout.nodes[&nd.id];
        let entry = groups.entry(r).or_insert_with(|| (Vec::new(), nl.rect));
        entry.0.push(nd.id.clone());
        entry.1 = entry.1.union(&nl.rect);
    }
    if groups.len() <= 1 {
        return;
    }
    let mut comps: Vec<(Vec<String>, Rect)> = groups.into_values().collect();
    crate::geom::compact_sort(&mut comps, |a, b| {
        b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0))
    });
    let max_count = comps[0].0.len();
    let has_island = comps[1..]
        .iter()
        .any(|(ids, _)| ids.len() <= 3 || ids.len() * 3 <= max_count);
    if !has_island {
        return;
    }
    let pad = layout.config.diagram_padding * 2.0;
    let canvas_area = (layout.bounds.width - pad).max(1.0) * (layout.bounds.height - pad).max(1.0);
    let bbox_sum: f64 = comps.iter().map(|(_, r)| r.width * r.height).sum();
    let fill_ratio = bbox_sum / canvas_area;
    let node_area: f64 = layout
        .nodes
        .values()
        .map(|nl| nl.rect.width * nl.rect.height)
        .sum();
    let node_fill = node_area / canvas_area;
    if fill_ratio >= 0.85 || node_fill >= 0.45 {
        return;
    }
    let sizes: Vec<usize> = comps.iter().map(|(ids, _)| ids.len()).collect();
    issues.push(LintIssue {
        rule: "disconnected_components".to_string(),
        severity: Severity::Info,
        message: format!(
            "Diagram has {} disconnected components (node counts {}); component bbox fill is {}%.",
            comps.len(),
            sizes.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "),
            crate::geom::fmt_fixed(fill_ratio * 100.0, 1)
        ),
        elements: comps[1..].iter().flat_map(|(ids, _)| ids.iter().cloned()).collect(),
        location: None,
        points: vec![],
        fix: FixHint {
            action: "group_or_connect_islands".to_string(),
            suggestion: "Place small disconnected islands in a compact subgraph beside shallow ranks, or connect them if a dependency exists.".to_string(),
            params: params(vec![
                ("component_count", jv!(comps.len())),
                ("component_sizes", jv!(sizes)),
                ("bbox_fill_ratio", jv!(round2(fill_ratio))),
                ("node_fill_ratio", jv!(round2(node_fill))),
            ]),
        },
    });

    let horiz = diagram.direction.is_horizontal();
    let main_span = |r: &Rect| if horiz { r.width } else { r.height };
    let cross_interval = |r: &Rect| {
        if horiz {
            (r.y, r.bottom())
        } else {
            (r.x, r.right())
        }
    };
    let max_span = main_span(&comps[0].1).max(1.0);
    let (mc0, mc1) = cross_interval(&comps[0].1);
    let void_island = comps[1..].iter().any(|(_, r)| {
        let (ic0, ic1) = cross_interval(r);
        main_span(r) < max_span * 0.75 && (ic1 < mc0 || ic0 > mc1)
    });
    if node_fill < 0.45 && void_island {
        issues.push(LintIssue {
            rule: "canvas_void".to_string(),
            severity: Severity::Info,
            message: format!(
                "Dead canvas void: disconnected island sits beside the main flow, leaving {}% of the canvas outside node shapes.",
                crate::geom::fmt_fixed((1.0 - node_fill) * 100.0, 1)
            ),
            elements: comps[1..].iter().flat_map(|(ids, _)| ids.iter().cloned()).collect(),
            location: Some(Rect::new(0.0, 0.0, layout.bounds.width, layout.bounds.height).rounded()),
            points: vec![],
            fix: FixHint {
                action: "compact_island_alignment".to_string(),
                suggestion: "Reorder branch declarations or wrap wide node labels so the deep branch sits directly under/beside the disconnected island.".to_string(),
                params: params(vec![
                    ("bbox_fill_ratio", jv!(round2(fill_ratio))),
                    ("node_fill_ratio", jv!(round2(node_fill))),
                    ("void_ratio", jv!(round2(1.0 - node_fill))),
                ]),
            },
        });
    }
}

/// Flags bloated `%%{init}%%` node/rank spacing when nothing collides to justify it.
#[inline(never)]
fn check_excessive_spacing(diagram: &Diagram, layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    if layout.nodes.len() < 3 {
        return;
    }
    let ns = layout.config.node_spacing;
    let rs = layout.config.rank_spacing;
    if ns <= 140.0 && rs <= 140.0 {
        return;
    }
    if issues.iter().any(|i| {
        matches!(
            i.rule.as_str(),
            "node_overlap" | "edge_label_overlap" | "edge_node_collision" | "subgraph_overlap"
        )
    }) {
        return;
    }
    // Long edge labels legitimately require wider rank/node corridors.
    let horiz = diagram.direction.is_horizontal();
    let max_lbl_main = layout
        .edges
        .iter()
        .filter_map(|e| e.label.as_ref())
        .map(|tl| if horiz { tl.width } else { tl.height })
        .fold(0.0f64, f64::max);
    let max_lbl_cross = layout
        .edges
        .iter()
        .filter_map(|e| e.label.as_ref())
        .map(|tl| if horiz { tl.height } else { tl.width })
        .fold(0.0f64, f64::max);
    if rs <= (max_lbl_main * 1.5 + 70.0).max(140.0) && ns <= (max_lbl_cross * 1.5 + 70.0).max(140.0)
    {
        return;
    }
    let severe = ns > 200.0 || rs > 180.0;
    issues.push(LintIssue {
        rule: "excessive_spacing".to_string(),
        severity: if severe { Severity::Warning } else { Severity::Info },
        message: format!(
            "Oversized spacing (`nodeSpacing`: {}, `rankSpacing`: {}) inflates canvas whitespace without collisions.",
            ns as i64,
            rs as i64
        ),
        elements: vec![],
        location: None,
        points: vec![],
        fix: FixHint {
            action: "reset_excessive_spacing".to_string(),
            suggestion: "Remove the `%%{init}%%` `nodeSpacing`/`rankSpacing` overrides or clamp them near defaults (`nodeSpacing`: 50, `rankSpacing`: 55).".to_string(),
            params: params(vec![
                ("current_node_spacing", jv!(round2(ns))),
                ("current_rank_spacing", jv!(round2(rs))),
                ("recommended_node_spacing", jv!(50)),
                ("recommended_rank_spacing", jv!(55)),
            ]),
        },
    });
}

/// Flags long skinny unfolded chains (many ranks with <= 2 nodes/rank) that sit
/// below the extreme aspect-ratio threshold yet waste vertical/horizontal space.
#[inline(never)]
fn check_deep_chain_ranks(layout: &LayoutResult, issues: &mut Vec<LintIssue>) {
    if layout.nodes.len() < 8 || !layout.clusters.is_empty() {
        return;
    }
    let max_rank = layout.nodes.values().map(|nl| nl.rank).max().unwrap_or(0) + 1;
    let avg_per_rank = layout.nodes.len() as f64 / max_rank as f64;
    if max_rank < 8 || avg_per_rank > 2.0 {
        return;
    }
    let pad = layout.config.diagram_padding * 2.0;
    let w = (layout.bounds.width - pad).max(1.0);
    let h = (layout.bounds.height - pad).max(1.0);
    let ratio = w / h;
    let extremity = ratio.max(1.0 / ratio);
    if extremity <= 2.2 {
        return;
    }
    issues.push(LintIssue {
        rule: "deep_chain_ranks".to_string(),
        severity: Severity::Info,
        message: format!(
            "Deep chain: {} ranks with {} nodes/rank (aspect {}:1).",
            max_rank,
            crate::geom::fmt_fixed(avg_per_rank, 1),
            crate::geom::fmt_fixed(ratio, 2)
        ),
        elements: vec![],
        location: None,
        points: vec![],
        fix: FixHint {
            action: "fold_deep_chain".to_string(),
            suggestion: "Fold the chain into 2-3 orthogonal subgraph stages (snake layout), or reduce `flowchart.rankSpacing` (e.g. 32-40) if vertical height dominates.".to_string(),
            params: params(vec![
                ("rank_count", jv!(max_rank)),
                ("avg_nodes_per_rank", jv!(round2(avg_per_rank))),
                ("recommended_rank_spacing", jv!(36)),
            ]),
        },
    });
}

/// Flags WCAG 2.x AA contrast failures on rendered text (< 4.5:1) and node/edge
/// strokes (< 3.0:1), evaluating the active theme plus inline `style`/`classDef`/
/// `linkStyle` overrides with the exact compositing used by the scene builder.
#[inline(never)]
fn check_low_contrast(
    diagram: &Diagram,
    layout: &LayoutResult,
    theme: &Theme,
    issues: &mut Vec<LintIssue>,
) {
    let canvas = composite_over(theme.background, Color::rgb(255, 255, 255));
    let recommended = if theme.is_dark() {
        "zinc-dark"
    } else {
        "editorial"
    };

    // Effective cluster fills (outermost first so nested translucent fills composite correctly).
    let depth_of = |id: &str| -> usize {
        let mut d = 0;
        let mut cur = layout.clusters.get(id).and_then(|c| c.scope.as_deref());
        while let Some(p) = cur {
            d += 1;
            cur = layout.clusters.get(p).and_then(|c| c.scope.as_deref());
        }
        d
    };
    let mut clusters: Vec<_> = layout.clusters.values().collect();
    crate::geom::compact_sort(&mut clusters, |a, b| {
        (depth_of(&a.id), &a.id).cmp(&(depth_of(&b.id), &b.id))
    });
    let mut cluster_bg: BTreeMap<&str, Color> = BTreeMap::new();
    for cl in &clusters {
        let parent_bg = cl
            .scope
            .as_deref()
            .and_then(|p| cluster_bg.get(p).copied())
            .unwrap_or(canvas);
        let style = diagram.subgraph_style(&cl.id);
        let raw_fill = style
            .fill
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.cluster_fill);
        let eff_fill = if theme.cluster_dots.is_some() {
            parent_bg
        } else {
            composite_over(raw_fill, parent_bg)
        };
        cluster_bg.insert(cl.id.as_str(), eff_fill);

        if !cl.title.trim().is_empty()
            && cl
                .title_text
                .lines
                .iter()
                .any(|l| !l.text.trim().is_empty())
        {
            let text_color = style
                .color
                .as_deref()
                .and_then(Color::parse)
                .unwrap_or(theme.cluster_text);
            let title_bg = if theme.cluster_title_halo {
                let a = if theme.cluster_header_left { 242 } else { 225 };
                composite_over(Color::rgba(canvas.r, canvas.g, canvas.b, a), eff_fill)
            } else {
                eff_fill
            };
            let loc = Rect::new(
                cl.title_origin.x,
                cl.title_origin.y,
                cl.title_text.width,
                cl.title_text.height,
            );
            push_contrast_issue(
                issues,
                "subgraph_title",
                "color",
                &format!("{}:title", cl.id),
                &format!("Subgraph '{}' title", cl.id),
                text_color,
                title_bg,
                4.5,
                recommended,
                loc,
            );
        }
    }

    let has_text =
        |tl: &crate::font::TextLayout| tl.lines.iter().any(|l| !l.text.trim().is_empty());

    for node in &diagram.nodes {
        let Some(nl) = layout.nodes.get(&node.id) else {
            continue;
        };
        let role = diagram
            .node_classes
            .get(&node.id)
            .and_then(|cs| cs.iter().find_map(|c| NodeRole::from_class(c)))
            .unwrap_or_else(|| NodeRole::for_shape(node.shape));
        let rc = theme.node_colors(role);
        let style = diagram.node_style(&node.id);
        let parent_bg = node
            .parent
            .as_deref()
            .and_then(|p| cluster_bg.get(p).copied())
            .unwrap_or(canvas);
        let raw_fill = style
            .fill
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(rc.fill);
        let eff_fill = composite_over(raw_fill, parent_bg);

        if has_text(&nl.text) {
            let text_color = style
                .color
                .as_deref()
                .and_then(Color::parse)
                .unwrap_or(rc.text);
            let loc = Rect::new(
                nl.text_origin.x,
                nl.text_origin.y,
                nl.text.width,
                nl.text.height,
            );
            push_contrast_issue(
                issues,
                "node_label",
                "color",
                &node.id,
                &format!("Node '{}' label", node.id),
                text_color,
                eff_fill,
                4.5,
                recommended,
                loc,
            );
        }

        let stroke = style
            .stroke
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(rc.stroke);
        if stroke.a > 0 && style.stroke_width != Some(0.0) {
            let r_canvas = contrast_ratio(stroke, canvas);
            let r_fill = contrast_ratio(stroke, eff_fill);
            let ratio = r_canvas.max(r_fill);
            if ratio < 3.0 {
                let against = if r_canvas >= r_fill { canvas } else { eff_fill };
                let mut suggested = suggest_contrast_color(stroke, against, 3.0);
                let other = if r_canvas >= r_fill { eff_fill } else { canvas };
                if contrast_ratio(suggested, other) < 3.0 {
                    let alt = suggest_contrast_color(stroke, other, 3.0);
                    if contrast_ratio(alt, against) >= 3.0 {
                        suggested = alt;
                    }
                }
                push_contrast_issue_with_suggestion(
                    issues,
                    "node_border",
                    "stroke",
                    &node.id,
                    &format!("Node '{}' border", node.id),
                    stroke,
                    against,
                    ratio,
                    3.0,
                    suggested,
                    recommended,
                    nl.rect,
                );
            }
        }
    }

    for el in &layout.edges {
        let Some(edge) = diagram.edges.get(el.id) else {
            continue;
        };
        if edge.line == EdgeLine::Invisible {
            continue;
        }
        let style = diagram
            .edge_styles
            .get(&edge.id)
            .cloned()
            .unwrap_or_default();
        let mut stroke = style
            .stroke
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.edge_stroke);
        if let Some((_, extra)) = style.extra.iter().find(|(k, _)| k == "stroke") {
            if let Some(c) = Color::parse(extra) {
                stroke = c;
            }
        }
        let connector_fg = theme.arrow_color.filter(|c| c.a > 0).unwrap_or(stroke);
        if stroke.a > 0 && style.stroke_width != Some(0.0) {
            let loc = el
                .points
                .first()
                .map(|p| Rect::new(p.x - 2.0, p.y - 2.0, 4.0, 4.0))
                .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0));
            let edge_el = format!("edge:{}", el.id);
            push_contrast_issue(
                issues,
                "connector",
                "stroke",
                &edge_el,
                &format!("Connector '{}' -> '{}'", el.from, el.to),
                connector_fg,
                canvas,
                3.0,
                recommended,
                loc,
            );
        }

        if let (Some(tl), Some(lr)) = (&el.label, el.label_rect) {
            if has_text(tl) {
                let text_color = style
                    .color
                    .as_deref()
                    .and_then(Color::parse)
                    .unwrap_or(theme.edge_text);
                let raw_bg = style
                    .fill
                    .as_deref()
                    .and_then(Color::parse)
                    .unwrap_or(theme.label_background);
                let eff_bg = if raw_bg.a == 0 {
                    canvas
                } else {
                    composite_over(raw_bg, canvas)
                };
                let r_bg = contrast_ratio(text_color, eff_bg);
                let r_canvas = contrast_ratio(text_color, canvas);
                let (ratio, against) = if r_bg <= r_canvas {
                    (r_bg, eff_bg)
                } else {
                    (r_canvas, canvas)
                };
                if ratio < 4.5 {
                    let edge_el = format!("edge:{}:label", el.id);
                    push_contrast_issue_with_suggestion(
                        issues,
                        "edge_label",
                        "color",
                        &edge_el,
                        &format!("Label on edge '{}' -> '{}'", el.from, el.to),
                        text_color,
                        against,
                        ratio,
                        4.5,
                        suggest_contrast_color(text_color, against, 4.5),
                        recommended,
                        lr,
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_contrast_issue(
    issues: &mut Vec<LintIssue>,
    element_kind: &str,
    property: &str,
    element_id: &str,
    label: &str,
    fg: Color,
    bg: Color,
    required: f64,
    recommended: &str,
    loc: Rect,
) {
    let ratio = contrast_ratio(fg, bg);
    if ratio < required {
        let suggested = suggest_contrast_color(fg, bg, required);
        push_contrast_issue_with_suggestion(
            issues,
            element_kind,
            property,
            element_id,
            label,
            fg,
            bg,
            ratio,
            required,
            suggested,
            recommended,
            loc,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn push_contrast_issue_with_suggestion(
    issues: &mut Vec<LintIssue>,
    element_kind: &str,
    property: &str,
    element_id: &str,
    label: &str,
    fg: Color,
    bg: Color,
    ratio: f64,
    required: f64,
    suggested: Color,
    recommended: &str,
    loc: Rect,
) {
    let req_str = crate::geom::fmt_fixed(required, 1);
    issues.push(LintIssue {
        rule: "low_contrast".to_string(),
        severity: Severity::Warning,
        message: format!(
            "{label} has low contrast {}:1 (< {req_str}:1 WCAG AA) between {} and {}.",
            crate::geom::fmt_fixed(ratio, 2),
            fg.to_css(),
            bg.to_css()
        ),
        elements: vec![element_id.to_string()],
        location: Some(loc.rounded()),
        points: vec![],
        fix: FixHint {
            action: "adjust_theme_contrast".to_string(),
            suggestion: format!(
                "Set `{property}: {}` on '{element_id}' to reach >= {req_str}:1 contrast against {}, or switch to a WCAG AA theme such as `{recommended}`.",
                suggested.to_css(),
                bg.to_css()
            ),
            params: params(vec![
                ("actual_ratio", jv!(round2(ratio))),
                ("required_ratio", jv!(required)),
                ("element", jv!(element_kind)),
                ("element_id", jv!(element_id)),
                ("property", jv!(property)),
                ("foreground", jv!(fg.to_css())),
                ("background", jv!(bg.to_css())),
                ("suggested_color", jv!(suggested.to_css())),
                ("recommended_theme", jv!(recommended)),
            ]),
        },
    });
}
