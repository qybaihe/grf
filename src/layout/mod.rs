pub mod compound;
pub mod coord;
pub mod dag;
pub mod order;
pub mod rank;
pub mod route;

use crate::ast::{Diagram, DiagramConfig, Direction, NodeShape};
use crate::font::{FontSet, TextLayout};
use crate::geom::{round2, Point, Rect, Size};
use crate::layout::coord::assign_coordinates;
use crate::layout::order::LayeredGraph;
use crate::shape::{shape_size, text_offset};
use crate::sorted_map::SortedMap;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct NodeLayout {
    pub id: String,
    pub rect: Rect,
    pub shape: NodeShape,
    pub text: TextLayout,
    pub text_origin: Point,
    pub rank: usize,
    pub scope: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ClusterLayout {
    pub id: String,
    pub title: String,
    pub rect: Rect,
    pub title_text: TextLayout,
    pub title_origin: Point,
    pub direction: Direction,
    pub scope: Option<String>,
    pub rank: Option<usize>,
    pub children_rect: Rect,
    pub rank_spans: Vec<(f64, f64)>,
    pub gaps: Vec<f64>,
    pub external_channels: usize,
}

#[derive(Debug, Clone)]
pub struct EdgeLayout {
    pub id: usize,
    pub from: String,
    pub to: String,
    pub points: Vec<Point>,
    pub start_tangent: Point,
    pub end_tangent: Point,
    pub label: Option<TextLayout>,
    pub label_rect: Option<Rect>,
    pub reversed_for_layout: bool,
}

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub nodes: BTreeMap<String, NodeLayout>,
    pub clusters: BTreeMap<String, ClusterLayout>,
    pub edges: Vec<EdgeLayout>,
    pub bounds: Rect,
    pub config: DiagramConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Participant {
    Node(usize),
    Cluster(usize),
    SelfBorder,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalEdgeGeom {
    pub edge_id: usize,
    pub from_part: Participant,
    pub to_part: Participant,
    pub points: Vec<Point>,
    pub reversed: bool,
}

pub(crate) struct ScopeGeom {
    pub size: Size,
    pub dir: Direction,
    /// Node index -> local center + rank.
    pub node_centers: SortedMap<usize, (Point, usize)>,
    /// Child subgraph index -> local top-left + rank.
    pub cluster_origins: SortedMap<usize, (Point, Option<usize>)>,
    pub local_edges: Vec<LocalEdgeGeom>,
    pub rank_spans: Vec<(f64, f64)>,
    pub gaps: Vec<f64>,
    pub children_rect: Rect,
    pub external_channels: usize,
    pub flat_clusters: Vec<ClusterLayout>,
}

pub(crate) struct LayoutEngine<'a> {
    pub diagram: &'a Diagram,
    pub fonts: &'a FontSet,
    pub node_sizes: Vec<Size>,
    pub node_texts: Vec<TextLayout>,
    pub cluster_titles: Vec<TextLayout>,
    pub node_idx: SortedMap<String, usize>,
    pub sg_idx: SortedMap<String, usize>,
    pub scopes: SortedMap<Option<usize>, ScopeGeom>,
    /// Number of edges crossing each cluster's border (for padding channels).
    pub external_counts: Vec<usize>,
    /// Scope that actually routed each edge (flattened edges belong to their
    /// compound root scope rather than their syntactic LCA subgraph).
    pub edge_scope: Vec<Option<usize>>,
}

pub fn layout(diagram: &Diagram, fonts: &FontSet) -> LayoutResult {
    let cfg = &diagram.config;
    let mut node_idx = SortedMap::new();
    let mut node_sizes = Vec::with_capacity(diagram.nodes.len());
    let mut node_texts = Vec::with_capacity(diagram.nodes.len());
    for (i, node) in diagram.nodes.iter().enumerate() {
        node_idx.insert(node.id.clone(), i);
        let text = fonts.layout_text(&node.label, cfg.font_size, cfg.max_label_width);
        let size = shape_size(node.shape, text.size(), cfg.padding);
        node_texts.push(text);
        node_sizes.push(size);
    }
    let mut sg_idx = SortedMap::new();
    let mut cluster_titles = Vec::with_capacity(diagram.subgraphs.len());
    for (i, sg) in diagram.subgraphs.iter().enumerate() {
        sg_idx.insert(sg.id.clone(), i);
        cluster_titles.push(fonts.layout_text(
            &sg.title,
            cfg.font_size * 0.95,
            cfg.max_label_width * 1.5,
        ));
    }

    let mut engine = LayoutEngine {
        diagram,
        fonts,
        node_sizes,
        node_texts,
        cluster_titles,
        node_idx,
        sg_idx,
        scopes: SortedMap::new(),
        external_counts: vec![0; diagram.subgraphs.len()],
        edge_scope: vec![None; diagram.edges.len()],
    };

    engine.compute_external_counts();
    engine.layout_scope(None);

    engine.assemble()
}

impl<'a> LayoutEngine<'a> {
    pub(crate) fn scope_parent(&self, scope: Option<usize>) -> Option<Option<usize>> {
        scope.map(|sg| {
            self.diagram.subgraphs[sg]
                .parent
                .as_ref()
                .and_then(|p| self.sg_idx.get(p).copied())
        })
    }

    /// Maps an endpoint ID into `(owner_scope, Participant)` for a given scope.
    pub(crate) fn participant_in(&self, scope: Option<usize>, id: &str) -> Option<Participant> {
        if let Some(&ni) = self.node_idx.get(id) {
            let mut cur = self.diagram.nodes[ni]
                .parent
                .as_ref()
                .and_then(|p| self.sg_idx.get(p).copied());
            loop {
                if cur == scope {
                    return Some(Participant::Node(ni));
                }
                let sg = cur?;
                if self.scope_parent(Some(sg)).flatten() == scope {
                    return Some(Participant::Cluster(sg));
                }
                cur = self.scope_parent(Some(sg)).flatten();
            }
        } else if let Some(&si) = self.sg_idx.get(id) {
            if Some(si) == scope {
                return Some(Participant::SelfBorder);
            }
            let mut cur = Some(si);
            loop {
                let sg = cur?;
                if self.scope_parent(Some(sg)).flatten() == scope {
                    return Some(Participant::Cluster(sg));
                }
                cur = self.scope_parent(Some(sg)).flatten();
            }
        } else {
            None
        }
    }

    fn edge_owner_scope(&self, from: &str, to: &str) -> Option<usize> {
        let from_scope = if let Some(&ni) = self.node_idx.get(from) {
            self.diagram.nodes[ni]
                .parent
                .as_ref()
                .and_then(|p| self.sg_idx.get(p).copied())
        } else if let Some(&si) = self.sg_idx.get(from) {
            if self.participant_in(Some(si), to).is_some() {
                Some(si)
            } else {
                self.scope_parent(Some(si)).flatten()
            }
        } else {
            None
        };
        let mut candidate = from_scope;
        loop {
            if self.participant_in(candidate, from).is_some()
                && self.participant_in(candidate, to).is_some()
            {
                return candidate;
            }
            candidate = self.scope_parent(candidate)?;
        }
    }

    fn compute_external_counts(&mut self) {
        for edge in &self.diagram.edges {
            let owner = self.edge_owner_scope(&edge.from, &edge.to);
            let from_chain = self.endpoint_scope_chain(&edge.from);
            let to_chain = self.endpoint_scope_chain(&edge.to);
            for &sg in from_chain.iter().chain(to_chain.iter()) {
                if Some(sg) != owner {
                    self.external_counts[sg] += 1;
                }
            }
        }
    }

    fn endpoint_scope_chain(&self, id: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut cur = if let Some(&ni) = self.node_idx.get(id) {
            self.diagram.nodes[ni]
                .parent
                .as_ref()
                .and_then(|p| self.sg_idx.get(p).copied())
        } else {
            self.sg_idx.get(id).copied()
        };
        while let Some(sg) = cur {
            out.push(sg);
            cur = self.scope_parent(Some(sg)).flatten();
        }
        out
    }

    pub(crate) fn scope_dir(&self, scope: Option<usize>) -> Direction {
        let id = scope.map(|i| self.diagram.subgraphs[i].id.as_str());
        self.diagram.effective_direction(id)
    }

    fn layout_scope(&mut self, scope: Option<usize>) {
        if compound::try_layout_compound(self, scope) {
            return;
        }
        let dir = self.scope_dir(scope);
        let cfg = &self.diagram.config;

        // Identify direct participants in deterministic declaration order.
        let mut participants: Vec<Participant> = Vec::new();
        let mut sizes: Vec<Size> = Vec::new();
        for (ni, node) in self.diagram.nodes.iter().enumerate() {
            let parent = node
                .parent
                .as_ref()
                .and_then(|p| self.sg_idx.get(p).copied());
            if parent == scope {
                participants.push(Participant::Node(ni));
                sizes.push(self.node_sizes[ni]);
            }
        }
        for (si, sg) in self.diagram.subgraphs.iter().enumerate() {
            let parent = sg.parent.as_ref().and_then(|p| self.sg_idx.get(p).copied());
            if parent == scope {
                if !self.scopes.contains_key(&Some(si)) {
                    self.layout_scope(Some(si));
                }
                participants.push(Participant::Cluster(si));
                let child_size = self.scopes.get(&Some(si)).map(|s| s.size).unwrap_or(Size {
                    width: 80.0,
                    height: 48.0,
                });
                sizes.push(child_size);
            }
        }
        let has_self_border = self.diagram.edges.iter().any(|e| {
            self.edge_owner_scope(&e.from, &e.to) == scope
                && (self.participant_in(scope, &e.from) == Some(Participant::SelfBorder)
                    || self.participant_in(scope, &e.to) == Some(Participant::SelfBorder))
        });
        if has_self_border {
            participants.push(Participant::SelfBorder);
            sizes.push(Size {
                width: 0.0,
                height: 0.0,
            });
        }

        let n = participants.len();
        let part_to_v: SortedMap<Participant, usize> = participants
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, i))
            .collect();

        let mut local_pairs = Vec::new();
        let mut edge_ids = Vec::new();
        let mut self_loops = Vec::new();
        for edge in &self.diagram.edges {
            if self.edge_owner_scope(&edge.from, &edge.to) != scope {
                continue;
            }
            let Some(pf) = self.participant_in(scope, &edge.from) else {
                continue;
            };
            let Some(pt) = self.participant_in(scope, &edge.to) else {
                continue;
            };
            let u = part_to_v[&pf];
            let v = part_to_v[&pt];
            if u == v && pf == pt && pf != Participant::SelfBorder {
                // True self-loop on this participant (e.g. A --> A or S1 --> S1).
                self_loops.push((edge.id, pf, pt));
            } else if pf == Participant::SelfBorder && pt == Participant::SelfBorder {
                self_loops.push((edge.id, pf, pt));
            } else {
                local_pairs.push((u, v));
                edge_ids.push(edge.id);
            }
        }

        let reversed = dag::break_cycles(n, &local_pairs);
        let dag_edges: Vec<(usize, usize)> = local_pairs
            .iter()
            .zip(&reversed)
            .map(|(&(u, v), &rev)| if rev { (v, u) } else { (u, v) })
            .collect();
        let ranks = rank::assign_ranks(n, &dag_edges);
        let mut layered = LayeredGraph::new(n, &ranks, &dag_edges);
        layered.minimize_crossings();

        let mut full_sizes: Vec<Size> = (0..layered.rank_of.len())
            .map(|v| {
                if v < n {
                    sizes[v]
                } else {
                    Size {
                        width: 0.0,
                        height: 0.0,
                    }
                }
            })
            .collect();
        // Self-border participates as a zero-size anchor on the outer margin.
        for (v, p) in participants.iter().enumerate() {
            if *p == Participant::SelfBorder {
                full_sizes[v] = Size {
                    width: 0.0,
                    height: 0.0,
                };
            }
        }

        let node_sep = cfg.node_spacing.max(24.0);
        let rank_sep = cfg.rank_spacing.max(28.0);
        let coords = assign_coordinates(&layered, &full_sizes, dir, node_sep, rank_sep);

        // Transform canonical (cross, main) -> local (x, y) according to direction.
        let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut centers = vec![Point::new(0.0, 0.0); n];
        for v in 0..n {
            let (cross, main) = coords.coords[v];
            let pt = canonical_to_xy(cross, main, dir);
            centers[v] = pt;
            let w = full_sizes[v].width;
            let h = full_sizes[v].height;
            min_x = min_x.min(pt.x - w * 0.5);
            min_y = min_y.min(pt.y - h * 0.5);
            max_x = max_x.max(pt.x + w * 0.5);
            max_y = max_y.max(pt.y + h * 0.5);
        }
        // Also include dummy waypoints in bounds.
        let mut dummy_pts: SortedMap<usize, Point> = SortedMap::new();
        for (v, &(cross, main)) in coords.coords.iter().enumerate().skip(n) {
            let pt = canonical_to_xy(cross, main, dir);
            dummy_pts.insert(v, pt);
            min_x = min_x.min(pt.x - 4.0);
            min_y = min_y.min(pt.y - 4.0);
            max_x = max_x.max(pt.x + 4.0);
            max_y = max_y.max(pt.y + 4.0);
        }
        if n == 0 {
            min_x = 0.0;
            min_y = 0.0;
            max_x = 40.0;
            max_y = 24.0;
        }

        let ext_channels = scope.map(|si| self.external_counts[si]).unwrap_or(0);
        let title_band = if let Some(si) = scope {
            let t = &self.cluster_titles[si];
            if t.width > 0.0 {
                t.height + 16.0
            } else {
                12.0
            }
        } else {
            0.0
        };
        let pad_base = if scope.is_some() {
            cfg.cluster_padding.max(20.0)
        } else {
            0.0
        };
        let channel_extra = if ext_channels > 0 {
            ext_channels.min(10) as f64 * 4.0 + 10.0
        } else {
            0.0
        };
        let forward_pairs: std::collections::BTreeSet<(usize, usize)> = local_pairs
            .iter()
            .zip(&reversed)
            .filter(|&(_, &rev)| !rev)
            .map(|(&(u, v), _)| (u, v))
            .collect();
        let n_ring_backedges = local_pairs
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

        let children_rect = if n > 0 {
            Rect::new(
                min_x + shift_x,
                min_y + shift_y,
                (max_x - min_x).max(20.0),
                (max_y - min_y).max(20.0),
            )
        } else {
            Rect::new(shift_x, shift_y, 40.0, 24.0)
        };

        let min_cluster_w = scope
            .map(|si| (self.cluster_titles[si].width + pad_side * 2.0 + 8.0).max(90.0))
            .unwrap_or(1.0);
        let width = (max_x - min_x) + pad_side * 2.0 + loop_extra;
        let height = (max_y - min_y) + pad_top + pad_bottom + loop_extra;
        let size = Size {
            width: width.max(min_cluster_w),
            height: height.max(if scope.is_some() {
                60.0 + title_band
            } else {
                1.0
            }),
        };

        // Rank spans and gaps in global main-axis coordinates (y for TB/BT, x for LR/RL).
        let (rank_spans, gaps) =
            transform_rank_geometry(&coords.rank_spans, &coords.gaps, dir, shift_x, shift_y);

        // Build participant boxes for local routing.
        let mut boxes: SortedMap<usize, Rect> = SortedMap::new();
        let mut node_centers = SortedMap::new();
        let mut cluster_origins = SortedMap::new();
        for (v, p) in participants.iter().enumerate() {
            let sz = full_sizes[v];
            let c = centers[v];
            let rect = Rect::from_center(c, sz);
            boxes.insert(v, rect);
            match *p {
                Participant::Node(ni) => {
                    node_centers.insert(ni, (c, ranks[v]));
                }
                Participant::Cluster(si) => {
                    cluster_origins.insert(si, (Point::new(rect.x, rect.y), Some(ranks[v])));
                }
                Participant::SelfBorder => {}
            }
        }

        let local_edges = route::route_local_edges(
            self,
            scope,
            dir,
            &participants,
            &boxes,
            &layered,
            &dummy_pts,
            &edge_ids,
            None,
            &reversed,
            &self_loops,
            &gaps,
            size,
            &[],
            &[],
        );
        for le in &local_edges {
            self.edge_scope[le.edge_id] = scope;
        }

        self.scopes.insert(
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
                flat_clusters: Vec::new(),
            },
        );
    }

    fn assemble(&self) -> LayoutResult {
        let cfg = &self.diagram.config;
        let mut nodes = BTreeMap::new();
        let mut clusters = BTreeMap::new();
        let pad = cfg.diagram_padding;
        self.place_scope(None, Point::new(pad, pad), &mut nodes, &mut clusters);

        let mut bounds = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut has_any = false;
        for nl in nodes.values() {
            bounds = if has_any {
                bounds.union(&nl.rect)
            } else {
                nl.rect
            };
            has_any = true;
        }
        for cl in clusters.values() {
            bounds = if has_any {
                bounds.union(&cl.rect)
            } else {
                cl.rect
            };
            has_any = true;
        }

        let mut edges = route::stitch_all_edges(self, &nodes, &clusters);
        for el in &edges {
            for w in el.points.windows(2) {
                let seg_rect = Rect::new(
                    w[0].x.min(w[1].x) - 4.0,
                    w[0].y.min(w[1].y) - 4.0,
                    (w[0].x - w[1].x).abs() + 8.0,
                    (w[0].y - w[1].y).abs() + 8.0,
                );
                bounds = if has_any {
                    bounds.union(&seg_rect)
                } else {
                    seg_rect
                };
                has_any = true;
            }
            if let Some(lr) = el.label_rect {
                bounds = if has_any { bounds.union(&lr) } else { lr };
                has_any = true;
            }
        }

        // Normalize so top-left of diagram content is exactly (diagram_padding, diagram_padding).
        let dx = pad - bounds.x;
        let dy = pad - bounds.y;
        if has_any && (dx.abs() > 1e-6 || dy.abs() > 1e-6) {
            let shift = Point::new(dx, dy);
            for nl in nodes.values_mut() {
                nl.rect.x += dx;
                nl.rect.y += dy;
                nl.text_origin.x += dx;
                nl.text_origin.y += dy;
            }
            for cl in clusters.values_mut() {
                cl.rect.x += dx;
                cl.rect.y += dy;
                cl.title_origin.x += dx;
                cl.title_origin.y += dy;
                cl.children_rect.x += dx;
                cl.children_rect.y += dy;
                if cl.direction.is_horizontal() {
                    for s in &mut cl.rank_spans {
                        s.0 += dx;
                        s.1 += dx;
                    }
                    for g in &mut cl.gaps {
                        *g += dx;
                    }
                } else {
                    for s in &mut cl.rank_spans {
                        s.0 += dy;
                        s.1 += dy;
                    }
                    for g in &mut cl.gaps {
                        *g += dy;
                    }
                }
            }
            for el in &mut edges {
                for p in &mut el.points {
                    p.x += dx;
                    p.y += dy;
                }
                if let Some(lr) = &mut el.label_rect {
                    lr.x += dx;
                    lr.y += dy;
                }
            }
            bounds.x += dx;
            bounds.y += dy;
            let _ = shift;
        }

        let total_w = if has_any { bounds.right() + pad } else { 120.0 };
        let total_h = if has_any { bounds.bottom() + pad } else { 80.0 };
        for nl in nodes.values_mut() {
            nl.rect = nl.rect.rounded();
            nl.text_origin.x = round2(nl.text_origin.x);
            nl.text_origin.y = round2(nl.text_origin.y);
        }
        for cl in clusters.values_mut() {
            cl.rect = cl.rect.rounded();
            cl.title_origin.x = round2(cl.title_origin.x);
            cl.title_origin.y = round2(cl.title_origin.y);
        }
        for el in &mut edges {
            for p in &mut el.points {
                p.x = round2(p.x);
                p.y = round2(p.y);
            }
            if let Some(lr) = &mut el.label_rect {
                *lr = lr.rounded();
            }
        }

        LayoutResult {
            nodes,
            clusters,
            edges,
            bounds: Rect::new(0.0, 0.0, round2(total_w), round2(total_h)),
            config: cfg.clone(),
        }
    }

    fn place_scope(
        &self,
        scope: Option<usize>,
        origin: Point,
        nodes: &mut BTreeMap<String, NodeLayout>,
        clusters: &mut BTreeMap<String, ClusterLayout>,
    ) {
        let Some(sg) = self.scopes.get(&scope) else {
            return;
        };
        for (&ni, &(c, rank)) in sg.node_centers.iter() {
            let node = &self.diagram.nodes[ni];
            let center = Point::new(c.x + origin.x, c.y + origin.y);
            let rect = Rect::from_center(center, self.node_sizes[ni]);
            let text = &self.node_texts[ni];
            let text_origin = text_offset(node.shape, &rect, text.size());
            nodes.insert(
                node.id.clone(),
                NodeLayout {
                    id: node.id.clone(),
                    rect,
                    shape: node.shape,
                    text: text.clone(),
                    text_origin,
                    rank,
                    scope: node.parent.clone(),
                },
            );
        }
        for (&si, &(tl, child_rank)) in sg.cluster_origins.iter() {
            let sub = &self.diagram.subgraphs[si];
            let child = &self.scopes[&Some(si)];
            let top_left = Point::new(tl.x + origin.x, tl.y + origin.y);
            let rect = Rect::new(top_left.x, top_left.y, child.size.width, child.size.height);
            let title_text = &self.cluster_titles[si];
            let title_origin = title_origin_for(
                &rect,
                title_text.width,
                self.diagram.config.cluster_header_left,
            );
            let horiz = child.dir.is_horizontal();
            let rank_spans = child
                .rank_spans
                .iter()
                .map(|&(a, b)| {
                    if horiz {
                        (a + top_left.x, b + top_left.x)
                    } else {
                        (a + top_left.y, b + top_left.y)
                    }
                })
                .collect();
            let gaps = child
                .gaps
                .iter()
                .map(|&g| {
                    if horiz {
                        g + top_left.x
                    } else {
                        g + top_left.y
                    }
                })
                .collect();
            let children_rect = Rect::new(
                child.children_rect.x + top_left.x,
                child.children_rect.y + top_left.y,
                child.children_rect.width,
                child.children_rect.height,
            );
            clusters.insert(
                sub.id.clone(),
                ClusterLayout {
                    id: sub.id.clone(),
                    title: sub.title.clone(),
                    rect,
                    title_text: title_text.clone(),
                    title_origin,
                    direction: child.dir,
                    scope: sub.parent.clone(),
                    rank: child_rank,
                    children_rect,
                    rank_spans,
                    gaps,
                    external_channels: child.external_channels,
                },
            );
            self.place_scope(Some(si), top_left, nodes, clusters);
        }
        for cl in &sg.flat_clusters {
            let mut placed = cl.clone();
            placed.rect.x += origin.x;
            placed.rect.y += origin.y;
            placed.title_origin.x += origin.x;
            placed.title_origin.y += origin.y;
            placed.children_rect.x += origin.x;
            placed.children_rect.y += origin.y;
            clusters.insert(placed.id.clone(), placed);
        }
    }
}

pub(crate) fn title_origin_for(rect: &Rect, title_w: f64, header_left: bool) -> Point {
    let x = if header_left {
        rect.x + 14.0
    } else {
        rect.x + (rect.width - title_w) * 0.5
    };
    Point::new(x, rect.y + 9.0)
}

pub(crate) fn canonical_to_xy(cross: f64, main: f64, dir: Direction) -> Point {
    match dir.normalized() {
        Direction::TB | Direction::TD => Point::new(cross, main),
        Direction::BT => Point::new(cross, -main),
        Direction::LR => Point::new(main, cross),
        Direction::RL => Point::new(-main, cross),
    }
}

pub(crate) fn transform_rank_geometry(
    spans: &[(f64, f64)],
    gaps: &[f64],
    dir: Direction,
    shift_x: f64,
    shift_y: f64,
) -> (Vec<(f64, f64)>, Vec<f64>) {
    let d = dir.normalized();
    let conv = |m: f64| match d {
        Direction::TB | Direction::TD => m + shift_y,
        Direction::BT => -m + shift_y,
        Direction::LR => m + shift_x,
        Direction::RL => -m + shift_x,
    };
    let out_spans: Vec<(f64, f64)> = spans
        .iter()
        .map(|&(a, b)| {
            let (ca, cb) = (conv(a), conv(b));
            (ca.min(cb), ca.max(cb))
        })
        .collect();
    let out_gaps: Vec<f64> = gaps.iter().map(|&g| conv(g)).collect();
    (out_spans, out_gaps)
}

pub(crate) fn upstream_downstream_faces(dir: Direction, rect: &Rect) -> (Point, Point) {
    let c = rect.center();
    match dir.normalized() {
        Direction::TB | Direction::TD => (Point::new(c.x, rect.y), Point::new(c.x, rect.bottom())),
        Direction::BT => (Point::new(c.x, rect.bottom()), Point::new(c.x, rect.y)),
        Direction::LR => (Point::new(rect.x, c.y), Point::new(rect.right(), c.y)),
        Direction::RL => (Point::new(rect.right(), c.y), Point::new(rect.x, c.y)),
    }
}
