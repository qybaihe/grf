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
    c1: f64,
    c2: f64,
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
        dummies.sort_unstable_by_key(|&(r, _)| r);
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

    let forward_pairs: std::collections::BTreeSet<(usize, usize)> = plans
        .iter()
        .filter(|p| !reversed[p.k])
        .map(|p| (p.a, p.b))
        .collect();
    let is_ring: Vec<bool> = plans
        .iter()
        .map(|p| {
            reversed[p.k]
                && (!p.dummies.is_empty() || !forward_pairs.contains(&(p.a, p.b)))
                && participants[p.a] != Participant::SelfBorder
                && participants[p.b] != Participant::SelfBorder
        })
        .collect();

    // Spread ports across each participant's upstream/downstream face in planar order.
    for v in 0..participants.len() {
        if participants[v] == Participant::SelfBorder {
            continue;
        }
        let c_cross = cross_of(boxes[&v].center());
        let half_cross = if horiz { boxes[&v].height } else { boxes[&v].width } * 0.5;

        if let Participant::Cluster(si) = participants[v] {
            spread_cluster_ports(
                engine,
                participants,
                &mut plans,
                v,
                si,
                boxes,
                d,
            );
            continue;
        }

        let max_spread = (half_cross - 8.0).clamp(0.0, 36.0);

        for outgoing in [true, false] {
            let mut left = Vec::new();
            let mut right = Vec::new();
            let mut center = Vec::new();
            for (pi, plan) in plans.iter().enumerate() {
                if is_ring[pi] {
                    continue;
                }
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
            // Monotonic port order in (neighbor_cross, edge_id) so multi-edges between
            // the same participant pair never braid.
            left.sort_unstable_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
            });
            right.sort_unstable_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
            });
            center.sort_unstable_by(|a, b| {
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
                ia.0.total_cmp(&ib.0)
                    .then_with(|| ia.1.total_cmp(&ib.1))
                    .then_with(|| a.1.total_cmp(&b.1))
                    .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
            });
            let left_count = left.len();
            if left_count > 0 && max_spread >= 2.0 {
                let step = (max_spread / left_count as f64).min(9.0);
                for (rank_i, &(pi, _)) in left.iter().enumerate() {
                    let off = -step * ((left_count - 1 - rank_i) as f64 + 0.6);
                    if outgoing {
                        plans[pi].out_offset = off;
                    } else {
                        plans[pi].in_offset = off;
                    }
                }
            }
            let right_count = right.len();
            if right_count > 0 && max_spread >= 2.0 {
                let step = (max_spread / right_count as f64).min(9.0);
                for (rank_i, &(pi, _)) in right.iter().enumerate() {
                    let off = step * (rank_i as f64 + 0.6);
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
    for (pi, plan) in plans.iter().enumerate() {
        if is_ring[pi]
            || participants[plan.a] == Participant::SelfBorder
            || participants[plan.b] == Participant::SelfBorder
        {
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
                c1,
                c2,
                port_mag,
            });
        }
    }

    let mut track_y: BTreeMap<(usize, usize, usize), f64> = BTreeMap::new();
    for (g, runs) in gap_runs.iter_mut().enumerate() {
        if runs.is_empty() {
            continue;
        }
        // Planar nesting order within each bend direction: innermost bends get the
        // track closest to the target rank (canonical +main), outermost bends get
        // tracks closer to the source rank. Left-going and right-going bends occupy
        // disjoint cross intervals (unless ports already invert), so coloring each
        // direction in its own nested order avoids cross-direction key distortion.
        // Planar nesting order within each bend direction: assign track indices
        // directly by target-cross rank rather than greedy interval reuse, so edges
        // sharing a fan-in/fan-out corridor never invert their nesting order.
        let mut left_runs: Vec<GapRun> = Vec::new();
        let mut right_runs: Vec<GapRun> = Vec::new();
        for r in runs.drain(..) {
            if r.c2 < r.c1 {
                left_runs.push(r);
            } else {
                right_runs.push(r);
            }
        }
        left_runs.sort_unstable_by(|a, b| {
            b.c2.total_cmp(&a.c2)
                .then_with(|| a.c1.total_cmp(&b.c1))
                .then_with(|| a.port_mag.total_cmp(&b.port_mag))
                .then_with(|| a.edge_k.cmp(&b.edge_k))
                .then_with(|| a.leg.cmp(&b.leg))
        });
        right_runs.sort_unstable_by(|a, b| {
            a.c2.total_cmp(&b.c2)
                .then_with(|| b.c1.total_cmp(&a.c1))
                .then_with(|| a.port_mag.total_cmp(&b.port_mag))
                .then_with(|| a.edge_k.cmp(&b.edge_k))
                .then_with(|| a.leg.cmp(&b.leg))
        });
        let n_tracks = left_runs.len().max(right_runs.len());
        let step = if n_tracks > 1 {
            (32.0 / (n_tracks - 1) as f64).min(5.0)
        } else {
            0.0
        };
        for group in [&left_runs, &right_runs] {
            for (ti, run) in group.iter().enumerate() {
                let canonical_offset = ((n_tracks - 1 - ti) as f64 - (n_tracks as f64 - 1.0) * 0.5) * step;
                track_y.insert((g, run.edge_k, run.leg), gaps[g] + canonical_offset * d.sign());
            }
        }
    }

    let mut out = Vec::new();
    for (pi, plan) in plans.iter().enumerate() {
        if is_ring[pi] {
            continue;
        }
        let mut pts = if participants[plan.a] == Participant::SelfBorder
            || participants[plan.b] == Participant::SelfBorder
        {
            let border_is_a = participants[plan.a] == Participant::SelfBorder;
            let child_v = if border_is_a { plan.b } else { plan.a };
            let child_rect = boxes[&child_v];
            let child_rank = layered.rank_of[child_v];
            let last_rank = layered.layers.len().saturating_sub(1);
            route_self_border_edge(
                engine,
                d,
                participants[child_v],
                &child_rect,
                border_is_a,
                child_rank,
                last_rank,
                gaps,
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

    route_outer_ring_backedges(engine, d, participants, boxes, &plans, &is_ring, scope_size, &mut out);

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
    out.sort_unstable_by_key(|e| e.edge_id);
    out
}

#[allow(clippy::too_many_arguments)]
fn route_outer_ring_backedges(
    engine: &LayoutEngine<'_>,
    dir: Direction,
    participants: &[Participant],
    boxes: &BTreeMap<usize, Rect>,
    plans: &[EdgePlan],
    is_ring: &[bool],
    scope_size: Size,
    out: &mut Vec<LocalEdgeGeom>,
) {
    if !is_ring.iter().any(|&b| b) {
        return;
    }
    let horiz = dir.is_horizontal();
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (v, r) in boxes {
        if participants[*v] == Participant::SelfBorder {
            continue;
        }
        min_x = min_x.min(r.x);
        min_y = min_y.min(r.y);
        max_x = max_x.max(r.right());
        max_y = max_y.max(r.bottom());
    }
    if !min_x.is_finite() {
        return;
    }

    let mut side_counts: BTreeMap<(usize, u8), usize> = BTreeMap::new();
    for (pi, plan) in plans.iter().enumerate() {
        if !is_ring[pi] {
            continue;
        }
        let src_rect = boxes[&plan.b];
        let dst_rect = boxes[&plan.a];
        let (low_side, high_side) = if horiz { (0u8, 2u8) } else { (3u8, 1u8) };

        let mut best: Option<(f64, Vec<Point>)> = None;
        for side in [low_side, high_side] {
            let count = side_counts.entry((plan.b, side)).or_insert(0);
            let port_idx = *count;
            *count += 1;
            let port_off = (port_idx as f64 - 1.0) * 6.0;
            let src_port = side_port(engine, participants[plan.b], &src_rect, side, port_off);
            let dst_port = side_port(engine, participants[plan.a], &dst_rect, side, port_off);

            for lane in 0..6usize {
                let reach = 14.0 + lane as f64 * 8.0;
                let ring_cross = match side {
                    0 => (min_y - reach).max(4.0),
                    2 => (max_y + reach).min(scope_size.height - 4.0),
                    3 => (min_x - reach).max(4.0),
                    _ => (max_x + reach).min(scope_size.width - 4.0),
                };
                let mut pts = if horiz {
                    vec![
                        src_port,
                        Point::new(src_port.x, ring_cross),
                        Point::new(dst_port.x, ring_cross),
                        dst_port,
                    ]
                } else {
                    vec![
                        src_port,
                        Point::new(ring_cross, src_port.y),
                        Point::new(ring_cross, dst_port.y),
                        dst_port,
                    ]
                };
                simplify_polyline(&mut pts);
                let mut cost = lane as f64 * 2.0 + polyline_len(&pts) * 0.005;
                for (&v, r) in boxes {
                    if v == plan.a || v == plan.b || participants[v] == Participant::SelfBorder {
                        continue;
                    }
                    let expanded = r.expand(2.0);
                    if pts.windows(2).any(|w| segment_intersects_rect(w[0], w[1], &expanded)) {
                        cost += 1000.0;
                    }
                }
                for e in out.iter() {
                    let shared = e.from_part == plan.pf
                        || e.from_part == plan.pt
                        || e.to_part == plan.pf
                        || e.to_part == plan.pt;
                    for w1 in pts.windows(2) {
                        for w2 in e.points.windows(2) {
                            let cross = (w1[1].x - w1[0].x) * (w2[1].y - w2[0].y)
                                - (w1[1].y - w1[0].y) * (w2[1].x - w2[0].x);
                            if cross.abs() < 1e-6 {
                                if !shared && segments_collinear_overlap(w1[0], w1[1], w2[0], w2[1]) {
                                    cost += 40.0;
                                }
                                continue;
                            }
                            if let Some((p, _, _)) = crate::geom::segment_intersection(w1[0], w1[1], w2[0], w2[1]) {
                                if shared {
                                    let near_port = [pts[0], *pts.last().unwrap(), e.points[0], *e.points.last().unwrap()]
                                        .iter()
                                        .any(|&ep| p.dist(ep) < 12.0);
                                    if near_port {
                                        continue;
                                    }
                                }
                                cost += 12.0;
                            }
                        }
                    }
                }
                if best.as_ref().map(|(bc, _)| cost < *bc - 1e-6).unwrap_or(true) {
                    best = Some((cost, pts));
                }
            }
        }
        if let Some((_, pts)) = best {
            out.push(LocalEdgeGeom {
                edge_id: plan.edge_id,
                from_part: plan.pf,
                to_part: plan.pt,
                points: pts,
                reversed: true,
            });
        }
    }
}

fn polyline_len(pts: &[Point]) -> f64 {
    pts.windows(2).map(|w| w[0].dist(w[1])).sum()
}

fn segments_collinear_overlap(a: Point, b: Point, c: Point, d: Point) -> bool {
    let eps = 0.5;
    if (a.x - b.x).abs() < eps && (c.x - d.x).abs() < eps && (a.x - c.x).abs() < eps {
        let (lo1, hi1) = (a.y.min(b.y), a.y.max(b.y));
        let (lo2, hi2) = (c.y.min(d.y), c.y.max(d.y));
        return lo1.min(hi2) < hi1.max(lo2) - 1.0 && lo1 < hi2 - 1.0 && lo2 < hi1 - 1.0;
    }
    if (a.y - b.y).abs() < eps && (c.y - d.y).abs() < eps && (a.y - c.y).abs() < eps {
        let (lo1, hi1) = (a.x.min(b.x), a.x.max(b.x));
        let (lo2, hi2) = (c.x.min(d.x), c.x.max(d.x));
        return lo1 < hi2 - 1.0 && lo2 < hi1 - 1.0;
    }
    false
}

fn side_port(
    engine: &LayoutEngine<'_>,
    part: Participant,
    rect: &Rect,
    side: u8,
    offset: f64,
) -> Point {
    let c = rect.center();
    let off = match side {
        0 | 2 => offset.clamp(-(rect.width * 0.5 - 6.0).max(0.0), (rect.width * 0.5 - 6.0).max(0.0)),
        _ => offset.clamp(-(rect.height * 0.5 - 6.0).max(0.0), (rect.height * 0.5 - 6.0).max(0.0)),
    };
    let shifted = match side {
        0 => Point::new(c.x + off, rect.y),
        2 => Point::new(c.x + off, rect.bottom()),
        3 => Point::new(rect.x, c.y + off),
        _ => Point::new(rect.right(), c.y + off),
    };
    match part {
        Participant::Node(ni) => {
            let shape = engine.diagram.nodes[ni].shape;
            let poly = crate::shape::shape_polygon(shape, rect);
            let target = match side {
                0 => Point::new(shifted.x, shifted.y - 200.0),
                2 => Point::new(shifted.x, shifted.y + 200.0),
                3 => Point::new(shifted.x - 200.0, shifted.y),
                _ => Point::new(shifted.x + 200.0, shifted.y),
            };
            ray_polygon_intersection(shifted, target, &poly).unwrap_or(shifted)
        }
        _ => shifted,
    }
}

fn upstream_side(dir: Direction) -> u8 {
    match dir.normalized() {
        Direction::TB | Direction::TD => 0,
        Direction::BT => 2,
        Direction::LR => 3,
        Direction::RL => 1,
    }
}

fn downstream_side(dir: Direction) -> u8 {
    match dir.normalized() {
        Direction::TB | Direction::TD => 2,
        Direction::BT => 0,
        Direction::LR => 1,
        Direction::RL => 3,
    }
}

#[derive(Debug, Clone, Copy)]
struct ClusterTargetInfo {
    main_key: f64,
    cross_key: f64,
    desired_cross: f64,
}

/// Computes the deterministic ordering key and ideal cluster-local border
/// attachment coordinate along the parent scope's cross axis for an edge
/// entering/leaving cluster `si` through border side `attach_side`.
fn cluster_border_target(
    engine: &LayoutEngine<'_>,
    si: usize,
    endpoint: &str,
    entering: bool,
    attach_side: u8,
) -> Option<ClusterTargetInfo> {
    let sg_id = &engine.diagram.subgraphs[si].id;
    if endpoint == sg_id {
        return None;
    }
    let child = engine.scopes.get(&Some(si))?;
    let part = engine.participant_in(Some(si), endpoint)?;
    let (pt, sz, child_rank) = match part {
        Participant::Node(ni) => {
            let (pt, r) = *child.node_centers.get(&ni)?;
            (pt, engine.node_sizes[ni], r)
        }
        Participant::Cluster(csi) => {
            let (tl, r) = *child.cluster_origins.get(&csi)?;
            let csz = engine.scopes.get(&Some(csi))?.size;
            (
                Point::new(tl.x + csz.width * 0.5, tl.y + csz.height * 0.5),
                csz,
                r.unwrap_or(0),
            )
        }
        Participant::SelfBorder => return None,
    };
    let child_rect = Rect::from_center(pt, sz);
    let child_dir = child.dir.normalized();
    let child_horiz = child_dir.is_horizontal();
    let (up_port, down_port) = upstream_downstream_faces(child_dir, &child_rect);
    let port = if entering { up_port } else { down_port };
    let last_rank = child.rank_spans.len().saturating_sub(1);
    let faces_0 = attach_side == upstream_side(child_dir);
    let faces_last = attach_side == downstream_side(child_dir);
    let direct = if entering {
        child_rank == 0 && faces_0
    } else {
        child_rank == last_rank && faces_last
    };

    let port_cross = if child_horiz { port.y } else { port.x };
    let title_h = engine.cluster_titles[si].height;
    let upstream_band = match child_dir {
        Direction::TB | Direction::TD => (10.0 + title_h + child.children_rect.y) * 0.5,
        Direction::BT => (child.size.height - 10.0 + child.children_rect.bottom()) * 0.5,
        Direction::LR => (10.0 + child.children_rect.x) * 0.5,
        Direction::RL => (child.size.width - 10.0 + child.children_rect.right()) * 0.5,
    };
    let downstream_band = match child_dir {
        Direction::TB | Direction::TD => (child.size.height - 10.0 + child.children_rect.bottom()) * 0.5,
        Direction::BT => (10.0 + title_h + child.children_rect.y) * 0.5,
        Direction::LR => (child.size.width - 10.0 + child.children_rect.right()) * 0.5,
        Direction::RL => (10.0 + child.children_rect.x) * 0.5,
    };
    let corridor_main = if entering {
        if child_rank > 0 {
            child.gaps.get(child_rank - 1).copied().unwrap_or(upstream_band)
        } else {
            upstream_band
        }
    } else if child_rank < last_rank {
        child.gaps.get(child_rank).copied().unwrap_or(downstream_band)
    } else {
        downstream_band
    };

    let attach_is_main = if child_horiz {
        attach_side == 1 || attach_side == 3
    } else {
        attach_side == 0 || attach_side == 2
    };
    if attach_is_main {
        let desired = if direct {
            port_cross
        } else {
            let size_cross = if child_horiz { child.size.height } else { child.size.width };
            let prefer_high = port_cross > size_cross * 0.5;
            if prefer_high { size_cross - 10.0 } else { 10.0 }
        };
        Some(ClusterTargetInfo {
            main_key: desired,
            cross_key: port_cross,
            desired_cross: desired,
        })
    } else {
        let travel_forward = if child_horiz {
            attach_side == 0
        } else {
            attach_side == 3
        };
        Some(ClusterTargetInfo {
            main_key: corridor_main,
            cross_key: if travel_forward { -port_cross } else { port_cross },
            desired_cross: corridor_main,
        })
    }
}

fn spread_cluster_ports(
    engine: &LayoutEngine<'_>,
    participants: &[Participant],
    plans: &mut [EdgePlan],
    v: usize,
    si: usize,
    boxes: &BTreeMap<usize, Rect>,
    parent_dir: Direction,
) {
    let d = parent_dir.normalized();
    let horiz = d.is_horizontal();
    let cross_of = |p: Point| if horiz { p.y } else { p.x };
    let rect = &boxes[&v];
    let c_cross = cross_of(rect.center());
    let rect_origin_cross = if horiz { rect.y } else { rect.x };
    let half_cross = if horiz { rect.height } else { rect.width } * 0.5;
    let usable = (half_cross - 6.0).max(0.0);

    for outgoing in [true, false] {
        let entering = !outgoing;
        let attach_side = if entering { upstream_side(d) } else { downstream_side(d) };
        let mut items: Vec<(usize, f64, ClusterTargetInfo, Option<f64>)> = Vec::new();
        for (pi, plan) in plans.iter().enumerate() {
            let is_endpoint = if outgoing { plan.a == v } else { plan.b == v };
            if !is_endpoint {
                continue;
            }
            let nv = if outgoing { plan.b } else { plan.a };
            let neighbor_cross = if participants[nv] == Participant::SelfBorder {
                c_cross
            } else if outgoing {
                plan.dummies
                    .first()
                    .map(|&(_, p)| cross_of(p))
                    .unwrap_or_else(|| cross_of(boxes[&nv].center()))
            } else {
                plan.dummies
                    .last()
                    .map(|&(_, p)| cross_of(p))
                    .unwrap_or_else(|| cross_of(boxes[&nv].center()))
            };
            let edge = &engine.diagram.edges[plan.edge_id];
            let endpoint = if entering { &edge.to } else { &edge.from };
            let info = cluster_border_target(engine, si, endpoint, entering, attach_side)
                .unwrap_or(ClusterTargetInfo {
                    main_key: 0.0,
                    cross_key: 0.0,
                    desired_cross: c_cross,
                });
            let has_target = endpoint != &engine.diagram.subgraphs[si].id;
            let desired = has_target
                .then(|| (rect_origin_cross + info.desired_cross - c_cross).clamp(-usable, usable));
            items.push((pi, neighbor_cross, info, desired));
        }
        if items.is_empty() {
            continue;
        }
        items.sort_unstable_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| a.2.main_key.total_cmp(&b.2.main_key))
                .then_with(|| a.2.cross_key.total_cmp(&b.2.cross_key))
                .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
        });
        let count = items.len();
        let min_step = if count > 1 {
            (usable * 2.0 / (count - 1) as f64).min(6.0)
        } else {
            0.0
        };
        let mut offsets: Vec<f64> = Vec::with_capacity(count);
        let mut i = 0;
        while i < count {
            if let Some(d) = items[i].3 {
                let mut j = i + 1;
                while j < count && items[j].3.map(|dj| (dj - d).abs() < 0.5).unwrap_or(false) {
                    j += 1;
                }
                let m = j - i;
                for k in 0..m {
                    let off = if m > 1 {
                        d + (k as f64 - (m as f64 - 1.0) * 0.5) * min_step
                    } else {
                        d
                    };
                    offsets.push(off.clamp(-usable, usable));
                }
                i = j;
            } else {
                let off = if count == 1 {
                    0.0
                } else {
                    -usable + 2.0 * usable * (i as f64 / (count - 1) as f64)
                };
                offsets.push(off);
                i += 1;
            }
        }
        // Enforce monotonic minimum separation in planar order while staying in bounds.
        for i in 1..count {
            if offsets[i] < offsets[i - 1] + min_step {
                offsets[i] = offsets[i - 1] + min_step;
            }
        }
        if count > 1 && offsets[count - 1] > usable {
            let overflow = offsets[count - 1] - usable;
            for off in &mut offsets {
                *off -= overflow;
            }
            for i in (0..count - 1).rev() {
                if offsets[i] > offsets[i + 1] - min_step {
                    offsets[i] = offsets[i + 1] - min_step;
                }
            }
        }
        for ((pi, _, _, _), off) in items.iter().zip(offsets) {
            let clamped = off.clamp(-usable, usable);
            if outgoing {
                plans[*pi].out_offset = clamped;
            } else {
                plans[*pi].in_offset = clamped;
            }
        }
    }
}

fn cluster_target_key(
    engine: &LayoutEngine<'_>,
    scope: Option<usize>,
    part: Participant,
    edge_k: usize,
    edge_ids: &[usize],
    entering_cluster: bool,
) -> (f64, f64) {
    let Participant::Cluster(si) = part else {
        return (0.0, 0.0);
    };
    let edge = &engine.diagram.edges[edge_ids[edge_k]];
    let endpoint = if entering_cluster { &edge.to } else { &edge.from };
    let parent_dir = engine.scope_dir(scope).normalized();
    let attach_side = if entering_cluster {
        upstream_side(parent_dir)
    } else {
        downstream_side(parent_dir)
    };
    match cluster_border_target(engine, si, endpoint, entering_cluster, attach_side) {
        Some(info) => (info.main_key, info.cross_key),
        None => (0.0, 0.0),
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
                let cy = if rect.height > 12.0 {
                    (c.y + offset_cross).clamp(rect.y + 6.0, rect.bottom() - 6.0)
                } else {
                    c.y
                };
                Point::new(anchor.x, cy)
            } else {
                let cx = if rect.width > 12.0 {
                    (c.x + offset_cross).clamp(rect.x + 6.0, rect.right() - 6.0)
                } else {
                    c.x
                };
                Point::new(cx, anchor.y)
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn route_self_border_edge(
    engine: &LayoutEngine<'_>,
    dir: Direction,
    child_part: Participant,
    child_rect: &Rect,
    a_is_border: bool,
    child_rank: usize,
    last_rank: usize,
    gaps: &[f64],
    scope_size: Size,
) -> Vec<Point> {
    let d = dir.normalized();
    let horiz = d.is_horizontal();
    let upstream_main = if horiz {
        if d == Direction::RL { scope_size.width - 4.0 } else { 4.0 }
    } else if d == Direction::BT {
        scope_size.height - 4.0
    } else {
        4.0
    };
    let downstream_main = if horiz {
        if d == Direction::RL { 4.0 } else { scope_size.width - 4.0 }
    } else if d == Direction::BT {
        4.0
    } else {
        scope_size.height - 4.0
    };
    let scope_cross = if horiz { scope_size.height } else { scope_size.width };

    if a_is_border {
        let target = port_with_offset(engine, child_part, d, child_rect, 0.0, false);
        let target_cross = if horiz { target.y } else { target.x };
        if child_rank == 0 {
            let border = if horiz {
                Point::new(upstream_main, target_cross)
            } else {
                Point::new(target_cross, upstream_main)
            };
            let elbow = if horiz {
                Point::new(upstream_main, target.y)
            } else {
                Point::new(target.x, upstream_main)
            };
            let mut pts = vec![border, elbow, target];
            simplify_polyline(&mut pts);
            return pts;
        }
        let corridor = gaps.get(child_rank - 1).copied().unwrap_or(upstream_main + 12.0);
        let prefer_high = target_cross > scope_cross * 0.5;
        let chan_cross = if prefer_high { scope_cross - 8.0 } else { 8.0 };
        let border = if horiz {
            Point::new(upstream_main, chan_cross)
        } else {
            Point::new(chan_cross, upstream_main)
        };
        let (p1, p2) = if horiz {
            (Point::new(corridor, chan_cross), Point::new(corridor, target.y))
        } else {
            (Point::new(chan_cross, corridor), Point::new(target.x, corridor))
        };
        let mut pts = vec![border, p1, p2, target];
        simplify_polyline(&mut pts);
        pts
    } else {
        let start = port_with_offset(engine, child_part, d, child_rect, 0.0, true);
        let start_cross = if horiz { start.y } else { start.x };
        if child_rank == last_rank {
            let border = if horiz {
                Point::new(downstream_main, start_cross)
            } else {
                Point::new(start_cross, downstream_main)
            };
            let elbow = if horiz {
                Point::new(downstream_main, start.y)
            } else {
                Point::new(start.x, downstream_main)
            };
            let mut pts = vec![start, elbow, border];
            simplify_polyline(&mut pts);
            return pts;
        }
        let corridor = gaps.get(child_rank).copied().unwrap_or(downstream_main - 12.0);
        let prefer_high = start_cross > scope_cross * 0.5;
        let chan_cross = if prefer_high { scope_cross - 8.0 } else { 8.0 };
        let border = if horiz {
            Point::new(downstream_main, chan_cross)
        } else {
            Point::new(chan_cross, downstream_main)
        };
        let (p1, p2) = if horiz {
            (Point::new(corridor, start.y), Point::new(corridor, chan_cross))
        } else {
            (Point::new(start.x, corridor), Point::new(chan_cross, corridor))
        };
        let mut pts = vec![start, p1, p2, border];
        simplify_polyline(&mut pts);
        pts
    }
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

#[derive(Debug, Clone, Copy, Default)]
struct ChannelInfo {
    border_rank: usize,
    port_rank: usize,
    gap_offset: f64,
    port_offset: f64,
}

type ChannelGroups = BTreeMap<(usize, u8), Vec<(f64, usize, usize)>>;
type SortGroup<K> = BTreeMap<K, Vec<((f64, f64), usize, usize)>>;
type PortGroups = BTreeMap<(Participant, bool), Vec<((f64, f64), f64, usize, usize)>>;

fn precompute_cluster_channels(
    engine: &LayoutEngine<'_>,
    origins: &BTreeMap<Option<usize>, Point>,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
) -> BTreeMap<(usize, usize), ChannelInfo> {
    let mut border_groups: ChannelGroups = BTreeMap::new();
    let mut gap_groups: SortGroup<(usize, usize, bool)> = BTreeMap::new();
    let mut port_groups: PortGroups = BTreeMap::new();

    for edge in &engine.diagram.edges {
        let owner = engine.edge_owner_scope(&edge.from, &edge.to);
        let origin = origins.get(&owner).copied().unwrap_or(Point::new(0.0, 0.0));
        let Some(local) = engine.scopes.get(&owner).and_then(|s| s.local_edges.iter().find(|le| le.edge_id == edge.id)) else {
            continue;
        };
        for (part, endpoint, local_pt, entering) in [
            (local.from_part, &edge.from, local.points.first().copied(), false),
            (local.to_part, &edge.to, local.points.last().copied(), true),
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
                border_groups.entry((si, side)).or_default().push((cross, edge.id, si));
                let key = cluster_border_target(engine, si, endpoint, entering, side)
                    .map(|info| (info.main_key, info.cross_key))
                    .unwrap_or((0.0, 0.0));
                let horiz = cl.direction.is_horizontal();
                let leaf_cross = nodes.get(endpoint).map(|nl| {
                    if horiz { nl.rect.center().y } else { nl.rect.center().x }
                });
                match engine.participant_in(Some(si), endpoint) {
                    Some(Participant::Node(ni)) => {
                        let nl = &nodes[&engine.diagram.nodes[ni].id];
                        let gap_idx = if entering { nl.rank.saturating_sub(1) } else { nl.rank };
                        gap_groups.entry((si, gap_idx, entering)).or_default().push((key, edge.id, si));
                        port_groups.entry((Participant::Node(ni), entering)).or_default().push((key, 0.0, edge.id, si));
                        break;
                    }
                    Some(Participant::Cluster(child_si)) if child_si != si => {
                        let child_cl = &clusters[&engine.diagram.subgraphs[child_si].id];
                        let child_rank = child_cl.rank.unwrap_or(0);
                        let gap_idx = if entering { child_rank.saturating_sub(1) } else { child_rank };
                        gap_groups.entry((si, gap_idx, entering)).or_default().push((key, edge.id, si));
                        let dir = cl.direction.normalized();
                        let (up, down) = upstream_downstream_faces(dir, &child_cl.rect);
                        let face_pt = if entering { up } else { down };
                        let face_cross = if horiz { face_pt.y } else { face_pt.x };
                        let half_cross = if horiz { child_cl.rect.height } else { child_cl.rect.width } * 0.5;
                        let raw_off = leaf_cross
                            .map(|lc| (lc - face_cross).clamp(-(half_cross * 0.7).min(36.0), (half_cross * 0.7).min(36.0)))
                            .unwrap_or(0.0);
                        port_groups.entry((Participant::Cluster(child_si), entering)).or_default().push((key, raw_off, edge.id, si));
                        bp = face_pt;
                        si = child_si;
                    }
                    _ => break,
                }
            }
        }
    }

    let mut ranks: BTreeMap<(usize, usize), ChannelInfo> = BTreeMap::new();
    for ((_si, _side), mut items) in border_groups {
        items.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (idx, &(_, edge_id, sg_idx)) in items.iter().enumerate() {
            ranks.entry((edge_id, sg_idx)).or_default().border_rank = idx;
        }
    }
    for ((si, _gap, _entering), mut items) in gap_groups {
        items.sort_unstable_by(|a, b| {
            a.0.0.total_cmp(&b.0.0)
                .then_with(|| a.0.1.total_cmp(&b.0.1))
                .then_with(|| a.1.cmp(&b.1))
        });
        let count = items.len();
        for (idx, &(_, edge_id, _)) in items.iter().enumerate() {
            let off = ((idx as f64 - (count as f64 - 1.0) * 0.5) * 4.5).clamp(-14.0, 14.0);
            ranks.entry((edge_id, si)).or_default().gap_offset = off;
        }
    }
    for ((_part, _entering), mut items) in port_groups {
        items.sort_unstable_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| a.0.0.total_cmp(&b.0.0))
                .then_with(|| a.0.1.total_cmp(&b.0.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        let count = items.len();
        let mut offsets: Vec<f64> = items.iter().map(|it| it.1).collect();
        for i in 1..count {
            if offsets[i] < offsets[i - 1] + 6.0 {
                offsets[i] = offsets[i - 1] + 6.0;
            }
        }
        if count > 1 {
            let mid = (offsets[0] + offsets[count - 1]) * 0.5;
            for off in &mut offsets {
                *off = (*off - mid).clamp(-36.0, 36.0);
            }
        }
        for (idx, (&(_, _, edge_id, sg_idx), off)) in items.iter().zip(offsets).enumerate() {
            let entry = ranks.entry((edge_id, sg_idx)).or_default();
            entry.port_offset = off;
            entry.port_rank = idx;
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
    channel_ranks: &BTreeMap<(usize, usize), ChannelInfo>,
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
    let info = channel_ranks.get(&(edge_id, sg_idx)).copied().unwrap_or_default();
    let port = port_with_offset(engine, child_part, dir, &child_rect, info.port_offset, !entering);

    let r = &cluster.rect;
    let side = border_side(r, border_pt);
    let last_rank = cluster.rank_spans.len().saturating_sub(1);
    let faces_0 = side == upstream_side(dir);
    let faces_last = side == downstream_side(dir);
    let direct = if entering {
        child_rank == 0 && faces_0
    } else {
        child_rank == last_rank && faces_last
    };
    let attach_is_main = if horiz { side == 1 || side == 3 } else { side == 0 || side == 2 };

    let upstream_band = match dir {
        Direction::TB | Direction::TD => (r.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5,
        Direction::BT => (r.bottom() - 10.0 + cluster.children_rect.bottom()) * 0.5,
        Direction::LR => (r.x + 10.0 + cluster.children_rect.x) * 0.5,
        Direction::RL => (r.right() - 10.0 + cluster.children_rect.right()) * 0.5,
    };
    let downstream_band = match dir {
        Direction::TB | Direction::TD => (r.bottom() - 10.0 + cluster.children_rect.bottom()) * 0.5,
        Direction::BT => (r.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5,
        Direction::LR => (r.right() - 10.0 + cluster.children_rect.right()) * 0.5,
        Direction::RL => (r.x + 10.0 + cluster.children_rect.x) * 0.5,
    };

    let corridor_main = if entering {
        if child_rank > 0 {
            cluster.gaps.get(child_rank - 1).copied().unwrap_or(upstream_band)
        } else {
            upstream_band
        }
    } else if child_rank < last_rank {
        cluster.gaps.get(child_rank).copied().unwrap_or(downstream_band)
    } else {
        downstream_band
    };

    let mut pts = vec![border_pt];
    if direct && attach_is_main {
        let title_l = cluster.title_origin.x - 5.0;
        let title_r = cluster.title_origin.x + cluster.title_text.width + 5.0;
        let hits_title = !horiz
            && side == 0
            && cluster.title_text.width > 0.5
            && ((border_pt.x > title_l && border_pt.x < title_r)
                || (port.x > title_l && port.x < title_r));
        if hits_title {
            let entry_x = if border_pt.x <= title_l || border_pt.x >= title_r {
                border_pt.x
            } else if border_pt.x - title_l < title_r - border_pt.x {
                (title_l - 4.0).max(r.x + 6.0)
            } else {
                (title_r + 4.0).min(r.right() - 6.0)
            };
            pts.push(Point::new(entry_x, border_pt.y));
            pts.push(Point::new(entry_x, upstream_band));
            pts.push(Point::new(port.x, upstream_band));
        } else {
            let traveling_positive = if horiz {
                port.y > border_pt.y
            } else {
                port.x > border_pt.x
            };
            let elbow_inset = if traveling_positive {
                4.0 + (5 - info.port_rank % 6) as f64 * 3.0
            } else {
                4.0 + (info.border_rank % 6) as f64 * 3.0
            };
            if horiz {
                let span = (port.x - border_pt.x).abs();
                if span > 1.0 {
                    let sign = if port.x > border_pt.x { 1.0 } else { -1.0 };
                    let ex = border_pt.x + sign * elbow_inset.min(span * 0.5);
                    pts.push(Point::new(ex, border_pt.y));
                    pts.push(Point::new(ex, port.y));
                }
            } else {
                let span = (port.y - border_pt.y).abs();
                if span > 1.0 {
                    let sign = if port.y > border_pt.y { 1.0 } else { -1.0 };
                    let ey = border_pt.y + sign * elbow_inset.min(span * 0.5);
                    pts.push(Point::new(border_pt.x, ey));
                    pts.push(Point::new(port.x, ey));
                }
            }
        }
    } else if !attach_is_main {
        // Orthogonal parent/child orientation: border_pt's cross coordinate already
        // sits on the child's main-axis gap or terminal padding band.
        let lane_main = if direct {
            if horiz { border_pt.y } else { border_pt.x }
        } else {
            corridor_main + info.gap_offset
        };
        if horiz {
            pts.push(Point::new(lane_main, border_pt.y));
            pts.push(Point::new(lane_main, port.y));
        } else {
            pts.push(Point::new(border_pt.x, lane_main));
            pts.push(Point::new(port.x, lane_main));
        }
    } else {
        // Same orientation, non-facing rank: travel along a dedicated padding channel
        // to the staggered empty corridor before/after the target rank, then to the port.
        let lane_main = if direct {
            corridor_main
        } else {
            corridor_main + info.gap_offset
        };
        let inset = 6.0 + (info.border_rank % 8) as f64 * 4.5;
        if horiz {
            let top_limit = r.y + 8.0 + cluster.title_text.height + 4.0;
            let chan_y = if port.y <= r.center().y {
                (top_limit + inset).min(cluster.children_rect.y - 4.0).max(top_limit)
            } else {
                r.bottom() - inset
            };
            pts.push(Point::new(border_pt.x, chan_y));
            pts.push(Point::new(lane_main, chan_y));
            pts.push(Point::new(lane_main, port.y));
        } else {
            let chan_x = if port.x <= r.center().x {
                r.x + inset
            } else {
                r.right() - inset
            };
            pts.push(Point::new(chan_x, border_pt.y));
            pts.push(Point::new(chan_x, lane_main));
            pts.push(Point::new(port.x, lane_main));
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
