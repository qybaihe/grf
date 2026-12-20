//! Deterministic, semantics-preserving `--autofix` engine.
//!
//! Every candidate transform is applied to the Mermaid source text, re-parsed,
//! re-laid-out, and re-linted in memory, and committed ONLY if:
//! 1. `semantics::compare_semantics` proves exact semantic equivalence against
//!    the original input (no deleted/added nodes or edges, no label drift, no
//!    `~~~` invisible-edge gaming, and existing subgraphs preserved unless the
//!    transform is an explicit chain snake/fold).
//! 2. It introduces no new errors, warnings, or crossings.
//! 3. It strictly improves the target lint score or aspect/void metric.

use crate::ast::{Diagram, Direction};
use crate::font::FontSet;
use crate::layout::LayoutResult;
use crate::lint::report::LintReport;
use crate::parser::edges::{parse_link, starts_link};
use crate::parser::text::{parse_node_token, split_statements};
use crate::parser::{parse_json_value, ParseError};
use crate::semantics::{compare_semantics, labels_equivalent, SubgraphPolicy};
use crate::sorted_map::SortedMap;
use crate::Engine;
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct AppliedFix {
    pub rule: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct AutofixResult {
    pub original_source: String,
    pub fixed_source: String,
    pub changed: bool,
    pub applied: Vec<AppliedFix>,
    pub before: LintReport,
    pub after: LintReport,
    pub semantics_preserved: bool,
}

struct Eval {
    source: String,
    diagram: Diagram,
    layout: LayoutResult,
    report: LintReport,
    score: (usize, usize, usize, usize),
    aspect_ext: f64,
    node_fill: f64,
}

impl Eval {
    fn new(
        engine: &Engine,
        source: String,
        orig: &Diagram,
        policy: SubgraphPolicy,
    ) -> Option<Self> {
        let diagram = engine.parse(&source).ok()?;
        if !compare_semantics(orig, &diagram, policy).is_empty() {
            return None;
        }
        let layout = engine.layout(&diagram);
        let report = engine.lint(&diagram, &layout);
        let s = &report.summary;
        let score = (s.errors, s.warnings, s.infos, s.total_edge_crossings);
        let ar = s.bounds.aspect_ratio;
        let aspect_ext = if ar > 0.0 {
            ar.max(1.0 / ar)
        } else {
            f64::INFINITY
        };
        let pad = layout.config.diagram_padding * 2.0;
        let canvas_area =
            (layout.bounds.width - pad).max(1.0) * (layout.bounds.height - pad).max(1.0);
        let node_area: f64 = layout
            .nodes
            .values()
            .map(|n| n.rect.width * n.rect.height)
            .sum();
        let node_fill = node_area / canvas_area;
        Some(Self {
            source,
            diagram,
            layout,
            report,
            score,
            aspect_ext,
            node_fill,
        })
    }

    fn accepts(&self, cand: &Self, allow_structural: bool) -> bool {
        let cs = &cand.report.summary;
        let s = &self.report.summary;
        if cs.errors > s.errors
            || cs.warnings > s.warnings
            || cs.total_edge_crossings > s.total_edge_crossings
        {
            return false;
        }
        if cand.score < self.score {
            return true;
        }
        let geom_warnings = |r: &LintReport| {
            r.issues
                .iter()
                .filter(|i| i.severity == crate::Severity::Warning && i.rule != "low_contrast")
                .count()
        };
        let cw = geom_warnings(&cand.report);
        let sw = geom_warnings(&self.report);
        if cs.errors == 0
            && cw == 0
            && sw == 0
            && cs.infos <= s.infos
            && (cand.aspect_ext < self.aspect_ext * 0.88 || cand.node_fill > self.node_fill * 1.15)
        {
            return true;
        }
        if allow_structural
            && cs.errors == 0
            && cw == 0
            && sw == 0
            && cand.aspect_ext < self.aspect_ext * 0.75
        {
            return true;
        }
        false
    }
}

pub fn autofix(engine: &Engine, source: &str) -> Result<AutofixResult, ParseError> {
    let orig_diagram = engine.parse(source)?;
    let orig_layout = engine.layout(&orig_diagram);
    let orig_report = engine.lint(&orig_diagram, &orig_layout);
    Ok(autofix_analyzed(
        engine,
        source,
        orig_diagram,
        orig_layout,
        orig_report,
    ))
}

pub fn autofix_analyzed(
    engine: &Engine,
    source: &str,
    orig_diagram: Diagram,
    orig_layout: LayoutResult,
    orig_report: LintReport,
) -> AutofixResult {
    let pad = orig_layout.config.diagram_padding * 2.0;
    let canvas_area =
        (orig_layout.bounds.width - pad).max(1.0) * (orig_layout.bounds.height - pad).max(1.0);
    let node_area: f64 = orig_layout
        .nodes
        .values()
        .map(|n| n.rect.width * n.rect.height)
        .sum();
    let ar = orig_report.summary.bounds.aspect_ratio;
    let mut cur = Eval {
        source: source.to_string(),
        diagram: orig_diagram.clone(),
        layout: orig_layout,
        score: (
            orig_report.summary.errors,
            orig_report.summary.warnings,
            orig_report.summary.infos,
            orig_report.summary.total_edge_crossings,
        ),
        aspect_ext: if ar > 0.0 {
            ar.max(1.0 / ar)
        } else {
            f64::INFINITY
        },
        node_fill: node_area / canvas_area,
        report: orig_report.clone(),
    };

    let mut applied: Vec<AppliedFix> = Vec::new();
    for _pass in 0..3 {
        let before_len = applied.len();

        // 1. Unreasonable padding overrides (`padding: 1`).
        if cur.diagram.config.padding < 8.0 {
            let cand_src = update_init_flowchart(&cur.source, &[("padding", None)]);
            try_commit(
                engine,
                &orig_diagram,
                &mut cur,
                cand_src,
                SubgraphPolicy::PreserveExisting,
                false,
                "text_overflow",
                "Removed unreasonable `padding` override (restored default padding 12)",
                &mut applied,
            );
        }

        // 2. Clamp bloated `%%{init}%%` spacing.
        if has_rule(&cur.report, "excessive_spacing") {
            let cand_src = update_init_flowchart(
                &cur.source,
                &[("nodeSpacing", Some(50.0)), ("rankSpacing", Some(55.0))],
            );
            try_commit(
                engine,
                &orig_diagram,
                &mut cur,
                cand_src,
                SubgraphPolicy::PreserveExisting,
                false,
                "excessive_spacing",
                "Clamped bloated `%%{init}%%` spacing to `nodeSpacing: 50, rankSpacing: 55`",
                &mut applied,
            );
        }

        // 3. Subgraph title wrapping (`<br/>`).
        let sg_targets: Vec<String> = cur
            .diagram
            .subgraphs
            .iter()
            .filter(|sg| {
                cur.report
                    .issues
                    .iter()
                    .any(|i| i.rule == "subgraph_overlap" && i.elements.contains(&sg.id))
            })
            .map(|sg| sg.id.clone())
            .collect();
        for sg_id in sg_targets {
            let Some(title) = cur
                .diagram
                .subgraphs
                .iter()
                .find(|s| s.id == sg_id)
                .map(|s| s.title.clone())
            else {
                continue;
            };
            for width in [190.0, 140.0, 100.0] {
                if let Some(wrapped) = wrap_label_safe(
                    engine.fonts(),
                    &title,
                    width,
                    cur.diagram.config.font_size * 0.95,
                ) {
                    if let Some(cand_src) = replace_subgraph_title(&cur.source, &sg_id, &wrapped) {
                        try_commit(
                            engine,
                            &orig_diagram,
                            &mut cur,
                            cand_src,
                            SubgraphPolicy::PreserveExisting,
                            false,
                            "subgraph_overlap",
                            &format!("Wrapped subgraph '{sg_id}' title with `<br/>`"),
                            &mut applied,
                        );
                        break;
                    }
                }
            }
        }

        // 4. Combined + per-label safe `<br/>` wrapping (nodes and edge labels).
        let wrap_needed = has_rule(&cur.report, "text_overflow")
            || has_rule(&cur.report, "awkward_line_break")
            || has_rule(&cur.report, "edge_label_overlap")
            || has_rule(&cur.report, "edge_crossing")
            || has_rule(&cur.report, "aspect_ratio")
            || has_rule(&cur.report, "canvas_void")
            || has_rule(&cur.report, "deep_chain_ranks");
        if wrap_needed {
            for width in [160.0f64, 120.0, 90.0] {
                let combined = wrap_all_candidate_labels(engine, &cur, width);
                if let Some(src_w) = combined {
                    if try_commit(
                        engine,
                        &orig_diagram,
                        &mut cur,
                        src_w.clone(),
                        SubgraphPolicy::PreserveExisting,
                        false,
                        "label_wrap",
                        &format!(
                            "Wrapped long node/edge labels at safe boundaries (target <= {} px)",
                            width as i64
                        ),
                        &mut applied,
                    ) {
                        break;
                    }
                    let src_ws = apply_simulated_spacing(engine, &src_w);
                    if src_ws != src_w
                        && try_commit(
                            engine,
                            &orig_diagram,
                            &mut cur,
                            src_ws,
                            SubgraphPolicy::PreserveExisting,
                            true,
                            "edge_label_overlap",
                            "Wrapped long labels and applied simulated spacing targets",
                            &mut applied,
                        )
                    {
                        break;
                    }
                    if let Some(src_wd) =
                        replace_header_direction(&src_w, orthogonal(cur.diagram.direction))
                    {
                        if try_commit(
                            engine,
                            &orig_diagram,
                            &mut cur,
                            src_wd.clone(),
                            SubgraphPolicy::PreserveExisting,
                            true,
                            "aspect_ratio",
                            "Wrapped long labels and switched to orthogonal direction",
                            &mut applied,
                        ) {
                            break;
                        }
                        let src_wds = apply_simulated_spacing(engine, &src_wd);
                        if try_commit(
                            engine,
                            &orig_diagram,
                            &mut cur,
                            src_wds,
                            SubgraphPolicy::PreserveExisting,
                            true,
                            "aspect_ratio",
                            "Wrapped long labels, switched direction, and tuned spacing",
                            &mut applied,
                        ) {
                            break;
                        }
                    }
                }
                // Also try direction + simulated spacing without wrapping (e.g. CJK labels).
                if has_rule(&cur.report, "aspect_ratio") {
                    if let Some(src_d) =
                        replace_header_direction(&cur.source, orthogonal(cur.diagram.direction))
                    {
                        let src_ds = apply_simulated_spacing(engine, &src_d);
                        if try_commit(
                            engine,
                            &orig_diagram,
                            &mut cur,
                            src_ds,
                            SubgraphPolicy::PreserveExisting,
                            true,
                            "aspect_ratio",
                            "Switched to orthogonal direction with simulated label spacing",
                            &mut applied,
                        ) {
                            break;
                        }
                    }
                }
            }
            // Individual wrap fallback for awkward mid-token wraps.
            for nd in &cur.diagram.nodes.clone() {
                let flagged = cur.report.issues.iter().any(|i| {
                    matches!(i.rule.as_str(), "text_overflow" | "awkward_line_break")
                        && i.elements.contains(&nd.id)
                });
                if !flagged {
                    continue;
                }
                for w in [150.0, 110.0, 80.0] {
                    if let Some(wrapped) =
                        wrap_label_safe(engine.fonts(), &nd.label, w, cur.diagram.config.font_size)
                    {
                        if let Some(cand_src) = replace_node_label(&cur.source, &nd.id, &wrapped) {
                            if try_commit(
                                engine,
                                &orig_diagram,
                                &mut cur,
                                cand_src,
                                SubgraphPolicy::PreserveExisting,
                                false,
                                "awkward_line_break",
                                &format!("Inserted safe `<br/>` wrap in node '{}' label", nd.id),
                                &mut applied,
                            ) {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // 5. Direction change for extreme aspect ratio (or crossing reduction).
        if has_rule(&cur.report, "aspect_ratio") || has_rule(&cur.report, "edge_crossing") {
            let target = cur
                .report
                .issues
                .iter()
                .find(|i| i.rule == "aspect_ratio" && i.fix.action == "change_direction")
                .and_then(|i| i.fix.params.get("recommended_direction"))
                .and_then(|v| v.as_str())
                .and_then(Direction::parse)
                .unwrap_or_else(|| orthogonal(cur.diagram.direction));
            if let Some(cand_src) = replace_header_direction(&cur.source, target) {
                try_commit(
                    engine,
                    &orig_diagram,
                    &mut cur,
                    cand_src,
                    SubgraphPolicy::PreserveExisting,
                    true,
                    "aspect_ratio",
                    &format!("Changed flowchart direction to `{}`", target.as_str()),
                    &mut applied,
                );
            }
        }

        // 6. Snake / fold layout for long linear chains.
        if has_rule(&cur.report, "aspect_ratio") || has_rule(&cur.report, "deep_chain_ranks") {
            for cand_src in snake_chain_candidates(&cur.source, &cur.diagram) {
                if try_commit(
                    engine,
                    &orig_diagram,
                    &mut cur,
                    cand_src,
                    SubgraphPolicy::Flexible,
                    true,
                    "aspect_ratio",
                    "Folded linear chain into multi-stage orthogonal subgraph snake layout",
                    &mut applied,
                ) {
                    break;
                }
            }
        }

        // 7. Verified `%%{init}%%` spacing targets for residual overlaps / deep chains.
        let (rec_ns, mut rec_rs) = recommended_spacing(&cur.report);
        if has_rule(&cur.report, "deep_chain_ranks")
            && rec_rs.is_none()
            && cur.diagram.config.rank_spacing > 30.0
        {
            rec_rs = Some(if cur.diagram.config.rank_spacing > 40.0 {
                36.0
            } else {
                30.0
            });
        }
        if rec_ns.is_some() || rec_rs.is_some() {
            let mut updates = Vec::new();
            if let Some(ns) = rec_ns {
                updates.push(("nodeSpacing", Some(ns.min(130.0))));
            }
            if let Some(rs) = rec_rs {
                updates.push(("rankSpacing", Some(rs.min(150.0))));
            }
            let cand_src = update_init_flowchart(&cur.source, &updates);
            let rule = if has_rule(&cur.report, "deep_chain_ranks")
                && !has_rule(&cur.report, "edge_label_overlap")
            {
                "deep_chain_ranks"
            } else if has_rule(&cur.report, "node_overlap") {
                "node_overlap"
            } else {
                "edge_label_overlap"
            };
            if let Some(cand) = Eval::new(
                engine,
                cand_src,
                &orig_diagram,
                SubgraphPolicy::PreserveExisting,
            ) {
                let aspect_ok = has_rule(&cur.report, "aspect_ratio")
                    || cand.aspect_ext <= cur.aspect_ext * 1.35;
                if aspect_ok && cur.accepts(&cand, false) {
                    cur = cand;
                    applied.push(AppliedFix {
                        rule: rule.to_string(),
                        description: format!(
                            "Applied verified `%%{{init}}%%` spacing targets ({})",
                            updates
                                .iter()
                                .map(|(k, v)| format!("{k}={}", v.unwrap_or(0.0) as i64))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    });
                }
            }
        }

        // 8. Bounded deterministic edge-declaration search for crossings & island voids.
        if has_rule(&cur.report, "edge_crossing") || has_rule(&cur.report, "canvas_void") {
            edge_reorder_search(engine, &orig_diagram, &mut cur, &mut applied);
        }

        if applied.len() == before_len {
            break;
        }
    }

    let semantics_preserved =
        compare_semantics(&orig_diagram, &cur.diagram, SubgraphPolicy::Flexible).is_empty();
    let changed = cur.source != source;
    AutofixResult {
        original_source: source.to_string(),
        fixed_source: cur.source,
        changed,
        applied,
        before: orig_report,
        after: cur.report,
        semantics_preserved,
    }
}

fn has_rule(report: &LintReport, rule: &str) -> bool {
    report.issues.iter().any(|i| i.rule == rule)
}

#[allow(clippy::too_many_arguments)]
fn try_commit(
    engine: &Engine,
    orig: &Diagram,
    cur: &mut Eval,
    cand_src: String,
    policy: SubgraphPolicy,
    allow_structural: bool,
    rule: &str,
    description: &str,
    applied: &mut Vec<AppliedFix>,
) -> bool {
    if cand_src == cur.source {
        return false;
    }
    if let Some(cand) = Eval::new(engine, cand_src, orig, policy) {
        if cur.accepts(&cand, allow_structural) {
            *cur = cand;
            applied.push(AppliedFix {
                rule: rule.to_string(),
                description: description.to_string(),
            });
            return true;
        }
    }
    false
}

fn apply_simulated_spacing(engine: &Engine, src: &str) -> String {
    let Ok(d) = engine.parse(src) else {
        return src.to_string();
    };
    let l = engine.layout(&d);
    let r = engine.lint(&d, &l);
    let (ns, rs) = recommended_spacing(&r);
    if ns.is_none() && rs.is_none() {
        return src.to_string();
    }
    let mut updates = Vec::new();
    if let Some(v) = ns {
        updates.push(("nodeSpacing", Some(v.min(130.0))));
    }
    if let Some(v) = rs {
        updates.push(("rankSpacing", Some(v.min(150.0))));
    }
    update_init_flowchart(src, &updates)
}

fn recommended_spacing(report: &LintReport) -> (Option<f64>, Option<f64>) {
    let mut ns: Option<f64> = None;
    let mut rs: Option<f64> = None;
    for iss in &report.issues {
        if !matches!(iss.rule.as_str(), "edge_label_overlap" | "node_overlap") {
            continue;
        }
        if let Some(v) = iss
            .fix
            .params
            .get("recommended_node_spacing")
            .and_then(|v| v.as_f64())
        {
            ns = Some(ns.map(|x| x.max(v)).unwrap_or(v));
        }
        if let Some(v) = iss
            .fix
            .params
            .get("recommended_rank_spacing")
            .and_then(|v| v.as_f64())
        {
            rs = Some(rs.map(|x| x.max(v)).unwrap_or(v));
        }
        if iss.rule == "node_overlap"
            && iss.fix.params.get("same_rank").and_then(|v| v.as_bool()) == Some(true)
            && ns.is_none()
        {
            ns = Some(75.0);
        }
    }
    (ns, rs)
}

/// Inserts `<br/>` only at semantics-preserving boundaries (existing spaces,
/// after `/`, `-`, `_`, or between CJK characters) so every line fits `max_w`.
pub fn wrap_label_safe(fonts: &FontSet, label: &str, max_w: f64, font_size: f64) -> Option<String> {
    if label.trim().is_empty() {
        return None;
    }
    let mut out_lines: Vec<String> = Vec::new();
    let mut changed = false;
    for raw_line in label.split('\n') {
        if fonts.measure_str(raw_line, font_size) <= max_w {
            out_lines.push(raw_line.to_string());
            continue;
        }
        let chars: Vec<(usize, char)> = raw_line.char_indices().collect();
        let mut cur = String::new();
        let mut last_break_out: Option<usize> = None;
        let mut last_break_in: Option<usize> = None;
        for (idx, &(_byte, ch)) in chars.iter().enumerate() {
            cur.push(ch);
            let next = chars.get(idx + 1).map(|&(_, c)| c);
            let consume_ws = ch.is_whitespace();
            let after_delim =
                matches!(ch, '/' | '-' | '_') || (is_cjk(ch) && next.map(is_cjk).unwrap_or(false));
            if consume_ws || after_delim {
                last_break_out = Some(if consume_ws {
                    cur.len() - ch.len_utf8()
                } else {
                    cur.len()
                });
                last_break_in = Some(cur.len());
            }
            if fonts.measure_str(&cur, font_size) > max_w {
                if let (Some(bo), Some(bi)) = (last_break_out, last_break_in) {
                    if bo > 0 {
                        let head = cur[..bo].trim_end().to_string();
                        if !head.is_empty() {
                            out_lines.push(head);
                        }
                        cur = cur[bi..].trim_start().to_string();
                        changed = true;
                        last_break_out = None;
                        last_break_in = None;
                    }
                }
            }
        }
        if !cur.trim().is_empty() {
            out_lines.push(cur.trim_end().to_string());
        }
    }
    if !changed || out_lines.len() <= 1 {
        return None;
    }
    let wrapped = out_lines.join("<br/>");
    let decoded_check = crate::parser::text::decode_label(&wrapped);
    if labels_equivalent(Some(label), Some(&decoded_check)) {
        Some(wrapped)
    } else {
        None
    }
}

fn is_cjk(ch: char) -> bool {
    let cp = ch as u32;
    (0x2e80..=0x303e).contains(&cp)
        || (0x3040..=0xa4cf).contains(&cp)
        || (0xac00..=0xd7a3).contains(&cp)
        || (0xf900..=0xfaff).contains(&cp)
        || (0xfe30..=0xfe6f).contains(&cp)
        || (0xff01..=0xff60).contains(&cp)
        || (0x20000..=0x3fffd).contains(&cp)
}

fn find_init_span(src: &str) -> Option<Range<usize>> {
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut in_quote = false;
    while i + 2 < bytes.len() {
        if bytes[i] == b'"' {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if !in_quote && bytes[i] == b'%' && bytes[i + 1] == b'%' {
            if bytes[i + 2] == b'{' {
                let start = i;
                i += 3;
                while i + 1 < bytes.len() {
                    if bytes[i] == b'%' && bytes[i + 1] == b'%' {
                        return Some(start..i + 2);
                    }
                    i += 1;
                }
                return None;
            } else {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
        }
        i += 1;
    }
    None
}

fn update_init_flowchart(src: &str, updates: &[(&str, Option<f64>)]) -> String {
    let span = find_init_span(src);
    let mut root = span
        .as_ref()
        .and_then(|r| {
            let raw = &src[r.clone()];
            let s = raw.find('{')?;
            let e = raw.rfind('}')?;
            parse_json_value(&raw[s..=e])
        })
        .unwrap_or_else(|| serde_json::json!({}));
    if !root.is_object() {
        root = serde_json::json!({});
    }
    let cfg_key = if root.get("init").is_some() {
        "init"
    } else {
        "flowchart"
    };
    let fc_parent = if cfg_key == "init" {
        root.as_object_mut()
            .unwrap()
            .entry("init")
            .or_insert_with(|| serde_json::json!({}))
    } else {
        &mut root
    };
    if !fc_parent.is_object() {
        *fc_parent = serde_json::json!({});
    }
    let fc = fc_parent
        .as_object_mut()
        .unwrap()
        .entry("flowchart")
        .or_insert_with(|| serde_json::json!({}));
    if !fc.is_object() {
        *fc = serde_json::json!({});
    }
    let fc_map = fc.as_object_mut().unwrap();
    for &(k, v) in updates {
        match v {
            Some(num) => {
                let rounded = num.round();
                if (num - rounded).abs() < 1e-6 {
                    fc_map.insert(k.to_string(), serde_json::Value::from(rounded as i64));
                } else if let Some(n) = serde_json::Number::from_f64(num) {
                    fc_map.insert(k.to_string(), serde_json::Value::Number(n));
                }
            }
            None => {
                fc_map.remove(k);
            }
        }
    }
    let fc_empty = fc_map.is_empty();
    if fc_empty {
        fc_parent.as_object_mut().unwrap().remove("flowchart");
    }
    let parent_empty = fc_parent.as_object().map(|m| m.is_empty()).unwrap_or(true);
    if parent_empty && cfg_key == "init" {
        root.as_object_mut().unwrap().remove("init");
    }
    let root_empty = root.as_object().map(|m| m.is_empty()).unwrap_or(true);

    if let Some(r) = span {
        if root_empty {
            let mut out = String::with_capacity(src.len());
            out.push_str(&src[..r.start]);
            out.push_str(&src[r.end..]);
            // Collapse leftover blank line where directive lived.
            out.replace("\n\n\n", "\n\n")
                .trim_start_matches('\n')
                .to_string()
        } else {
            let directive = format!("%%{{init: {}}}%%", compact_json(&root));
            format!("{}{}{}", &src[..r.start], directive, &src[r.end..])
        }
    } else if root_empty {
        src.to_string()
    } else {
        format!("%%{{init: {}}}%%\n{}", compact_json(&root), src)
    }
}

fn compact_json(v: &serde_json::Value) -> String {
    use serde_json::Value;
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                crate::geom::fmt_fixed(n.as_f64().unwrap_or(0.0), 2)
            }
        }
        Value::String(s) => {
            let mut out = String::from("\"");
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }
        Value::Array(xs) => format!(
            "[{}]",
            xs.iter().map(compact_json).collect::<Vec<_>>().join(",")
        ),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, val)| format!(
                    "{}:{}",
                    compact_json(&Value::String(k.clone())),
                    compact_json(val)
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

fn replace_header_direction(src: &str, dir: Direction) -> Option<String> {
    let mut offset = 0usize;
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("%%") || trimmed.is_empty() {
            offset += line.len();
            continue;
        }
        let lead = line.len() - trimmed.len();
        for kw in ["flowchart", "graph"] {
            if let Some(rest) = trimmed.strip_prefix(kw) {
                if rest.starts_with(char::is_whitespace) {
                    let after_kw = lead + kw.len();
                    let ws = rest.len() - rest.trim_start().len();
                    let tok_start = offset + after_kw + ws;
                    let tok = rest.trim_start();
                    let tok_len = tok
                        .find(char::is_whitespace)
                        .unwrap_or_else(|| tok.trim_end().len());
                    if Direction::parse(&tok[..tok_len]).is_some() {
                        return Some(format!(
                            "{}{}{}",
                            &src[..tok_start],
                            dir.as_str(),
                            &src[tok_start + tok_len..]
                        ));
                    }
                }
            }
        }
        break;
    }
    None
}

const SHAPES: &[(&str, &str)] = &[
    ("(((", ")))"),
    ("([", "])"),
    ("[[", "]]"),
    ("[(", ")]"),
    ("((", "))"),
    ("{{", "}}"),
    ("[/", "\\]"),
    ("[\\", "/]"),
    ("[/", "/]"),
    ("[\\", "\\]"),
    (">", "]"),
    ("[", "]"),
    ("(", ")"),
    ("{", "}"),
];

fn shape_close_end(s: &str, close: &str) -> Option<usize> {
    if s.starts_with('"') {
        let mut i = 1;
        let b = s.as_bytes();
        while i < b.len() {
            if b[i] == b'"' {
                let after = s[i + 1..].trim_start();
                if let Some(stripped) = after.strip_prefix(close) {
                    return Some(s.len() - stripped.len() - close.len());
                }
            }
            i += 1;
        }
        None
    } else {
        s.find(close)
    }
}

fn replace_node_label(src: &str, node_id: &str, new_label: &str) -> Option<String> {
    let bytes = src.as_bytes();
    let mut search_from = 0usize;
    while let Some(rel) = src[search_from..].find(node_id) {
        let pos = search_from + rel;
        search_from = pos + node_id.len();
        // Skip comments.
        let line_start = src[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if let Some(pct) = src[line_start..pos].find("%%") {
            if !src[line_start..line_start + pct].contains('"') {
                continue;
            }
        }
        let before_ok = pos == 0 || {
            let prev = src[..pos].chars().next_back()?;
            !(prev.is_alphanumeric() || prev == '_' || prev == '-')
        };
        if !before_ok {
            continue;
        }
        let after = &src[pos + node_id.len()..];
        let trimmed = after.trim_start();
        if let Some(cls_rest) = trimmed.strip_prefix(":::") {
            let cls_len = cls_rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .map(char::len_utf8)
                .sum::<usize>();
            let after_cls = cls_rest[cls_len..].trim_start();
            if let Some((ls, le)) = find_shape_inner(after_cls) {
                let base = src.len() - after_cls.len();
                let mut out = src[..base + ls].to_string();
                out.push_str(new_label);
                out.push_str(&src[base + le..]);
                return Some(out);
            }
        }
        if let Some((ls, le)) = find_shape_inner(trimmed) {
            let base = src.len() - trimmed.len();
            let mut out = src[..base + ls].to_string();
            out.push_str(new_label);
            out.push_str(&src[base + le..]);
            return Some(out);
        }
        if bytes
            .get(pos + node_id.len())
            .map(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .unwrap_or(false)
        {
            continue;
        }
    }
    None
}

fn find_shape_inner(s: &str) -> Option<(usize, usize)> {
    for &(open, close) in SHAPES {
        if let Some(rest) = s.strip_prefix(open) {
            if let Some(end) = shape_close_end(rest, close) {
                return Some((open.len(), open.len() + end));
            }
        }
    }
    None
}

fn replace_subgraph_title(src: &str, sg_id: &str, new_title: &str) -> Option<String> {
    for (_ln, stmt) in split_statements(src) {
        let Some(rest) = stmt.strip_prefix("subgraph") else {
            continue;
        };
        let rest = rest.trim_start();
        // Find statement byte offset in src.
        let Some(stmt_pos) = src.find(&stmt) else {
            continue;
        };
        let rest_base = stmt_pos + stmt.len() - rest.len();
        if rest.starts_with('"') {
            if crate::parser::text::unquote(rest) == sg_id {
                return Some(format!(
                    "{}\"{}\"{}",
                    &src[..rest_base],
                    new_label_escape(new_title),
                    &src[rest_base + rest.len()..]
                ));
            }
            continue;
        }
        if let Ok(Some((id, shape, used))) = parse_node_token(rest) {
            if let Some((_, _)) = shape {
                if id == sg_id {
                    let after_id = &rest[id.len()..];
                    let trimmed = after_id.trim_start();
                    if let Some((ls, le)) = find_shape_inner(trimmed) {
                        let base = rest_base + (rest.len() - trimmed.len());
                        return Some(format!(
                            "{}{}{}",
                            &src[..base + ls],
                            new_title,
                            &src[base + le..]
                        ));
                    }
                }
                continue;
            }
            if id == sg_id && rest[used..].trim().is_empty() {
                let bracketed = format!("{} [\"{}\"]", rest.trim(), new_label_escape(new_title));
                return Some(format!("{}{}", &src[..rest_base], bracketed));
            }
        }
        if crate::parser::text::decode_label(rest) == sg_id {
            return Some(format!(
                "{}\"{}\"",
                &src[..rest_base],
                new_label_escape(new_title)
            ));
        }
    }
    None
}

fn new_label_escape(s: &str) -> String {
    s.replace('"', "&quot;")
}

fn replace_edge_label(src: &str, target_edge_id: usize, new_label: &str) -> Option<String> {
    let mut seen_edges = 0usize;
    for (_ln, stmt) in split_statements(src) {
        let stmt_trimmed = stmt.trim();
        let kw = stmt_trimmed.split_whitespace().next().unwrap_or("");
        if matches!(
            kw,
            "subgraph"
                | "end"
                | "direction"
                | "classDef"
                | "class"
                | "style"
                | "linkStyle"
                | "click"
                | "flowchart"
                | "graph"
        ) || stmt_trimmed.starts_with("%%")
        {
            continue;
        }
        let Some(stmt_pos) = src.find(&stmt) else {
            continue;
        };
        let mut rem = &stmt[..];
        let Some((lhs, used)) = scan_endpoint_group(rem) else {
            continue;
        };
        rem = &rem[used..];
        while starts_link(rem) {
            let ws_link = rem.len() - rem.trim_start().len();
            let Some(link) = parse_link(rem) else { break };
            let after_link = &rem[link.consumed..];
            let Some((rhs, used_rhs)) = scan_endpoint_group(after_link) else {
                break;
            };
            let count = lhs.len() * rhs.len();
            if target_edge_id >= seen_edges && target_edge_id < seen_edges + count {
                // Locate label within this link slice `rem[..link.consumed]`.
                let link_slice = &rem[..link.consumed];
                let link_base = stmt_pos + (stmt.len() - rem.len()) + ws_link;
                if let Some((ls, le)) = find_link_label_span(link_slice) {
                    let abs_s = link_base - ws_link + ls;
                    let abs_e = link_base - ws_link + le;
                    return Some(format!("{}{}{}", &src[..abs_s], new_label, &src[abs_e..]));
                }
            }
            seen_edges += count;
            rem = &after_link[used_rhs..];
        }
    }
    None
}

fn scan_endpoint_group(s: &str) -> Option<(Vec<String>, usize)> {
    let mut ids = Vec::new();
    let mut pos = 0usize;
    loop {
        let (id, _, used) = parse_node_token(&s[pos..]).ok()??;
        ids.push(id);
        pos += used;
        let t = s[pos..].trim_start();
        if t.starts_with('&') {
            pos = s.len() - t.len() + 1;
        } else {
            break;
        }
    }
    Some((ids, pos))
}

fn find_link_label_span(link: &str) -> Option<(usize, usize)> {
    // Pipe label takes precedence at the end of the link.
    if let Some(bar) = link.find('|') {
        let end = link[bar + 1..].find('|').map(|e| bar + 1 + e)?;
        return Some((bar + 1, end));
    }
    // Inline `-- text -->`, `-. text .->`, `== text ==>`.
    let bytes = link.as_bytes();
    let mut p = 0;
    if matches!(bytes.first(), Some(b'<') | Some(b'o') | Some(b'x')) {
        p += 1;
    }
    let sep = *bytes.get(p)?;
    if sep == b'-' && bytes.get(p + 1) == Some(&b'.') {
        p += 2;
        if bytes.get(p) == Some(&b' ') || bytes.get(p) == Some(&b'\t') {
            let start = p + 1;
            let rel = link[start..].find(".-")?;
            let end = start + rel;
            if end > start {
                return Some((start, end));
            }
        }
    } else if (sep == b'-' || sep == b'=')
        && bytes.get(p + 1) == Some(&sep)
        && bytes.get(p + 2) != Some(&sep)
    {
        let start = p + 2;
        let delim = if sep == b'-' { "--" } else { "==" };
        let rel = link[start..].find(delim)?;
        if rel > 0 && link.as_bytes()[start + rel - 1].is_ascii_whitespace() {
            return Some((start, start + rel));
        }
    }
    None
}

/// Generates 2- and 3-stage orthogonal subgraph snake layouts for pure linear chains.
fn snake_chain_candidates(src: &str, d: &Diagram) -> Vec<String> {
    let n = d.nodes.len();
    if n < 4 || !d.subgraphs.is_empty() || d.edges.len() != n - 1 {
        return Vec::new();
    }
    let mut adj: SortedMap<&str, (usize, &crate::ast::Edge)> = SortedMap::new();
    let mut in_deg: SortedMap<&str, usize> =
        d.nodes.iter().map(|nd| (nd.id.as_str(), 0usize)).collect();
    for e in &d.edges {
        if !in_deg.contains_key(e.from.as_str()) || !in_deg.contains_key(e.to.as_str()) {
            return Vec::new();
        }
        if adj.contains_key(e.from.as_str()) {
            return Vec::new();
        }
        adj.insert(e.from.as_str(), (0, e));
        *in_deg.get_mut(e.to.as_str()).unwrap() += 1;
        if in_deg[e.to.as_str()] > 1 {
            return Vec::new();
        }
    }
    let mut next_map: SortedMap<&str, &crate::ast::Edge> =
        adj.into_iter().map(|(k, (_, e))| (k, e)).collect();
    let Some((&start, _)) = in_deg.iter().find(|(_, &deg)| deg == 0) else {
        return Vec::new();
    };
    let mut chain_nodes = vec![start];
    let mut chain_edges = Vec::new();
    while let Some(&e) = next_map.get(chain_nodes.last().unwrap()) {
        chain_edges.push(e);
        chain_nodes.push(e.to.as_str());
    }
    let _ = &mut next_map;
    if chain_nodes.len() != n {
        return Vec::new();
    }

    // Recover exact node token text and link text per chain step from statements.
    let mut node_decl: SortedMap<String, String> = SortedMap::new();
    let mut link_text: SortedMap<usize, String> = SortedMap::new();
    for (_ln, stmt) in split_statements(src) {
        let s = stmt.trim();
        if s.starts_with("%%") || s.starts_with("flowchart") || s.starts_with("graph") {
            continue;
        }
        let kw = s.split_whitespace().next().unwrap_or("");
        if matches!(
            kw,
            "classDef" | "class" | "style" | "linkStyle" | "click" | "accTitle" | "accDescr"
        ) {
            continue;
        }
        let mut rem = s;
        let Ok(Some((first_id, _, first_used))) = parse_node_token(rem) else {
            continue;
        };
        node_decl
            .entry(first_id)
            .or_insert_with(|| rem[..first_used].trim().to_string());
        let Some((lhs, lhs_used)) = scan_endpoint_group(rem) else {
            continue;
        };
        let mut cur_lhs = lhs;
        rem = &rem[lhs_used..];
        while starts_link(rem) {
            let Some(link) = parse_link(rem) else { break };
            let link_str = rem[..link.consumed].trim().to_string();
            let after = &rem[link.consumed..];
            let Some((rhs, used_rhs)) = scan_endpoint_group(after) else {
                break;
            };
            for u in &cur_lhs {
                for v in &rhs {
                    let after_trim = after.trim_start();
                    if let Ok(Some((_, Some(_), tok_used))) = parse_node_token(after_trim) {
                        node_decl.insert(v.clone(), after_trim[..tok_used].trim().to_string());
                    }
                    if let Some(e) = chain_edges.iter().find(|e| &e.from == u && &e.to == v) {
                        link_text.insert(e.id, link_str.clone());
                    }
                }
            }
            cur_lhs = rhs;
            rem = &after[used_rhs..];
        }
    }
    if link_text.len() != chain_edges.len() {
        return Vec::new();
    }

    let mut trailing = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("classDef")
            || t.starts_with("class ")
            || t.starts_with("style ")
            || t.starts_with("linkStyle")
        {
            trailing.push(line);
        }
    }

    let mut out = Vec::new();
    for stages in [2usize, 3] {
        if stages >= n {
            continue;
        }
        for (outer, inner) in [
            (Direction::LR, Direction::TB),
            (Direction::TB, Direction::LR),
        ] {
            let per = n.div_ceil(stages);
            let mut s = format!("flowchart {}\n", outer.as_str());
            for st in 0..stages {
                let lo = st * per;
                if lo >= n {
                    break;
                }
                let hi = ((st + 1) * per).min(n);
                s.push_str(&format!(
                    "    subgraph __grf_stage_{} [\"Stage {}\"]\n        direction {}\n",
                    st + 1,
                    st + 1,
                    inner.as_str()
                ));
                for (offset, &nid) in chain_nodes[lo..hi].iter().enumerate() {
                    let gi = lo + offset;
                    let decl = node_decl.get(nid).map(String::as_str).unwrap_or(nid);
                    if gi < hi - 1 {
                        let e = chain_edges[gi];
                        let lnk = link_text[&e.id].as_str();
                        s.push_str(&format!("        {decl} {lnk} {}\n", chain_nodes[gi + 1]));
                    } else {
                        s.push_str(&format!("        {decl}\n",));
                    }
                }
                s.push_str("    end\n");
                if hi < n {
                    let e = chain_edges[hi - 1];
                    s.push_str(&format!(
                        "    {} {} {}\n",
                        chain_nodes[hi - 1],
                        link_text[&e.id],
                        chain_nodes[hi]
                    ));
                }
            }
            for t in &trailing {
                s.push_str(t);
                s.push('\n');
            }
            out.push(s);
        }
    }
    out
}

fn orthogonal(dir: Direction) -> Direction {
    if dir.is_horizontal() {
        Direction::TB
    } else {
        Direction::LR
    }
}

fn wrap_all_candidate_labels(engine: &Engine, cur: &Eval, max_w: f64) -> Option<String> {
    let mut src = cur.source.clone();
    let mut changed = false;
    let wide_ctx = has_rule(&cur.report, "aspect_ratio")
        || has_rule(&cur.report, "edge_crossing")
        || has_rule(&cur.report, "canvas_void")
        || has_rule(&cur.report, "deep_chain_ranks");
    for nd in &cur.diagram.nodes {
        let flagged = cur.report.issues.iter().any(|i| {
            matches!(i.rule.as_str(), "text_overflow" | "awkward_line_break")
                && i.elements.contains(&nd.id)
        });
        let wide = wide_ctx
            && cur
                .layout
                .nodes
                .get(&nd.id)
                .map(|nl| nl.text.width > max_w + 30.0)
                .unwrap_or(false);
        if !flagged && !wide {
            continue;
        }
        if let Some(w) = wrap_label_safe(
            engine.fonts(),
            &nd.label,
            max_w,
            cur.diagram.config.font_size,
        ) {
            if let Some(next) = replace_node_label(&src, &nd.id, &w) {
                src = next;
                changed = true;
            }
        }
    }
    for e in &cur.diagram.edges {
        let Some(lbl) = &e.label else { continue };
        if lbl.chars().count() < 14 {
            continue;
        }
        let flagged = cur.report.issues.iter().any(|i| {
            i.rule == "edge_label_overlap" && i.elements.contains(&format!("edge:{}:label", e.id))
        });
        let wide = wide_ctx
            && engine
                .fonts()
                .measure_str(lbl, cur.diagram.config.font_size * 0.88)
                > max_w + 20.0;
        if !flagged && !wide {
            continue;
        }
        if let Some(w) = wrap_label_safe(
            engine.fonts(),
            lbl,
            max_w,
            cur.diagram.config.font_size * 0.88,
        ) {
            if let Some(next) = replace_edge_label(&src, e.id, &w) {
                src = next;
                changed = true;
            }
        }
    }
    if changed {
        Some(src)
    } else {
        None
    }
}

fn movable_edge_lines(lines: &[&str]) -> Vec<usize> {
    let mut movable = Vec::new();
    let mut depth = 0i32;
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with("subgraph") {
            depth += 1;
            continue;
        }
        if t == "end" {
            depth -= 1;
            continue;
        }
        if depth == 0
            && !t.is_empty()
            && !t.starts_with("%%")
            && !t.starts_with("flowchart")
            && !t.starts_with("graph")
            && !t.starts_with("direction")
            && !t.starts_with("classDef")
            && !t.starts_with("class ")
            && !t.starts_with("style ")
            && !t.starts_with("linkStyle")
            && !t.starts_with("click")
            && starts_link_after_node(t)
        {
            movable.push(idx);
        }
    }
    movable
}

fn stmt_endpoints(s: &str) -> (Vec<String>, Vec<String>) {
    let Some((lhs, used)) = scan_endpoint_group(s) else {
        return (Vec::new(), Vec::new());
    };
    let mut rem = &s[used..];
    let mut last = lhs.clone();
    while starts_link(rem) {
        let Some(link) = parse_link(rem) else { break };
        let after = &rem[link.consumed..];
        let Some((rhs, u2)) = scan_endpoint_group(after) else {
            break;
        };
        last = rhs;
        rem = &after[u2..];
    }
    (lhs, last)
}

fn reorder_accepts(cur: &Eval, cand: &Eval) -> Option<String> {
    let s = &cur.report.summary;
    let c = &cand.report.summary;
    if c.errors > s.errors || c.warnings > s.warnings {
        return None;
    }
    if c.errors == 0 && c.warnings <= s.warnings && c.total_edge_crossings < s.total_edge_crossings
    {
        return Some(format!(
            "Reordered edge declarations (crossings {} -> {})",
            s.total_edge_crossings, c.total_edge_crossings
        ));
    }
    if c.errors == 0
        && c.warnings == 0
        && c.infos < s.infos
        && cand.node_fill > cur.node_fill + 0.02
    {
        return Some(format!(
            "Reordered branch declarations to align disconnected island (fill {}% -> {}%)",
            crate::geom::fmt_fixed(cur.node_fill * 100.0, 1),
            crate::geom::fmt_fixed(cand.node_fill * 100.0, 1)
        ));
    }
    None
}

fn edge_reorder_search(
    engine: &Engine,
    orig: &Diagram,
    cur: &mut Eval,
    applied: &mut Vec<AppliedFix>,
) {
    let trailing_newline = cur.source.ends_with('\n');
    let join_lines = |ls: &[&str]| -> String {
        let mut s = ls.join("\n");
        if trailing_newline {
            s.push('\n');
        }
        s
    };

    // 1. Rank-aware topological statement sort (groups fan-outs by source rank & target lane).
    {
        let lines: Vec<&str> = cur.source.lines().collect();
        let movable = movable_edge_lines(&lines);
        if movable.len() >= 2 {
            let horiz = cur.diagram.direction.is_horizontal();
            type StmtKey = (usize, usize, i64, usize);
            let mut keyed: Vec<(StmtKey, &str)> = movable
                .iter()
                .enumerate()
                .map(|(ord, &li)| {
                    let (srcs, dsts) = stmt_endpoints(lines[li].trim());
                    let r_src = srcs
                        .iter()
                        .filter_map(|id| cur.layout.nodes.get(id).map(|n| n.rank))
                        .min()
                        .unwrap_or(0);
                    let r_dst = dsts
                        .iter()
                        .filter_map(|id| cur.layout.nodes.get(id).map(|n| n.rank))
                        .min()
                        .unwrap_or(0);
                    let cross = dsts
                        .iter()
                        .filter_map(|id| cur.layout.nodes.get(id))
                        .map(|n| {
                            let c = n.rect.center();
                            (if horiz { c.y } else { c.x } * 100.0) as i64
                        })
                        .sum::<i64>();
                    ((r_src, r_dst, cross, ord), lines[li])
                })
                .collect();
            crate::geom::compact_sort(&mut keyed, |a, b| a.0.cmp(&b.0));
            let mut trial = lines.clone();
            for ((_, li), (_, text)) in movable.iter().enumerate().zip(keyed.iter()) {
                trial[*li] = *text;
            }
            let cand_src = join_lines(&trial);
            if let Some(cand) = Eval::new(engine, cand_src, orig, SubgraphPolicy::PreserveExisting)
            {
                if let Some(desc) = reorder_accepts(cur, &cand) {
                    *cur = cand;
                    applied.push(AppliedFix {
                        rule: if has_rule(&cur.report, "edge_crossing") {
                            "edge_crossing"
                        } else {
                            "canvas_void"
                        }
                        .to_string(),
                        description: desc,
                    });
                }
            }
        }
    }

    // 2. Adjacent-swap + bounded relocation hill climbing.
    let budget = 28usize;
    let mut evals = 0usize;
    'outer: for _pass in 0..3 {
        let current_lines: Vec<String> = cur.source.lines().map(str::to_string).collect();
        let movable =
            movable_edge_lines(&current_lines.iter().map(String::as_str).collect::<Vec<_>>());
        if movable.len() < 2 {
            return;
        }
        // Adjacent swaps first (cheap and high-yield for fan-out branch order).
        for w in movable.windows(2) {
            if evals >= budget {
                break 'outer;
            }
            evals += 1;
            let mut trial = current_lines.clone();
            trial.swap(w[0], w[1]);
            let refs: Vec<&str> = trial.iter().map(String::as_str).collect();
            if let Some(cand) = Eval::new(
                engine,
                join_lines(&refs),
                orig,
                SubgraphPolicy::PreserveExisting,
            ) {
                if let Some(desc) = reorder_accepts(cur, &cand) {
                    *cur = cand;
                    applied.push(AppliedFix {
                        rule: if has_rule(&cur.report, "edge_crossing") {
                            "edge_crossing"
                        } else {
                            "canvas_void"
                        }
                        .to_string(),
                        description: desc,
                    });
                    continue 'outer;
                }
            }
        }
        // Relocation search within budget.
        for (pos, &line_idx) in movable.iter().enumerate() {
            for (target_pos, &anchor) in movable.iter().enumerate() {
                if target_pos.abs_diff(pos) <= 1 {
                    continue;
                }
                if evals >= budget {
                    break 'outer;
                }
                evals += 1;
                let mut trial = current_lines.clone();
                let stmt = trial.remove(line_idx);
                let insert_at = if anchor > line_idx {
                    anchor - 1
                } else {
                    anchor
                };
                trial.insert(insert_at, stmt);
                let refs: Vec<&str> = trial.iter().map(String::as_str).collect();
                if let Some(cand) = Eval::new(
                    engine,
                    join_lines(&refs),
                    orig,
                    SubgraphPolicy::PreserveExisting,
                ) {
                    if let Some(desc) = reorder_accepts(cur, &cand) {
                        *cur = cand;
                        applied.push(AppliedFix {
                            rule: if has_rule(&cur.report, "edge_crossing") {
                                "edge_crossing"
                            } else {
                                "canvas_void"
                            }
                            .to_string(),
                            description: desc,
                        });
                        continue 'outer;
                    }
                }
            }
        }
    }
}

fn starts_link_after_node(s: &str) -> bool {
    if let Some((_, used)) = scan_endpoint_group(s) {
        starts_link(&s[used..])
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_urls_and_cjk_without_breaking_semantics() {
        let fonts = FontSet::embedded();
        let url = "POST /api/v2/organizations/1234567890/subscriptions/reconcile-async-worker";
        let w = wrap_label_safe(&fonts, url, 160.0, 16.0).expect("url wrap");
        let dec = crate::parser::text::decode_label(&w);
        assert!(labels_equivalent(Some(url), Some(&dec)), "{w}");
        assert!(!dec.contains("/ "));

        let cjk = "员工在企业微信中提交差旅费用报销申请单并上传全部发票";
        let wc = wrap_label_safe(&fonts, cjk, 160.0, 16.0).expect("cjk wrap");
        let decc = crate::parser::text::decode_label(&wc);
        assert!(labels_equivalent(Some(cjk), Some(&decc)), "{wc}");
    }
}
