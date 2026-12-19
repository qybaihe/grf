/// Layer assignment: longest-path initialization followed by deterministic
/// network-simplex style rank compaction (minimizes total edge span).
pub fn assign_ranks(n: usize, dag_edges: &[(usize, usize)]) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    if dag_edges.is_empty() {
        return vec![0; n];
    }
    let mut adj_in = vec![Vec::new(); n];
    let mut adj_out = vec![Vec::new(); n];
    for &(u, v) in dag_edges {
        adj_out[u].push(v);
        adj_in[v].push(u);
    }

    let mut deg: Vec<usize> = adj_in.iter().map(Vec::len).collect();
    let mut queue: std::collections::BTreeSet<usize> = (0..n).filter(|&i| deg[i] == 0).collect();
    let mut rank = vec![0usize; n];
    while let Some(&u) = queue.iter().next() {
        queue.remove(&u);
        for &v in &adj_out[u] {
            rank[v] = rank[v].max(rank[u] + 1);
            deg[v] -= 1;
            if deg[v] == 0 {
                queue.insert(v);
            }
        }
    }

    compact_ranks(&mut rank, dag_edges);

    // Feasible source/sink slack tightening (e.g. a source with a single long
    // outgoing edge sits directly above its earliest successor).
    for _ in 0..4 {
        let mut changed = false;
        for v in 0..n {
            if adj_in[v].is_empty() && !adj_out[v].is_empty() {
                let target = adj_out[v].iter().map(|&w| rank[w]).min().unwrap() - 1;
                if target > rank[v] {
                    rank[v] = target;
                    changed = true;
                }
            } else if adj_out[v].is_empty() && !adj_in[v].is_empty() {
                let target = adj_in[v].iter().map(|&u| rank[u]).max().unwrap() + 1;
                if target < rank[v] {
                    rank[v] = target;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let min_r = *rank.iter().min().unwrap_or(&0);
    for r in &mut rank {
        *r -= min_r;
    }
    rank
}

type RankMove = (usize, Vec<bool>, isize, (usize, usize), i64);

fn compact_ranks(rank: &mut [usize], edges: &[(usize, usize)]) {
    let n = rank.len();
    let mut r: Vec<isize> = rank.iter().map(|&v| v as isize).collect();
    let mut tree_edges: Vec<(usize, usize)> = Vec::with_capacity(n.saturating_sub(1));
    let mut in_tree = vec![false; n];
    in_tree[0] = true;
    let mut count = 1;
    while count < n {
        let mut grew = false;
        for &(u, v) in edges {
            if r[v] == r[u] + 1 {
                match (in_tree[u], in_tree[v]) {
                    (true, false) => {
                        in_tree[v] = true;
                        tree_edges.push((u, v));
                        count += 1;
                        grew = true;
                    }
                    (false, true) => {
                        in_tree[u] = true;
                        tree_edges.push((u, v));
                        count += 1;
                        grew = true;
                    }
                    _ => {}
                }
            }
        }
        if !grew {
            // Disconnected tight-edge component: keep its feasible ranks untouched.
            let v = (0..n).find(|&i| !in_tree[i]).unwrap();
            in_tree[v] = true;
            count += 1;
        }
    }

    let max_iters = (n * edges.len().max(1)).clamp(32, 2048);
    for _ in 0..max_iters {
        let mut best_move: Option<RankMove> = None;
        for (ti, &(_tu, tv)) in tree_edges.iter().enumerate() {
            let comp_b = tree_component_without(n, &tree_edges, ti, tv);
            let mut gain = -1i64;
            let mut max_shift = isize::MAX;
            let mut entering: Option<(usize, usize)> = None;
            for &(a, b) in edges {
                match (comp_b[a], comp_b[b]) {
                    (true, false) => {
                        gain += 1;
                        let slack = (r[b] - r[a] - 1).max(0);
                        if slack < max_shift
                            || (slack == max_shift && entering.map(|e| (a, b) < e).unwrap_or(true))
                        {
                            max_shift = slack;
                            entering = Some((a, b));
                        }
                    }
                    (false, true) => {
                        gain -= 1;
                    }
                    _ => {}
                }
            }
            if gain > 0 && max_shift > 0 && max_shift != isize::MAX {
                if let Some(enter) = entering {
                    let better = match &best_move {
                        None => true,
                        Some((bti, _, best_shift, _, best_gain)) => {
                            let improvement = gain * max_shift as i64;
                            let best_improvement = *best_gain * *best_shift as i64;
                            improvement > best_improvement
                                || (improvement == best_improvement && ti < *bti)
                        }
                    };
                    if better {
                        best_move = Some((ti, comp_b, max_shift, enter, gain));
                    }
                }
            }
        }
        let Some((ti, comp_b, shift, enter, _)) = best_move else {
            break;
        };
        for v in 0..n {
            if comp_b[v] {
                r[v] += shift;
            }
        }
        tree_edges.remove(ti);
        tree_edges.push(enter);
        crate::geom::compact_sort(&mut tree_edges, |a, b| a.cmp(b));
    }
    let min_r = r.iter().copied().min().unwrap_or(0);
    for (dst, src) in rank.iter_mut().zip(r) {
        *dst = (src - min_r).max(0) as usize;
    }
}

fn tree_component_without(
    n: usize,
    tree_edges: &[(usize, usize)],
    skip: usize,
    start: usize,
) -> Vec<bool> {
    let mut adj = vec![Vec::new(); n];
    for (i, &(u, v)) in tree_edges.iter().enumerate() {
        if i != skip {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut seen = vec![false; n];
    let mut stack = vec![start];
    seen[start] = true;
    while let Some(u) = stack.pop() {
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                stack.push(v);
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_dag_forward() {
        let edges = vec![(0, 1), (0, 2), (1, 3), (2, 3), (0, 3)];
        let r = assign_ranks(4, &edges);
        for &(u, v) in &edges {
            assert!(r[v] > r[u], "edge {u}->{v} ranks {:?}", r);
        }
        assert_eq!(r[0], 0);
        assert!(r[3] - r[0] <= 3);
    }

    #[test]
    fn compacts_flat_source() {
        // 0 -> 2, 1 -> 2, 2 -> 3, plus 3 -> 4: 0 and 1 should both sit in rank 0.
        let edges = vec![(0, 2), (1, 2), (2, 3), (3, 4)];
        let r = assign_ranks(5, &edges);
        assert_eq!(r, vec![0, 0, 1, 2, 3]);
    }

    #[test]
    fn compacts_pull_up() {
        // 0 -> 1 -> 3, 0 -> 2 -> 3, 2 -> 4, 4 -> 3: longest path gives [0,1,1,3,2];
        // compaction can tighten spans while preserving rank[v] > rank[u].
        let edges = vec![(0, 1), (1, 3), (0, 2), (2, 3), (2, 4), (4, 3)];
        let r = assign_ranks(5, &edges);
        for &(u, v) in &edges {
            assert!(r[v] > r[u]);
        }
    }
}
