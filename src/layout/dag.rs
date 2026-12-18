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
    if dfs_count <= fas_count {
        dfs_reversed
    } else {
        fas_reversed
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
