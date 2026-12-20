use crate::ast::Direction;
use crate::geom::Size;
use crate::layout::order::LayeredGraph;

pub struct CoordResult {
    /// Canonical `(cross, main)` center coordinates per vertex ID.
    pub coords: Vec<(f64, f64)>,
    pub rank_spans: Vec<(f64, f64)>,
    pub gaps: Vec<f64>,
    pub cross_span: (f64, f64),
}

pub fn main_size(size: Size, dir: Direction) -> f64 {
    if dir.is_horizontal() {
        size.width
    } else {
        size.height
    }
}

pub fn cross_size(size: Size, dir: Direction) -> f64 {
    if dir.is_horizontal() {
        size.height
    } else {
        size.width
    }
}

pub fn assign_coordinates(
    graph: &LayeredGraph,
    sizes: &[Size],
    dir: Direction,
    node_sep: f64,
    rank_sep: f64,
) -> CoordResult {
    assign_coordinates_compound(graph, sizes, dir, node_sep, rank_sep, None, 0.0, None)
}

#[allow(clippy::too_many_arguments)]
pub fn assign_coordinates_compound(
    graph: &LayeredGraph,
    sizes: &[Size],
    dir: Direction,
    node_sep: f64,
    rank_sep: f64,
    adj_extra: Option<&[Vec<f64>]>,
    spacer_width: f64,
    rank_seps: Option<&[f64]>,
) -> CoordResult {
    let layer_count = graph.layers.len();
    let n = graph.rank_of.len();
    let mut coords = vec![(0.0, 0.0); n];
    if layer_count == 0 {
        return CoordResult {
            coords,
            rank_spans: Vec::new(),
            gaps: Vec::new(),
            cross_span: (0.0, 0.0),
        };
    }

    let dummy_sep = node_sep.clamp(10.0, 18.0);
    let cross_ext: Vec<f64> = (0..n)
        .map(|v| {
            if graph.is_dummy[v] {
                if graph.dummy_of[v].is_none() {
                    spacer_width
                } else {
                    0.0
                }
            } else {
                cross_size(sizes[v], dir)
            }
        })
        .collect();

    let mut rank_spans = Vec::with_capacity(layer_count);
    let mut gaps = Vec::with_capacity(layer_count.saturating_sub(1));
    let mut cursor = 0.0;
    for (r, layer) in graph.layers.iter().enumerate() {
        let thick = layer
            .iter()
            .map(|&v| main_size(sizes[v], dir))
            .fold(0.0f64, f64::max);
        let start = cursor;
        let end = cursor + thick;
        rank_spans.push((start, end));
        for &v in layer {
            coords[v].1 = (start + end) * 0.5;
        }
        if r + 1 < layer_count {
            let rs = rank_seps
                .and_then(|v| v.get(r))
                .copied()
                .unwrap_or(rank_sep);
            gaps.push(end + rs * 0.5);
            cursor = end + rs;
        } else {
            cursor = end;
        }
    }

    // Initial left-packed placement per layer, centered.
    let mut x = vec![0.0f64; n];
    for (r, layer) in graph.layers.iter().enumerate() {
        let extra_row = adj_extra.and_then(|ae| ae.get(r));
        let mut cur = 0.0;
        for (i, &v) in layer.iter().enumerate() {
            if i == 0 {
                cur = cross_ext[v] * 0.5;
            } else {
                let a = layer[i - 1];
                let base = (cross_ext[a] + cross_ext[v]) * 0.5;
                let extra = if graph.is_dummy[a] && graph.is_dummy[v] {
                    dummy_sep
                } else if graph.is_dummy[a] || graph.is_dummy[v] {
                    node_sep * 0.55
                } else {
                    node_sep
                };
                let cpad = extra_row.and_then(|row| row.get(i)).copied().unwrap_or(0.0);
                cur += base + extra + cpad;
            }
            x[v] = cur;
        }
        if let (Some(&first), Some(&last)) = (layer.first(), layer.last()) {
            let left = x[first] - cross_ext[first] * 0.5;
            let right = x[last] + cross_ext[last] * 0.5;
            let shift = -(left + right) * 0.5;
            for &v in layer {
                x[v] += shift;
            }
        }
    }

    // Neighbor-median alignment passes (down then up), enforcing separation.
    for _ in 0..10 {
        for r in 1..layer_count {
            relax_layer(
                graph, r, &mut x, &cross_ext, adj_extra, node_sep, dummy_sep, true,
            );
        }
        for r in (0..layer_count.saturating_sub(1)).rev() {
            relax_layer(
                graph, r, &mut x, &cross_ext, adj_extra, node_sep, dummy_sep, false,
            );
        }
    }

    // Center layers around their weighted common center.
    let layer_centers: Vec<f64> = graph
        .layers
        .iter()
        .filter_map(|layer| {
            let first = *layer.first()?;
            let last = *layer.last()?;
            let l = x[first] - cross_ext[first] * 0.5;
            let r = x[last] + cross_ext[last] * 0.5;
            Some((l + r) * 0.5)
        })
        .collect();
    let center = if layer_centers.is_empty() {
        0.0
    } else {
        layer_centers.iter().sum::<f64>() / layer_centers.len() as f64
    };
    for xv in &mut x {
        *xv -= center;
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for v in 0..n {
        min_x = min_x.min(x[v] - cross_ext[v] * 0.5);
        max_x = max_x.max(x[v] + cross_ext[v] * 0.5);
        coords[v].0 = x[v];
    }

    CoordResult {
        coords,
        rank_spans,
        gaps,
        cross_span: (min_x, max_x),
    }
}

#[allow(clippy::too_many_arguments)]
fn relax_layer(
    graph: &LayeredGraph,
    r: usize,
    x: &mut [f64],
    cross_ext: &[f64],
    adj_extra: Option<&[Vec<f64>]>,
    node_sep: f64,
    dummy_sep: f64,
    from_above: bool,
) {
    let layer = &graph.layers[r];
    let m = layer.len();
    if m == 0 {
        return;
    }
    let extra_row = adj_extra.and_then(|ae| ae.get(r));
    let gap_at = |i: usize| -> f64 {
        let a = layer[i - 1];
        let b = layer[i];
        let base = (cross_ext[a] + cross_ext[b]) * 0.5;
        let extra = if graph.is_dummy[a] && graph.is_dummy[b] {
            dummy_sep
        } else if graph.is_dummy[a] || graph.is_dummy[b] {
            node_sep * 0.55
        } else {
            node_sep
        };
        base + extra + extra_row.and_then(|row| row.get(i)).copied().unwrap_or(0.0)
    };
    let mut desired = vec![0.0; m];
    for (i, &v) in layer.iter().enumerate() {
        let mut neigh = Vec::new();
        for &(u, w) in &graph.segments {
            if from_above && w == v && graph.rank_of[u] + 1 == r {
                neigh.push(x[u]);
            } else if !from_above && u == v && r + 1 == graph.rank_of[w] {
                neigh.push(x[w]);
            }
        }
        if neigh.is_empty() {
            desired[i] = x[v];
        } else {
            crate::geom::compact_sort(&mut neigh, |a, b| {
                a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
            });
            let mid = neigh.len() / 2;
            desired[i] = if neigh.len() % 2 == 1 {
                neigh[mid]
            } else {
                (neigh[mid - 1] + neigh[mid]) * 0.5
            };
        }
    }

    // Forward pass: clamp against left neighbor.
    let mut new_x = desired.clone();
    for i in 1..m {
        let min_pos = new_x[i - 1] + gap_at(i);
        if new_x[i] < min_pos {
            new_x[i] = min_pos;
        }
    }
    // Backward pass: pull right-shifted vertices back toward desired without violating gaps.
    for i in (0..m.saturating_sub(1)).rev() {
        let max_pos = new_x[i + 1] - gap_at(i + 1);
        if new_x[i] > max_pos {
            new_x[i] = max_pos;
        } else if desired[i] < new_x[i] {
            new_x[i] = desired[i].max(if i > 0 {
                new_x[i - 1] + gap_at(i)
            } else {
                f64::NEG_INFINITY
            });
        }
    }
    // Recenter layer drift around its previous center if unconstrained.
    let old_first = layer[0];
    let old_last = layer[m - 1];
    let old_mid =
        (x[old_first] - cross_ext[old_first] * 0.5 + x[old_last] + cross_ext[old_last] * 0.5) * 0.5;
    let new_mid =
        (new_x[0] - cross_ext[old_first] * 0.5 + new_x[m - 1] + cross_ext[old_last] * 0.5) * 0.5;
    let drift = old_mid - new_mid;
    for (i, &v) in layer.iter().enumerate() {
        x[v] = new_x[i] + drift * 0.25;
    }
    // Ensure hard separation after drift.
    for i in 1..m {
        let min_pos = x[layer[i - 1]] + gap_at(i);
        if x[layer[i]] < min_pos {
            x[layer[i]] = min_pos;
        }
    }
}
