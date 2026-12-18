use crate::ast::Direction;
use crate::font::TextLayout;
use crate::geom::{ray_polygon_intersection, segment_intersects_rect, Point, Rect, Size};
use crate::layout::order::LayeredGraph;
use crate::layout::{
    upstream_downstream_faces, ClusterLayout, EdgeLayout, LayoutEngine, LocalEdgeGeom, NodeLayout,
    Participant,
};
use crate::shape::boundary_port;
use std::collections::BTreeMap;

struct EdgePlan {
    edge_id: usize,
    k: usize,
    pf: Participant,
    pt: Participant,
    a: usize,
    b: usize,
    ra: usize,
    dummies: Vec<(usize, Point)>,
    out_offset: f64,
    in_offset: f64,
    start: Point,
    end: Point,
}

struct GapRun {
    edge_k: usize,
    leg: usize,
    lo: f64,
    hi: f64,
    preferred: isize,
    port_mag: f64,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn route_local_edges(
    engine: &LayoutEngine<'_>,
    scope: Option<usize>,
    dir: Direction,
    participants: &[Participant],
    boxes: &BTreeMap<usize, Rect>,
    layered: &LayeredGraph,
    dummy_pts: &BTreeMap<usize, Point>,
    edge_ids: &[usize],
    reversed: &[bool],
    self_loops: &[(usize, Participant, Participant)],
    gaps: &[f64],
    scope_size: Size,
) -> Vec<LocalEdgeGeom> {
    let d = dir.normalized();
    let horiz = d.is_horizontal();
    let cross_of = |p: Point| if horiz { p.y } else { p.x };
    let main_of = |p: Point| if horiz { p.x } else { p.y };
    let make = |cross: f64, main: f64| {
        if horiz {
            Point::new(main, cross)
        } else {
            Point::new(cross, main)
        }
    };

    let mut plans = Vec::with_capacity(edge_ids.len());
    for (k, &edge_id) in edge_ids.iter().enumerate() {
        let edge = &engine.diagram.edges[edge_id];
        let pf = engine.participant_in(scope, &edge.from).unwrap();
        let pt = engine.participant_in(scope, &edge.to).unwrap();
        let u = participants.iter().position(|&p| p == pf).unwrap();
        let v = participants.iter().position(|&p| p == pt).unwrap();
        let rev = reversed[k];
        let (a, b) = if rev { (v, u) } else { (u, v) };
        let mut dummies: Vec<(usize, Point)> = dummy_pts
            .iter()
            .filter(|(&vid, _)| layered.dummy_of[vid] == Some(k))
            .map(|(&vid, &pt)| (layered.rank_of[vid], pt))
            .collect();
        dummies.sort_by_key(|&(r, _)| r);
        plans.push(EdgePlan {
            edge_id,
            k,
            pf,
            pt,
            a,
            b,
            ra: layered.rank_of[a],
            dummies,
            out_offset: 0.0,
            in_offset: 0.0,
            start: Point::default(),
            end: Point::default(),
        });
    }

    // Spread ports across each participant's upstream/downstream face in planar order.
    for v in 0..participants.len() {
        if participants[v] == Participant::SelfBorder {
            continue;
        }
        let c_cross = cross_of(boxes[&v].center());
        let half_cross = if horiz { boxes[&v].height } else { boxes[&v].width } * 0.5;
        let max_spread = (half_cross - 8.0).clamp(0.0, 36.0);

        for outgoing in [true, false] {
            let mut left = Vec::new();
            let mut right = Vec::new();
            let mut center = Vec::new();
            for (pi, plan) in plans.iter().enumerate() {
                let is_endpoint = if outgoing { plan.a == v } else { plan.b == v };
                if !is_endpoint {
                    continue;
                }
                let neighbor_cross = if outgoing {
                    plan.dummies.first().map(|&(_, p)| cross_of(p)).unwrap_or_else(|| cross_of(boxes[&plan.b].center()))
                } else {
                    plan.dummies.last().map(|&(_, p)| cross_of(p)).unwrap_or_else(|| cross_of(boxes[&plan.a].center()))
                };
                if neighbor_cross < c_cross - 6.0 {
                    left.push((pi, neighbor_cross));
                } else if neighbor_cross > c_cross + 6.0 {
                    right.push((pi, neighbor_cross));
                } else {
                    center.push((pi, neighbor_cross));
                }
            }
            // Natural planar order: closest-to-center neighbor gets innermost port.
            left.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            right.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            center.sort_by(|a, b| {
                let key_for = |pi: usize| {
                    let plan = &plans[pi];
                    let neighbor = if outgoing { participants[plan.b] } else { participants[plan.a] };
                    if matches!(participants[v], Participant::Cluster(_)) {
                        cluster_target_key(engine, scope, participants[v], plan.k, edge_ids, !outgoing)
                    } else {
                        cluster_target_key(engine, scope, neighbor, plan.k, edge_ids, outgoing)
                    }
                };
                let ia = key_for(a.0);
                let ib = key_for(b.0);
                ia.total_cmp(&ib)
                    .then_with(|| a.1.total_cmp(&b.1))
                    .then_with(|| a.0.cmp(&b.0))
            });
            for (group, sign) in [(&left, -1.0), (&right, 1.0)] {
                let count = group.len();
                if count == 0 || max_spread < 2.0 {
                    continue;
                }
                let step = (max_spread / count as f64).min(9.0);
                for (rank_i, &(pi, _)) in group.iter().enumerate() {
                    let off = sign * step * (rank_i as f64 + 0.6);
                    if outgoing {
                        plans[pi].out_offset = off;
                    } else {
                        plans[pi].in_offset = off;
                    }
                }
            }
            if center.len() > 1 && max_spread >= 2.0 {
                let count = center.len();
                let step = (max_spread * 1.5 / count as f64).min(9.0);
                for (rank_i, &(pi, _)) in center.iter().enumerate() {
                    let off = (rank_i as f64 - (count as f64 - 1.0) * 0.5) * step;
                    if outgoing {
                        plans[pi].out_offset = off;
                    } else {
                        plans[pi].in_offset = off;
                    }
                }
            }
        }
    }

    for plan in &mut plans {
        plan.start = port_with_offset(engine, participants[plan.a], d, &boxes[&plan.a], plan.out_offset, true);
        plan.end = port_with_offset(engine, participants[plan.b], d, &boxes[&plan.b], plan.in_offset, false);
    }

    // Assign non-overlapping horizontal tracks in each inter-rank gap.
    let mut gap_runs: Vec<Vec<GapRun>> = (0..gaps.len()).map(|_| Vec::new()).collect();
    for plan in &plans {
        if participants[plan.a] == Participant::SelfBorder || participants[plan.b] == Participant::SelfBorder {
            continue;
        }
        let mut crosses = Vec::new();
        crosses.push((plan.ra, cross_of(plan.start), true));
        for &(dr, dp) in &plan.dummies {
            crosses.push((dr, cross_of(dp), false));
        }
        let last_r = plan.dummies.last().map(|&(r, _)| r).unwrap_or(plan.ra);
        crosses.push((last_r, cross_of(plan.end), false));

        for leg in 0..crosses.len() - 1 {
            let (r, c1, is_first) = crosses[leg];
            let (_, c2, _) = crosses[leg + 1];
            let is_last = leg + 2 == crosses.len();
            if (c1 - c2).abs() < 1.0 || r >= gaps.len() {
                continue;
            }
            let lo = c1.min(c2);
            let hi = c1.max(c2);
            let port_mag = if is_first {
                plan.out_offset.abs()
            } else if is_last {
                plan.in_offset.abs()
            } else {
                0.0
            };
            gap_runs[r].push(GapRun {
                edge_k: plan.k,
                leg,
                lo,
                hi,
                preferred: if is_first { -1 } else { 1 },
                port_mag,
            });
        }
    }

    let mut track_y: BTreeMap<(usize, usize, usize), f64> = BTreeMap::new();
    for (g, runs) in gap_runs.iter_mut().enumerate() {
        if runs.is_empty() {
            continue;
        }
        // Sort runs by planar port order:
        // - Outgoing (-1): outermost port first -> highest track (closest to source rank).
        // - Incoming (+1): innermost port first -> highest track (closest to source rank).
        runs.sort_by(|a, b| {
            let ord = if a.preferred == -1 {
                b.port_mag.partial_cmp(&a.port_mag)
            } else {
                a.port_mag.partial_cmp(&b.port_mag)
            };
            ord.unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.lo.total_cmp(&b.lo))
                .then_with(|| a.edge_k.cmp(&b.edge_k))
        });
        let mut tracks: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut assigned: Vec<(usize, usize, usize, isize)> = Vec::new();
        for run in runs.iter() {
            let mut chosen = None;
            for (ti, occupied) in tracks.iter().enumerate() {
                let conflicts = occupied.iter().any(|&(lo, hi)| run.lo < hi + 2.0 && run.hi > lo - 2.0);
                if !conflicts {
                    chosen = Some(ti);
                    break;
                }
            }
            let ti = chosen.unwrap_or_else(|| {
                tracks.push(Vec::new());
                tracks.len() - 1
            });
            tracks[ti].push((run.lo, run.hi));
            assigned.push((run.edge_k, run.leg, ti, run.preferred));
        }
        for (ek, leg, ti, _) in assigned {
            let offset = (ti as f64 - 1.0) * 5.0;
            track_y.insert((g, ek, leg), gaps[g] + offset.clamp(-16.0, 16.0));
        }
    }

    let mut out = Vec::new();
    for plan in &plans {
        let box_a = boxes[&plan.a];
        let box_b = boxes[&plan.b];
        let mut pts = if participants[plan.a] == Participant::SelfBorder
            || participants[plan.b] == Participant::SelfBorder
        {
            route_self_border_edge(
                d,
                &box_a,
                &box_b,
                participants[plan.a] == Participant::SelfBorder,
                scope_size,
            )
        } else {
            let start = plan.start;
            let end = plan.end;
            let mut p = vec![start];
            let mut cur_cross = cross_of(start);
            let first_gap = track_y
                .get(&(plan.ra, plan.k, 0))
                .copied()
                .or_else(|| gaps.get(plan.ra).copied())
                .unwrap_or(main_of(end));
            p.push(make(cur_cross, first_gap));

            for (leg_idx, &(dr, dp)) in plan.dummies.iter().enumerate() {
                let dc = cross_of(dp);
                if (dc - cur_cross).abs() > 0.5 {
                    p.push(make(dc, main_of(*p.last().unwrap())));
                }
                let next_gap = track_y
                    .get(&(dr, plan.k, leg_idx + 1))
                    .copied()
                    .or_else(|| gaps.get(dr).copied())
                    .unwrap_or(main_of(end));
                p.push(make(dc, next_gap));
                cur_cross = dc;
            }
            let end_cross = cross_of(end);
            if (cur_cross - end_cross).abs() > 0.5 {
                p.push(make(end_cross, main_of(*p.last().unwrap())));
            }
            p.push(end);
            p
        };
        if reversed[plan.k] {
            pts.reverse();
        }
        simplify_polyline(&mut pts);
        out.push(LocalEdgeGeom {
            edge_id: plan.edge_id,
            from_part: plan.pf,
            to_part: plan.pt,
            points: pts,
            reversed: reversed[plan.k],
        });
    }

    for &(edge_id, pf, pt) in self_loops {
        let v = participants.iter().position(|&p| p == pf).unwrap_or(0);
        let rect = boxes.get(&v).copied().unwrap_or(Rect::new(8.0, 8.0, 40.0, 30.0));
        let pts = route_self_loop(d, &rect, gaps, scope_size);
        out.push(LocalEdgeGeom {
            edge_id,
            from_part: pf,
            to_part: pt,
            points: pts,
            reversed: false,
        });
    }
    out.sort_by_key(|e| e.edge_id);
    out
}

fn cluster_target_key(
    engine: &LayoutEngine<'_>,
    scope: Option<usize>,
    part: Participant,
    edge_k: usize,
    edge_ids: &[usize],
    entering_cluster: bool,
) -> f64 {
    let Participant::Cluster(si) = part else {
        return 0.0;
    };
    let edge = &engine.diagram.edges[edge_ids[edge_k]];
    let endpoint = if entering_cluster { &edge.to } else { &edge.from };
    if endpoint == &engine.diagram.subgraphs[si].id {
        return 0.0;
    }
    let Some(child_scope) = engine.scopes.get(&Some(si)) else {
        return 0.0;
    };
    let local_pt = match engine.participant_in(Some(si), endpoint) {
        Some(Participant::Node(ni)) => child_scope.node_centers.get(&ni).map(|&(p, _)| p),
        Some(Participant::Cluster(csi)) => child_scope.cluster_origins.get(&csi).map(|&(p, _)| {
            Point::new(
                p.x + child_scope.size.width * 0.5,
                p.y + child_scope.size.height * 0.5,
            )
        }),
        _ => None,
    };
    let Some(pt) = local_pt else {
        return 0.0;
    };
    let internal_cross = if child_scope.dir.is_horizontal() { pt.y } else { pt.x };
    let parent_dir = engine.scope_dir(scope).normalized();
    let approaching_from_high_cross = matches!(
        (entering_cluster, parent_dir),
        (true, Direction::LR)
            | (true, Direction::BT)
            | (false, Direction::RL)
            | (false, Direction::TB)
            | (false, Direction::TD)
    );
    if approaching_from_high_cross {
        -internal_cross
    } else {
        internal_cross
    }
}

fn port_with_offset(
    engine: &LayoutEngine<'_>,
    part: Participant,
    dir: Direction,
    rect: &Rect,
    offset_cross: f64,
    downstream: bool,
) -> Point {
    let horiz = dir.is_horizontal();
    let (up, down) = upstream_downstream_faces(dir, rect);
    let anchor = if downstream { down } else { up };
    let c = rect.center();
    let shifted = if horiz {
        Point::new(c.x, c.y + offset_cross)
    } else {
        Point::new(c.x + offset_cross, c.y)
    };
    match part {
        Participant::Node(ni) => {
            let shape = engine.diagram.nodes[ni].shape;
            let poly = crate::shape::shape_polygon(shape, rect);
            let sign = if downstream { 1.0 } else { -1.0 };
            let target = if horiz {
                let dx = if matches!(dir.normalized(), Direction::RL) { -sign } else { sign };
                Point::new(shifted.x + dx * 200.0, shifted.y)
            } else {
                let dy = if matches!(dir.normalized(), Direction::BT) { -sign } else { sign };
                Point::new(shifted.x, shifted.y + dy * 200.0)
            };
            ray_polygon_intersection(shifted, target, &poly)
                .unwrap_or_else(|| boundary_port(shape, rect, target))
        }
        _ => {
            if horiz {
                let cy = (c.y + offset_cross).clamp(rect.y + 6.0, rect.bottom() - 6.0);
                Point::new(anchor.x, cy)
            } else {
                let cx = (c.x + offset_cross).clamp(rect.x + 6.0, rect.right() - 6.0);
                Point::new(cx, anchor.y)
            }
        }
    }
}

fn route_self_border_edge(
    dir: Direction,
    box_a: &Rect,
    box_b: &Rect,
    a_is_border: bool,
    scope_size: Size,
) -> Vec<Point> {
    let horiz = dir.is_horizontal();
    if a_is_border {
        let target = shape_downstream_port_dummy(dir, box_b, false);
        let border = if horiz {
            let x = if matches!(dir, Direction::RL) { scope_size.width - 4.0 } else { 4.0 };
            Point::new(x, target.y)
        } else {
            let y = if matches!(dir, Direction::BT) { scope_size.height - 4.0 } else { 4.0 };
            Point::new(target.x, y)
        };
        let mid = if horiz {
            Point::new((border.x + target.x) * 0.5, border.y)
        } else {
            Point::new(border.x, (border.y + target.y) * 0.5)
        };
        let mid2 = if horiz {
            Point::new(mid.x, target.y)
        } else {
            Point::new(target.x, mid.y)
        };
        vec![border, mid, mid2, target]
    } else {
        let start = shape_downstream_port_dummy(dir, box_a, true);
        let border = if horiz {
            let x = if matches!(dir, Direction::RL) { 4.0 } else { scope_size.width - 4.0 };
            Point::new(x, start.y)
        } else {
            let y = if matches!(dir, Direction::BT) { 4.0 } else { scope_size.height - 4.0 };
            Point::new(start.x, y)
        };
        let mid = if horiz {
            Point::new((start.x + border.x) * 0.5, start.y)
        } else {
            Point::new(start.x, (start.y + border.y) * 0.5)
        };
        let mid2 = if horiz {
            Point::new(mid.x, border.y)
        } else {
            Point::new(border.x, mid.y)
        };
        vec![start, mid, mid2, border]
    }
}

fn shape_downstream_port_dummy(dir: Direction, rect: &Rect, downstream: bool) -> Point {
    let (up, down) = upstream_downstream_faces(dir, rect);
    if downstream { down } else { up }
}

fn route_self_loop(dir: Direction, rect: &Rect, _gaps: &[f64], scope_size: Size) -> Vec<Point> {
    let c = rect.center();
    // Route on the cross-axis face into the node-spacing corridor to avoid downstream fans.
    if dir.is_horizontal() {
        let depth = (rect.bottom() + 20.0).min(scope_size.height - 4.0);
        vec![
            Point::new(c.x - 10.0, rect.bottom()),
            Point::new(c.x - 10.0, depth),
            Point::new(c.x + 10.0, depth),
            Point::new(c.x + 10.0, rect.bottom()),
        ]
    } else {
        let reach = (rect.right() + 20.0).min(scope_size.width - 4.0);
        vec![
            Point::new(rect.right(), c.y - 10.0),
            Point::new(reach, c.y - 10.0),
            Point::new(reach, c.y + 10.0),
            Point::new(rect.right(), c.y + 10.0),
        ]
    }
}

pub(crate) fn simplify_polyline(pts: &mut Vec<Point>) {
    if pts.len() <= 2 {
        return;
    }
    let mut out: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in pts.iter() {
        if let Some(&last) = out.last() {
            if (p.x - last.x).abs() < 1e-4 && (p.y - last.y).abs() < 1e-4 {
                continue;
            }
        }
        out.push(p);
    }
    let mut i = 1;
    while i + 1 < out.len() {
        let a = out[i - 1];
        let b = out[i];
        let c = out[i + 1];
        let collinear = ((a.x - b.x).abs() < 1e-4 && (b.x - c.x).abs() < 1e-4)
            || ((a.y - b.y).abs() < 1e-4 && (b.y - c.y).abs() < 1e-4);
        if collinear {
            out.remove(i);
        } else {
            i += 1;
        }
    }
    *pts = out;
}

pub(crate) fn stitch_all_edges(
    engine: &LayoutEngine<'_>,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
) -> Vec<EdgeLayout> {
    let mut origins: BTreeMap<Option<usize>, Point> = BTreeMap::new();
    origins.insert(None, Point::new(engine.diagram.config.diagram_padding, engine.diagram.config.diagram_padding));
    for cl in clusters.values() {
        let si = engine.sg_idx[&cl.id];
        origins.insert(Some(si), Point::new(cl.rect.x, cl.rect.y));
    }

    let channel_ranks = precompute_cluster_channels(engine, &origins, nodes, clusters);
    let mut out = Vec::with_capacity(engine.diagram.edges.len());

    for edge in &engine.diagram.edges {
        let owner = engine.edge_owner_scope(&edge.from, &edge.to);
        let origin = origins.get(&owner).copied().unwrap_or(Point::new(0.0, 0.0));
        let local = engine.scopes.get(&owner).and_then(|s| {
            s.local_edges.iter().find(|le| le.edge_id == edge.id)
        });
        let Some(local) = local else {
            continue;
        };
        let mut pts: Vec<Point> = local
            .points
            .iter()
            .map(|p| Point::new(p.x + origin.x, p.y + origin.y))
            .collect();
        if pts.len() < 2 {
            continue;
        }

        if let Participant::Cluster(si) = local.from_part {
            if engine.diagram.subgraphs[si].id != edge.from {
                let mut prefix = connect_inside(
                    engine,
                    edge.id,
                    si,
                    pts[0],
                    &edge.from,
                    false,
                    nodes,
                    clusters,
                    &channel_ranks,
                );
                prefix.reverse();
                pts.splice(0..1, prefix);
            }
        }
        if let Participant::Cluster(si) = local.to_part {
            if engine.diagram.subgraphs[si].id != edge.to {
                let suffix = connect_inside(
                    engine,
                    edge.id,
                    si,
                    *pts.last().unwrap(),
                    &edge.to,
                    true,
                    nodes,
                    clusters,
                    &channel_ranks,
                );
                let last = pts.len() - 1;
                pts.splice(last..=last, suffix);
            }
        }
        simplify_polyline(&mut pts);

        let start_tangent = unit_dir(pts[0], pts[1]);
        let end_tangent = unit_dir(pts[pts.len() - 2], pts[pts.len() - 1]);

        out.push(EdgeLayout {
            id: edge.id,
            from: edge.from.clone(),
            to: edge.to.clone(),
            points: pts,
            start_tangent,
            end_tangent,
            label: None,
            label_rect: None,
            reversed_for_layout: local.reversed,
        });
    }

    // Second pass: place labels with full visibility of all routed edges.
    let mut placed_labels: Vec<Rect> = Vec::new();
    for idx in 0..out.len() {
        let edge_id = out[idx].id;
        let edge = &engine.diagram.edges[edge_id];
        if let Some(raw_label) = &edge.label {
            if !raw_label.trim().is_empty() && !matches!(edge.line, crate::ast::EdgeLine::Invisible) {
                let tl = engine.fonts.layout_text(
                    raw_label,
                    engine.diagram.config.font_size * 0.88,
                    engine.diagram.config.max_label_width * 0.75,
                );
                let rect = place_edge_label(&out[idx].points, &tl, nodes, clusters, &placed_labels, &out, edge_id);
                placed_labels.push(rect);
                out[idx].label = Some(tl);
                out[idx].label_rect = Some(rect);
            }
        }
    }
    out
}

fn border_side(r: &Rect, border_pt: Point) -> u8 {
    if (border_pt.x - r.x).abs() < 1.5 {
        3
    } else if (border_pt.x - r.right()).abs() < 1.5 {
        1
    } else if (border_pt.y - r.y).abs() < 1.5 {
        0
    } else {
        2
    }
}

type ChannelGroups = BTreeMap<(usize, u8), Vec<(f64, usize, usize)>>;

fn precompute_cluster_channels(
    engine: &LayoutEngine<'_>,
    origins: &BTreeMap<Option<usize>, Point>,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
) -> BTreeMap<(usize, usize), usize> {
    let mut groups: ChannelGroups = BTreeMap::new();
    for edge in &engine.diagram.edges {
        let owner = engine.edge_owner_scope(&edge.from, &edge.to);
        let origin = origins.get(&owner).copied().unwrap_or(Point::new(0.0, 0.0));
        let Some(local) = engine.scopes.get(&owner).and_then(|s| s.local_edges.iter().find(|le| le.edge_id == edge.id)) else {
            continue;
        };
        for (part, endpoint, local_pt) in [
            (local.from_part, &edge.from, local.points.first().copied()),
            (local.to_part, &edge.to, local.points.last().copied()),
        ] {
            let Participant::Cluster(mut si) = part else { continue };
            let Some(mut bp) = local_pt.map(|p| Point::new(p.x + origin.x, p.y + origin.y)) else { continue };
            loop {
                if engine.diagram.subgraphs[si].id == *endpoint {
                    break;
                }
                let cl = &clusters[&engine.diagram.subgraphs[si].id];
                let side = border_side(&cl.rect, bp);
                let cross = if side == 1 || side == 3 { bp.y } else { bp.x };
                groups.entry((si, side)).or_default().push((cross, edge.id, si));
                // Advance one level deeper toward endpoint for nested clusters.
                match engine.participant_in(Some(si), endpoint) {
                    Some(Participant::Cluster(child_si)) if child_si != si => {
                        let child_cl = &clusters[&engine.diagram.subgraphs[child_si].id];
                        let dir = cl.direction.normalized();
                        let (up, down) = upstream_downstream_faces(dir, &child_cl.rect);
                        bp = match side {
                            0 | 3 => up,
                            _ => down,
                        };
                        si = child_si;
                    }
                    _ => break,
                }
            }
        }
    }
    let _ = nodes;
    let mut ranks = BTreeMap::new();
    for ((_si, _side), mut items) in groups {
        items.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (idx, &(_, edge_id, sg_idx)) in items.iter().enumerate() {
            ranks.insert((edge_id, sg_idx), idx);
        }
    }
    ranks
}

#[allow(clippy::too_many_arguments)]
fn connect_inside(
    engine: &LayoutEngine<'_>,
    edge_id: usize,
    sg_idx: usize,
    border_pt: Point,
    target_id: &str,
    entering: bool,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
    channel_ranks: &BTreeMap<(usize, usize), usize>,
) -> Vec<Point> {
    let cluster_id = &engine.diagram.subgraphs[sg_idx].id;
    let cluster = &clusters[cluster_id];
    let Some(part) = engine.participant_in(Some(sg_idx), target_id) else {
        return vec![border_pt];
    };
    let (child_rect, child_rank, child_part) = match part {
        Participant::Node(ni) => {
            let nl = &nodes[&engine.diagram.nodes[ni].id];
            (nl.rect, nl.rank, Participant::Node(ni))
        }
        Participant::Cluster(si) => {
            let cl = &clusters[&engine.diagram.subgraphs[si].id];
            (cl.rect, cl.rank.unwrap_or(0), Participant::Cluster(si))
        }
        Participant::SelfBorder => return vec![border_pt],
    };

    let dir = cluster.direction.normalized();
    let horiz = dir.is_horizontal();
    let (up_port, down_port) = upstream_downstream_faces(dir, &child_rect);
    let target_port = if entering { up_port } else { down_port };
    let port = match child_part {
        Participant::Node(ni) => {
            let shape = engine.diagram.nodes[ni].shape;
            let c = child_rect.center();
            let far = Point::new(
                target_port.x + (target_port.x - c.x) * 2.0,
                target_port.y + (target_port.y - c.y) * 2.0,
            );
            boundary_port(shape, &child_rect, far)
        }
        _ => target_port,
    };

    let last_rank = cluster.rank_spans.len().saturating_sub(1);
    let gap_coord = if entering {
        if child_rank > 0 {
            let fallback = if horiz { child_rect.x - 12.0 } else { child_rect.y - 12.0 };
            cluster.gaps.get(child_rank - 1).copied().unwrap_or(fallback)
        } else {
            // Upstream padding band between cluster border/title and children_rect.
            match dir {
                Direction::TB | Direction::TD => (cluster.rect.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5,
                Direction::BT => (cluster.rect.bottom() - 10.0 + cluster.children_rect.bottom()) * 0.5,
                Direction::LR => (cluster.rect.x + 10.0 + cluster.children_rect.x) * 0.5,
                Direction::RL => (cluster.rect.right() - 10.0 + cluster.children_rect.right()) * 0.5,
            }
        }
    } else if child_rank < last_rank {
        cluster.gaps.get(child_rank).copied().unwrap_or_else(|| {
            if horiz { child_rect.right() + 12.0 } else { child_rect.bottom() + 12.0 }
        })
    } else {
        match dir {
            Direction::TB | Direction::TD => (cluster.rect.bottom() - 10.0 + cluster.children_rect.bottom()) * 0.5,
            Direction::BT => (cluster.rect.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5,
            Direction::LR => (cluster.rect.right() - 10.0 + cluster.children_rect.right()) * 0.5,
            Direction::RL => (cluster.rect.x + 10.0 + cluster.children_rect.x) * 0.5,
        }
    };

    // Determine which side of cluster.rect border_pt sits on: 0=top, 1=right, 2=bottom, 3=left.
    let r = &cluster.rect;
    let side = border_side(r, border_pt);
    let chan_idx = channel_ranks.get(&(edge_id, sg_idx)).copied().unwrap_or(0);
    let inset = 6.0 + (chan_idx as f64) * 4.0;

    // Stagger band coordinates when gap_coord falls inside a padding band so parallel
    // border stubs never share the same horizontal/vertical line.
    let band_stagger = |base: f64, lo: f64, hi: f64| -> f64 {
        if lo > hi {
            return base;
        }
        let shifted = base + (chan_idx as f64) * 4.0;
        shifted.clamp(lo, hi)
    };
    let gap_coord = if horiz {
        if child_rank == 0 && entering {
            band_stagger(gap_coord, r.x + 6.0, cluster.children_rect.x - 6.0)
        } else if !entering && child_rank == last_rank {
            band_stagger(gap_coord, cluster.children_rect.right() + 6.0, r.right() - 6.0)
        } else {
            gap_coord
        }
    } else if child_rank == 0 && entering {
        band_stagger(gap_coord, r.y + 6.0, cluster.children_rect.y - 6.0)
    } else if !entering && child_rank == last_rank {
        band_stagger(gap_coord, cluster.children_rect.bottom() + 6.0, r.bottom() - 6.0)
    } else {
        gap_coord
    };

    let mut pts = vec![border_pt];
    if horiz {
        // Main axis = x. Gap corridor is vertical at x = gap_coord; port is at (port.x, port.y).
        let top_band = (r.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5;
        match side {
            0 => {
                // Already in top padding band: move horizontally to gap x, then down to port.y.
                pts.push(Point::new(border_pt.x, top_band));
                pts.push(Point::new(gap_coord, top_band));
                pts.push(Point::new(gap_coord, port.y));
            }
            2 => {
                let y = r.bottom() - inset;
                pts.push(Point::new(border_pt.x, y));
                pts.push(Point::new(gap_coord, y));
                pts.push(Point::new(gap_coord, port.y));
            }
            3 | 1 => {
                let x = if side == 3 { r.x + inset } else { r.right() - inset };
                pts.push(Point::new(x, border_pt.y));
                pts.push(Point::new(x, top_band));
                pts.push(Point::new(gap_coord, top_band));
                pts.push(Point::new(gap_coord, port.y));
            }
            _ => unreachable!(),
        }
    } else {
        // Main axis = y. Gap corridor is horizontal at y = gap_coord; port is at (port.x, port.y).
        let top_band = ((r.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5)
            .max(r.y + 6.0);
        match side {
            3 | 1 => {
                let x = if side == 3 { r.x + inset } else { r.right() - inset };
                pts.push(Point::new(x, border_pt.y));
                pts.push(Point::new(x, gap_coord));
                pts.push(Point::new(port.x, gap_coord));
            }
            0 => {
                if entering && child_rank == 0 {
                    pts.push(Point::new(border_pt.x, top_band));
                    pts.push(Point::new(port.x, top_band));
                } else {
                    let x = r.x + inset;
                    pts.push(Point::new(border_pt.x, top_band));
                    pts.push(Point::new(x, top_band));
                    pts.push(Point::new(x, gap_coord));
                    pts.push(Point::new(port.x, gap_coord));
                }
            }
            _ => {
                let y = r.bottom() - inset;
                if !entering && child_rank == last_rank {
                    pts.push(Point::new(port.x, gap_coord));
                    pts.push(Point::new(border_pt.x, y));
                } else {
                    let x = r.right() - inset;
                    pts.push(Point::new(border_pt.x, y));
                    pts.push(Point::new(x, y));
                    pts.push(Point::new(x, gap_coord));
                    pts.push(Point::new(port.x, gap_coord));
                }
            }
        }
    }
    pts.push(port);
    simplify_polyline(&mut pts);

    if let Participant::Cluster(child_sg) = child_part {
        if engine.diagram.subgraphs[child_sg].id != target_id {
            let nested = connect_inside(
                engine,
                edge_id,
                child_sg,
                port,
                target_id,
                entering,
                nodes,
                clusters,
                channel_ranks,
            );
            pts.extend(nested.into_iter().skip(1));
            simplify_polyline(&mut pts);
        }
    }
    pts
}

fn unit_dir(from: Point, to: Point) -> Point {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 {
        Point::new(0.0, 1.0)
    } else {
        Point::new(dx / len, dy / len)
    }
}

fn place_edge_label(
    pts: &[Point],
    tl: &TextLayout,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
    placed_labels: &[Rect],
    edges: &[EdgeLayout],
    self_edge_id: usize,
) -> Rect {
    let lw = tl.width + 8.0;
    let lh = tl.height + 2.0;
    let mid_idx = (pts.len() - 1) / 2;
    let mut candidates = Vec::new();
    for offset_seg in [0isize, 1, -1, 2, -2] {
        let idx = (mid_idx as isize + offset_seg).clamp(0, pts.len().saturating_sub(2) as isize) as usize;
        let a = pts[idx];
        let b = pts[idx + 1];
        let seg_mid = a.lerp(b, 0.5);
        let vertical = (a.x - b.x).abs() < 1.0;
        for side in [1.0, -1.0] {
            for perp_extra in [0.0, 12.0, 24.0, 36.0, 52.0] {
                for along in [0.0, 14.0, -14.0, 28.0, -28.0, 44.0, -44.0] {
                    let (cx, cy) = if vertical {
                        (
                            seg_mid.x + side * (lw * 0.5 + 6.0 + perp_extra),
                            seg_mid.y + along,
                        )
                    } else {
                        (
                            seg_mid.x + along,
                            seg_mid.y + side * (lh * 0.5 + 6.0 + perp_extra),
                        )
                    };
                    candidates.push(Rect::from_center(Point::new(cx, cy), Size { width: lw, height: lh }));
                }
            }
        }
        // Centered on the segment (classic Mermaid inline label with opaque halo).
        let center_rect = Rect::from_center(seg_mid, Size { width: lw, height: lh });
        let seg_clear = if vertical {
            // Prefer beside the line if space permits; centered is fallback.
            false
        } else {
            true
        };
        if seg_clear {
            candidates.push(center_rect);
        }
    }

    let collides = |r: &Rect| -> bool {
        for nl in nodes.values() {
            if r.intersects(&nl.rect.expand(2.0)) {
                return true;
            }
        }
        for cl in clusters.values() {
            let title_rect = Rect::new(
                cl.title_origin.x,
                cl.title_origin.y,
                cl.title_text.width,
                cl.title_text.height,
            );
            if r.intersects(&title_rect) {
                return true;
            }
        }
        for pl in placed_labels {
            if r.intersects(&pl.expand(2.0)) {
                return true;
            }
        }
        for e in edges {
            if e.id == self_edge_id {
                continue;
            }
            for w in e.points.windows(2) {
                if segment_intersects_rect(w[0], w[1], &r.expand(1.5)) {
                    return true;
                }
            }
        }
        false
    };

    for cand in candidates {
        if !collides(&cand) {
            return cand;
        }
    }
    // Fallback: offset further perpendicular from the middle segment.
    let a = pts[mid_idx];
    let b = pts[mid_idx + 1];
    let seg_mid = a.lerp(b, 0.5);
    let vertical = (a.x - b.x).abs() < 1.0;
    if vertical {
        Rect::from_center(Point::new(seg_mid.x + lw * 0.5 + 10.0, seg_mid.y), Size { width: lw, height: lh })
    } else {
        Rect::from_center(Point::new(seg_mid.x, seg_mid.y - lh * 0.5 - 10.0), Size { width: lw, height: lh })
    }
}
