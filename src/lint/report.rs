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
        let mut out = String::with_capacity(1024 + self.issues.len() * 384);
        out.push_str("{\n  \"version\": ");
        write_json_str(&mut out, &self.version);
        let _ = write!(
            out,
            ",\n  \"clean\": {},\n  \"summary\": {{\n    \"errors\": {},\n    \"warnings\": {},\n    \"infos\": {},\n    \"total_issues\": {},\n    \"total_edge_crossings\": {},\n    \"nodes\": {},\n    \"edges\": {},\n    \"clusters\": {},\n    \"bounds\": {{\n      \"width\": {},\n      \"height\": {},\n      \"aspect_ratio\": {}\n    }}\n  }},\n  \"issues\": [",
            self.clean,
            self.summary.errors,
            self.summary.warnings,
            self.summary.infos,
            self.summary.total_issues,
            self.summary.total_edge_crossings,
            self.summary.nodes,
            self.summary.edges,
            self.summary.clusters,
            json_num(self.summary.bounds.width),
            json_num(self.summary.bounds.height),
            json_num(self.summary.bounds.aspect_ratio),
        );
        if !self.issues.is_empty() {
            out.push('\n');
        }
        for (idx, issue) in self.issues.iter().enumerate() {
            if idx > 0 {
                out.push_str(",\n");
            }
            out.push_str("    {\n      \"rule\": ");
            write_json_str(&mut out, &issue.rule);
            out.push_str(",\n      \"severity\": ");
            write_json_str(&mut out, issue.severity.as_str());
            out.push_str(",\n      \"message\": ");
            write_json_str(&mut out, &issue.message);
            out.push_str(",\n      \"elements\": [");
            if !issue.elements.is_empty() {
                out.push('\n');
                for (ei, el) in issue.elements.iter().enumerate() {
                    if ei > 0 {
                        out.push_str(",\n");
                    }
                    out.push_str("        ");
                    write_json_str(&mut out, el);
                }
                out.push_str("\n      ");
            }
            out.push(']');
            if let Some(loc) = &issue.location {
                let _ = write!(
                    out,
                    ",\n      \"location\": {{\n        \"x\": {},\n        \"y\": {},\n        \"width\": {},\n        \"height\": {}\n      }}",
                    json_num(loc.x),
                    json_num(loc.y),
                    json_num(loc.width),
                    json_num(loc.height)
                );
            }
            if !issue.points.is_empty() {
                out.push_str(",\n      \"points\": [\n");
                for (pi, p) in issue.points.iter().enumerate() {
                    if pi > 0 {
                        out.push_str(",\n");
                    }
                    let _ = write!(
                        out,
                        "        {{\n          \"x\": {},\n          \"y\": {}\n        }}",
                        json_num(p.x),
                        json_num(p.y)
                    );
                }
                out.push_str("\n      ]");
            }
            out.push_str(",\n      \"fix\": {\n        \"action\": ");
            write_json_str(&mut out, &issue.fix.action);
            out.push_str(",\n        \"suggestion\": ");
            write_json_str(&mut out, &issue.fix.suggestion);
            if !issue.fix.params.is_empty() {
                out.push_str(",\n        \"params\": {\n");
                for (pi, (k, v)) in issue.fix.params.iter().enumerate() {
                    if pi > 0 {
                        out.push_str(",\n");
                    }
                    out.push_str("          ");
                    write_json_str(&mut out, k);
                    out.push_str(": ");
                    write_json_value(&mut out, v, 5);
                }
                out.push_str("\n        }");
            }
            out.push_str("\n      }\n    }");
        }
        if !self.issues.is_empty() {
            out.push('\n');
        }
        out.push_str("  ]\n}");
        out
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if self.clean {
            let _ = writeln!(
                out,
                "grf lint: clean — 0 issues across {} nodes, {} edges, {} clusters ({}x{}, aspect {})",
                self.summary.nodes,
                self.summary.edges,
                self.summary.clusters,
                round2(self.summary.bounds.width),
                round2(self.summary.bounds.height),
                crate::geom::fmt_fixed(self.summary.bounds.aspect_ratio, 2),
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
                let f = crate::geom::fmt_fixed;
                meta.push(format!(
                    "at ({}, {}) {}x{}",
                    f(loc.x, 1),
                    f(loc.y, 1),
                    f(loc.width, 1),
                    f(loc.height, 1)
                ));
            }
            if !issue.points.is_empty() {
                let pts = issue
                    .points
                    .iter()
                    .map(|p| {
                        format!(
                            "({}, {})",
                            crate::geom::fmt_fixed(p.x, 1),
                            crate::geom::fmt_fixed(p.y, 1)
                        )
                    })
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
            let _ = writeln!(
                out,
                "  fix [{}]: {}",
                issue.fix.action, issue.fix.suggestion
            );
        }
        out
    }
}

#[doc(hidden)]
pub fn json_num(v: f64) -> String {
    if !v.is_finite() {
        return "null".to_string();
    }
    crate::geom::fmt_fixed(v, 4)
}

#[doc(hidden)]
pub fn write_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Serializes a [`serde_json::Value`] as single-line compact JSON (safe for
/// newline-delimited JSON-RPC / MCP stdio framing), avoiding linking `serde_json`'s
/// `Serializer`/`PrettyFormatter` into size-constrained binaries.
#[doc(hidden)]
pub fn json_stringify(v: &serde_json::Value) -> String {
    fn write(out: &mut String, v: &serde_json::Value) {
        use serde_json::Value;
        match v {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    let _ = write!(out, "{i}");
                } else if let Some(u) = n.as_u64() {
                    let _ = write!(out, "{u}");
                } else if let Some(f) = n.as_f64() {
                    out.push_str(&json_num(f));
                } else {
                    out.push_str("null");
                }
            }
            Value::String(s) => write_json_str(out, s),
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(out, item);
                }
                out.push(']');
            }
            Value::Object(map) => {
                out.push('{');
                for (i, (k, val)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_str(out, k);
                    out.push(':');
                    write(out, val);
                }
                out.push('}');
            }
        }
    }
    let mut out = String::with_capacity(256);
    write(&mut out, v);
    out
}

fn write_json_value(out: &mut String, v: &serde_json::Value, depth: usize) {
    use serde_json::Value;
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                let _ = write!(out, "{i}");
            } else if let Some(u) = n.as_u64() {
                let _ = write!(out, "{u}");
            } else if let Some(f) = n.as_f64() {
                out.push_str(&json_num(f));
            } else {
                out.push_str("null");
            }
        }
        Value::String(s) => write_json_str(out, s),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            let pad = "  ".repeat(depth + 1);
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&pad);
                write_json_value(out, item, depth + 1);
            }
            out.push('\n');
            out.push_str(&"  ".repeat(depth));
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            let pad = "  ".repeat(depth + 1);
            for (i, (k, val)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&pad);
                write_json_str(out, k);
                out.push_str(": ");
                write_json_value(out, val, depth + 1);
            }
            out.push('\n');
            out.push_str(&"  ".repeat(depth));
            out.push('}');
        }
    }
}
