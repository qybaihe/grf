use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_grf")
}

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grf-mcp-test-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_mcp_session(requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for req in requests {
            writeln!(stdin, "{req}").unwrap();
        }
        stdin.flush().unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "grf mcp exited non-zero: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect()
}

#[test]
fn mcp_stdio_handshake_and_all_four_tools() {
    let sample = "flowchart LR\n  subgraph Core[\"Core\"]\n    A([Start]) --> B{OK?}\n    B -->|Yes| C[\"A long descriptive label that benefits from clean wrapping\"]\n  end";
    let reqs = vec![
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"mcp-test","version":"0.1.0"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"grf_themes","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"grf_lint","arguments":{"mermaid":sample,"theme":"editorial"}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"grf_autofix","arguments":{"mermaid":sample,"theme":"editorial"}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"grf_render","arguments":{"mermaid":sample,"theme":"editorial","format":"svg","autofix":true}}}),
        json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"grf_render","arguments":{"mermaid":"flowchart LR\nA-->B","theme":"cjk-ink","format":"png_base64","scale":1}}}),
        json!({"jsonrpc":"2.0","id":9,"method":"resources/read","params":{"uri":"grf://skill/SKILL.md"}}),
        json!({"jsonrpc":"2.0","id":10,"method":"unknown/method"}),
        json!({"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"grf_render","arguments":{"mermaid":"not a diagram"}}}),
    ];
    let responses = run_mcp_session(&reqs);
    // Notification must NOT produce a response.
    assert_eq!(responses.len(), reqs.len() - 1);

    let find = |id: i64| responses.iter().find(|r| r["id"] == json!(id)).unwrap();

    let init = &find(1)["result"];
    assert_eq!(init["protocolVersion"], "2024-11-05");
    assert_eq!(init["serverInfo"]["name"], "grf");
    let instructions = init["instructions"].as_str().unwrap();
    assert!(instructions.contains("grf_lint") && instructions.contains("editorial"));

    assert_eq!(find(2)["result"], json!({}));

    let tools = find(3)["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        vec!["grf_render", "grf_lint", "grf_autofix", "grf_themes"]
    );

    let themes: Value =
        serde_json::from_str(find(4)["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(themes["total"], 22);
    assert_eq!(themes["families"].as_array().unwrap().len(), 4);
    assert!(themes["families"][0]["themes"][0]["contrast"]["node_text"].is_number());

    let lint: Value =
        serde_json::from_str(find(5)["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(lint["summary"]["nodes"].as_u64().unwrap() >= 3);
    assert!(lint["issues"].is_array());

    let fixed = &find(6)["result"]["structuredContent"];
    assert_eq!(fixed["semantics_preserved"], true);
    assert!(fixed["mermaid"].as_str().unwrap().contains("flowchart"));
    assert!(fixed["applied"].is_array());
    assert!(fixed["before"]["summary"]["nodes"].is_number());
    assert!(fixed["after"]["summary"]["nodes"].is_number());

    let svg_render = &find(7)["result"]["content"];
    assert!(svg_render[0]["text"].as_str().unwrap().starts_with("<svg"));
    let svg_summary: Value = serde_json::from_str(svg_render[1]["text"].as_str().unwrap()).unwrap();
    assert_eq!(svg_summary["theme"], "editorial");
    assert_eq!(svg_summary["autofix"], true);
    assert!(svg_summary["lint"]["summary"].is_object());

    let png_render = &find(8)["result"]["content"];
    assert_eq!(png_render[0]["type"], "image");
    assert_eq!(png_render[0]["mimeType"], "image/png");
    let b64 = png_render[0]["data"].as_str().unwrap();
    // PNG magic 0x89 0x50 0x4E 0x47 encodes to "iVBORw0KGgo=" prefix.
    assert!(b64.starts_with("iVBORw0KGgo"));

    let skill = &find(9)["result"]["contents"][0]["text"];
    assert!(skill.as_str().unwrap().contains("name: grf"));

    assert_eq!(find(10)["error"]["code"], -32601);
    assert_eq!(find(11)["result"]["isError"], true);
}

#[test]
fn mcp_reports_json_parse_error() {
    let mut child = Command::new(bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{{not-json").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["error"]["code"], -32700);
}

#[test]
fn doctor_verify_handshake_passes() {
    let out = Command::new(bin())
        .args(["doctor", "--verify-handshake"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "doctor failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("grf doctor v"));
    assert!(text.contains("[OK] MCP live stdio handshake"));
    assert!(text.contains("tools/list=4"));

    let json_out = Command::new(bin())
        .args(["doctor", "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let doc: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(doc["ok"], true);
    assert_eq!(doc["handshake"]["ok"], true);
    assert_eq!(doc["handshake"]["sample_svg"], true);
}

#[test]
fn setup_dry_run_writes_nothing_in_sandbox() {
    let home = scratch_dir("dry-run");
    let out = Command::new(bin())
        .args(["setup", "--all", "--client", "all", "--dry-run"])
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("(dry-run)"));
    assert!(text.contains("Would configure"));
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn sandboxed_setup_doctor_uninstall_round_trip_preserves_unrelated_config() {
    let home = scratch_dir("round-trip");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    let claude_orig =
        r#"{"theme":"dark","mcpServers":{"other":{"command":"other-bin","args":["serve"]}}}"#;
    let codex_orig =
        "# keep comment\nmodel = \"o3\"\n\n[mcp_servers.other]\ncommand = \"other-bin\"\n";
    std::fs::write(home.join(".claude.json"), claude_orig).unwrap();
    std::fs::write(home.join(".codex").join("config.toml"), codex_orig).unwrap();

    let clients = "claude,codex,cursor,kimi,opencode,agents";
    for run_idx in 0..2 {
        let out = Command::new(bin())
            .args(["setup", "--all", "--client", clients])
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "setup run {run_idx} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        if run_idx == 1 {
            assert!(String::from_utf8_lossy(&out.stdout).contains("idempotent"));
        }
    }

    // Backups created for pre-existing files; unrelated keys preserved.
    assert!(home.join(".claude.json.grf.bak").exists());
    assert!(home.join(".codex").join("config.toml.grf.bak").exists());
    let claude: Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".claude.json")).unwrap()).unwrap();
    assert_eq!(claude["theme"], "dark");
    assert_eq!(claude["mcpServers"]["other"]["command"], "other-bin");
    assert!(claude["mcpServers"]["grf"]["command"]
        .as_str()
        .unwrap()
        .ends_with("grf"));
    let codex = std::fs::read_to_string(home.join(".codex").join("config.toml")).unwrap();
    assert!(codex.contains("# keep comment"));
    assert!(codex.contains("[mcp_servers.other]"));
    assert!(codex.contains("[mcp_servers.grf]"));

    for rel in [
        ".claude/skills/grf/SKILL.md",
        ".codex/skills/grf/SKILL.md",
        ".cursor/skills/grf/SKILL.md",
        ".kimi-code/skills/grf/SKILL.md",
        ".config/opencode/skills/grf/SKILL.md",
        ".agents/skills/grf/SKILL.md",
    ] {
        assert!(home.join(rel).exists(), "missing {rel}");
    }

    let doc = Command::new(bin())
        .args(["doctor", "--verify-handshake"])
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .output()
        .unwrap();
    assert!(doc.status.success());
    let doc_text = String::from_utf8_lossy(&doc.stdout);
    assert!(doc_text.contains("Registered clients:"));
    assert!(doc_text.contains("[OK] Claude Code (mcp)"));
    assert!(doc_text.contains("[OK] Codex CLI (mcp)"));
    assert!(doc_text.contains("[OK] Kimi Code (mcp)"));
    assert!(doc_text.contains("[OK] OpenCode (mcp)"));

    let un = Command::new(bin())
        .args(["setup", "--uninstall", "--client", clients])
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .output()
        .unwrap();
    assert!(un.status.success());
    let claude_after: Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".claude.json")).unwrap()).unwrap();
    assert_eq!(claude_after["theme"], "dark");
    assert!(claude_after["mcpServers"].get("grf").is_none());
    assert_eq!(claude_after["mcpServers"]["other"]["command"], "other-bin");
    let codex_after = std::fs::read_to_string(home.join(".codex").join("config.toml")).unwrap();
    assert!(!codex_after.contains("mcp_servers.grf"));
    assert!(codex_after.contains("[mcp_servers.other]"));
    assert!(!home.join(".agents/skills/grf/SKILL.md").exists());
    assert!(
        !home.join(".kimi-code/mcp.json").exists() || {
            let kimi: Value = serde_json::from_str(
                &std::fs::read_to_string(home.join(".kimi-code/mcp.json")).unwrap(),
            )
            .unwrap();
            kimi["mcpServers"].get("grf").is_none()
        }
    );

    let _ = std::fs::remove_dir_all(&home);
}
