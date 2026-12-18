use crate::geom::{round2, Point, Rect};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixHint {
    pub action: String,
    pub suggestion: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintIssue {
    pub rule: String,
    pub severity: Severity,
    pub message: String,
    pub elements: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Rect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
    pub fix: FixHint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundsSummary {
    pub width: f64,
    pub height: f64,
    pub aspect_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintSummary {
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub total_issues: usize,
    pub total_edge_crossings: usize,
    pub nodes: usize,
    pub edges: usize,
    pub clusters: usize,
    pub bounds: BoundsSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintReport {
    pub version: String,
    pub clean: bool,
    pub summary: LintSummary,
    pub issues: Vec<LintIssue>,
}

impl LintReport {
    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if self.clean {
            let _ = writeln!(
                out,
                "grf lint: clean — 0 issues across {} nodes, {} edges, {} clusters ({}x{}, aspect {:.2})",
                self.summary.nodes,
                self.summary.edges,
                self.summary.clusters,
                round2(self.summary.bounds.width),
                round2(self.summary.bounds.height),
                self.summary.bounds.aspect_ratio,
            );
            return out;
        }
        let _ = writeln!(
            out,
            "grf lint: {} issue(s) ({} error(s), {} warning(s), {} info) — {} nodes, {} edges, {} clusters, {} edge crossing(s)",
            self.summary.total_issues,
            self.summary.errors,
            self.summary.warnings,
            self.summary.infos,
            self.summary.nodes,
            self.summary.edges,
            self.summary.clusters,
            self.summary.total_edge_crossings,
        );
        for issue in &self.issues {
            let _ = writeln!(
                out,
                "\n[{}] {}: {}",
                issue.severity.as_str().to_ascii_uppercase(),
                issue.rule,
                issue.message
            );
            let mut meta = Vec::new();
            if let Some(loc) = issue.location {
                meta.push(format!(
                    "at ({:.1}, {:.1}) {:.1}x{:.1}",
                    loc.x, loc.y, loc.width, loc.height
                ));
            }
            if !issue.points.is_empty() {
                let pts = issue
                    .points
                    .iter()
                    .map(|p| format!("({:.1}, {:.1})", p.x, p.y))
                    .collect::<Vec<_>>()
                    .join(", ");
                meta.push(format!("points: {pts}"));
            }
            if !issue.elements.is_empty() {
                meta.push(format!("elements: {}", issue.elements.join(", ")));
            }
            if !meta.is_empty() {
                let _ = writeln!(out, "  {}", meta.join(" | "));
            }
            let _ = writeln!(out, "  fix [{}]: {}", issue.fix.action, issue.fix.suggestion);
        }
        out
    }
}
