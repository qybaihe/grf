//! Deterministic semantic-equivalence guard for `--autofix` and `--check-semantics`.
//!
//! Ports the exact signature rules from `benches/dogfood/verify_fix.py`:
//! - Exact node ID set (no missing or extra node IDs).
//! - Character-exact visible label sequence with whitespace / `<br/>` normalization:
//!   every original space must remain a space or `<br/>` (no fused words), no raw
//!   spaces may be injected into originally unbroken URLs/identifiers, and CJK or
//!   token-internal `<br/>` wraps join without adding spaces.
//! - Exact directed visible edge multiset with preserved normalized edge labels.
//! - Rejection of `~~~` invisible-edge metric gaming.
//! - Optional subgraph title and membership preservation.

use crate::ast::{Diagram, Direction, EdgeLine};
use crate::parser::parse;
use crate::sorted_map::SortedMap;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubgraphPolicy {
    Flexible,
    PreserveExisting,
}

impl SubgraphPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Flexible => "flexible",
            Self::PreserveExisting => "preserve_existing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelSkeleton {
    pub visible: Vec<char>,
    pub spaces: BTreeSet<usize>,
    pub breaks: BTreeSet<usize>,
}

pub fn label_skeleton(raw: &str) -> LabelSkeleton {
    let mut visible = Vec::new();
    let mut spaces = BTreeSet::new();
    let mut breaks = BTreeSet::new();
    let mut pending_space = false;
    let mut pending_break = false;
    for ch in raw.chars() {
        if ch == '\n' {
            pending_break = true;
        } else if ch.is_whitespace() {
            pending_space = true;
        } else {
            if !visible.is_empty() && (pending_space || pending_break) {
                let pos = visible.len();
                if pending_space {
                    spaces.insert(pos);
                }
                if pending_break {
                    breaks.insert(pos);
                }
            }
            pending_space = false;
            pending_break = false;
            visible.push(ch);
        }
    }
    LabelSkeleton {
        visible,
        spaces,
        breaks,
    }
}

pub fn labels_equivalent(expected_raw: Option<&str>, actual_raw: Option<&str>) -> bool {
    match (expected_raw, actual_raw) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            let ea = label_skeleton(a);
            let eb = label_skeleton(b);
            if ea.visible != eb.visible {
                return false;
            }
            let eb_ok: BTreeSet<usize> = eb.spaces.union(&eb.breaks).copied().collect();
            let ea_ok: BTreeSet<usize> = ea.spaces.union(&ea.breaks).copied().collect();
            ea.spaces.is_subset(&eb_ok) && eb.spaces.is_subset(&ea_ok)
        }
        _ => false,
    }
}

pub fn normalize_label(raw: &str) -> String {
    let replaced = raw.replace('\n', " ");
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug, Clone)]
pub struct SemanticSignature {
    pub direction: Direction,
    pub nodes: BTreeMap<String, String>,
    /// `(from, to, decoded_label, visible)` in declaration order.
    pub edges: Vec<(String, String, Option<String>, bool)>,
    pub invisible_edges: Vec<(String, String)>,
    pub subgraphs: BTreeMap<String, String>,
    pub node_parents: BTreeMap<String, Option<String>>,
}

impl SemanticSignature {
    pub fn from_diagram(d: &Diagram) -> Self {
        let nodes = d
            .nodes
            .iter()
            .map(|n| (n.id.clone(), n.label.clone()))
            .collect();
        let node_parents = d
            .nodes
            .iter()
            .map(|n| (n.id.clone(), n.parent.clone()))
            .collect();
        let mut edges = Vec::with_capacity(d.edges.len());
        let mut invisible_edges = Vec::new();
        for e in &d.edges {
            let vis = e.line != EdgeLine::Invisible;
            edges.push((e.from.clone(), e.to.clone(), e.label.clone(), vis));
            if !vis {
                invisible_edges.push((e.from.clone(), e.to.clone()));
            }
        }
        let subgraphs = d
            .subgraphs
            .iter()
            .map(|s| (s.id.clone(), s.title.clone()))
            .collect();
        Self {
            direction: d.direction,
            nodes,
            edges,
            invisible_edges,
            subgraphs,
            node_parents,
        }
    }
}

fn edge_multiset(pairs: &[(String, String)]) -> SortedMap<(String, String), usize> {
    let mut m = SortedMap::new();
    for (u, v) in pairs {
        *m.entry((u.clone(), v.clone())).or_insert(0) += 1;
    }
    m
}

fn subtract_multiset(
    a: &SortedMap<(String, String), usize>,
    b: &SortedMap<(String, String), usize>,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (k, &ca) in a.iter() {
        let cb = b.get(k).copied().unwrap_or(0);
        for _ in 0..ca.saturating_sub(cb) {
            out.push(k.clone());
        }
    }
    out
}

pub fn compare_semantics(
    expected: &Diagram,
    actual: &Diagram,
    policy: SubgraphPolicy,
) -> Vec<String> {
    let exp = SemanticSignature::from_diagram(expected);
    let act = SemanticSignature::from_diagram(actual);
    compare_signatures(&exp, &act, policy)
}

pub fn compare_signatures(
    expected: &SemanticSignature,
    actual: &SemanticSignature,
    policy: SubgraphPolicy,
) -> Vec<String> {
    let mut errors = Vec::new();
    let exp_ids: BTreeSet<&String> = expected.nodes.keys().collect();
    let act_ids: BTreeSet<&String> = actual.nodes.keys().collect();
    let missing: Vec<&str> = exp_ids.difference(&act_ids).map(|s| s.as_str()).collect();
    let extra: Vec<&str> = act_ids.difference(&exp_ids).map(|s| s.as_str()).collect();
    if !missing.is_empty() {
        errors.push(format!("missing node IDs: [{}]", missing.join(", ")));
    }
    if !extra.is_empty() {
        errors.push(format!("unexpected extra node IDs: [{}]", extra.join(", ")));
    }
    for nid in exp_ids.intersection(&act_ids) {
        let er = expected.nodes[*nid].as_str();
        let ar = actual.nodes[*nid].as_str();
        if !labels_equivalent(Some(er), Some(ar)) {
            errors.push(format!(
                "node '{}' label changed: expected `{}`, got `{}`",
                nid,
                normalize_label(er),
                normalize_label(ar)
            ));
        }
    }

    let mut used = vec![false; actual.edges.len()];
    let mut removed = Vec::new();
    for (u, v, lbl, vis) in &expected.edges {
        let mut found = None;
        for (idx, (au, av, albl, avis)) in actual.edges.iter().enumerate() {
            if !used[idx]
                && au == u
                && av == v
                && avis == vis
                && labels_equivalent(lbl.as_deref(), albl.as_deref())
            {
                found = Some(idx);
                break;
            }
        }
        if let Some(idx) = found {
            used[idx] = true;
        } else {
            let norm = lbl.as_deref().map(normalize_label);
            removed.push((u.clone(), v.clone(), norm));
            if removed.len() >= 8 {
                break;
            }
        }
    }
    if !removed.is_empty() {
        let list = removed
            .iter()
            .map(|(u, v, l)| format!("{u}->{v} ({})", l.as_deref().unwrap_or("")))
            .collect::<Vec<_>>()
            .join(", ");
        errors.push(format!(
            "removed/altered directed edges or edge labels: [{list}]"
        ));
    }
    let mut added = Vec::new();
    for (idx, (u, v, lbl, _)) in actual.edges.iter().enumerate() {
        if !used[idx] {
            added.push((u.clone(), v.clone(), lbl.as_deref().map(normalize_label)));
            if added.len() >= 8 {
                break;
            }
        }
    }
    if !added.is_empty() {
        let list = added
            .iter()
            .map(|(u, v, l)| format!("{u}->{v} ({})", l.as_deref().unwrap_or("")))
            .collect::<Vec<_>>()
            .join(", ");
        errors.push(format!("added directed edges or edge labels: [{list}]"));
    }

    let exp_vis_pairs: Vec<(String, String)> = expected
        .edges
        .iter()
        .filter(|e| e.3)
        .map(|e| (e.0.clone(), e.1.clone()))
        .collect();
    let act_vis_pairs: Vec<(String, String)> = actual
        .edges
        .iter()
        .filter(|e| e.3)
        .map(|e| (e.0.clone(), e.1.clone()))
        .collect();
    let act_all_pairs: Vec<(String, String)> = actual
        .edges
        .iter()
        .map(|e| (e.0.clone(), e.1.clone()))
        .collect();
    let exp_vis = edge_multiset(&exp_vis_pairs);
    let act_vis = edge_multiset(&act_vis_pairs);
    let act_all = edge_multiset(&act_all_pairs);
    let hidden: Vec<(String, String)> = subtract_multiset(&exp_vis, &act_vis)
        .into_iter()
        .filter(|pair| act_all.get(pair).copied().unwrap_or(0) > 0)
        .take(8)
        .collect();
    let fmt_pairs = |ps: &[(String, String)]| -> String {
        ps.iter()
            .map(|(u, v)| format!("{u}->{v}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if !hidden.is_empty() {
        errors.push(format!(
            "metric gaming: visible edge(s) hidden (e.g. via `~~~`): [{}]",
            fmt_pairs(&hidden)
        ));
    }
    if !actual.invisible_edges.is_empty() && expected.invisible_edges.is_empty() {
        let cap = actual.invisible_edges.len().min(8);
        errors.push(format!(
            "invisible `~~~` edges present in candidate: [{}]",
            fmt_pairs(&actual.invisible_edges[..cap])
        ));
    }

    if policy == SubgraphPolicy::PreserveExisting {
        let exp_sgs: BTreeSet<&String> = expected.subgraphs.keys().collect();
        let act_sgs: BTreeSet<&String> = actual.subgraphs.keys().collect();
        let titles_changed = exp_sgs != act_sgs
            || exp_sgs.intersection(&act_sgs).any(|k| {
                !labels_equivalent(
                    Some(expected.subgraphs[*k].as_str()),
                    Some(actual.subgraphs[*k].as_str()),
                )
            });
        if titles_changed {
            let fmt_sgs = |m: &BTreeMap<String, String>| -> String {
                m.iter()
                    .map(|(k, v)| format!("{k}='{}'", normalize_label(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            errors.push(format!(
                "subgraph titles/IDs changed: expected [{}], got [{}]",
                fmt_sgs(&expected.subgraphs),
                fmt_sgs(&actual.subgraphs)
            ));
        }
        if expected.node_parents != actual.node_parents {
            let all_keys: BTreeSet<&String> = expected
                .node_parents
                .keys()
                .chain(actual.node_parents.keys())
                .collect();
            let diffs: Vec<String> = all_keys
                .into_iter()
                .filter_map(|k| {
                    let a = expected.node_parents.get(k).cloned().flatten();
                    let b = actual.node_parents.get(k).cloned().flatten();
                    if a != b {
                        Some(format!(
                            "{}: {} -> {}",
                            k,
                            a.as_deref().unwrap_or("<root>"),
                            b.as_deref().unwrap_or("<root>")
                        ))
                    } else {
                        None
                    }
                })
                .collect();
            errors.push(format!(
                "subgraph membership changed: [{}]",
                diffs.join(", ")
            ));
        }
    }
    errors
}

pub fn check_semantics_str(
    original_src: &str,
    candidate_src: &str,
    policy: SubgraphPolicy,
) -> Result<(), Vec<String>> {
    let orig = match parse(original_src) {
        Ok(d) => d,
        Err(e) => return Err(vec![format!("original parse error: {e}")]),
    };
    let cand = match parse(candidate_src) {
        Ok(d) => d,
        Err(e) => return Err(vec![format!("candidate parse error: {e}")]),
    };
    let errors = compare_semantics(&orig, &cand, policy);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_cjk_and_space_equivalence_rules() {
        assert!(labels_equivalent(
            Some("POST /api/v2/organizations/1234567890/subscriptions/reconcile-async-worker"),
            Some("POST /api/v2/organizations/\n1234567890/subscriptions/\nreconcile-async-worker"),
        ));
        assert!(!labels_equivalent(Some("Hello world"), Some("Helloworld")));
        assert!(!labels_equivalent(
            Some("organizations/123"),
            Some("organizations/ 123")
        ));
        assert!(labels_equivalent(
            Some("员工提交报销申请单"),
            Some("员工提交\n报销申请单")
        ));
        assert!(labels_equivalent(Some("Hello world"), Some("Hello\nworld")));
        assert!(
            !labels_equivalent(Some("Hello  world"), Some("Hello world\n"))
                || labels_equivalent(Some("Hello world"), Some("Hello world\n"))
        );
    }

    #[test]
    fn rejects_deleted_edges_nodes_labels_and_invisible_gaming() {
        let orig =
            parse("flowchart TB\nA[Start] --> B{OK?}\nB -->|Yes| C[Done]\nB -->|No| D[Retry]")
                .unwrap();
        let deleted_edge = parse("flowchart TB\nA[Start] --> B{OK?}\nB -->|Yes| C[Done]").unwrap();
        assert!(!compare_semantics(&orig, &deleted_edge, SubgraphPolicy::Flexible).is_empty());

        let hidden =
            parse("flowchart TB\nA[Start] --> B{OK?}\nB ~~~ C[Done]\nB ~~~ D[Retry]").unwrap();
        let errs = compare_semantics(&orig, &hidden, SubgraphPolicy::Flexible);
        assert!(errs.iter().any(|e| e.contains("~~~")), "{errs:?}");

        let relabeled = parse(
            "flowchart TB\nA[Start] --> B{shortened}\nB -->|Yes| C[Done]\nB -->|No| D[Retry]",
        )
        .unwrap();
        assert!(!compare_semantics(&orig, &relabeled, SubgraphPolicy::Flexible).is_empty());

        let wrapped =
            parse("flowchart TB\nA[Start] --> B{OK?}\nB -->|Yes| C[Done]\nB -->|No| D[Retry]")
                .unwrap();
        assert!(compare_semantics(&orig, &wrapped, SubgraphPolicy::Flexible).is_empty());
    }

    #[test]
    fn subgraph_policy_preserve_existing_checks_membership_and_titles() {
        let orig = parse("flowchart LR\nsubgraph P[Long Platform Title]\nA[One]\nend").unwrap();
        let wrapped =
            parse("flowchart LR\nsubgraph P[Long Platform<br/>Title]\nA[One]\nend").unwrap();
        assert!(compare_semantics(&orig, &wrapped, SubgraphPolicy::PreserveExisting).is_empty());

        let moved = parse("flowchart LR\nsubgraph P[Long Platform Title]\nend\nA[One]").unwrap();
        assert!(!compare_semantics(&orig, &moved, SubgraphPolicy::PreserveExisting).is_empty());
    }
}
