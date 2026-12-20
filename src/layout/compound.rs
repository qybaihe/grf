use crate::geom::{Point, Rect, Size};
use crate::layout::coord::assign_coordinates_compound;
use crate::layout::order::LayeredGraph;
use crate::layout::{
    canonical_to_xy, dag, rank, route, ClusterLayout, LayoutEngine, Participant, ScopeGeom,
};
use crate::sorted_map::SortedMap;

/// Flattens descendant subgraphs that share `scope`'s effective direction (and
/// have no direct ID-attached edges) into a single compound layered Sugiyama
/// graph with cluster border/spacer dummies and laminar ordering. Subgraphs with
/// distinct `direction` overrides or direct ID edges stay atomic rigid boxes.
#[inline(never)]
pub(crate) fn try_layout_compound(engine: &mut LayoutEngine<'_>, scope: Option<usize>) -> bool {
    let dir = engine.scope_dir(scope).normalized();
    let cfg = &engine.diagram.config;

    let mut direct_has_id_edge = vec![false; engine.diagram.subgraphs.len()];
    for e in &engine.diagram.edges {
        if let Some(&si) = engine.sg_idx.get(&e.from) {
            direct_has_id_edge[si] = true;
        }
        if let Some(&si) = engine.sg_idx.get(&e.to) {
            direct_has_id_edge[si] = true;
        }
    }

    // Partition direct children of `scope` into flattened vs atomic subgraphs.
    let mut flat_set = std::collections::BTreeSet::new();
    let mut atomic_set = std::collections::BTreeSet::new();
    let mut cluster_parent: SortedMap<usize, Option<usize>> = SortedMap::new();

    let can_flatten = |engine: &LayoutEngine<'_>, si: usize| -> bool {
        if direct_has_id_edge[si] || engine.scope_dir(Some(si)).normalized() != dir {
            return false;
        }
        // Require at least one descendant node so empty subgraphs use the atomic path.
        engine.diagram.nodes.iter().any(|n| {
            let mut cur = n
                .parent
                .as_ref()
                .and_then(|p| engine.sg_idx.get(p).copied());
            while let Some(c) = cur {
                if c == si {
                    return true;
                }
                cur = engine.scope_parent(Some(c)).flatten();
            }
            false
        })
    };

    for (si, sg) in engine.diagram.subgraphs.iter().enumerate() {
        let parent = sg
            .parent
            .as_ref()
            .and_then(|p| engine.sg_idx.get(p).copied());
        if parent == scope {
            if can_flatten(engine, si) {
                flat_set.insert(si);
                cluster_parent.insert(si, None);
            } else {
                atomic_set.insert(si);
            }
        }
    }
    if flat_set.is_empty() {
        return false;
    }
    // Descendants of flattened subgraphs: flatten if eligible, else mark atomic subtree.
    loop {
        let mut changed = false;
        for (si, sg) in engine.diagram.subgraphs.iter().enumerate() {
            if flat_set.contains(&si) || atomic_set.contains(&si) {
                continue;
            }
            let parent = sg
                .parent
                .as_ref()
                .and_then(|p| engine.sg_idx.get(p).copied());
            let Some(p) = parent else { continue };
            if flat_set.contains(&p) {
                if can_flatten(engine, si) {
                    flat_set.insert(si);
                    cluster_parent.insert(si, Some(p));
                } else {
                    atomic_set.insert(si);
                }
                changed = true;
            } else if atomic_set.contains(&p) {
                atomic_set.insert(si);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    // Build atoms in deterministic declaration order.
    let mut atoms: Vec<Participant> = Vec::new();
    let mut atom_sizes: Vec<Size> = Vec::new();
    let mut atom_cluster: Vec<Option<usize>> = Vec::new();
    let is_in_atomic = |engine: &LayoutEngine<'_>, mut cur: Option<usize>| -> bool {
        while let Some(c) = cur {
            if atomic_set.contains(&c) {
                return true;
            }
            cur = engine.scope_parent(Some(c)).flatten();
        }
        false
    };

    for (ni, node) in engine.diagram.nodes.iter().enumerate() {
        let parent = node
            .parent
            .as_ref()
            .and_then(|p| engine.sg_idx.get(p).copied());
        if is_in_atomic(engine, parent) {
            continue;
        }
        let belongs = match parent {
            None => scope.is_none(),
            Some(p) => Some(p) == scope || flat_set.contains(&p),
        };
        if belongs {
            let owner = if parent == scope { None } else { parent };
            atoms.push(Participant::Node(ni));
            atom_sizes.push(engine.node_sizes[ni]);
            atom_cluster.push(owner);
        }
    }
    for (si, sg) in engine.diagram.subgraphs.iter().enumerate() {
        if !atomic_set.contains(&si) {
            continue;
        }
        let parent = sg
            .parent
            .as_ref()
            .and_then(|p| engine.sg_idx.get(p).copied());
        let in_atomic_ancestor = match parent {
            None => false,
            Some(p) => atomic_set.contains(&p),
        };
        if in_atomic_ancestor {
            continue;
        }
        if !engine.scopes.contains_key(&Some(si)) {
            engine.layout_scope(Some(si));
        }
        let child_size = engine
            .scopes
            .get(&Some(si))
            .map(|s| s.size)
            .unwrap_or(Size {
                width: 80.0,
                height: 48.0,
            });
        let owner = if parent == scope { None } else { parent };
        atoms.push(Participant::Cluster(si));
        atom_sizes.push(child_size);
        atom_cluster.push(owner);
    }

    let scope_id = scope.map(|si| engine.diagram.subgraphs[si].id.as_str());
    let has_self_border = scope_id.is_some_and(|sid| {
        engine
            .diagram
            .edges
            .iter()
            .any(|e| e.from == sid || e.to == sid)
    });
    if has_self_border {
        atoms.push(Participant::SelfBorder);
        atom_sizes.push(Size {
            width: 0.0,
            height: 0.0,
        });
        atom_cluster.push(None);
    }

    let n = atoms.len();
    let atom_of: SortedMap<Participant, usize> =
        atoms.iter().enumerate().map(|(i, &p)| (p, i)).collect();

    let resolve_atom = |engine: &LayoutEngine<'_>, id: &str| -> Option<usize> {
        if Some(id) == scope_id {
            return atom_of.get(&Participant::SelfBorder).copied();
        }
        if let Some(&ni) = engine.node_idx.get(id) {
            let mut cur = engine.diagram.nodes[ni]
                .parent
                .as_ref()
                .and_then(|p| engine.sg_idx.get(p).copied());
            loop {
                if cur == scope {
                    return atom_of.get(&Participant::Node(ni)).copied();
                }
                let sg = cur?;
                if flat_set.contains(&sg) {
                    cur = engine.scope_parent(Some(sg)).flatten();
                } else {
                    return atom_of.get(&Participant::Cluster(sg)).copied();
                }
            }
        } else if let Some(&si) = engine.sg_idx.get(id) {
            let mut cur = Some(si);
            while let Some(sg) = cur {
                if let Some(&a) = atom_of.get(&Participant::Cluster(sg)) {
                    return Some(a);
                }
                cur = engine.scope_parent(Some(sg)).flatten();
            }
            None
        } else {
            None
        }
    };

    let mut pairs = Vec::new();
    let mut edge_ids = Vec::new();
    let mut self_loops = Vec::new();
    for edge in &engine.diagram.edges {
        if let Participant::Cluster(si) = engine
            .participant_in(scope, &edge.from)
            .unwrap_or(Participant::SelfBorder)
        {
            if atomic_set.contains(&si) && engine.edge_owner_scope(&edge.from, &edge.to) == Some(si)
            {
                continue;
            }
        }
        if let Participant::Cluster(si) = engine
            .participant_in(scope, &edge.to)
            .unwrap_or(Participant::SelfBorder)
        {
            if atomic_set.contains(&si) && engine.edge_owner_scope(&edge.from, &edge.to) == Some(si)
            {
                continue;
            }
        }
        let (Some(u), Some(v)) = (
            resolve_atom(engine, &edge.from),
            resolve_atom(engine, &edge.to),
        ) else {
            continue;
        };
        if u == v {
            self_loops.push((edge.id, atoms[u], atoms[v]));
        } else {
            pairs.push((u, v));
            edge_ids.push(edge.id);
        }
    }

    let reversed = dag::break_cycles(n, &pairs);
    let dag_edges: Vec<(usize, usize)> = pairs
        .iter()
        .zip(&reversed)
        .map(|(&(u, v), &rev)| if rev { (v, u) } else { (u, v) })
        .collect();
    let ranks = rank::assign_ranks(n, &dag_edges);
    let mut layered = LayeredGraph::new(n, &ranks, &dag_edges);

    // Ancestor chain helper (immediate flattened cluster -> ... -> None).
    let ancestors = |owner: Option<usize>| -> Vec<usize> {
        let mut out = Vec::new();
        let mut cur = owner;
        while let Some(c) = cur {
            out.push(c);
            cur = cluster_parent.get(&c).copied().flatten();
        }
        out
    };

    // Assign dummy ownership: an edge dummy at rank r belongs to the deepest
    // common flattened ancestor of its endpoints (internal channel of that cluster).
    let mut vertex_owner: Vec<Option<usize>> = Vec::with_capacity(layered.rank_of.len());
    vertex_owner.extend_from_slice(&atom_cluster);
    let lca_owner = |oa: Option<usize>, ob: Option<usize>| -> Option<usize> {
        let aa = ancestors(oa);
        let bb = ancestors(ob);
        aa.into_iter().find(|c| bb.contains(c))
    };
    for &dummy_ei in layered.dummy_of.iter().skip(n) {
        let owner = if let Some(ei) = dummy_ei {
            let (u, w) = dag_edges[ei];
            lca_owner(atom_cluster[u], atom_cluster[w])
        } else {
            None
        };
        vertex_owner.push(owner);
    }

    // Insert cluster border/spacer dummies on any rank inside a cluster's span
    // where none of its descendant atoms sit, keeping each cluster contiguous.
    let mut cluster_span: SortedMap<usize, (usize, usize)> = SortedMap::new();
    for (a, &owner) in atom_cluster.iter().enumerate() {
        for c in ancestors(owner) {
            let entry = cluster_span.entry(c).or_insert((ranks[a], ranks[a]));
            entry.0 = entry.0.min(ranks[a]);
            entry.1 = entry.1.max(ranks[a]);
        }
    }
    // Sort clusters deepest-first so spacers materialize bottom-up cleanly.
    let mut flat_clusters: Vec<usize> = flat_set.iter().copied().collect();
    crate::geom::compact_sort(&mut flat_clusters, |&a, &b| {
        ancestors(Some(b)).len().cmp(&ancestors(Some(a)).len())
    });
    for &c in &flat_clusters {
        let &(lo, hi) = &cluster_span[&c];
        let my_parent = cluster_parent.get(&c).copied().flatten();
        for r in lo..=hi {
            let has_member = layered.layers[r].iter().any(|&v| {
                let mut cur = vertex_owner[v];
                while let Some(k) = cur {
                    if k == c {
                        return true;
                    }
                    cur = cluster_parent.get(&k).copied().flatten();
                }
                false
            });
            if !has_member {
                layered.add_spacer(r, my_parent);
                vertex_owner.push(my_parent);
            }
        }
    }
    layered.set_hierarchy(vertex_owner.clone(), cluster_parent.clone());
    layered.minimize_crossings();

    // Unify sibling-cluster cross order across all shared ranks so a pair of
    // clusters never flips left/right between ranks (which would wrap boxes).
    let mut early_spans: SortedMap<usize, (usize, usize)> = SortedMap::new();
    for (a, &owner) in atom_cluster.iter().enumerate() {
        for c in ancestors(owner) {
            let e = early_spans.entry(c).or_insert((ranks[a], ranks[a]));
            e.0 = e.0.min(ranks[a]);
            e.1 = e.1.max(ranks[a]);
        }
    }
    // Encode sibling items as `Some(cluster_id)` for flattened clusters and
    // `None`-tagged atom indices `usize::MAX - a` for atomic child clusters.
    let mut early_sibs: SortedMap<Option<usize>, Vec<usize>> = SortedMap::new();
    for &c in &flat_set {
        early_sibs.entry(cluster_parent[&c]).or_default().push(c);
    }
    for (a, &p) in atoms.iter().enumerate() {
        if matches!(p, Participant::Cluster(_)) {
            early_sibs
                .entry(atom_cluster[a])
                .or_default()
                .push(usize::MAX - a);
        }
    }
    let item_matches = |tag: usize, v: usize| -> bool {
        if tag >= usize::MAX - n {
            v == usize::MAX - tag
        } else {
            ancestors(vertex_owner[v]).contains(&tag)
        }
    };
    let item_span = |tag: usize| -> (usize, usize) {
        if tag >= usize::MAX - n {
            let r = ranks[usize::MAX - tag];
            (r, r)
        } else {
            early_spans[&tag]
        }
    };
    let mut flipped = false;
    for sibs in early_sibs.values() {
        for i in 0..sibs.len() {
            for j in (i + 1)..sibs.len() {
                let ca = sibs[i];
                let cb = sibs[j];
                let (alo, ahi) = item_span(ca);
                let (blo, bhi) = item_span(cb);
                if ahi < blo || bhi < alo {
                    continue;
                }
                let mut votes = 0i32;
                for layer in layered
                    .layers
                    .iter()
                    .take(ahi.min(bhi) + 1)
                    .skip(alo.max(blo))
                {
                    let pa = layer.iter().position(|&v| item_matches(ca, v));
                    let pb = layer.iter().position(|&v| item_matches(cb, v));
                    if let (Some(x), Some(y)) = (pa, pb) {
                        if x < y {
                            votes += 1;
                        } else {
                            votes -= 1;
                        }
                    }
                }
                let want_a_first = votes >= 0;
                for r in alo.max(blo)..=ahi.min(bhi) {
                    let layer = &layered.layers[r];
                    let a_pos: Vec<usize> = layer
                        .iter()
                        .enumerate()
                        .filter(|(_, &v)| item_matches(ca, v))
                        .map(|(idx, _)| idx)
                        .collect();
                    let b_pos: Vec<usize> = layer
                        .iter()
                        .enumerate()
                        .filter(|(_, &v)| item_matches(cb, v))
                        .map(|(idx, _)| idx)
                        .collect();
                    let (Some(&as_), Some(&ae), Some(&bs), Some(&be)) =
                        (a_pos.first(), a_pos.last(), b_pos.first(), b_pos.last())
                    else {
                        continue;
                    };
                    if (want_a_first && bs < as_ && be < ae)
                        || (!want_a_first && as_ < bs && ae < be)
                    {
                        let (s0, e0, s1, e1) = if want_a_first {
                            (bs, be, as_, ae)
                        } else {
                            (as_, ae, bs, be)
                        };
                        let mut reordered = Vec::with_capacity(e1 - s0 + 1);
                        reordered.extend_from_slice(&layer[s1..=e1]);
                        reordered.extend_from_slice(&layer[e0 + 1..s1]);
                        reordered.extend_from_slice(&layer[s0..=e0]);
                        let old_slice: Vec<usize> = layer[s0..=e1].to_vec();
                        let before_c = layered.local_crossings_pub(r);
                        layered.layers[r][s0..=e1].copy_from_slice(&reordered);
                        layered.recompute_positions();
                        if layered.local_crossings_pub(r) <= before_c {
                            flipped = true;
                        } else {
                            layered.layers[r][s0..=e1].copy_from_slice(&old_slice);
                            layered.recompute_positions();
                        }
                    }
                }
            }
        }
    }
    if flipped {
        layered.recompute_positions();
    }

    let total_v = layered.rank_of.len();
    let full_sizes: Vec<Size> = (0..total_v)
        .map(|v| {
            if v < n {
                atom_sizes[v]
            } else {
                Size {
                    width: 0.0,
                    height: 0.0,
                }
            }
        })
        .collect();

    let cpad = cfg.cluster_padding.max(18.0);
    let node_sep = cfg.node_spacing.max(24.0);
    let rank_sep = cfg.rank_spacing.max(28.0);
    let horiz = dir.is_horizontal();

    let title_band_of = |engine: &LayoutEngine<'_>, si: usize| -> f64 {
        let sg = &engine.diagram.subgraphs[si];
        if sg.title.trim().is_empty() {
            8.0
        } else {
            engine.cluster_titles[si].height + 16.0
        }
    };

    // Compute per-layer adjacent extra separation for crossed cluster borders.
    // In horizontal layouts the entered (lower) cluster's title band sits at its top.
    let mut adj_extra: Vec<Vec<f64>> = Vec::with_capacity(layered.layers.len());
    for layer in &layered.layers {
        let mut row = vec![0.0; layer.len()];
        for i in 1..layer.len() {
            let a = ancestors(vertex_owner[layer[i - 1]]);
            let b = ancestors(vertex_owner[layer[i]]);
            let ar: Vec<usize> = a.iter().rev().copied().collect();
            let br: Vec<usize> = b.iter().rev().copied().collect();
            let lca_len = ar.iter().zip(br.iter()).take_while(|(x, y)| x == y).count();
            let exits = a.len() - lca_len;
            let enters = b.len() - lca_len;
            if exits + enters > 0 {
                let entered_title = if horiz {
                    b.iter()
                        .take(enters)
                        .map(|&c| title_band_of(engine, c))
                        .fold(0.0f64, f64::max)
                } else {
                    0.0
                };
                row[i] = (exits + enters) as f64 * cpad + entered_title + 8.0;
            }
        }
        adj_extra.push(row);
    }

    // Per-gap main-axis separation so clusters closing at rank g and opening at
    // rank g+1 (including nested child margins and title bands) never overlap.
    let layer_count = layered.layers.len();
    let mut rank_seps = vec![rank_sep; layer_count.saturating_sub(1)];
    for (g, rs_slot) in rank_seps.iter_mut().enumerate() {
        let mut down_need = 0.0f64;
        let mut up_need = 0.0f64;
        let mut clearance_need = 0.0f64;
        for &c in &flat_clusters {
            let &(lo, hi) = &cluster_span[&c];
            let depth = ancestors(Some(c)).len() as f64;
            let tb = title_band_of(engine, c);
            let title_w = engine.cluster_titles[c].width;
            let header_clear = 2.0 * (cpad + 4.0 * (depth - 1.0).max(0.0) + tb + 18.0);
            if hi == g {
                let title_extra = if horiz {
                    (title_w * 0.5).min(24.0)
                } else {
                    0.0
                };
                let bt_extra = if dir == crate::ast::Direction::BT {
                    clearance_need = clearance_need.max(header_clear);
                    tb
                } else {
                    0.0
                };
                down_need = down_need.max(cpad + 4.0 * depth + bt_extra + title_extra);
            }
            if lo == g + 1 {
                let title_extra = if horiz {
                    (title_w * 0.5).min(24.0)
                } else {
                    0.0
                };
                let tb_extra =
                    if matches!(dir, crate::ast::Direction::TB | crate::ast::Direction::TD) {
                        clearance_need = clearance_need.max(header_clear);
                        tb
                    } else {
                        0.0
                    };
                up_need = up_need.max(cpad + 4.0 * depth + tb_extra + title_extra);
            }
        }
        // Atomic child clusters already include their padding in their size.
        *rs_slot = rank_sep.max(down_need + up_need + 10.0).max(clearance_need);
    }

    let mut coords = assign_coordinates_compound(
        &layered,
        &full_sizes,
        dir,
        node_sep,
        rank_sep,
        Some(&adj_extra),
        cpad * 1.5,
        Some(&rank_seps),
    );

    // Transform canonical (cross, main) -> local (x, y).
    let cross_of = |p: Point| if horiz { p.y } else { p.x };
    let mut centers = vec![Point::new(0.0, 0.0); n];
    let mut all_pts = vec![Point::new(0.0, 0.0); total_v];
    for v in 0..total_v {
        let (cross, main) = coords.coords[v];
        let pt = canonical_to_xy(cross, main, dir);
        all_pts[v] = pt;
        if v < n {
            centers[v] = pt;
        }
    }

    let mut siblings: SortedMap<Option<usize>, Vec<usize>> = SortedMap::new();
    for &c in &flat_clusters {
        siblings.entry(cluster_parent[&c]).or_default().push(c);
    }

    let mut child_clusters_of: SortedMap<usize, Vec<usize>> = SortedMap::new();
    for &c in &flat_clusters {
        if let Some(p) = cluster_parent[&c] {
            child_clusters_of.entry(p).or_default().push(c);
        }
    }

    // Exact post-layout sibling disjointness solver: separates any residual
    // sibling box intersections (including atomic subclusters and cross-order
    // flips across ranks) on the cross axis for rank-sharing pairs or on the
    // main axis for rank-disjoint pairs.
    let mut atomic_by_parent: SortedMap<Option<usize>, Vec<usize>> = SortedMap::new();
    for (a, &p) in atoms.iter().enumerate() {
        if matches!(p, Participant::Cluster(_)) {
            atomic_by_parent.entry(atom_cluster[a]).or_default().push(a);
        }
    }
    let max_passes = (flat_clusters.len() + atomic_by_parent.len() + 2) * 3;
    let mut flat_geoms = build_flat_geoms(
        engine,
        &flat_clusters,
        &child_clusters_of,
        &atom_cluster,
        &ancestors,
        &all_pts[..n],
        &full_sizes,
        dir,
        cpad,
    );
    for _ in 0..max_passes {
        let rects: SortedMap<usize, Rect> = flat_geoms
            .iter()
            .map(|cl| (engine.sg_idx[&cl.id], cl.rect))
            .collect();
        let mut parents: std::collections::BTreeSet<Option<usize>> =
            siblings.keys().copied().collect();
        parents.extend(atomic_by_parent.keys().copied());
        let mut adjusted = false;
        'outer: for parent in parents {
            let mut items: Vec<(bool, usize, Rect, usize, usize)> = Vec::new();
            if let Some(fs) = siblings.get(&parent) {
                for &c in fs {
                    let (lo, hi) = cluster_span[&c];
                    items.push((true, c, rects[&c], lo, hi));
                }
            }
            if let Some(ats) = atomic_by_parent.get(&parent) {
                for &a in ats {
                    items.push((
                        false,
                        a,
                        Rect::from_center(all_pts[a], full_sizes[a]),
                        ranks[a],
                        ranks[a],
                    ));
                }
            }
            for i in 0..items.len() {
                for j in (i + 1)..items.len() {
                    let (fa, ia, ra, lo_a, hi_a) = items[i];
                    let (fb, ib, rb, lo_b, hi_b) = items[j];
                    if !ra.intersects(&rb) {
                        continue;
                    }
                    let belongs = |is_flat: bool, idx: usize, v: usize| -> bool {
                        if is_flat {
                            ancestors(vertex_owner[v]).contains(&idx)
                        } else {
                            v == idx
                        }
                    };
                    if lo_a.max(lo_b) <= hi_a.min(hi_b) {
                        // Rank-sharing siblings: separate on the cross axis.
                        let mut a_first = 0i32;
                        for layer in layered
                            .layers
                            .iter()
                            .take(hi_a.min(hi_b) + 1)
                            .skip(lo_a.max(lo_b))
                        {
                            let pa = layer.iter().position(|&v| belongs(fa, ia, v));
                            let pb = layer.iter().position(|&v| belongs(fb, ib, v));
                            if let (Some(x), Some(y)) = (pa, pb) {
                                if x < y {
                                    a_first += 1;
                                } else {
                                    a_first -= 1;
                                }
                            }
                        }
                        let ca = cross_of(ra.center());
                        let cb = cross_of(rb.center());
                        let a_upper = if a_first != 0 { a_first > 0 } else { ca <= cb };
                        let (uf, ui, ur, lf, li, l_lo, l_hi) = if a_upper {
                            (fa, ia, ra, fb, ib, lo_b, hi_b)
                        } else {
                            (fb, ib, rb, fa, ia, lo_a, hi_a)
                        };
                        let u_cross_max = if horiz { ur.bottom() } else { ur.right() };
                        let l_cross_min = if horiz {
                            if a_upper {
                                rb.y
                            } else {
                                ra.y
                            }
                        } else if a_upper {
                            rb.x
                        } else {
                            ra.x
                        };
                        let delta = (u_cross_max - l_cross_min + 8.0).max(1.0);
                        for v in 0..total_v {
                            if v >= n && layered.dummy_of[v].is_none() {
                                continue;
                            }
                            let r = layered.rank_of[v];
                            if !(l_lo..=l_hi).contains(&r) {
                                continue;
                            }
                            let layer = &layered.layers[r];
                            let in_lower = belongs(lf, li, v);
                            let after_lower = layer
                                .iter()
                                .position(|&x| belongs(lf, li, x))
                                .and_then(|s| layer[s..].iter().position(|&x| x == v))
                                .is_some();
                            if (in_lower || after_lower) && !belongs(uf, ui, v) {
                                if horiz {
                                    all_pts[v].y += delta;
                                } else {
                                    all_pts[v].x += delta;
                                }
                            }
                        }
                    } else {
                        // Rank-disjoint siblings: widen the main-axis gap.
                        let (first_hi, second_lo, delta) = if hi_a < lo_b {
                            let d = if horiz {
                                ra.right() - rb.x + 8.0
                            } else {
                                ra.bottom() - rb.y + 8.0
                            };
                            (hi_a, lo_b, d.max(1.0))
                        } else {
                            let d = if horiz {
                                rb.right() - ra.x + 8.0
                            } else {
                                rb.bottom() - ra.y + 8.0
                            };
                            (hi_b, lo_a, d.max(1.0))
                        };
                        let (dx, dy) = match dir {
                            crate::ast::Direction::LR => (delta, 0.0),
                            crate::ast::Direction::RL => (-delta, 0.0),
                            crate::ast::Direction::BT => (0.0, -delta),
                            _ => (0.0, delta),
                        };
                        for v in 0..total_v {
                            if layered.rank_of[v] >= second_lo
                                && (v < n || layered.dummy_of[v].is_some())
                            {
                                all_pts[v].x += dx;
                                all_pts[v].y += dy;
                            }
                        }
                        for (r, span) in coords.rank_spans.iter_mut().enumerate() {
                            if r >= second_lo {
                                span.0 += delta;
                                span.1 += delta;
                            }
                        }
                        for (g, gap) in coords.gaps.iter_mut().enumerate() {
                            if g >= first_hi {
                                *gap += delta;
                            }
                        }
                    }
                    centers[..n].copy_from_slice(&all_pts[..n]);
                    flat_geoms = build_flat_geoms(
                        engine,
                        &flat_clusters,
                        &child_clusters_of,
                        &atom_cluster,
                        &ancestors,
                        &all_pts[..n],
                        &full_sizes,
                        dir,
                        cpad,
                    );
                    adjusted = true;
                    break 'outer;
                }
            }
        }
        if !adjusted {
            break;
        }
    }

    // Compute scope bounds and cluster boxes bottom-up.
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for v in 0..n {
        let pt = centers[v];
        let sz = full_sizes[v];
        min_x = min_x.min(pt.x - sz.width * 0.5);
        min_y = min_y.min(pt.y - sz.height * 0.5);
        max_x = max_x.max(pt.x + sz.width * 0.5);
        max_y = max_y.max(pt.y + sz.height * 0.5);
    }
    let mut dummy_pts: SortedMap<usize, Point> = SortedMap::new();
    for (v, &pt) in all_pts.iter().enumerate().skip(n) {
        dummy_pts.insert(v, pt);
        if layered.dummy_of[v].is_some() {
            min_x = min_x.min(pt.x - 4.0);
            min_y = min_y.min(pt.y - 4.0);
            max_x = max_x.max(pt.x + 4.0);
            max_y = max_y.max(pt.y + 4.0);
        }
    }
    for cl in &flat_geoms {
        min_x = min_x.min(cl.rect.x);
        min_y = min_y.min(cl.rect.y);
        max_x = max_x.max(cl.rect.right());
        max_y = max_y.max(cl.rect.bottom());
    }

    if n == 0 {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 40.0;
        max_y = 24.0;
    }

    let ext_channels = scope.map(|si| engine.external_counts[si]).unwrap_or(0);
    let title_band = scope.map(|si| title_band_of(engine, si)).unwrap_or(0.0);
    let pad_base = if scope.is_some() { cpad } else { 0.0 };
    let channel_extra = if ext_channels > 0 {
        ext_channels.min(10) as f64 * 4.0 + 10.0
    } else {
        0.0
    };
    let forward_pairs: std::collections::BTreeSet<(usize, usize)> = pairs
        .iter()
        .zip(&reversed)
        .filter(|&(_, &rev)| !rev)
        .map(|(&(u, v), _)| (u, v))
        .collect();
    let n_ring_backedges = pairs
        .iter()
        .zip(&reversed)
        .filter(|&(&(u, v), &rev)| {
            rev && (ranks[u].abs_diff(ranks[v]) >= 2 || !forward_pairs.contains(&(u, v)))
        })
        .count();
    let ring_extra = if n_ring_backedges > 0 {
        (n_ring_backedges.min(6) as f64) * 8.0 + 18.0
    } else {
        0.0
    };
    let pad_side = pad_base + channel_extra + ring_extra;
    let pad_top = if scope.is_some() {
        pad_side + title_band
    } else {
        0.0
    };
    let pad_bottom = pad_side;
    let loop_extra = if self_loops.is_empty() { 0.0 } else { 28.0 };

    let shift_x = -min_x + pad_side;
    let shift_y = -min_y + pad_top;

    for pt in &mut centers {
        pt.x += shift_x;
        pt.y += shift_y;
    }
    for pt in dummy_pts.values_mut() {
        pt.x += shift_x;
        pt.y += shift_y;
    }
    for cl in &mut flat_geoms {
        cl.rect.x += shift_x;
        cl.rect.y += shift_y;
        cl.title_origin.x += shift_x;
        cl.title_origin.y += shift_y;
        cl.children_rect.x += shift_x;
        cl.children_rect.y += shift_y;
    }

    let children_rect = Rect::new(
        min_x + shift_x,
        min_y + shift_y,
        (max_x - min_x).max(20.0),
        (max_y - min_y).max(20.0),
    );
    let width = (max_x - min_x) + pad_side * 2.0 + loop_extra;
    let height = (max_y - min_y) + pad_top + pad_bottom + loop_extra;
    let size = Size {
        width: width.max(if scope.is_some() { 80.0 } else { 1.0 }),
        height: height.max(if scope.is_some() {
            60.0 + title_band
        } else {
            1.0
        }),
    };
    let (rank_spans, gaps) = crate::layout::transform_rank_geometry(
        &coords.rank_spans,
        &coords.gaps,
        dir,
        shift_x,
        shift_y,
    );

    let mut boxes: SortedMap<usize, Rect> = SortedMap::new();
    let mut node_centers = SortedMap::new();
    let mut cluster_origins = SortedMap::new();
    for (v, &p) in atoms.iter().enumerate() {
        let rect = Rect::from_center(centers[v], full_sizes[v]);
        boxes.insert(v, rect);
        match p {
            Participant::Node(ni) => {
                node_centers.insert(ni, (centers[v], ranks[v]));
            }
            Participant::Cluster(si) => {
                cluster_origins.insert(si, (Point::new(rect.x, rect.y), Some(ranks[v])));
            }
            Participant::SelfBorder => {}
        }
    }

    let named_flat: Vec<&ClusterLayout> = flat_geoms
        .iter()
        .filter(|cl| !cl.title.trim().is_empty() && cl.title_text.width > 0.5)
        .collect();
    let title_rects: Vec<Rect> = named_flat
        .iter()
        .map(|cl| title_clearance_rect(cl))
        .collect();
    let cluster_rects: Vec<Rect> = named_flat.iter().map(|cl| cl.rect).collect();
    let local_edges = route::route_local_edges(
        engine,
        scope,
        dir,
        &atoms,
        &boxes,
        &layered,
        &dummy_pts,
        &edge_ids,
        Some(&pairs),
        &reversed,
        &self_loops,
        &gaps,
        size,
        &title_rects,
        &cluster_rects,
    );
    for le in &local_edges {
        engine.edge_scope[le.edge_id] = scope;
    }

    engine.scopes.insert(
        scope,
        ScopeGeom {
            size,
            dir,
            node_centers,
            cluster_origins,
            local_edges,
            rank_spans,
            gaps,
            children_rect,
            external_channels: ext_channels,
            flat_clusters: flat_geoms,
        },
    );
    true
}

pub(crate) fn title_clearance_rect(cl: &ClusterLayout) -> Rect {
    Rect::new(
        cl.title_origin.x - 8.0,
        cl.title_origin.y - 7.0,
        cl.title_text.width + 16.0,
        cl.title_text.height + 10.0,
    )
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn build_flat_geoms(
    engine: &LayoutEngine<'_>,
    flat_clusters: &[usize],
    child_clusters_of: &SortedMap<usize, Vec<usize>>,
    atom_cluster: &[Option<usize>],
    ancestors: &dyn Fn(Option<usize>) -> Vec<usize>,
    centers: &[Point],
    full_sizes: &[Size],
    dir: crate::ast::Direction,
    cpad: f64,
) -> Vec<ClusterLayout> {
    let mut flat_geoms = Vec::with_capacity(flat_clusters.len());
    let mut cluster_rects: SortedMap<usize, Rect> = SortedMap::new();
    for &c in flat_clusters {
        let sg = &engine.diagram.subgraphs[c];
        let has_title = !sg.title.trim().is_empty();
        let tband = if has_title {
            engine.cluster_titles[c].height + 16.0
        } else {
            8.0
        };
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        for (a, &owner) in atom_cluster.iter().enumerate() {
            if ancestors(owner).contains(&c) {
                let r = Rect::from_center(centers[a], full_sizes[a]);
                x0 = x0.min(r.x);
                y0 = y0.min(r.y);
                x1 = x1.max(r.right());
                y1 = y1.max(r.bottom());
            }
        }
        if let Some(kids) = child_clusters_of.get(&c) {
            for &kid in kids {
                if let Some(kr) = cluster_rects.get(&kid) {
                    x0 = x0.min(kr.x - 4.0);
                    y0 = y0.min(kr.y - 4.0);
                    x1 = x1.max(kr.right() + 4.0);
                    y1 = y1.max(kr.bottom() + 4.0);
                }
            }
        }
        if !x0.is_finite() {
            x0 = 0.0;
            y0 = 0.0;
            x1 = 60.0;
            y1 = 32.0;
        }
        let children_rect = Rect::new(x0, y0, (x1 - x0).max(20.0), (y1 - y0).max(20.0));
        let mut rx = x0 - cpad;
        let mut ry = y0 - cpad - tband;
        let mut rw = (x1 - x0) + 2.0 * cpad;
        let mut rh = (y1 - y0) + 2.0 * cpad + tband;
        let title = &engine.cluster_titles[c];
        let min_w = if has_title {
            title.width + 2.0 * cpad + 8.0
        } else {
            60.0
        };
        if rw < min_w {
            let extra = min_w - rw;
            rx -= extra * 0.5;
            rw = min_w;
        }
        rh = rh.max(48.0 + tband);
        if has_title {
            if let Some(kids) = child_clusters_of.get(&c) {
                for &kid in kids {
                    if let Some(kr) = cluster_rects.get(&kid) {
                        let title_bottom = ry + 9.0 + title.height;
                        if kr.y < title_bottom + 4.0 && kr.right() > rx && kr.x < rx + rw {
                            let lift = (title_bottom + 4.0 - kr.y).max(0.0);
                            ry -= lift;
                            rh += lift;
                        }
                    }
                }
            }
        }
        let rect = Rect::new(rx, ry, rw, rh);
        let title_origin = crate::layout::title_origin_for(
            &rect,
            if has_title { title.width } else { 0.0 },
            engine.diagram.config.cluster_header_left,
        );
        cluster_rects.insert(c, rect);
        flat_geoms.push(ClusterLayout {
            id: sg.id.clone(),
            title: sg.title.clone(),
            rect,
            title_text: title.clone(),
            title_origin,
            direction: dir,
            scope: sg.parent.clone(),
            rank: None,
            children_rect,
            rank_spans: Vec::new(),
            gaps: Vec::new(),
            external_channels: 0,
        });
    }
    flat_geoms
}
