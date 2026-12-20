/// Deterministic cycle breaking via DFS + Eades-Lin-Smyth greedy FAS ordering.
/// Returns `reversed[i] = true` for edges that point backward in the linear order.
pub fn break_cycles(n: usize, edges: &[(usize, usize)]) -> Vec<bool> {
    if n == 0 || edges.is_empty() {
        return vec![false; edges.len()];
    }
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    let mut in_deg = vec![0usize; n];
    for (idx, &(u, v)) in edges.iter().enumerate() {
        if u == v {
            continue;
        }
        adj[u].push((v, idx));
        in_deg[v] += 1;
    }

    // First use DFS tree/back-edge detection for stability, then refine with greedy FAS.
    let mut state = vec![0u8; n];
    let mut dfs_order = Vec::with_capacity(n);
    let mut dfs_reversed = vec![false; edges.len()];
    for start in 0..n {
        if state[start] != 0 || in_deg[start] != 0 {
            continue;
        }
        dfs_iter(start, &adj, &mut state, &mut dfs_order, &mut dfs_reversed);
    }
    for start in 0..n {
        if state[start] == 0 {
            dfs_iter(start, &adj, &mut state, &mut dfs_order, &mut dfs_reversed);
        }
    }
    let dfs_count = dfs_reversed.iter().filter(|&&b| b).count();

    // Greedy FAS (Eades et al.) starting from DFS-informed vertex order.
    let mut out_w = vec![0i64; n];
    let mut in_w = vec![0i64; n];
    let mut out_neighbors: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut in_neighbors: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(u, v) in edges {
        if u != v {
            out_w[u] += 1;
            in_w[v] += 1;
            out_neighbors[u].push(v);
            in_neighbors[v].push(u);
        }
    }
    let mut removed = vec![false; n];
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    let dfs_rank: Vec<usize> = {
        let mut r = vec![0; n];
        for (i, &v) in dfs_order.iter().enumerate() {
            r[v] = i;
        }
        r
    };

    for _ in 0..n {
        let mut progressed = true;
        while progressed {
            progressed = false;
            for v in 0..n {
                if !removed[v] && out_w[v] == 0 {
                    removed[v] = true;
                    right.push(v);
                    for &u in &in_neighbors[v] {
                        if !removed[u] {
                            out_w[u] -= 1;
                        }
                    }
                    progressed = true;
                }
            }
            for v in 0..n {
                if !removed[v] && in_w[v] == 0 && out_w[v] > 0 {
                    removed[v] = true;
                    left.push(v);
                    for &w in &out_neighbors[v] {
                        if !removed[w] {
                            in_w[w] -= 1;
                        }
                    }
                    progressed = true;
                }
            }
        }
        let mut best: Option<usize> = None;
        let mut best_score = i64::MIN;
        for v in 0..n {
            if removed[v] {
                continue;
            }
            let score = out_w[v] - in_w[v];
            if score > best_score
                || (score == best_score && best.map(|b| dfs_rank[v] < dfs_rank[b]).unwrap_or(true))
            {
                best = Some(v);
                best_score = score;
            }
        }
        if let Some(v) = best {
            removed[v] = true;
            left.push(v);
            for &w in &out_neighbors[v] {
                if !removed[w] {
                    in_w[w] -= 1;
                }
            }
            for &u in &in_neighbors[v] {
                if !removed[u] {
                    out_w[u] -= 1;
                }
            }
        }
    }
    right.reverse();
    left.extend(right);
    let mut pos = vec![0usize; n];
    for (i, &v) in left.iter().enumerate() {
        pos[v] = i;
    }
    let fas_reversed: Vec<bool> = edges
        .iter()
        .map(|&(u, v)| u != v && pos[u] > pos[v])
        .collect();
    let fas_count = fas_reversed.iter().filter(|&&b| b).count();
    let weights = edge_weights(n, edges);
    let weighted_count = |rev: &[bool]| -> usize {
        rev.iter()
            .zip(&weights)
            .filter(|(&b, _)| b)
            .map(|(_, &w)| w)
            .sum()
    };
    let _ = (dfs_count, fas_count);
    let mut order = if weighted_count(&dfs_reversed) <= weighted_count(&fas_reversed) {
        // Reconstruct topological order consistent with DFS non-reversed edges.
        let mut adj = vec![Vec::new(); n];
        let mut deg = vec![0usize; n];
        for (i, &(u, v)) in edges.iter().enumerate() {
            if u == v {
                continue;
            }
            let (a, b) = if dfs_reversed[i] { (v, u) } else { (u, v) };
            adj[a].push(b);
            deg[b] += 1;
        }
        let mut ready: std::collections::BTreeSet<usize> =
            (0..n).filter(|&v| deg[v] == 0).collect();
        let mut topo = Vec::with_capacity(n);
        while let Some(&v) = ready.iter().next() {
            ready.remove(&v);
            topo.push(v);
            for &w in &adj[v] {
                deg[w] -= 1;
                if deg[w] == 0 {
                    ready.insert(w);
                }
            }
        }
        for v in 0..n {
            if !topo.contains(&v) {
                topo.push(v);
            }
        }
        topo
    } else {
        left
    };
    sift_linear_order(n, edges, &weights, &mut order);
    let mut final_pos = vec![0usize; n];
    for (i, &v) in order.iter().enumerate() {
        final_pos[v] = i;
    }
    edges
        .iter()
        .map(|&(u, v)| u != v && final_pos[u] > final_pos[v])
        .collect()
}

/// Chain-preserving FAS weights: sole-successor / sole-predecessor pipeline
/// edges cost more to reverse than fan-in/fan-out hub feedback edges.
fn edge_weights(n: usize, edges: &[(usize, usize)]) -> Vec<usize> {
    let mut out_deg = vec![0usize; n];
    let mut in_deg = vec![0usize; n];
    for &(u, v) in edges {
        if u != v {
            out_deg[u] += 1;
            in_deg[v] += 1;
        }
    }
    edges
        .iter()
        .map(|&(u, v)| {
            if out_deg[u] == 1 && in_deg[u] >= 2 {
                // Sole forward exit out of a merge/loop-header node (main trunk).
                6
            } else if (in_deg[v] == 1 && out_deg[v] == 1) || (in_deg[u] == 1 && out_deg[u] == 1) {
                3
            } else if in_deg[v] == 1 || out_deg[u] == 1 {
                2
            } else {
                1
            }
        })
        .collect()
}

fn order_cost(
    n: usize,
    edges: &[(usize, usize)],
    weights: &[usize],
    order: &[usize],
) -> (usize, usize) {
    let mut pos = vec![0usize; n];
    for (i, &v) in order.iter().enumerate() {
        pos[v] = i;
    }
    let mut rev = 0usize;
    let mut span = 0usize;
    for (ei, &(u, v)) in edges.iter().enumerate() {
        if u != v && pos[u] > pos[v] {
            rev += weights[ei];
            span += pos[u] - pos[v];
        }
    }
    (rev, span)
}

/// Deterministic vertex-insertion sifting over the FAS linear order.
/// Minimizes `(weighted_reversed_edges, total_backward_span)` in O(passes * n * E).
fn sift_linear_order(
    n: usize,
    edges: &[(usize, usize)],
    weights: &[usize],
    order: &mut Vec<usize>,
) {
    if n <= 2 || n > 512 {
        return;
    }
    let mut incident: Vec<Vec<(usize, bool, usize)>> = vec![Vec::new(); n];
    for (ei, &(u, v)) in edges.iter().enumerate() {
        if u != v {
            incident[u].push((v, true, weights[ei]));
            incident[v].push((u, false, weights[ei]));
        }
    }
    let mut best_cost = order_cost(n, edges, weights, order);
    let mut pos = vec![0usize; n];
    let mut diff = vec![0isize; n + 2];
    for _ in 0..4 {
        let mut improved = false;
        for v in 0..n {
            for (i, &x) in order.iter().enumerate() {
                pos[x] = i;
            }
            let cur_idx = pos[v];
            let mut cur_rev = 0usize;
            for &(w, outgoing, wt) in &incident[v] {
                let backward = if outgoing {
                    cur_idx > pos[w]
                } else {
                    pos[w] > cur_idx
                };
                if backward {
                    cur_rev += wt;
                }
            }

            // Exact non-incident backward-edge span for every insertion slot k
            // via a difference array over shortened-order endpoint intervals.
            diff.fill(0);
            let mut short_sum = 0usize;
            for &(a, b) in edges {
                if a == b || a == v || b == v {
                    continue;
                }
                let (mut lo, mut hi) = if pos[a] > pos[b] {
                    (pos[b], pos[a])
                } else {
                    continue;
                };
                if lo > cur_idx {
                    lo -= 1;
                }
                if hi > cur_idx {
                    hi -= 1;
                }
                short_sum += hi - lo;
                diff[lo + 1] += 1;
                diff[hi + 1] -= 1;
            }

            let mut inside = 0isize;
            let mut best_idx = cur_idx;
            let mut local_best = best_cost;
            for (k, &d) in diff.iter().enumerate().take(n) {
                inside += d;
                if k == cur_idx {
                    continue;
                }
                let shift = |pw: usize| if pw > cur_idx { pw - 1 } else { pw };
                let (mut rev, mut span) = (0usize, 0usize);
                for &(w, outgoing, wt) in &incident[v] {
                    let pw = shift(pos[w]);
                    let new_pw = if pw >= k { pw + 1 } else { pw };
                    let backward = if outgoing { k > new_pw } else { new_pw > k };
                    if backward {
                        rev += wt;
                        span += k.abs_diff(new_pw);
                    }
                }
                let non_inc = (short_sum as isize + inside) as usize;
                let c = (best_cost.0 - cur_rev + rev, non_inc + span);
                if c < local_best {
                    local_best = c;
                    best_idx = k;
                }
            }
            if best_idx != cur_idx {
                let x = order.remove(cur_idx);
                order.insert(best_idx, x);
                debug_assert_eq!(local_best, order_cost(n, edges, weights, order));
                best_cost = local_best;
                improved = true;
            }
        }
        if !improved {
            break;
        }
    }
}

fn dfs_iter(
    start: usize,
    adj: &[Vec<(usize, usize)>],
    state: &mut [u8],
    order: &mut Vec<usize>,
    reversed: &mut [bool],
) {
    let mut stack = vec![(start, 0usize)];
    state[start] = 1;
    order.push(start);
    while let Some((u, idx)) = stack.last_mut() {
        if *idx < adj[*u].len() {
            let (v, ei) = adj[*u][*idx];
            *idx += 1;
            if state[v] == 0 {
                state[v] = 1;
                order.push(v);
                stack.push((v, 0));
            } else if state[v] == 1 {
                reversed[ei] = true;
            }
        } else {
            state[*u] = 2;
            stack.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_acyclic(n: usize, edges: &[(usize, usize)], rev: &[bool]) -> bool {
        let mut adj = vec![Vec::new(); n];
        let mut deg = vec![0; n];
        for (i, &(u, v)) in edges.iter().enumerate() {
            if u == v {
                continue;
            }
            let (a, b) = if rev[i] { (v, u) } else { (u, v) };
            adj[a].push(b);
            deg[b] += 1;
        }
        let mut q: Vec<usize> = (0..n).filter(|&i| deg[i] == 0).collect();
        let mut seen = 0;
        while let Some(u) = q.pop() {
            seen += 1;
            for &v in &adj[u] {
                deg[v] -= 1;
                if deg[v] == 0 {
                    q.push(v);
                }
            }
        }
        seen == n
    }

    #[test]
    fn breaks_cycles() {
        let edges = vec![(0, 1), (1, 2), (2, 0), (1, 3), (3, 1)];
        let rev = break_cycles(4, &edges);
        assert!(is_acyclic(4, &edges, &rev));
        assert_eq!(rev, break_cycles(4, &edges));
    }
}
