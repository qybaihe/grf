use crate::sorted_map::SortedMap;

/// Layered graph where real nodes and multi-layer dummy nodes share a single
/// vertex ID space (`0..real_count` are real, `real_count..total` are dummies).
/// Optional `vertex_owner` / `owner_parent` enforce laminar compound-cluster
/// contiguity during barycenter/median sweeps and block-transpose passes.
pub struct LayeredGraph {
    pub layers: Vec<Vec<usize>>,
    pub rank_of: Vec<usize>,
    pub is_dummy: Vec<bool>,
    pub dummy_of: Vec<Option<usize>>,
    pub real_count: usize,
    /// Directed segments `(u, v)` between adjacent ranks.
    pub segments: Vec<(usize, usize)>,
    pub segment_edge: Vec<usize>,
    pub vertex_owner: Vec<Option<usize>>,
    pub(crate) owner_parent: SortedMap<usize, Option<usize>>,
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
            vertex_owner: Vec::new(),
            owner_parent: SortedMap::new(),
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

    pub(crate) fn set_hierarchy(
        &mut self,
        vertex_owner: Vec<Option<usize>>,
        owner_parent: SortedMap<usize, Option<usize>>,
    ) {
        self.vertex_owner = vertex_owner;
        self.owner_parent = owner_parent;
    }

    /// Inserts a zero-edge cluster border/spacer dummy at `rank` so a compound
    /// cluster remains contiguous on ranks where none of its real atoms sit.
    pub fn add_spacer(&mut self, rank: usize, owner: Option<usize>) -> usize {
        let d = self.rank_of.len();
        self.rank_of.push(rank);
        self.is_dummy.push(true);
        self.dummy_of.push(None);
        self.in_segs.push(Vec::new());
        self.out_segs.push(Vec::new());
        self.pos.push(self.layers[rank].len());
        if !self.vertex_owner.is_empty() {
            self.vertex_owner.push(owner);
        }
        self.layers[rank].push(d);
        d
    }

    fn has_hierarchy(&self) -> bool {
        !self.vertex_owner.is_empty() && self.vertex_owner.iter().any(Option::is_some)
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
            crate::geom::compact_sort(layer, |a, b| a.cmp(b));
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

    pub fn recompute_positions(&mut self) {
        self.recompute_pos();
    }

    pub fn local_crossings_pub(&self, r: usize) -> usize {
        self.local_crossings(r)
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
        let initial_layers = self.layers.clone();
        let mut best_layers = initial_layers.clone();
        let mut best_crossings = self.total_crossings();
        if best_crossings == 0 {
            self.transpose_all();
            return;
        }

        for restart in 0..2 {
            if restart == 1 {
                if best_crossings == 0 {
                    break;
                }
                self.layers = initial_layers
                    .iter()
                    .map(|l| l.iter().rev().copied().collect())
                    .collect();
                self.recompute_pos();
            } else {
                self.layers = initial_layers.clone();
                self.recompute_pos();
            }
            let (layers, crossings) = self.run_sweeps(best_crossings);
            if crossings < best_crossings || (crossings == best_crossings && restart == 0) {
                best_crossings = crossings;
                best_layers = layers;
            }
        }
        self.layers = best_layers;
        self.recompute_pos();
        self.transpose_all();
        self.sift_layers();
    }

    /// Deterministic vertex/group insertion sifting within each layer's sibling
    /// groups to escape adjacent-transpose plateaus (e.g. dense bipartite fans).
    fn sift_layers(&mut self) {
        let mut global_best = self.total_crossings();
        if global_best == 0 {
            return;
        }
        let mut global_best_layers = self.layers.clone();
        for _ in 0..2 {
            let mut improved = false;
            for r in 0..self.layers.len() {
                let n = self.layers[r].len();
                if n <= 2 || n > 48 {
                    continue;
                }
                if self.has_hierarchy() {
                    let mut tree = self.build_layer_tree(r);
                    for node in (0..tree.children.len()).rev() {
                        let len = tree.children[node].len();
                        if len <= 2 {
                            continue;
                        }
                        for idx in 0..len {
                            let base_c = self.local_crossings(r);
                            let child = tree.children[node].remove(idx);
                            let mut best_pos = idx;
                            let mut best_c = base_c;
                            for k in 0..=tree.children[node].len() {
                                if k == idx {
                                    continue;
                                }
                                tree.children[node].insert(k, child);
                                self.layers[r] = tree.flatten();
                                for (p, &v) in self.layers[r].iter().enumerate() {
                                    self.pos[v] = p;
                                }
                                let c = self.local_crossings(r);
                                tree.children[node].remove(k);
                                if c < best_c {
                                    best_c = c;
                                    best_pos = k;
                                }
                            }
                            tree.children[node].insert(best_pos, child);
                            self.layers[r] = tree.flatten();
                            for (p, &v) in self.layers[r].iter().enumerate() {
                                self.pos[v] = p;
                            }
                            if best_pos != idx {
                                improved = true;
                            }
                        }
                    }
                } else {
                    for idx in 0..n {
                        let base_c = self.local_crossings(r);
                        let v = self.layers[r].remove(idx);
                        let mut best_pos = idx;
                        let mut best_c = base_c;
                        for k in 0..n {
                            if k == idx {
                                continue;
                            }
                            self.layers[r].insert(k, v);
                            for (p, &x) in self.layers[r].iter().enumerate() {
                                self.pos[x] = p;
                            }
                            let c = self.local_crossings(r);
                            self.layers[r].remove(k);
                            if c < best_c {
                                best_c = c;
                                best_pos = k;
                            }
                        }
                        self.layers[r].insert(best_pos, v);
                        for (p, &x) in self.layers[r].iter().enumerate() {
                            self.pos[x] = p;
                        }
                        if best_pos != idx {
                            improved = true;
                        }
                    }
                }
                self.transpose_layer(r);
            }
            if !improved {
                break;
            }
            // Let adjacent layers re-align via barycenter/median after a block move.
            for r in 1..self.layers.len() {
                self.order_layer(r, true, false);
                self.transpose_layer(r);
            }
            for r in (0..self.layers.len().saturating_sub(1)).rev() {
                self.order_layer(r, false, true);
                self.transpose_layer(r);
            }
            let total = self.total_crossings();
            if total < global_best {
                global_best = total;
                global_best_layers = self.layers.clone();
            }
        }
        self.sift_dummy_chains(&mut global_best, &mut global_best_layers);
        self.layers = global_best_layers;
        self.recompute_pos();
    }

    /// Moves a multi-rank edge's dummy chain as a unit within its laminar owner
    /// group so long bypasses do not drag real nodes out of planar alignment.
    fn sift_dummy_chains(&mut self, best_c: &mut usize, best_layers: &mut Vec<Vec<usize>>) {
        let mut chains: SortedMap<usize, Vec<usize>> = SortedMap::new();
        for (v, &ei_opt) in self.dummy_of.iter().enumerate().skip(self.real_count) {
            if let Some(ei) = ei_opt {
                chains.entry(ei).or_default().push(v);
            }
        }
        if chains.len() == 0 {
            return;
        }
        let mut chain_list: Vec<(usize, Vec<usize>)> = chains.into_iter().collect();
        crate::geom::compact_sort(&mut chain_list, |a, b| {
            b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0))
        });
        for (_, dummies) in chain_list.into_iter().take(16) {
            for slot in [0usize, usize::MAX] {
                self.layers = best_layers.clone();
                let mut valid = true;
                for &d in &dummies {
                    let r = self.rank_of[d];
                    let owner = self.vertex_owner.get(d).copied().flatten();
                    let layer = &mut self.layers[r];
                    let Some(cur) = layer.iter().position(|&v| v == d) else {
                        valid = false;
                        break;
                    };
                    layer.remove(cur);
                    let insert_at = if slot == 0 {
                        layer
                            .iter()
                            .position(|&v| self.vertex_owner.get(v).copied().flatten() == owner)
                            .unwrap_or(layer.len())
                    } else {
                        layer
                            .iter()
                            .rposition(|&v| self.vertex_owner.get(v).copied().flatten() == owner)
                            .map(|p| p + 1)
                            .unwrap_or(0)
                    };
                    layer.insert(insert_at, d);
                }
                if !valid {
                    continue;
                }
                self.recompute_pos();
                self.transpose_all();
                let c = self.total_crossings();
                if c < *best_c {
                    *best_c = c;
                    *best_layers = self.layers.clone();
                    if c == 0 {
                        return;
                    }
                }
            }
        }
        self.layers = best_layers.clone();
        self.recompute_pos();
    }

    fn run_sweeps(&mut self, mut best_crossings: usize) -> (Vec<Vec<usize>>, usize) {
        let mut best_layers = self.layers.clone();
        let start_c = self.total_crossings();
        if start_c < best_crossings {
            best_crossings = start_c;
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
        (best_layers, best_crossings)
    }

    fn neighbor_positions(&self, v: usize, from_above: bool, out: &mut Vec<usize>) {
        if from_above {
            for &si in &self.in_segs[v] {
                let (u, _) = self.segments[si];
                let p = self.pos[u];
                out.push(p);
                if !self.is_dummy[u] {
                    out.push(p);
                    out.push(p);
                }
            }
        } else {
            for &si in &self.out_segs[v] {
                let (_, w) = self.segments[si];
                let p = self.pos[w];
                out.push(p);
                if !self.is_dummy[w] {
                    out.push(p);
                    out.push(p);
                }
            }
        }
    }

    fn order_key(neigh: &mut Vec<usize>, fallback: f64, use_median: bool) -> f64 {
        if neigh.is_empty() {
            fallback
        } else if use_median {
            crate::geom::compact_sort(neigh.as_mut_slice(), |a, b| a.cmp(b));
            let m = neigh.len() / 2;
            if neigh.len() % 2 == 1 {
                neigh[m] as f64
            } else {
                (neigh[m - 1] + neigh[m]) as f64 * 0.5
            }
        } else {
            neigh.iter().sum::<usize>() as f64 / neigh.len() as f64
        }
    }

    fn order_layer(&mut self, r: usize, from_above: bool, use_median: bool) {
        if !self.has_hierarchy() {
            let layer = &self.layers[r];
            let mut keys: Vec<(f64, usize, usize)> = Vec::with_capacity(layer.len());
            for &v in layer {
                let mut neigh = Vec::new();
                self.neighbor_positions(v, from_above, &mut neigh);
                let key = Self::order_key(&mut neigh, self.pos[v] as f64, use_median);
                keys.push((key, self.pos[v], v));
            }
            crate::geom::compact_sort(&mut keys, |a, b| {
                a.0.total_cmp(&b.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
            });
            self.layers[r] = keys.into_iter().map(|(_, _, v)| v).collect();
            for (i, &v) in self.layers[r].iter().enumerate() {
                self.pos[v] = i;
            }
            return;
        }

        let mut tree = self.build_layer_tree(r);
        let mut neigh = Vec::new();
        let sort_node = |node: usize, tree: &mut LayerTree, neigh: &mut Vec<usize>| {
            let mut keyed = Vec::with_capacity(tree.children[node].len());
            for (idx, &child) in tree.children[node].iter().enumerate() {
                neigh.clear();
                Self::collect_subtree_neighbors(self, child, tree, from_above, neigh);
                if neigh.is_empty() {
                    if let TreeChild::Group(g) = child {
                        if let Some(cid) = tree.group_cluster[g] {
                            let adj_r = if from_above { r.wrapping_sub(1) } else { r + 1 };
                            if let Some(adj_layer) = self.layers.get(adj_r) {
                                for &av in adj_layer {
                                    let mut cur = self.vertex_owner.get(av).copied().flatten();
                                    while let Some(k) = cur {
                                        if k == cid {
                                            neigh.push(self.pos[av]);
                                            break;
                                        }
                                        cur = self.owner_parent.get(&k).copied().flatten();
                                    }
                                }
                            }
                        }
                    }
                }
                let first_pos = Self::subtree_first_pos(child, tree, &self.pos);
                let key = Self::order_key(neigh, first_pos as f64, use_median);
                keyed.push((key, first_pos, idx, child));
            }
            crate::geom::compact_sort(&mut keyed, |a, b| {
                a.0.total_cmp(&b.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
            });
            tree.children[node] = keyed.into_iter().map(|k| k.3).collect();
        };
        for node in (0..tree.children.len()).rev() {
            sort_node(node, &mut tree, &mut neigh);
        }
        self.layers[r] = tree.flatten();
        for (i, &v) in self.layers[r].iter().enumerate() {
            self.pos[v] = i;
        }
    }

    fn collect_subtree_neighbors(
        &self,
        child: TreeChild,
        tree: &LayerTree,
        from_above: bool,
        out: &mut Vec<usize>,
    ) {
        match child {
            TreeChild::Leaf(v) => self.neighbor_positions(v, from_above, out),
            TreeChild::Group(g) => {
                for &c in &tree.children[g] {
                    self.collect_subtree_neighbors(c, tree, from_above, out);
                }
            }
        }
    }

    fn subtree_first_pos(child: TreeChild, tree: &LayerTree, pos: &[usize]) -> usize {
        match child {
            TreeChild::Leaf(v) => pos[v],
            TreeChild::Group(g) => tree.children[g]
                .first()
                .map(|&c| Self::subtree_first_pos(c, tree, pos))
                .unwrap_or(usize::MAX),
        }
    }

    fn build_layer_tree(&self, r: usize) -> LayerTree {
        let mut tree = LayerTree {
            children: vec![Vec::new()],
            group_cluster: vec![None],
        };
        let mut group_of: SortedMap<Option<usize>, usize> = SortedMap::new();
        group_of.insert(None, 0);
        for &v in &self.layers[r] {
            let owner = self.vertex_owner.get(v).copied().flatten();
            let mut chain = Vec::new();
            let mut cur = owner;
            while let Some(c) = cur {
                chain.push(c);
                cur = self.owner_parent.get(&c).copied().flatten();
            }
            let mut parent_node = 0usize;
            for c in chain.into_iter().rev() {
                let node = if let Some(&g) = group_of.get(&Some(c)) {
                    g
                } else {
                    let g = tree.children.len();
                    tree.children.push(Vec::new());
                    tree.group_cluster.push(Some(c));
                    group_of.insert(Some(c), g);
                    tree.children[parent_node].push(TreeChild::Group(g));
                    g
                };
                parent_node = node;
            }
            tree.children[parent_node].push(TreeChild::Leaf(v));
        }
        tree
    }

    /// Exact O(S log S) adjacent-layer crossing count via Fenwick suffix sums.
    /// Segments sharing an upper endpoint never count as crossing each other.
    pub fn pair_crossings(&self, upper: usize) -> usize {
        let segs = &self.layer_segments[upper];
        let s = segs.len();
        if s <= 1 {
            return 0;
        }
        if s <= 24 {
            let mut count = 0;
            for i in 0..s {
                let (u1, v1) = self.segments[segs[i]];
                let (pu1, pv1) = (self.pos[u1], self.pos[v1]);
                for j in (i + 1)..s {
                    let (u2, v2) = self.segments[segs[j]];
                    let (pu2, pv2) = (self.pos[u2], self.pos[v2]);
                    if (pu1 < pu2 && pv1 > pv2) || (pu1 > pu2 && pv1 < pv2) {
                        count += 1;
                    }
                }
            }
            return count;
        }
        let mut items: Vec<(usize, usize)> = segs
            .iter()
            .map(|&si| {
                let (u, v) = self.segments[si];
                (self.pos[u], self.pos[v])
            })
            .collect();
        crate::geom::compact_sort(&mut items, |a, b| a.cmp(b));
        let mut pvs: Vec<usize> = items.iter().map(|&(_, pv)| pv).collect();
        crate::geom::compact_sort(&mut pvs, |a, b| a.cmp(b));
        pvs.dedup();
        let m = pvs.len();
        let mut bit = vec![0u32; m + 1];
        let mut count = 0usize;
        let mut i = 0;
        while i < s {
            let pu = items[i].0;
            let mut j = i;
            while j < s && items[j].0 == pu {
                let pv_idx = pvs.binary_search(&items[j].1).unwrap();
                let mut k = m - pv_idx - 1;
                let mut gt = 0usize;
                while k > 0 {
                    gt += bit[k] as usize;
                    k &= k - 1;
                }
                count += gt;
                j += 1;
            }
            for &(_, pv) in &items[i..j] {
                let pv_idx = pvs.binary_search(&pv).unwrap();
                let mut idx = m - pv_idx;
                while idx <= m {
                    bit[idx] += 1;
                    idx += idx.isolate_lowest_one();
                }
            }
            i = j;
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
        if self.has_hierarchy() {
            self.transpose_compound_layer(r);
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

    fn transpose_compound_layer(&mut self, r: usize) {
        let n = self.layers[r].len();
        let mut passes = 0;
        let mut improved = true;
        while improved && passes < (n * 2).min(24) {
            improved = false;
            passes += 1;
            let mut tree = self.build_layer_tree(r);
            for node in (0..tree.children.len()).rev() {
                let len = tree.children[node].len();
                for i in 0..len.saturating_sub(1) {
                    let before = self.local_crossings(r);
                    tree.children[node].swap(i, i + 1);
                    self.layers[r] = tree.flatten();
                    for (idx, &v) in self.layers[r].iter().enumerate() {
                        self.pos[v] = idx;
                    }
                    let after = self.local_crossings(r);
                    if after < before {
                        improved = true;
                    } else {
                        tree.children[node].swap(i, i + 1);
                        self.layers[r] = tree.flatten();
                        for (idx, &v) in self.layers[r].iter().enumerate() {
                            self.pos[v] = idx;
                        }
                    }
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

#[derive(Clone, Copy)]
enum TreeChild {
    Leaf(usize),
    Group(usize),
}

struct LayerTree {
    children: Vec<Vec<TreeChild>>,
    group_cluster: Vec<Option<usize>>,
}

impl LayerTree {
    fn flatten(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.flatten_into(0, &mut out);
        out
    }

    fn flatten_into(&self, node: usize, out: &mut Vec<usize>) {
        for &child in &self.children[node] {
            match child {
                TreeChild::Leaf(v) => out.push(v),
                TreeChild::Group(g) => self.flatten_into(g, out),
            }
        }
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
    fn dense_bipartite_fan_avoids_inverted_plateau() {
        // 08_argo container -> artifact bipartite core: declaration order must not
        // collapse into the 37-crossing reversed plateau (optimum is 33).
        let ranks = vec![0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        let edges = vec![
            (1, 5),
            (1, 14),
            (0, 7),
            (2, 7),
            (3, 7),
            (0, 11),
            (3, 11),
            (4, 10),
            (1, 10),
            (2, 10),
            (3, 10),
            (4, 12),
            (1, 12),
            (2, 12),
            (3, 12),
            (4, 6),
            (3, 6),
            (4, 8),
            (3, 8),
            (4, 9),
            (3, 9),
            (4, 13),
            (3, 13),
        ];
        let mut g = LayeredGraph::new(15, &ranks, &edges);
        g.minimize_crossings();
        assert!(
            g.total_crossings() <= 36,
            "expected <= 36 crossings, got {} layers={:?}",
            g.total_crossings(),
            g.layers
        );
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

    #[test]
    fn fenwick_crossings_matches_quadratic() {
        let ranks = vec![0, 0, 0, 0, 1, 1, 1, 1];
        let edges = vec![
            (0, 4),
            (0, 5),
            (1, 4),
            (1, 6),
            (2, 5),
            (2, 7),
            (3, 6),
            (3, 7),
            (0, 7),
        ];
        let mut g = LayeredGraph::new(8, &ranks, &edges);
        for _ in 0..6 {
            let fast = g.pair_crossings(0);
            let segs = &g.layer_segments[0];
            let mut slow = 0;
            for i in 0..segs.len() {
                let (u1, v1) = g.segments[segs[i]];
                for j in (i + 1)..segs.len() {
                    let (u2, v2) = g.segments[segs[j]];
                    if (g.pos[u1] < g.pos[u2] && g.pos[v1] > g.pos[v2])
                        || (g.pos[u1] > g.pos[u2] && g.pos[v1] < g.pos[v2])
                    {
                        slow += 1;
                    }
                }
            }
            assert_eq!(fast, slow);
            g.layers[1].rotate_left(1);
            g.recompute_pos();
        }
    }

    #[test]
    fn compound_hierarchy_keeps_cluster_members_contiguous() {
        // Cluster 10 owns {0, 1}; cluster 11 owns {2, 3}. Targets 4 (in 11's next stage),
        // 5, 6. Ensure sweeps never interleave members of different clusters.
        let ranks = vec![0, 0, 0, 0, 1, 1, 1];
        let edges = vec![(0, 5), (1, 4), (2, 6), (3, 6)];
        let mut g = LayeredGraph::new(7, &ranks, &edges);
        g.set_hierarchy(
            vec![Some(10), Some(10), Some(11), Some(11), None, None, None],
            SortedMap::from_iter([(10, None), (11, None)]),
        );
        g.minimize_crossings();
        let l0 = &g.layers[0];
        let p0 = l0.iter().position(|&v| v == 0).unwrap();
        let p1 = l0.iter().position(|&v| v == 1).unwrap();
        assert_eq!(p0.abs_diff(p1), 1, "cluster 10 members split: {l0:?}");
        let p2 = l0.iter().position(|&v| v == 2).unwrap();
        let p3 = l0.iter().position(|&v| v == 3).unwrap();
        assert_eq!(p2.abs_diff(p3), 1, "cluster 11 members split: {l0:?}");
    }
}
