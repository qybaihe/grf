/// Layered graph where real nodes and multi-layer dummy nodes share a single
/// vertex ID space (`0..real_count` are real, `real_count..total` are dummies).
pub struct LayeredGraph {
    pub layers: Vec<Vec<usize>>,
    pub rank_of: Vec<usize>,
    pub is_dummy: Vec<bool>,
    pub dummy_of: Vec<Option<usize>>,
    pub real_count: usize,
    /// Directed segments `(u, v)` between adjacent ranks.
    pub segments: Vec<(usize, usize)>,
    pub segment_edge: Vec<usize>,
    layer_segments: Vec<Vec<usize>>,
    in_segs: Vec<Vec<usize>>,
    out_segs: Vec<Vec<usize>>,
    pos: Vec<usize>,
}

impl LayeredGraph {
    pub fn new(real_count: usize, ranks: &[usize], dag_edges: &[(usize, usize)]) -> Self {
        let layer_count = ranks.iter().copied().max().unwrap_or(0) + 1;
        let mut g = Self {
            layers: vec![Vec::new(); layer_count],
            rank_of: ranks.to_vec(),
            is_dummy: vec![false; real_count],
            dummy_of: vec![None; real_count],
            real_count,
            segments: Vec::new(),
            segment_edge: Vec::new(),
            layer_segments: vec![Vec::new(); layer_count.saturating_sub(1)],
            in_segs: Vec::new(),
            out_segs: Vec::new(),
            pos: Vec::new(),
        };
        for v in 0..real_count {
            g.layers[ranks[v]].push(v);
        }
        for (ei, &(u, v)) in dag_edges.iter().enumerate() {
            let ru = ranks[u];
            let rv = ranks[v];
            let mut prev = u;
            for r in (ru + 1)..rv {
                let d = g.rank_of.len();
                g.rank_of.push(r);
                g.is_dummy.push(true);
                g.dummy_of.push(Some(ei));
                g.layers[r].push(d);
                g.add_segment(prev, d, ei);
                prev = d;
            }
            g.add_segment(prev, v, ei);
        }
        g.finish_init();
        g
    }

    fn add_segment(&mut self, u: usize, v: usize, ei: usize) {
        let si = self.segments.len();
        self.segments.push((u, v));
        self.segment_edge.push(ei);
        let r = self.rank_of[u];
        if r < self.layer_segments.len() {
            self.layer_segments[r].push(si);
        }
    }

    fn finish_init(&mut self) {
        for layer in &mut self.layers {
            layer.sort_unstable();
        }
        let n = self.rank_of.len();
        self.in_segs = vec![Vec::new(); n];
        self.out_segs = vec![Vec::new(); n];
        for (si, &(u, v)) in self.segments.iter().enumerate() {
            self.out_segs[u].push(si);
            self.in_segs[v].push(si);
        }
        self.pos = vec![0; n];
        self.recompute_pos();
    }

    fn recompute_pos(&mut self) {
        for layer in &self.layers {
            for (i, &v) in layer.iter().enumerate() {
                self.pos[v] = i;
            }
        }
    }

    pub fn minimize_crossings(&mut self) {
        if self.layers.len() <= 1 {
            return;
        }
        let mut best_layers = self.layers.clone();
        let mut best_crossings = self.total_crossings();
        self.transpose_all();
        let c0 = self.total_crossings();
        if c0 < best_crossings {
            best_crossings = c0;
            best_layers = self.layers.clone();
        }

        let layer_count = self.layers.len();
        let mut stale = 0;
        for sweep in 0..24 {
            let downward = sweep % 2 == 0;
            let use_median = (sweep / 2) % 2 == 1;
            if downward {
                for r in 1..layer_count {
                    self.order_layer(r, true, use_median);
                    self.transpose_layer(r);
                }
            } else {
                for r in (0..layer_count - 1).rev() {
                    self.order_layer(r, false, use_median);
                    self.transpose_layer(r);
                }
            }
            let c = self.total_crossings();
            if c < best_crossings {
                best_crossings = c;
                best_layers = self.layers.clone();
                stale = 0;
                if c == 0 {
                    break;
                }
            } else {
                stale += 1;
                if stale >= 4 {
                    break;
                }
            }
        }
        self.layers = best_layers;
        self.recompute_pos();
        self.transpose_all();
    }

    fn order_layer(&mut self, r: usize, from_above: bool, use_median: bool) {
        let layer = &self.layers[r];
        let mut keys: Vec<(f64, usize, usize)> = Vec::with_capacity(layer.len());
        for &v in layer {
            let mut neigh = Vec::new();
            if from_above {
                for &si in &self.in_segs[v] {
                    let (u, _) = self.segments[si];
                    neigh.push(self.pos[u]);
                }
            } else {
                for &si in &self.out_segs[v] {
                    let (_, w) = self.segments[si];
                    neigh.push(self.pos[w]);
                }
            }
            let key = if neigh.is_empty() {
                self.pos[v] as f64
            } else if use_median {
                neigh.sort_unstable();
                let m = neigh.len() / 2;
                if neigh.len() % 2 == 1 {
                    neigh[m] as f64
                } else {
                    (neigh[m - 1] + neigh[m]) as f64 * 0.5
                }
            } else {
                neigh.iter().sum::<usize>() as f64 / neigh.len() as f64
            };
            keys.push((key, self.pos[v], v));
        }
        keys.sort_unstable_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        self.layers[r] = keys.into_iter().map(|(_, _, v)| v).collect();
        for (i, &v) in self.layers[r].iter().enumerate() {
            self.pos[v] = i;
        }
    }

    pub fn pair_crossings(&self, upper: usize) -> usize {
        let segs = &self.layer_segments[upper];
        let mut count = 0;
        for i in 0..segs.len() {
            let (u1, v1) = self.segments[segs[i]];
            let (pu1, pv1) = (self.pos[u1], self.pos[v1]);
            for j in (i + 1)..segs.len() {
                let (u2, v2) = self.segments[segs[j]];
                let (pu2, pv2) = (self.pos[u2], self.pos[v2]);
                if (pu1 < pu2 && pv1 > pv2) || (pu1 > pu2 && pv1 < pv2) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn total_crossings(&self) -> usize {
        (0..self.layer_segments.len())
            .map(|r| self.pair_crossings(r))
            .sum()
    }

    fn transpose_all(&mut self) {
        for r in 0..self.layers.len() {
            self.transpose_layer(r);
        }
    }

    fn transpose_layer(&mut self, r: usize) {
        let n = self.layers[r].len();
        if n <= 1 {
            return;
        }
        let mut improved = true;
        let mut passes = 0;
        while improved && passes < n * 2 {
            improved = false;
            passes += 1;
            for i in 0..n - 1 {
                let before = self.local_crossings(r);
                self.layers[r].swap(i, i + 1);
                let a = self.layers[r][i];
                let b = self.layers[r][i + 1];
                self.pos[a] = i;
                self.pos[b] = i + 1;
                let after = self.local_crossings(r);
                if after < before {
                    improved = true;
                } else {
                    self.layers[r].swap(i, i + 1);
                    self.pos[a] = i + 1;
                    self.pos[b] = i;
                }
            }
        }
    }

    fn local_crossings(&self, r: usize) -> usize {
        let mut c = 0;
        if r > 0 {
            c += self.pair_crossings(r - 1);
        }
        if r < self.layer_segments.len() {
            c += self.pair_crossings(r);
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduces_crossings_bipartite() {
        // Two layers with inverted edges: 0->3, 0->4, 1->2, 1->3.
        let ranks = vec![0, 0, 1, 1, 1];
        let edges = vec![(0, 3), (0, 4), (1, 2), (1, 3)];
        let mut g = LayeredGraph::new(5, &ranks, &edges);
        let before = g.total_crossings();
        g.minimize_crossings();
        assert!(g.total_crossings() <= before);
        assert_eq!(g.total_crossings(), 0);
    }

    #[test]
    fn multi_layer_dummy_crossings() {
        let ranks = vec![0, 0, 2, 2];
        let edges = vec![(0, 3), (1, 2)];
        let mut g = LayeredGraph::new(4, &ranks, &edges);
        assert_eq!(g.layers[1].len(), 2);
        g.minimize_crossings();
        assert_eq!(g.total_crossings(), 0);
    }
}
