use crate::ast::Direction;
use crate::font::TextLayout;
use crate::geom::{
    collinear_overlap_length, ray_polygon_intersection, segment_intersects_polygon,
    segment_intersects_rect, transverse_segment_intersection, Point, Rect, Size,
};
use crate::layout::order::LayeredGraph;
use crate::layout::{
    upstream_downstream_faces, ClusterLayout, EdgeLayout, LayoutEngine, LocalEdgeGeom, NodeLayout,
    Participant,
};
use crate::shape::boundary_port;
use crate::sorted_map::SortedMap;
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
#[inline(never)]
pub(crate) fn route_local_edges(
    engine: &LayoutEngine<'_>,
    scope: Option<usize>,
    dir: Direction,
    participants: &[Participant],
    boxes: &SortedMap<usize, Rect>,
    layered: &LayeredGraph,
    dummy_pts: &SortedMap<usize, Point>,
    edge_ids: &[usize],
    edge_atoms: Option<&[(usize, usize)]>,
    reversed: &[bool],
    self_loops: &[(usize, Participant, Participant)],
    gaps: &[f64],
    scope_size: Size,
    title_rects: &[Rect],
    cluster_rects: &[Rect],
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
        let (pf, pt, u, v) = if let Some(ea) = edge_atoms {
            let (u, v) = ea[k];
            (participants[u], participants[v], u, v)
        } else {
            let pf = engine.participant_in(scope, &edge.from).unwrap();
            let pt = engine.participant_in(scope, &edge.to).unwrap();
            let u = participants.iter().position(|&p| p == pf).unwrap();
            let v = participants.iter().position(|&p| p == pt).unwrap();
            (pf, pt, u, v)
        };
        let rev = reversed[k];
        let (a, b) = if rev { (v, u) } else { (u, v) };
        let mut dummies: Vec<(usize, Point)> = dummy_pts
            .iter()
            .filter(|(&vid, _)| layered.dummy_of[vid] == Some(k))
            .map(|(&vid, &pt)| (layered.rank_of[vid], pt))
            .collect();
        crate::geom::compact_sort(&mut dummies, |a, b| a.0.cmp(&b.0));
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
                && participants[p.a] != Participant::SelfBorder
                && participants[p.b] != Participant::SelfBorder
        })
        .collect();
    let _ = forward_pairs;

    // Spread ports across each participant's upstream/downstream face in planar order.
    for v in 0..participants.len() {
        if participants[v] == Participant::SelfBorder {
            continue;
        }
        let c_cross = cross_of(boxes[&v].center());
        let half_cross = if horiz {
            boxes[&v].height
        } else {
            boxes[&v].width
        } * 0.5;

        if let Participant::Cluster(si) = participants[v] {
            spread_cluster_ports(engine, participants, &mut plans, v, si, boxes, d);
            continue;
        }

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
                    plan.dummies
                        .first()
                        .map(|&(_, p)| cross_of(p))
                        .unwrap_or_else(|| cross_of(boxes[&plan.b].center()))
                } else {
                    plan.dummies
                        .last()
                        .map(|&(_, p)| cross_of(p))
                        .unwrap_or_else(|| cross_of(boxes[&plan.a].center()))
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
            crate::geom::compact_sort(&mut left, |a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
            });
            crate::geom::compact_sort(&mut right, |a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| plans[a.0].edge_id.cmp(&plans[b.0].edge_id))
            });
            crate::geom::compact_sort(&mut center, |a, b| {
                let key_for = |pi: usize| {
                    let plan = &plans[pi];
                    let neighbor = if outgoing {
                        participants[plan.b]
                    } else {
                        participants[plan.a]
                    };
                    if matches!(participants[v], Participant::Cluster(_)) {
                        cluster_target_key(
                            engine,
                            scope,
                            participants[v],
                            plan.k,
                            edge_ids,
                            !outgoing,
                        )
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
        plan.start = port_with_offset(
            engine,
            participants[plan.a],
            d,
            &boxes[&plan.a],
            plan.out_offset,
            true,
        );
        plan.end = port_with_offset(
            engine,
            participants[plan.b],
            d,
            &boxes[&plan.b],
            plan.in_offset,
            false,
        );
    }

    // Assign non-overlapping horizontal tracks in each inter-rank gap.
    let mut gap_runs: Vec<Vec<GapRun>> = (0..gaps.len()).map(|_| Vec::new()).collect();
    for plan in &plans {
        if participants[plan.a] == Participant::SelfBorder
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

    let mut track_y: SortedMap<(usize, usize, usize), f64> = SortedMap::new();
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
        crate::geom::compact_sort(&mut left_runs, |a, b| {
            b.c2.total_cmp(&a.c2)
                .then_with(|| a.c1.total_cmp(&b.c1))
                .then_with(|| a.port_mag.total_cmp(&b.port_mag))
                .then_with(|| a.edge_k.cmp(&b.edge_k))
                .then_with(|| a.leg.cmp(&b.leg))
        });
        crate::geom::compact_sort(&mut right_runs, |a, b| {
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
                let canonical_offset =
                    ((n_tracks - 1 - ti) as f64 - (n_tracks as f64 - 1.0) * 0.5) * step;
                track_y.insert(
                    (g, run.edge_k, run.leg),
                    gaps[g] + canonical_offset * d.sign(),
                );
            }
        }
    }

    let mut out = Vec::new();
    for plan in &plans {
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

    refine_perimeter_routes(
        engine,
        d,
        participants,
        boxes,
        &plans,
        &is_ring,
        gaps,
        scope_size,
        title_rects,
        cluster_rects,
        &mut out,
    );

    for &(edge_id, pf, pt) in self_loops {
        let v = participants.iter().position(|&p| p == pf).unwrap_or(0);
        let rect = boxes
            .get(&v)
            .copied()
            .unwrap_or(Rect::new(8.0, 8.0, 40.0, 30.0));
        let pts = route_self_loop(
            engine,
            d,
            pf,
            v,
            &rect,
            participants,
            boxes,
            title_rects,
            &out,
        );
        out.push(LocalEdgeGeom {
            edge_id,
            from_part: pf,
            to_part: pt,
            points: pts,
            reversed: false,
        });
    }
    crate::geom::compact_sort(&mut out, |a, b| a.edge_id.cmp(&b.edge_id));
    out
}

fn part_polygon(engine: &LayoutEngine<'_>, part: Participant, rect: &Rect) -> Vec<Point> {
    match part {
        Participant::Node(ni) => crate::shape::shape_polygon(engine.diagram.nodes[ni].shape, rect),
        _ => rect.corners().to_vec(),
    }
}

/// Geometric cost of a candidate polyline: heavy penalties for unrelated node
/// collisions and cluster-title hits, moderate penalties for transverse edge
/// crossings (exempting shared-endpoint fan corridors), and a tiny length/bend
/// tie-breaker for determinism and compactness.
fn score_candidate(
    pts: &[Point],
    src_v: usize,
    dst_v: usize,
    polys: &[(usize, Vec<Point>)],
    title_rects: &[Rect],
    committed: &[(usize, usize, Vec<Point>)],
) -> f64 {
    score_candidate_weighted(pts, src_v, dst_v, polys, title_rects, committed, 250.0)
}

#[allow(clippy::too_many_arguments)]
fn score_candidate_weighted(
    pts: &[Point],
    src_v: usize,
    dst_v: usize,
    polys: &[(usize, Vec<Point>)],
    title_rects: &[Rect],
    committed: &[(usize, usize, Vec<Point>)],
    title_cost: f64,
) -> f64 {
    let mut cost = polyline_len(pts) * 0.01 + pts.len().saturating_sub(2) as f64 * 1.5;
    for &(v, ref poly) in polys {
        if v == src_v || v == dst_v {
            continue;
        }
        if pts
            .windows(2)
            .any(|w| segment_intersects_polygon(w[0], w[1], poly))
        {
            cost += 10_000.0;
        }
    }
    for tr in title_rects {
        if pts
            .windows(2)
            .any(|w| segment_intersects_rect(w[0], w[1], tr))
        {
            cost += title_cost;
        }
    }
    let total_len = polyline_len(pts);
    for (cv, dw, cpts) in committed {
        let shares_src = *cv == src_v || *dw == src_v;
        let shares_dst = *cv == dst_v || *dw == dst_v;
        for (si1, w1) in pts.windows(2).enumerate() {
            for (si2, w2) in cpts.windows(2).enumerate() {
                if let Some((p, t1, t2)) =
                    transverse_segment_intersection(w1[0], w1[1], w2[0], w2[1])
                {
                    let d1_from = arc_len_to(pts, si1, t1);
                    let d2_from = arc_len_to(cpts, si2, t2);
                    let d1_to = total_len - d1_from;
                    let d2_to = polyline_len(cpts) - d2_from;
                    let fan1 = pts.first().unwrap().dist(pts.get(1).copied().unwrap_or(p)) + 12.0;
                    let fan2 = cpts
                        .first()
                        .unwrap()
                        .dist(cpts.get(1).copied().unwrap_or(p))
                        + 12.0;
                    if shares_src && d1_from <= fan1 && d2_from <= fan2 {
                        continue;
                    }
                    if shares_dst && d1_to <= fan1 && d2_to <= fan2 {
                        continue;
                    }
                    if p.dist(pts[0]) < 3.0 || p.dist(*pts.last().unwrap()) < 3.0 {
                        continue;
                    }
                    cost += 90.0;
                } else if !shares_src
                    && !shares_dst
                    && collinear_overlap_length(w1[0], w1[1], w2[0], w2[1]) > 6.0
                {
                    cost += 12.0;
                }
            }
        }
    }
    cost
}

fn arc_len_to(pts: &[Point], seg: usize, t: f64) -> f64 {
    let mut d = 0.0;
    for w in pts[..seg.min(pts.len().saturating_sub(1))].windows(2) {
        d += w[0].dist(w[1]);
    }
    if seg + 1 < pts.len() {
        d += pts[seg].dist(pts[seg + 1]) * t;
    }
    d
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn refine_perimeter_routes(
    engine: &LayoutEngine<'_>,
    dir: Direction,
    participants: &[Participant],
    boxes: &SortedMap<usize, Rect>,
    plans: &[EdgePlan],
    is_ring: &[bool],
    gaps: &[f64],
    scope_size: Size,
    title_rects: &[Rect],
    cluster_rects: &[Rect],
    out: &mut [LocalEdgeGeom],
) {
    let polys: Vec<(usize, Vec<Point>)> = boxes
        .iter()
        .filter(|(v, _)| participants[**v] != Participant::SelfBorder)
        .map(|(&v, r)| (v, part_polygon(engine, participants[v], r)))
        .collect();
    let horiz = dir.is_horizontal();
    let cross_of = |p: Point| if horiz { p.y } else { p.x };
    let main_of = |p: Point| if horiz { p.x } else { p.y };
    let make = |cross: f64, main: f64| {
        if horiz {
            Point::new(main, cross)
        } else {
            Point::new(cross, main)
        }
    };
    let (low_side, high_side) = if horiz { (0u8, 2u8) } else { (3u8, 1u8) };

    let has_node_hit = |pts: &[Point], a: usize, b: usize| -> bool {
        polys.iter().any(|(v, poly)| {
            *v != a
                && *v != b
                && pts
                    .windows(2)
                    .any(|w| segment_intersects_polygon(w[0], w[1], poly))
        })
    };

    // Commit clean non-ring edges first; re-route ring edges (longest span first),
    // forward edges that collide with an unrelated node, and long bypasses that
    // incur multiple transverse crossings in their gap channel.
    let base_committed: Vec<(usize, usize, Vec<Point>)> = plans
        .iter()
        .enumerate()
        .filter(|(pi, _)| !is_ring[*pi])
        .map(|(pi, p)| (p.a, p.b, out[pi].points.clone()))
        .collect();
    let mut candidates_idx: Vec<usize> = (0..plans.len())
        .filter(|&pi| {
            if participants[plans[pi].a] == Participant::SelfBorder
                || participants[plans[pi].b] == Participant::SelfBorder
            {
                return false;
            }
            if is_ring[pi] || has_node_hit(&out[pi].points, plans[pi].a, plans[pi].b) {
                return true;
            }
            let others: Vec<(usize, usize, Vec<Point>)> = base_committed
                .iter()
                .filter(|c| {
                    c.2.first() != out[pi].points.first() || c.2.last() != out[pi].points.last()
                })
                .cloned()
                .collect();
            let baseline = polyline_len(&out[pi].points) * 0.01
                + out[pi].points.len().saturating_sub(2) as f64 * 1.5;
            let sc = score_candidate(
                &out[pi].points,
                plans[pi].a,
                plans[pi].b,
                &polys,
                &[],
                &others,
            );
            if !plans[pi].dummies.is_empty() && sc - baseline >= 80.0 {
                return true;
            }
            if plans.len() <= 16 && sc - baseline >= 80.0 {
                return true;
            }
            false
        })
        .collect();
    if !candidates_idx.is_empty() {
        crate::geom::compact_sort(&mut candidates_idx, |&pa, &pb| {
            let a = &plans[pa];
            let b = &plans[pb];
            (!is_ring[pa], std::cmp::Reverse(a.dummies.len()), a.edge_id).cmp(&(
                !is_ring[pb],
                std::cmp::Reverse(b.dummies.len()),
                b.edge_id,
            ))
        });

        let is_candidate: Vec<bool> = {
            let mut v = vec![false; plans.len()];
            for &pi in &candidates_idx {
                v[pi] = true;
            }
            v
        };
        let mut committed: Vec<(usize, usize, Vec<Point>)> = plans
            .iter()
            .enumerate()
            .filter(|(pi, _)| !is_candidate[*pi])
            .map(|(pi, p)| (p.a, p.b, out[pi].points.clone()))
            .collect();
        let lane_used: SortedMap<(u8, i32), usize> = SortedMap::new();

        for pi in candidates_idx {
            let plan = &plans[pi];
            let (src_v, dst_v) = if is_ring[pi] {
                (plan.b, plan.a)
            } else {
                (plan.a, plan.b)
            };
            let src_r = boxes[&src_v];
            let dst_r = boxes[&dst_v];
            let mut best_pts = out[pi].points.clone();
            if is_ring[pi] {
                best_pts.reverse();
            }
            let mut best_cost =
                score_candidate(&best_pts, src_v, dst_v, &polys, title_rects, &committed);

            let s_main = main_of(src_r.center());
            let d_main = main_of(dst_r.center());
            let s_hm = if horiz { src_r.width } else { src_r.height } * 0.5;
            let d_hm = if horiz { dst_r.width } else { dst_r.height } * 0.5;
            let span_lo = (s_main - s_hm).min(d_main - d_hm) - 12.0;
            let span_hi = (s_main + s_hm).max(d_main + d_hm) + 12.0;

            let src_cross_lo =
                cross_of(src_r.center()) - if horiz { src_r.height } else { src_r.width } * 0.5;
            let src_cross_hi =
                cross_of(src_r.center()) + if horiz { src_r.height } else { src_r.width } * 0.5;
            let dst_cross_lo =
                cross_of(dst_r.center()) - if horiz { dst_r.height } else { dst_r.width } * 0.5;
            let dst_cross_hi =
                cross_of(dst_r.center()) + if horiz { dst_r.height } else { dst_r.width } * 0.5;

            let mut obs_lo = src_cross_lo.min(dst_cross_lo);
            let mut obs_hi = src_cross_hi.max(dst_cross_hi);
            for (&v, r) in boxes.iter() {
                if v == src_v || v == dst_v || participants[v] == Participant::SelfBorder {
                    continue;
                }
                let rm0 = main_of(Point::new(r.x, r.y));
                let rm1 = main_of(Point::new(r.right(), r.bottom()));
                let (m0, m1) = (rm0.min(rm1), rm0.max(rm1));
                if m1 < span_lo || m0 > span_hi {
                    continue;
                }
                let c = cross_of(r.center());
                let hc = if horiz { r.height } else { r.width } * 0.5;
                obs_lo = obs_lo.min(c - hc);
                obs_hi = obs_hi.max(c + hc);
            }

            let r_src = if is_ring[pi] {
                plan.ra + plan.dummies.len() + 1
            } else {
                plan.ra
            };
            let r_dst = if is_ring[pi] {
                plan.ra
            } else {
                plan.ra + plan.dummies.len() + 1
            };
            let _ = scope_size;
            let last_rank = gaps.len();
            let (mut min_main, mut max_main) = (f64::INFINITY, f64::NEG_INFINITY);
            for (&bv, br) in boxes.iter() {
                if participants[bv] == Participant::SelfBorder {
                    continue;
                }
                let m0 = main_of(Point::new(br.x, br.y));
                let m1 = main_of(Point::new(br.right(), br.bottom()));
                min_main = min_main.min(m0.min(m1));
                max_main = max_main.max(m0.max(m1));
            }
            let outer_up = min_main - 14.0;
            let outer_down = max_main + 14.0;
            let g_before_src = if r_src > 0 {
                gaps.get(r_src - 1).copied()
            } else {
                Some(outer_up)
            };
            let g_after_src = if r_src < last_rank {
                gaps.get(r_src).copied()
            } else {
                Some(outer_down)
            };
            let g_before_dst = if r_dst > 0 {
                gaps.get(r_dst - 1).copied()
            } else {
                Some(outer_up)
            };
            let g_after_dst = if r_dst < last_rank {
                gaps.get(r_dst).copied()
            } else {
                Some(outer_down)
            };

            for chan_side in [low_side, high_side] {
                for lane in 0..5usize {
                    let chan_cross = (if chan_side == low_side {
                        obs_lo - 10.0 - lane as f64 * 7.0
                    } else {
                        obs_hi + 10.0 + lane as f64 * 7.0
                    })
                    .max(4.0);
                    let lane_key = (chan_side, (chan_cross * 0.5).round() as i32);
                    let reuse_penalty = lane_used.get(&lane_key).copied().unwrap_or(0) as f64 * 6.0;

                    for slot in 0..3usize {
                        let port_off = (slot as f64 - 1.0) * 9.0;
                        let direct_src =
                            side_port(engine, participants[src_v], &src_r, chan_side, port_off);
                        let direct_dst =
                            side_port(engine, participants[dst_v], &dst_r, chan_side, port_off);

                        // Family A: direct side-port U-route (3 segments).
                        let mut ua = vec![
                            direct_src,
                            make(chan_cross, main_of(direct_src)),
                            make(chan_cross, main_of(direct_dst)),
                            direct_dst,
                        ];
                        simplify_polyline(&mut ua);
                        let ca =
                            score_candidate(&ua, src_v, dst_v, &polys, title_rects, &committed)
                                + reuse_penalty;
                        if ca < best_cost - 1e-6 {
                            best_cost = ca;
                            best_pts = ua;
                        }

                        // Family B: gap-assisted perimeter route (exits via inter-rank gap
                        // so same-rank obstacles beside the node never block the stub).
                        let up_src = port_with_offset(
                            engine,
                            participants[src_v],
                            dir,
                            &src_r,
                            port_off,
                            false,
                        );
                        let down_src = port_with_offset(
                            engine,
                            participants[src_v],
                            dir,
                            &src_r,
                            port_off,
                            true,
                        );
                        let up_dst = port_with_offset(
                            engine,
                            participants[dst_v],
                            dir,
                            &dst_r,
                            port_off,
                            false,
                        );
                        let down_dst = port_with_offset(
                            engine,
                            participants[dst_v],
                            dir,
                            &dst_r,
                            port_off,
                            true,
                        );

                        let src_entries: [(Point, Option<f64>); 3] = [
                            (direct_src, None),
                            (up_src, g_before_src),
                            (down_src, g_after_src),
                        ];
                        let dst_entries: [(Point, Option<f64>); 3] = [
                            (direct_dst, None),
                            (up_dst, g_before_dst),
                            (down_dst, g_after_dst),
                        ];
                        for (sp, sg) in src_entries {
                            for (dp, dg) in dst_entries {
                                if sg.is_none() && dg.is_none() {
                                    continue;
                                }
                                let mut pts = vec![sp];
                                let cur_m = if let Some(gm) = sg {
                                    pts.push(make(cross_of(sp), gm));
                                    pts.push(make(chan_cross, gm));
                                    gm
                                } else {
                                    let m = main_of(sp);
                                    pts.push(make(chan_cross, m));
                                    m
                                };
                                if let Some(gm) = dg {
                                    if (gm - cur_m).abs() > 0.5 {
                                        pts.push(make(chan_cross, gm));
                                    }
                                    pts.push(make(cross_of(dp), gm));
                                } else {
                                    pts.push(make(chan_cross, main_of(dp)));
                                }
                                pts.push(dp);
                                simplify_polyline(&mut pts);
                                let c = score_candidate(
                                    &pts,
                                    src_v,
                                    dst_v,
                                    &polys,
                                    title_rects,
                                    &committed,
                                ) + reuse_penalty
                                    + 2.0;
                                if c < best_cost - 1e-6 {
                                    best_cost = c;
                                    best_pts = pts;
                                }
                            }
                        }
                    }
                }
            }
            if is_ring[pi] {
                best_pts.reverse();
            }
            out[pi].points = best_pts;
            committed.push((src_v, dst_v, out[pi].points.clone()));
        }
    }

    // Local cluster-title detours: replace any title-crossing sub-chain with a
    // clean orthogonal bypass around the header clearance box, preserving tangents.
    if !title_rects.is_empty() {
        let mut committed_all: Vec<(usize, usize, Vec<Point>)> = plans
            .iter()
            .enumerate()
            .map(|(pi, p)| (p.a, p.b, out[pi].points.clone()))
            .collect();
        for pi in 0..plans.len() {
            let a = plans[pi].a;
            let b = plans[pi].b;
            let others: Vec<(usize, usize, Vec<Point>)> = committed_all
                .iter()
                .enumerate()
                .filter(|(idx, _)| *idx != pi)
                .map(|(_, c)| c.clone())
                .collect();
            let fixed = detour_around_titles(
                &out[pi].points,
                a,
                b,
                &polys,
                title_rects,
                cluster_rects,
                &others,
            );
            committed_all[pi].2 = fixed.clone();
            out[pi].points = fixed;
        }
    }
}

fn strictly_outside(p: Point, r: &Rect) -> bool {
    p.x < r.x - 0.5 || p.x > r.right() + 0.5 || p.y < r.y - 0.5 || p.y > r.bottom() + 0.5
}

fn push_ortho(out: &mut Vec<Point>, from: Point, to: Point, vert_first: bool) {
    if (from.x - to.x).abs() < 0.5 || (from.y - to.y).abs() < 0.5 {
        out.push(to);
    } else if vert_first {
        out.push(Point::new(from.x, to.y));
        out.push(to);
    } else {
        out.push(Point::new(to.x, from.y));
        out.push(to);
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn detour_around_titles(
    pts: &[Point],
    src_v: usize,
    dst_v: usize,
    polys: &[(usize, Vec<Point>)],
    title_rects: &[Rect],
    cluster_rects: &[Rect],
    others: &[(usize, usize, Vec<Point>)],
) -> Vec<Point> {
    let mut best_pts = pts.to_vec();
    for _ in 0..4 {
        let Some((ti, seg_i)) = best_pts.windows(2).enumerate().find_map(|(si, w)| {
            title_rects
                .iter()
                .position(|tr| segment_intersects_rect(w[0], w[1], &tr.expand(-1.0)))
                .map(|ti| (ti, si))
        }) else {
            break;
        };
        let tr = title_rects[ti];
        let obs = tr.expand(5.0);
        let mut i = seg_i;
        while i > 0 && !strictly_outside(best_pts[i], &obs) {
            i -= 1;
        }
        let mut j = seg_i + 1;
        while j + 1 < best_pts.len() && !strictly_outside(best_pts[j], &obs) {
            j += 1;
        }
        let a = best_pts[i];
        let b = best_pts[j];
        if !strictly_outside(a, &obs) || !strictly_outside(b, &obs) {
            break;
        }
        let a_vert = if i > 0 {
            (best_pts[i - 1].x - a.x).abs() < 0.5
        } else {
            (a.x - best_pts[1].x).abs() < 0.5
        };
        let b_vert = if j + 1 < best_pts.len() {
            (best_pts[j + 1].x - b.x).abs() < 0.5
        } else {
            (best_pts[j - 1].x - b.x).abs() < 0.5
        };
        let corners = [
            Point::new(obs.x, obs.y),
            Point::new(obs.right(), obs.y),
            Point::new(obs.right(), obs.bottom()),
            Point::new(obs.x, obs.bottom()),
        ];
        let side_pen = |c: Point| -> f64 {
            let Some(cr) = cluster_rects.get(ti) else {
                return 0.0;
            };
            let cramped_left = c.x <= obs.x + 0.5 && obs.x - cr.x < 22.0;
            let cramped_right = c.x >= obs.right() - 0.5 && cr.right() - obs.right() < 22.0;
            if cramped_left || cramped_right {
                60.0
            } else {
                0.0
            }
        };
        let mut best_cost =
            score_candidate_weighted(&best_pts, src_v, dst_v, polys, title_rects, others, 3_000.0);
        let mut round_pts = best_pts.clone();
        for (av_pen, av) in [(0.0, a_vert), (3.0, !a_vert)] {
            for (bv_pen, bv_end_horiz) in [(0.0, b_vert), (3.0, !b_vert)] {
                let pen = av_pen + bv_pen;
                for (ci, &c1) in corners.iter().enumerate() {
                    for (dir_s, count) in [(1usize, 1usize), (3, 1), (1, 2), (3, 2)] {
                        let c2 = corners[(ci + dir_s * count) % 4];
                        let mut mid = Vec::with_capacity(9);
                        mid.push(a);
                        push_ortho(&mut mid, a, c1, av);
                        if count == 2 {
                            mid.push(corners[(ci + dir_s) % 4]);
                        }
                        mid.push(c2);
                        push_ortho(&mut mid, c2, b, !bv_end_horiz);
                        mid.push(b);
                        simplify_polyline(&mut mid);
                        if mid.windows(2).any(|w| {
                            segment_intersects_rect(w[0], w[1], &tr.expand(-0.5))
                                || polys.iter().any(|(v, poly)| {
                                    *v != src_v
                                        && *v != dst_v
                                        && segment_intersects_polygon(w[0], w[1], poly)
                                })
                        }) {
                            continue;
                        }
                        let mut cand = Vec::with_capacity(best_pts.len() + mid.len());
                        cand.extend_from_slice(&best_pts[..i]);
                        cand.extend_from_slice(&mid);
                        cand.extend_from_slice(&best_pts[j + 1..]);
                        simplify_polyline(&mut cand);
                        let cost = score_candidate_weighted(
                            &cand,
                            src_v,
                            dst_v,
                            polys,
                            title_rects,
                            others,
                            3_000.0,
                        ) + pen
                            + side_pen(c1)
                            + side_pen(c2);
                        if cost < best_cost - 1e-6 {
                            best_cost = cost;
                            round_pts = cand;
                        }
                    }
                }
            }
        }
        if round_pts.len() == best_pts.len()
            && round_pts
                .iter()
                .zip(best_pts.iter())
                .all(|(p, q)| p.dist(*q) < 1e-4)
        {
            break;
        }
        best_pts = round_pts;
    }
    best_pts
}

fn polyline_len(pts: &[Point]) -> f64 {
    pts.windows(2).map(|w| w[0].dist(w[1])).sum()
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
        0 | 2 => offset.clamp(
            -(rect.width * 0.5 - 6.0).max(0.0),
            (rect.width * 0.5 - 6.0).max(0.0),
        ),
        _ => offset.clamp(
            -(rect.height * 0.5 - 6.0).max(0.0),
            (rect.height * 0.5 - 6.0).max(0.0),
        ),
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
        Direction::TB | Direction::TD => {
            (child.size.height - 10.0 + child.children_rect.bottom()) * 0.5
        }
        Direction::BT => (10.0 + title_h + child.children_rect.y) * 0.5,
        Direction::LR => (child.size.width - 10.0 + child.children_rect.right()) * 0.5,
        Direction::RL => (10.0 + child.children_rect.x) * 0.5,
    };
    let corridor_main = if entering {
        if child_rank > 0 {
            child
                .gaps
                .get(child_rank - 1)
                .copied()
                .unwrap_or(upstream_band)
        } else {
            upstream_band
        }
    } else if child_rank < last_rank {
        child
            .gaps
            .get(child_rank)
            .copied()
            .unwrap_or(downstream_band)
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
            let size_cross = if child_horiz {
                child.size.height
            } else {
                child.size.width
            };
            let prefer_high = port_cross > size_cross * 0.5;
            if prefer_high {
                size_cross - 10.0
            } else {
                10.0
            }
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
            cross_key: if travel_forward {
                -port_cross
            } else {
                port_cross
            },
            desired_cross: corridor_main,
        })
    }
}

#[inline(never)]
fn spread_cluster_ports(
    engine: &LayoutEngine<'_>,
    participants: &[Participant],
    plans: &mut [EdgePlan],
    v: usize,
    si: usize,
    boxes: &SortedMap<usize, Rect>,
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
        let attach_side = if entering {
            upstream_side(d)
        } else {
            downstream_side(d)
        };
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
        crate::geom::compact_sort(&mut items, |a, b| {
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
    let endpoint = if entering_cluster {
        &edge.to
    } else {
        &edge.from
    };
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
                let dx = if matches!(dir.normalized(), Direction::RL) {
                    -sign
                } else {
                    sign
                };
                Point::new(shifted.x + dx * 200.0, shifted.y)
            } else {
                let dy = if matches!(dir.normalized(), Direction::BT) {
                    -sign
                } else {
                    sign
                };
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
        if d == Direction::RL {
            scope_size.width - 4.0
        } else {
            4.0
        }
    } else if d == Direction::BT {
        scope_size.height - 4.0
    } else {
        4.0
    };
    let downstream_main = if horiz {
        if d == Direction::RL {
            4.0
        } else {
            scope_size.width - 4.0
        }
    } else if d == Direction::BT {
        4.0
    } else {
        scope_size.height - 4.0
    };
    let scope_cross = if horiz {
        scope_size.height
    } else {
        scope_size.width
    };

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
        let corridor = gaps
            .get(child_rank - 1)
            .copied()
            .unwrap_or(upstream_main + 12.0);
        let prefer_high = target_cross > scope_cross * 0.5;
        let chan_cross = if prefer_high { scope_cross - 8.0 } else { 8.0 };
        let border = if horiz {
            Point::new(upstream_main, chan_cross)
        } else {
            Point::new(chan_cross, upstream_main)
        };
        let (p1, p2) = if horiz {
            (
                Point::new(corridor, chan_cross),
                Point::new(corridor, target.y),
            )
        } else {
            (
                Point::new(chan_cross, corridor),
                Point::new(target.x, corridor),
            )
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
        let corridor = gaps
            .get(child_rank)
            .copied()
            .unwrap_or(downstream_main - 12.0);
        let prefer_high = start_cross > scope_cross * 0.5;
        let chan_cross = if prefer_high { scope_cross - 8.0 } else { 8.0 };
        let border = if horiz {
            Point::new(downstream_main, chan_cross)
        } else {
            Point::new(chan_cross, downstream_main)
        };
        let (p1, p2) = if horiz {
            (
                Point::new(corridor, start.y),
                Point::new(corridor, chan_cross),
            )
        } else {
            (
                Point::new(start.x, corridor),
                Point::new(chan_cross, corridor),
            )
        };
        let mut pts = vec![start, p1, p2, border];
        simplify_polyline(&mut pts);
        pts
    }
}

#[allow(clippy::too_many_arguments)]
fn route_self_loop(
    engine: &LayoutEngine<'_>,
    dir: Direction,
    pf: Participant,
    v: usize,
    rect: &Rect,
    participants: &[Participant],
    boxes: &SortedMap<usize, Rect>,
    title_rects: &[Rect],
    committed_edges: &[LocalEdgeGeom],
) -> Vec<Point> {
    let polys: Vec<(usize, Vec<Point>)> = boxes
        .iter()
        .filter(|(bv, _)| **bv != v && participants[**bv] != Participant::SelfBorder)
        .map(|(&bv, r)| (bv, part_polygon(engine, participants[bv], r)))
        .collect();
    let committed: Vec<(usize, usize, Vec<Point>)> = committed_edges
        .iter()
        .map(|e| {
            let a = participants
                .iter()
                .position(|&p| p == e.from_part)
                .unwrap_or(usize::MAX);
            let b = participants
                .iter()
                .position(|&p| p == e.to_part)
                .unwrap_or(usize::MAX);
            (a, b, e.points.clone())
        })
        .collect();
    let preferred: [u8; 4] = if dir.is_horizontal() {
        [0, 2, 1, 3]
    } else {
        [1, 3, 0, 2]
    };
    let mut best: Option<(f64, Vec<Point>)> = None;
    for (rank_i, &side) in preferred.iter().enumerate() {
        let p1 = side_port(engine, pf, rect, side, -10.0);
        let p2 = side_port(engine, pf, rect, side, 10.0);
        let reach = 22.0;
        let out1 = match side {
            0 => Point::new(p1.x, (rect.y - reach).max(4.0)),
            2 => Point::new(p1.x, rect.bottom() + reach),
            3 => Point::new((rect.x - reach).max(4.0), p1.y),
            _ => Point::new(rect.right() + reach, p1.y),
        };
        let out2 = match side {
            0 => Point::new(p2.x, out1.y),
            2 => Point::new(p2.x, out1.y),
            3 => Point::new(out1.x, p2.y),
            _ => Point::new(out1.x, p2.y),
        };
        let mut pts = vec![p1, out1, out2, p2];
        simplify_polyline(&mut pts);
        let cost =
            score_candidate(&pts, v, v, &polys, title_rects, &committed) + rank_i as f64 * 3.0;
        if best
            .as_ref()
            .map(|(bc, _)| cost < *bc - 1e-6)
            .unwrap_or(true)
        {
            best = Some((cost, pts));
        }
    }
    best.map(|(_, p)| p).unwrap_or_else(|| {
        let c = rect.center();
        vec![
            Point::new(rect.right(), c.y - 10.0),
            Point::new(rect.right() + 20.0, c.y - 10.0),
            Point::new(rect.right() + 20.0, c.y + 10.0),
            Point::new(rect.right(), c.y + 10.0),
        ]
    })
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

#[inline(never)]
pub(crate) fn stitch_all_edges(
    engine: &LayoutEngine<'_>,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
) -> Vec<EdgeLayout> {
    let mut origins: SortedMap<Option<usize>, Point> = SortedMap::new();
    origins.insert(
        None,
        Point::new(
            engine.diagram.config.diagram_padding,
            engine.diagram.config.diagram_padding,
        ),
    );
    for cl in clusters.values() {
        let si = engine.sg_idx[&cl.id];
        origins.insert(Some(si), Point::new(cl.rect.x, cl.rect.y));
    }

    let channel_ranks = precompute_cluster_channels(engine, &origins, nodes, clusters);
    let mut out = Vec::with_capacity(engine.diagram.edges.len());

    for edge in &engine.diagram.edges {
        let owner = engine.edge_scope.get(edge.id).copied().unwrap_or(None);
        let origin = origins.get(&owner).copied().unwrap_or(Point::new(0.0, 0.0));
        let local = engine
            .scopes
            .get(&owner)
            .and_then(|s| s.local_edges.iter().find(|le| le.edge_id == edge.id));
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

    let named_clusters: Vec<&ClusterLayout> = clusters
        .values()
        .filter(|cl| !cl.title.trim().is_empty() && cl.title_text.width > 0.5)
        .collect();
    let title_rects: Vec<Rect> = named_clusters
        .iter()
        .map(|cl| crate::layout::compound::title_clearance_rect(cl))
        .collect();
    let cluster_rects: Vec<Rect> = named_clusters.iter().map(|cl| cl.rect).collect();
    if !title_rects.is_empty() {
        let polys: Vec<(usize, Vec<Point>)> = engine
            .diagram
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(ni, n)| {
                let nl = nodes.get(&n.id)?;
                Some((ni, crate::shape::shape_polygon(n.shape, &nl.rect)))
            })
            .collect();
        let key_of = |id: &str| -> usize {
            if let Some(&ni) = engine.node_idx.get(id) {
                ni
            } else {
                engine.diagram.nodes.len()
                    + engine.sg_idx.get(id).copied().unwrap_or(usize::MAX / 2)
            }
        };
        for idx in 0..out.len() {
            if !out[idx].points.windows(2).any(|w| {
                title_rects
                    .iter()
                    .any(|tr| segment_intersects_rect(w[0], w[1], &tr.expand(-1.0)))
            }) {
                continue;
            }
            let sv = key_of(&out[idx].from);
            let dv = key_of(&out[idx].to);
            let others: Vec<(usize, usize, Vec<Point>)> = out
                .iter()
                .enumerate()
                .filter(|(oi, e)| {
                    *oi != idx
                        && !matches!(
                            engine.diagram.edges[e.id].line,
                            crate::ast::EdgeLine::Invisible
                        )
                })
                .map(|(_, e)| (key_of(&e.from), key_of(&e.to), e.points.clone()))
                .collect();
            let pts = detour_around_titles(
                &out[idx].points,
                sv,
                dv,
                &polys,
                &title_rects,
                &cluster_rects,
                &others,
            );
            if pts.len() >= 2 {
                out[idx].start_tangent = unit_dir(pts[0], pts[1]);
                out[idx].end_tangent = unit_dir(pts[pts.len() - 2], pts[pts.len() - 1]);
                out[idx].points = pts;
            }
        }
    }

    // Second pass: place labels with full visibility of all routed edges.
    let mut placed_labels: Vec<Rect> = Vec::new();
    for idx in 0..out.len() {
        let edge_id = out[idx].id;
        let edge = &engine.diagram.edges[edge_id];
        if let Some(raw_label) = &edge.label {
            if !raw_label.trim().is_empty() && !matches!(edge.line, crate::ast::EdgeLine::Invisible)
            {
                let tl = engine.fonts.layout_text(
                    raw_label,
                    engine.diagram.config.font_size * 0.88,
                    engine.diagram.config.max_label_width * 0.75,
                );
                let rect = place_edge_label(
                    &out[idx].points,
                    &tl,
                    nodes,
                    clusters,
                    &placed_labels,
                    &out,
                    edge_id,
                    engine.diagram.config.cluster_header_left,
                );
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

type ChannelGroups = SortedMap<(usize, u8), Vec<(f64, usize, usize)>>;
type SortGroup<K> = SortedMap<K, Vec<((f64, f64), usize, usize)>>;
type PortGroups = SortedMap<(Participant, bool), Vec<((f64, f64), f64, usize, usize)>>;

#[inline(never)]
fn precompute_cluster_channels(
    engine: &LayoutEngine<'_>,
    origins: &SortedMap<Option<usize>, Point>,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
) -> SortedMap<(usize, usize), ChannelInfo> {
    let mut border_groups: ChannelGroups = SortedMap::new();
    let mut gap_groups: SortGroup<(usize, usize, bool)> = SortedMap::new();
    let mut port_groups: PortGroups = SortedMap::new();

    for edge in &engine.diagram.edges {
        let owner = engine.edge_scope.get(edge.id).copied().unwrap_or(None);
        let origin = origins.get(&owner).copied().unwrap_or(Point::new(0.0, 0.0));
        let Some(local) = engine
            .scopes
            .get(&owner)
            .and_then(|s| s.local_edges.iter().find(|le| le.edge_id == edge.id))
        else {
            continue;
        };
        for (part, endpoint, local_pt, entering) in [
            (
                local.from_part,
                &edge.from,
                local.points.first().copied(),
                false,
            ),
            (local.to_part, &edge.to, local.points.last().copied(), true),
        ] {
            let Participant::Cluster(mut si) = part else {
                continue;
            };
            let Some(mut bp) = local_pt.map(|p| Point::new(p.x + origin.x, p.y + origin.y)) else {
                continue;
            };
            loop {
                if engine.diagram.subgraphs[si].id == *endpoint {
                    break;
                }
                let cl = &clusters[&engine.diagram.subgraphs[si].id];
                let side = border_side(&cl.rect, bp);
                let cross = if side == 1 || side == 3 { bp.y } else { bp.x };
                border_groups
                    .entry((si, side))
                    .or_default()
                    .push((cross, edge.id, si));
                let key = cluster_border_target(engine, si, endpoint, entering, side)
                    .map(|info| (info.main_key, info.cross_key))
                    .unwrap_or((0.0, 0.0));
                let horiz = cl.direction.is_horizontal();
                let leaf_cross = nodes.get(endpoint).map(|nl| {
                    if horiz {
                        nl.rect.center().y
                    } else {
                        nl.rect.center().x
                    }
                });
                match engine.participant_in(Some(si), endpoint) {
                    Some(Participant::Node(ni)) => {
                        let nl = &nodes[&engine.diagram.nodes[ni].id];
                        let gap_idx = if entering {
                            nl.rank.saturating_sub(1)
                        } else {
                            nl.rank
                        };
                        gap_groups
                            .entry((si, gap_idx, entering))
                            .or_default()
                            .push((key, edge.id, si));
                        port_groups
                            .entry((Participant::Node(ni), entering))
                            .or_default()
                            .push((key, 0.0, edge.id, si));
                        break;
                    }
                    Some(Participant::Cluster(child_si)) if child_si != si => {
                        let child_cl = &clusters[&engine.diagram.subgraphs[child_si].id];
                        let child_rank = child_cl.rank.unwrap_or(0);
                        let gap_idx = if entering {
                            child_rank.saturating_sub(1)
                        } else {
                            child_rank
                        };
                        gap_groups
                            .entry((si, gap_idx, entering))
                            .or_default()
                            .push((key, edge.id, si));
                        let dir = cl.direction.normalized();
                        let (up, down) = upstream_downstream_faces(dir, &child_cl.rect);
                        let face_pt = if entering { up } else { down };
                        let face_cross = if horiz { face_pt.y } else { face_pt.x };
                        let half_cross = if horiz {
                            child_cl.rect.height
                        } else {
                            child_cl.rect.width
                        } * 0.5;
                        let raw_off = leaf_cross
                            .map(|lc| {
                                (lc - face_cross).clamp(
                                    -(half_cross * 0.7).min(36.0),
                                    (half_cross * 0.7).min(36.0),
                                )
                            })
                            .unwrap_or(0.0);
                        port_groups
                            .entry((Participant::Cluster(child_si), entering))
                            .or_default()
                            .push((key, raw_off, edge.id, si));
                        bp = face_pt;
                        si = child_si;
                    }
                    _ => break,
                }
            }
        }
    }

    let mut ranks: SortedMap<(usize, usize), ChannelInfo> = SortedMap::new();
    for ((_si, _side), mut items) in border_groups {
        crate::geom::compact_sort(&mut items, |a, b| {
            a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1))
        });
        for (idx, &(_, edge_id, sg_idx)) in items.iter().enumerate() {
            ranks.entry((edge_id, sg_idx)).or_default().border_rank = idx;
        }
    }
    for ((si, _gap, _entering), mut items) in gap_groups {
        crate::geom::compact_sort(&mut items, |a, b| {
            a.0 .0
                .total_cmp(&b.0 .0)
                .then_with(|| a.0 .1.total_cmp(&b.0 .1))
                .then_with(|| a.1.cmp(&b.1))
        });
        let count = items.len();
        for (idx, &(_, edge_id, _)) in items.iter().enumerate() {
            let off = ((idx as f64 - (count as f64 - 1.0) * 0.5) * 4.5).clamp(-14.0, 14.0);
            ranks.entry((edge_id, si)).or_default().gap_offset = off;
        }
    }
    for ((_part, _entering), mut items) in port_groups {
        crate::geom::compact_sort(&mut items, |a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| a.0 .0.total_cmp(&b.0 .0))
                .then_with(|| a.0 .1.total_cmp(&b.0 .1))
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
#[inline(never)]
fn connect_inside(
    engine: &LayoutEngine<'_>,
    edge_id: usize,
    sg_idx: usize,
    border_pt: Point,
    target_id: &str,
    entering: bool,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
    channel_ranks: &SortedMap<(usize, usize), ChannelInfo>,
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
    let info = channel_ranks
        .get(&(edge_id, sg_idx))
        .copied()
        .unwrap_or_default();
    let port = port_with_offset(
        engine,
        child_part,
        dir,
        &child_rect,
        info.port_offset,
        !entering,
    );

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
    let attach_is_main = if horiz {
        side == 1 || side == 3
    } else {
        side == 0 || side == 2
    };

    let upstream_band = match dir {
        Direction::TB | Direction::TD => {
            (r.y + 10.0 + cluster.title_text.height + cluster.children_rect.y) * 0.5
        }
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
            cluster
                .gaps
                .get(child_rank - 1)
                .copied()
                .unwrap_or(upstream_band)
        } else {
            upstream_band
        }
    } else if child_rank < last_rank {
        cluster
            .gaps
            .get(child_rank)
            .copied()
            .unwrap_or(downstream_band)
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
        // Orthogonal parent/child orientation: attach to the child's facing
        // perimeter side and take a direct L-route when the corridor is clear.
        let face_port = side_port(
            engine,
            child_part,
            &child_rect,
            side,
            info.port_offset.clamp(-12.0, 12.0),
        );
        let elbow = if horiz {
            Point::new(face_port.x, border_pt.y)
        } else {
            Point::new(border_pt.x, face_port.y)
        };
        let sg_id = &engine.diagram.subgraphs[sg_idx].id;
        let blocked = nodes.values().any(|nl| {
            nl.scope.as_deref() == Some(sg_id.as_str())
                && !nl.rect.intersects(&child_rect)
                && segment_intersects_rect(border_pt, elbow, &nl.rect.expand(1.0))
                || (nl.scope.as_deref() == Some(sg_id.as_str())
                    && !nl.rect.intersects(&child_rect)
                    && segment_intersects_rect(elbow, face_port, &nl.rect.expand(1.0)))
        });
        if !blocked {
            pts.push(elbow);
            pts.push(face_port);
        } else {
            let lane_main = if direct {
                if horiz {
                    border_pt.y
                } else {
                    border_pt.x
                }
            } else {
                corridor_main + info.gap_offset
            };
            if horiz {
                pts.push(Point::new(lane_main, border_pt.y));
                pts.push(Point::new(lane_main, face_port.y));
            } else {
                pts.push(Point::new(border_pt.x, lane_main));
                pts.push(Point::new(face_port.x, lane_main));
            }
            pts.push(face_port);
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
                (top_limit + inset)
                    .min(cluster.children_rect.y - 4.0)
                    .max(top_limit)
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

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn place_edge_label(
    pts: &[Point],
    tl: &TextLayout,
    nodes: &BTreeMap<String, NodeLayout>,
    clusters: &BTreeMap<String, ClusterLayout>,
    placed_labels: &[Rect],
    edges: &[EdgeLayout],
    self_edge_id: usize,
    modern_pill: bool,
) -> Rect {
    let lw = tl.width + 8.0;
    let lh = tl.height + 2.0;
    let mid_idx = (pts.len() - 1) / 2;
    let mut candidates = Vec::new();
    for offset_seg in [0isize, 1, -1, 2, -2] {
        let idx =
            (mid_idx as isize + offset_seg).clamp(0, pts.len().saturating_sub(2) as isize) as usize;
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
                    candidates.push(Rect::from_center(
                        Point::new(cx, cy),
                        Size {
                            width: lw,
                            height: lh,
                        },
                    ));
                }
            }
        }
        // Centered on the segment (classic Mermaid inline label with opaque halo).
        let center_rect = Rect::from_center(
            seg_mid,
            Size {
                width: lw,
                height: lh,
            },
        );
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

    let extra = if modern_pill { 2.0 } else { 0.0 };
    let collides = |r: &Rect| -> bool {
        let pill = r.expand(extra);
        for nl in nodes.values() {
            if pill.intersects(&nl.rect.expand(2.0)) {
                return true;
            }
        }
        for cl in clusters.values() {
            let title_rect = if modern_pill {
                Rect::new(
                    cl.title_origin.x - 7.5,
                    cl.title_origin.y - 2.5,
                    cl.title_text.width + 15.0,
                    cl.title_text.height + 5.0,
                )
            } else {
                Rect::new(
                    cl.title_origin.x,
                    cl.title_origin.y,
                    cl.title_text.width,
                    cl.title_text.height,
                )
            };
            if pill.intersects(&title_rect) {
                return true;
            }
        }
        for pl in placed_labels {
            if pill.intersects(&pl.expand(2.0 + extra)) {
                return true;
            }
        }
        for e in edges {
            if e.id == self_edge_id {
                continue;
            }
            for w in e.points.windows(2) {
                if segment_intersects_rect(w[0], w[1], &pill.expand(1.5)) {
                    return true;
                }
            }
        }
        false
    };
    let straddles = |r: &Rect| -> bool {
        let pill = r.expand(if modern_pill { 4.0 } else { 1.0 });
        clusters
            .values()
            .any(|cl| pill.intersects(&cl.rect) && !cl.rect.contains_rect(&pill))
    };

    for cand in &candidates {
        if !collides(cand) && !straddles(cand) {
            return *cand;
        }
    }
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
        Rect::from_center(
            Point::new(seg_mid.x + lw * 0.5 + 10.0, seg_mid.y),
            Size {
                width: lw,
                height: lh,
            },
        )
    } else {
        Rect::from_center(
            Point::new(seg_mid.x, seg_mid.y - lh * 0.5 - 10.0),
            Size {
                width: lw,
                height: lh,
            },
        )
    }
}
