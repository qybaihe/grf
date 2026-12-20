//! Installation, font, client-registration, and live MCP stdio handshake diagnostics (`grf doctor`).

use crate::mcp::{self, obj, s, SKILL_MARKDOWN};
use crate::setup::{client_paths, home_dir, resolved_grf_exe, ClientKind, McpConfigKind};
use grf::lint::report::json_stringify;
use grf::theme::builtin_themes;
use grf::{Engine, FontSet};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

struct HandshakeResult {
    ok: bool,
    tool_count: usize,
    has_instructions: bool,
    sample_svg_ok: bool,
    skill_resource_ok: bool,
    error: Option<String>,
}

#[inline(never)]
pub fn run(args: &[String]) -> i32 {
    let mut verify_handshake = false;
    let mut as_json = false;
    for arg in args {
        match arg.as_str() {
            "--verify-handshake" => verify_handshake = true,
            "--json" => as_json = true,
            "-h" | "--help" => {
                println!("Usage: grf doctor [--verify-handshake] [--json]");
                return 0;
            }
            other => {
                eprintln!("error: unknown doctor option `{other}`");
                return 2;
            }
        }
    }

    let version = env!("CARGO_PKG_VERSION");
    let exe = resolved_grf_exe();
    let exe_ok = Path::new(&exe).exists();

    let fonts = FontSet::embedded();
    let expected_faces = if cfg!(feature = "cjk-font") { 2 } else { 1 };
    let font_ok = fonts.face_count() >= expected_faces;

    let engine = Engine::with_fonts(fonts);
    let sample_mmd = "flowchart LR\n  A([Start]) --> B{Valid?}\n  B -->|Yes| C[Render SVG]\n  B -->|No| D[Autofix]\n  D --> B";
    let core_ok = match engine.analyze(sample_mmd) {
        Ok((d, l, r)) => {
            let svg = engine.render_svg(&d, &l);
            let png_ok = engine
                .render_png(&d, &l, 1.0)
                .map(|b| b.starts_with(b"\x89PNG\r\n\x1a\n"))
                .unwrap_or(false);
            svg.contains("<svg") && png_ok && r.summary.errors == 0
        }
        Err(_) => false,
    };

    let tools_resp =
        mcp::handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    let tool_count = tools_resp
        .as_ref()
        .and_then(|r| r.pointer("/result/tools"))
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let schema_bytes = json_stringify(&mcp::tool_schemas()).len();
    let themes_count = builtin_themes().len();

    let handshake = if verify_handshake || as_json {
        Some(verify_stdio_handshake())
    } else {
        None
    };

    let client_audits = match home_dir() {
        Ok(home) => audit_client_registrations(&home),
        Err(_) => Vec::new(),
    };

    let handshake_ok = handshake.as_ref().map(|h| h.ok).unwrap_or(true);
    let all_ok = exe_ok && font_ok && core_ok && tool_count == 4 && handshake_ok;

    if as_json {
        let out = json!({
            "version": version,
            "ok": all_ok,
            "binary": { "path": exe, "exists": exe_ok },
            "fonts": { "ok": font_ok, "embedded_faces": expected_faces, "cjk_embedded": cfg!(feature = "cjk-font") },
            "core": { "ok": core_ok, "themes": themes_count },
            "mcp_schema": { "ok": tool_count == 4, "tools": tool_count, "approx_tokens": schema_bytes / 4 },
            "handshake": handshake.as_ref().map(|h| json!({
                "ok": h.ok,
                "tools": h.tool_count,
                "instructions": h.has_instructions,
                "sample_svg": h.sample_svg_ok,
                "skill_resource": h.skill_resource_ok,
                "error": h.error
            })),
            "clients": client_audits
        });
        println!("{}", json_stringify(&out));
        return if all_ok { 0 } else { 1 };
    }

    println!("grf doctor v{version}");
    status_line(
        if exe_ok { "OK" } else { "WARN" },
        &format!("Binary path: {exe}"),
    );
    check_line(
        font_ok,
        &format!(
            "Embedded fonts ({expected_faces} face(s), Latin + CJK subset={})",
            cfg!(feature = "cjk-font")
        ),
    );
    check_line(
        core_ok,
        &format!("Core parse/layout/SVG/PNG + lint self-test ({themes_count} built-in themes)"),
    );
    check_line(
        tool_count == 4,
        &format!(
            "MCP JSON-RPC schema self-test ({tool_count} tools, ~{} schema tokens)",
            schema_bytes / 4
        ),
    );

    if !client_audits.is_empty() {
        println!("  Registered clients:");
        for item in &client_audits {
            let ok = item.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
            let client = item.get("client").and_then(|v| v.as_str()).unwrap_or("");
            let kind = item.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let path = item.get("path").and_then(|v| v.as_str()).unwrap_or("");
            println!(
                "    [{}] {client} ({kind}) -> {path}",
                if ok { "OK" } else { "WARN" }
            );
        }
    } else {
        println!("  [INFO] No local AI client registrations found yet (run `grf setup --all`).");
    }

    if let Some(h) = handshake {
        check_line(
            h.ok,
            &format!(
                "MCP live stdio handshake (initialize + notifications/initialized + tools/list={}, sample tools/call svg={}, skill={})",
                h.tool_count, h.sample_svg_ok, h.skill_resource_ok
            ),
        );
        if let Some(err) = &h.error {
            println!("       detail: {err}");
        }
        println!("  Ready: CLI + Skill work immediately; MCP tools activate on new or reloaded client sessions.");
    }

    if all_ok {
        0
    } else {
        1
    }
}

#[inline(never)]
fn status_line(tag: &str, msg: &str) {
    println!("  [{tag}] {msg}");
}

#[inline(never)]
fn check_line(ok: bool, msg: &str) {
    status_line(if ok { "OK" } else { "FAIL" }, msg);
}

#[cold]
#[inline(never)]
fn fail_handshake(msg: String) -> HandshakeResult {
    HandshakeResult {
        ok: false,
        tool_count: 0,
        has_instructions: false,
        sample_svg_ok: false,
        skill_resource_ok: false,
        error: Some(msg),
    }
}

#[inline(never)]
fn verify_stdio_handshake() -> HandshakeResult {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return fail_handshake(format!("current_exe: {e}")),
    };

    let mut child = match Command::new(&exe)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return fail_handshake(format!("spawn `grf mcp`: {e}")),
    };

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    const HANDSHAKE_WIRE: &str = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"grf-doctor","version":""#,
        env!("CARGO_PKG_VERSION"),
        r#""}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"grf_render","arguments":{"mermaid":"flowchart LR\n  A[Doctor] --> B{Handshake}\n  B --> C[OK]","theme":"editorial","format":"svg"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"grf://skill/SKILL.md"}}"#,
        "\n",
    );

    if let Err(e) = stdin.write_all(HANDSHAKE_WIRE.as_bytes()) {
        let _ = child.kill();
        return fail_handshake(format!("write stdin: {e}"));
    }
    let _ = stdin.flush();
    drop(stdin);

    let mut responses: Vec<Value> = Vec::new();
    for line in (&mut reader).lines().map_while(Result::ok) {
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            responses.push(v);
        }
    }
    let _ = child.wait();

    let find = |target: i64| {
        responses
            .iter()
            .find(|r| r.get("id") == Some(&json!(target)))
    };
    let init_resp = find(1);
    let tools_resp = find(2);
    let call_resp = find(3);
    let skill_resp = find(4);

    let has_instructions = init_resp
        .and_then(|r| r.pointer("/result/instructions"))
        .and_then(|v| v.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let tool_count = tools_resp
        .and_then(|r| r.pointer("/result/tools"))
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let sample_svg_ok = call_resp
        .and_then(|r| r.pointer("/result/content/0/text"))
        .and_then(|v| v.as_str())
        .map(|s| s.contains("<svg"))
        .unwrap_or(false);
    let skill_resource_ok = skill_resp
        .and_then(|r| r.pointer("/result/contents/0/text"))
        .and_then(|v| v.as_str())
        .map(|s| s == SKILL_MARKDOWN)
        .unwrap_or(false);

    let ok = has_instructions && tool_count == 4 && sample_svg_ok && skill_resource_ok;
    HandshakeResult {
        ok,
        tool_count,
        has_instructions,
        sample_svg_ok,
        skill_resource_ok,
        error: if ok {
            None
        } else {
            Some(format!(
                "MCP stdio handshake incomplete (responses={}, instructions={}, tools={}, svg={}, skill={})",
                responses.len(),
                has_instructions,
                tool_count,
                sample_svg_ok,
                skill_resource_ok
            ))
        },
    }
}

#[inline(never)]
fn audit_client_registrations(home: &Path) -> Vec<Value> {
    let mut audits = Vec::new();
    for kind in ClientKind::ALL {
        let paths = client_paths(home, kind);
        let label = kind.label();
        if let Some(mcp) = &paths.mcp {
            let entry: Option<(String, String)> = match mcp {
                McpConfigKind::JsonMcpServers { path, .. } => {
                    read_mcp_command_json(path, "mcpServers")
                }
                McpConfigKind::JsonOpenCode { path } => read_mcp_command_json(path, "mcp"),
                McpConfigKind::CodexToml { path } => {
                    fs::read_to_string(path).ok().and_then(|raw| {
                        let after = raw.split("[mcp_servers.grf]").nth(1)?;
                        let cmd = after
                            .lines()
                            .take_while(|l| !(l.trim().starts_with('[') && l.trim().ends_with(']')))
                            .find(|l| l.trim().starts_with("command"))?
                            .split('=')
                            .nth(1)?
                            .trim()
                            .trim_matches('"')
                            .replace("\\\\", "\\")
                            .replace("\\\"", "\"");
                        Some((path.display().to_string(), cmd))
                    })
                }
            };
            if let Some((path, cmd)) = entry {
                let bin_ok = cmd == "grf" || Path::new(&cmd).exists();
                audits.push(obj(vec![
                    ("client", s(label)),
                    ("kind", s("mcp")),
                    ("path", s(path)),
                    ("command", s(cmd)),
                    ("ok", Value::Bool(bin_ok)),
                ]));
            }
        }
        if let Some(skill) = &paths.skill {
            if skill.exists() {
                let ok = fs::read_to_string(skill)
                    .map(|s| s.contains("name: grf"))
                    .unwrap_or(false);
                audits.push(obj(vec![
                    ("client", s(label)),
                    ("kind", s("skill")),
                    ("path", s(skill.display().to_string())),
                    ("ok", Value::Bool(ok)),
                ]));
            }
        }
    }
    audits
}

#[inline(never)]
fn read_mcp_command_json(path: &Path, top_key: &str) -> Option<(String, String)> {
    let raw = fs::read_to_string(path).ok()?;
    let doc: Value = serde_json::from_str(&raw).ok()?;
    let entry = doc.get(top_key)?.get("grf")?;
    let cmd = match entry.get("command")? {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr.first()?.as_str()?.to_string(),
        _ => return None,
    };
    Some((path.display().to_string(), cmd))
}
