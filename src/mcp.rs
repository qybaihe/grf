//! Minimal synchronous JSON-RPC 2.0 stdio MCP server (`grf mcp`).
//!
//! Uses newline-delimited JSON (standard MCP stdio transport) over `stdin`/`stdout`
//! with zero async runtime or framework dependencies.

use grf::geom::round2;
use grf::lint::report::json_stringify;
use grf::semantics::{compare_semantics, SubgraphPolicy};
use grf::theme::{builtin_themes, get_theme, ThemeFamily, ThemeStyle};
use grf::{autofix, Engine, FontSet, LintReport};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub const SKILL_URI: &str = "grf://skill/SKILL.md";
pub const SKILL_MARKDOWN: &str = include_str!("../skills/grf/SKILL.md");

const INSTRUCTIONS: &str = "grf renders deterministic, publication-grade Mermaid flowcharts (flowchart/graph) to SVG or PNG and lints geometry + WCAG 2.x contrast. High-aesthetic workflow: (1) choose an intentional theme (`editorial` for docs, `tokyo-night`/`github-dark` for dark IDE, `sketch` for hand-drawn, `cjk-ink`/`cjk-editorial` for Chinese/CJK; default is `default` Mermaid lavender unless `%%{init}%%` sets a theme); call `grf_themes` to browse all 22 presets and contrast ratios. (2) Call `grf_lint` on your Mermaid source, then `grf_autofix` to apply semantics-preserving fixes (wrapping `<br/>`, direction, spacing, crossings) until errors/warnings reach 0. Never use `~~~` invisible edges; group clusters with `subgraph ID[\"Title\"]`. (3) Call `grf_render` with `autofix: true` for final SVG or `png_base64`.";

const TOOL_SCHEMAS_JSON: &str = r#"[
  {
    "name": "grf_render",
    "description": "Render a Mermaid flowchart to deterministic SVG text or base64 PNG, with optional semantics-preserving autofix and a geometry/WCAG lint summary.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "mermaid": { "type": "string", "description": "Mermaid flowchart/graph source text." },
        "theme": { "type": "string", "description": "Built-in theme name or alias (default: \"default\" Mermaid lavender, or the diagram's %%{init}%% theme). Recommended: editorial, zinc-light, tokyo-night, github-dark, sketch, cjk-ink." },
        "format": { "type": "string", "enum": ["svg", "png_base64"], "description": "Output format: \"svg\" (default) or \"png_base64\"." },
        "scale": { "type": "number", "description": "PNG raster scale factor in [0.25, 8.0] (default: 2.0)." },
        "autofix": { "type": "boolean", "description": "Run verified semantics-preserving autofix before rendering (default: false)." }
      },
      "required": ["mermaid"]
    }
  },
  {
    "name": "grf_lint",
    "description": "Run all deterministic geometry and WCAG 2.x contrast lint rules (overlaps, crossings, text overflow, aspect ratio, low_contrast) and return structured JSON with fix hints.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "mermaid": { "type": "string", "description": "Mermaid flowchart/graph source text." },
        "theme": { "type": "string", "description": "Optional built-in theme name or alias used for WCAG contrast checks." }
      },
      "required": ["mermaid"]
    }
  },
  {
    "name": "grf_autofix",
    "description": "Apply verified, semantics-preserving layout/source fixes (label wrapping, direction, spacing, chain folding) guarded by exact node/label/directed-edge equivalence. Returns fixed Mermaid source, applied fixes, and before/after lint summaries.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "mermaid": { "type": "string", "description": "Mermaid flowchart/graph source text." },
        "theme": { "type": "string", "description": "Optional built-in theme name or alias." }
      },
      "required": ["mermaid"]
    }
  },
  {
    "name": "grf_themes",
    "description": "List all 22 canonical built-in themes grouped by family (Editorial & Minimal, Developer IDE, Material & Sketch, CJK) with aliases and WCAG contrast ratios.",
    "inputSchema": { "type": "object", "properties": {} }
  }
]"#;

#[inline(never)]
pub fn tool_schemas() -> Value {
    serde_json::from_str(TOOL_SCHEMAS_JSON).unwrap_or_else(|_| json!([]))
}

#[inline(never)]
pub fn run_stdio() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("grf mcp: stdin read error: {e}");
                return 1;
            }
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_request(&req),
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            })),
        };
        if let Some(resp) = response {
            let line_out = json_stringify(&resp);
            if let Err(e) = writer
                .write_all(line_out.as_bytes())
                .and_then(|_| writer.write_all(b"\n"))
                .and_then(|_| writer.flush())
            {
                if e.kind() == std::io::ErrorKind::BrokenPipe {
                    break;
                }
                eprintln!("grf mcp: stdout write error: {e}");
                return 1;
            }
        }
    }
    0
}

#[inline(never)]
pub fn handle_request(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let Some(method) = req.get("method").and_then(|v| v.as_str()) else {
        return id.map(|id| rpc_error(id, -32600, "Invalid Request: missing method"));
    };

    if method.starts_with("notifications/") {
        return None;
    }

    let id = id?;
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "initialize" => {
            let client_ver = params.get("protocolVersion").and_then(|v| v.as_str());
            let protocol_version = match client_ver {
                Some(v)
                    if matches!(v, "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25") =>
                {
                    v
                }
                _ => "2024-11-05",
            };
            Some(rpc_result(
                id,
                json!({
                    "protocolVersion": protocol_version,
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "grf",
                        "version": env!("CARGO_PKG_VERSION")
                    },
                    "instructions": INSTRUCTIONS
                }),
            ))
        }
        "ping" => Some(rpc_result(id, json!({}))),
        "tools/list" => Some(rpc_result(id, json!({ "tools": tool_schemas() }))),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let empty = json!({});
            let args = params.get("arguments").unwrap_or(&empty);
            if !args.is_object() {
                return Some(rpc_error(
                    id,
                    -32602,
                    "Invalid params: arguments must be an object",
                ));
            }
            let outcome = match name {
                "grf_render" => call_render(args),
                "grf_lint" => call_lint(args),
                "grf_autofix" => call_autofix(args),
                "grf_themes" => call_themes(),
                _ => return Some(rpc_error(id, -32602, format!("Unknown tool: {name}"))),
            };
            Some(rpc_result(id, outcome))
        }
        "resources/list" => Some(rpc_result(
            id,
            json!({
                "resources": [{
                    "uri": SKILL_URI,
                    "name": "grf Agent Skill Playbook",
                    "description": "High-aesthetic Mermaid flowchart workflow, theme guide, and CLI/MCP reference.",
                    "mimeType": "text/markdown"
                }]
            }),
        )),
        "resources/read" => {
            let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            if uri == SKILL_URI {
                Some(rpc_result(
                    id,
                    json!({
                        "contents": [{
                            "uri": SKILL_URI,
                            "mimeType": "text/markdown",
                            "text": SKILL_MARKDOWN
                        }]
                    }),
                ))
            } else {
                Some(rpc_error(id, -32602, format!("Unknown resource: {uri}")))
            }
        }
        _ => Some(rpc_error(id, -32601, format!("Method not found: {method}"))),
    }
}

#[inline(never)]
pub(crate) fn obj(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in pairs {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

pub(crate) fn s(v: impl Into<String>) -> Value {
    Value::String(v.into())
}

#[inline(never)]
fn rpc_result(id: Value, result: Value) -> Value {
    obj(vec![("jsonrpc", s("2.0")), ("id", id), ("result", result)])
}

#[cold]
#[inline(never)]
fn rpc_error(id: Value, code: i64, message: impl Into<String>) -> Value {
    obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id),
        (
            "error",
            obj(vec![("code", code.into()), ("message", s(message.into()))]),
        ),
    ])
}

#[inline(never)]
fn tool_error(message: impl Into<String>) -> Value {
    obj(vec![
        ("isError", Value::Bool(true)),
        (
            "content",
            Value::Array(vec![obj(vec![
                ("type", s("text")),
                ("text", s(message.into())),
            ])]),
        ),
    ])
}

fn tool_ok(text: String, structured: Value) -> Value {
    obj(vec![
        (
            "content",
            Value::Array(vec![obj(vec![("type", s("text")), ("text", s(text))])]),
        ),
        ("structuredContent", structured),
    ])
}

fn build_engine(theme_name: Option<&str>) -> Result<Engine, String> {
    let mut engine = Engine::with_fonts(FontSet::embedded());
    if let Some(name) = theme_name {
        let theme = get_theme(name).ok_or_else(|| {
            let names: Vec<&str> = builtin_themes().iter().map(|t| t.name).collect();
            format!("unknown theme `{name}` (available: {})", names.join(", "))
        })?;
        engine = engine.with_theme(theme);
    }
    Ok(engine)
}

fn extract_source(args: &Value) -> Result<(&str, Option<&str>), String> {
    let mermaid = args
        .get("mermaid")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing required string argument `mermaid`".to_string())?;
    if mermaid.trim().is_empty() {
        return Err("`mermaid` source is empty".to_string());
    }
    let theme = match args.get("theme") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.trim().is_empty() => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => return Err("`theme` must be a string".to_string()),
    };
    Ok((mermaid, theme))
}

fn lint_json_value(report: &LintReport) -> Value {
    serde_json::from_str(&report.to_json_pretty())
        .unwrap_or_else(|_| json!({ "clean": report.clean }))
}

fn summary_json_value(sm: &grf::LintSummary) -> Value {
    obj(vec![
        ("errors", sm.errors.into()),
        ("warnings", sm.warnings.into()),
        ("infos", sm.infos.into()),
        ("total_issues", sm.total_issues.into()),
        ("total_edge_crossings", sm.total_edge_crossings.into()),
        ("nodes", sm.nodes.into()),
        ("edges", sm.edges.into()),
        ("clusters", sm.clusters.into()),
        (
            "bounds",
            obj(vec![
                ("width", sm.bounds.width.into()),
                ("height", sm.bounds.height.into()),
                ("aspect_ratio", sm.bounds.aspect_ratio.into()),
            ]),
        ),
    ])
}

#[inline(never)]
fn call_lint(args: &Value) -> Value {
    let (source, theme_name) = match extract_source(args) {
        Ok(v) => v,
        Err(e) => return tool_error(e),
    };
    let engine = match build_engine(theme_name) {
        Ok(e) => e,
        Err(e) => return tool_error(e),
    };
    let diagram = match engine.parse(source) {
        Ok(d) => d,
        Err(e) => return tool_error(format!("parse error: {e}")),
    };
    let effective_theme = engine.theme_for(&diagram).name;
    let layout = engine.layout(&diagram);
    let report = engine.lint(&diagram, &layout);
    let payload = obj(vec![
        ("theme", s(effective_theme)),
        ("report", lint_json_value(&report)),
    ]);
    tool_ok(report.to_json_pretty(), payload)
}

fn report_brief(report: &LintReport) -> Value {
    obj(vec![
        ("summary", summary_json_value(&report.summary)),
        ("clean", Value::Bool(report.clean)),
    ])
}

#[inline(never)]
fn call_autofix(args: &Value) -> Value {
    let (source, theme_name) = match extract_source(args) {
        Ok(v) => v,
        Err(e) => return tool_error(e),
    };
    let engine = match build_engine(theme_name) {
        Ok(e) => e,
        Err(e) => return tool_error(e),
    };
    let res = match autofix(&engine, source) {
        Ok(r) => r,
        Err(e) => return tool_error(format!("parse error: {e}")),
    };
    let semantic_errors = match (engine.parse(source), engine.parse(&res.fixed_source)) {
        (Ok(orig), Ok(fixed)) => compare_semantics(&orig, &fixed, SubgraphPolicy::Flexible),
        _ => vec!["failed to re-parse source during semantic guard".to_string()],
    };
    let semantics_ok = res.semantics_preserved && semantic_errors.is_empty();
    let payload = obj(vec![
        ("changed", Value::Bool(res.changed)),
        ("semantics_preserved", Value::Bool(semantics_ok)),
        (
            "semantic_errors",
            Value::Array(semantic_errors.into_iter().map(Value::String).collect()),
        ),
        ("mermaid", s(res.fixed_source)),
        (
            "applied",
            Value::Array(
                res.applied
                    .iter()
                    .map(|f| {
                        obj(vec![
                            ("rule", s(f.rule.as_str())),
                            ("description", s(f.description.as_str())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("before", report_brief(&res.before)),
        ("after", report_brief(&res.after)),
    ]);
    let mut out = tool_ok(json_stringify(&payload), payload);
    if !semantics_ok {
        out["isError"] = Value::Bool(true);
    }
    out
}

#[inline(never)]
fn call_render(args: &Value) -> Value {
    let (source, theme_name) = match extract_source(args) {
        Ok(v) => v,
        Err(e) => return tool_error(e),
    };
    let format = match args.get("format") {
        None | Some(Value::Null) => "svg",
        Some(Value::String(s)) if s == "svg" || s == "png_base64" => s.as_str(),
        Some(_) => return tool_error("`format` must be \"svg\" or \"png_base64\""),
    };
    let scale = match args.get("scale") {
        None | Some(Value::Null) => 2.0,
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && (0.25..=8.0).contains(&n) => n,
            _ => return tool_error("`scale` must be a finite number in [0.25, 8.0]"),
        },
    };
    let do_autofix = match args.get("autofix") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return tool_error("`autofix` must be a boolean"),
    };

    let engine = match build_engine(theme_name) {
        Ok(e) => e,
        Err(e) => return tool_error(e),
    };

    let mut applied_fixes = Vec::new();
    let effective_source = if do_autofix {
        match autofix(&engine, source) {
            Ok(res) => {
                applied_fixes = res
                    .applied
                    .iter()
                    .map(|f| json!({ "rule": f.rule, "description": f.description }))
                    .collect();
                res.fixed_source
            }
            Err(e) => return tool_error(format!("parse error: {e}")),
        }
    } else {
        source.to_string()
    };

    let diagram = match engine.parse(&effective_source) {
        Ok(d) => d,
        Err(e) => return tool_error(format!("parse error: {e}")),
    };
    let layout = engine.layout(&diagram);
    let report = engine.lint(&diagram, &layout);
    let theme_used = engine.theme_for(&diagram).name;

    let summary = obj(vec![
        ("theme", s(theme_used)),
        ("format", s(format)),
        ("autofix", Value::Bool(do_autofix)),
        ("applied_fixes", Value::Array(applied_fixes)),
        ("mermaid", s(effective_source)),
        ("lint", lint_json_value(&report)),
    ]);
    let summary_text = json_stringify(&summary);

    let primary = if format == "png_base64" {
        let png = match engine.render_png(&diagram, &layout, scale) {
            Ok(b) => b,
            Err(e) => return tool_error(format!("PNG render error: {e}")),
        };
        obj(vec![
            ("type", s("image")),
            ("data", s(base64_encode(&png))),
            ("mimeType", s("image/png")),
        ])
    } else {
        obj(vec![
            ("type", s("text")),
            ("text", s(engine.render_svg(&diagram, &layout))),
        ])
    };
    obj(vec![
        (
            "content",
            Value::Array(vec![
                primary,
                obj(vec![("type", s("text")), ("text", s(summary_text))]),
            ]),
        ),
        ("structuredContent", summary),
    ])
}

fn family_slug(f: ThemeFamily) -> &'static str {
    match f {
        ThemeFamily::EditorialMinimal => "editorial_minimal",
        ThemeFamily::DeveloperIde => "developer_ide",
        ThemeFamily::MaterialSketch => "material_sketch",
        ThemeFamily::Cjk => "cjk",
    }
}

#[inline(never)]
fn call_themes() -> Value {
    let themes = builtin_themes();
    let families: Vec<Value> = ThemeFamily::ALL
        .iter()
        .map(|&family| {
            let items: Vec<Value> = themes
                .iter()
                .filter(|t| t.family == family)
                .map(|t| {
                    let c = t.contrast_report();
                    obj(vec![
                        ("name", s(t.name)),
                        (
                            "aliases",
                            Value::Array(t.aliases.iter().map(|a| s(*a)).collect()),
                        ),
                        ("mode", s(t.mode_badge())),
                        (
                            "style",
                            s(match t.style {
                                ThemeStyle::HandDrawn(_) => "hand-drawn",
                                ThemeStyle::Crisp => "crisp",
                            }),
                        ),
                        ("description_en", s(t.description_en)),
                        ("description_zh", s(t.description_zh)),
                        ("wcag_aa", Value::Bool(c.passes_wcag())),
                        (
                            "contrast",
                            obj(vec![
                                ("node_text", round2(c.node_text).into()),
                                ("edge_text", round2(c.edge_text).into()),
                                ("cluster_text", round2(c.cluster_text).into()),
                                ("node_border", round2(c.node_border).into()),
                                ("connector", round2(c.connector).into()),
                            ]),
                        ),
                    ])
                })
                .collect();
            obj(vec![
                ("family", s(family_slug(family))),
                ("title_en", s(family.title_en())),
                ("title_zh", s(family.title_zh())),
                ("themes", Value::Array(items)),
            ])
        })
        .collect();
    let payload = obj(vec![
        ("default_theme", s("default")),
        ("recommended_default_for_docs", s("editorial")),
        ("total", themes.len().into()),
        ("families", Value::Array(families)),
    ]);
    tool_ok(json_stringify(&payload), payload)
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn initialize_and_tools() {
        let init = handle_request(&json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}
        }))
        .unwrap();
        assert!(init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("grf_lint"));
        assert!(
            handle_request(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
                .is_none()
        );
        let list =
            handle_request(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 4);
    }
}
