//! Idempotent AI-agent MCP + Agent Skill registration (`grf setup`).
//!
//! Always backs up existing config files (`<file>.grf.bak`) before modifying,
//! preserves unrelated keys/sections, and uses the absolute `grf` binary path.

use crate::mcp::{obj, s, SKILL_MARKDOWN};
use grf::lint::report::json_stringify;
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClientKind {
    Claude,
    Codex,
    Cursor,
    Kimi,
    OpenCode,
    Windsurf,
    Gemini,
    Agents,
}

impl ClientKind {
    pub const ALL: [Self; 8] = [
        Self::Claude,
        Self::Codex,
        Self::Cursor,
        Self::Kimi,
        Self::OpenCode,
        Self::Windsurf,
        Self::Gemini,
        Self::Agents,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex CLI",
            Self::Cursor => "Cursor",
            Self::Kimi => "Kimi Code",
            Self::OpenCode => "OpenCode",
            Self::Windsurf => "Windsurf",
            Self::Gemini => "Gemini CLI",
            Self::Agents => "Universal Agent Skills",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "claude" | "claude-code" => Some(Self::Claude),
            "codex" | "codex-cli" => Some(Self::Codex),
            "cursor" => Some(Self::Cursor),
            "kimi" | "kimi-code" => Some(Self::Kimi),
            "opencode" | "open-code" => Some(Self::OpenCode),
            "windsurf" => Some(Self::Windsurf),
            "gemini" | "gemini-cli" => Some(Self::Gemini),
            "agents" | "universal" => Some(Self::Agents),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SetupMode {
    Both,
    SkillOnly,
    McpOnly,
}

impl SetupMode {
    fn wants_mcp(self) -> bool {
        matches!(self, Self::Both | Self::McpOnly)
    }
    fn wants_skill(self) -> bool {
        matches!(self, Self::Both | Self::SkillOnly)
    }
}

pub fn home_dir() -> Result<PathBuf, String> {
    if let Some(h) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(h));
    }
    if let Some(h) = env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(h));
    }
    Err("cannot determine home directory (set HOME or USERPROFILE)".to_string())
}

pub fn resolved_grf_exe() -> String {
    env::current_exe()
        .ok()
        .and_then(|p| fs::canonicalize(&p).ok().or(Some(p)))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "grf".to_string())
}

pub enum McpConfigKind {
    JsonMcpServers { path: PathBuf, include_type: bool },
    JsonOpenCode { path: PathBuf },
    CodexToml { path: PathBuf },
}

pub struct ClientPaths {
    pub mcp: Option<McpConfigKind>,
    pub skill: Option<PathBuf>,
}

#[inline(never)]
pub fn client_paths(home: &Path, kind: ClientKind) -> ClientPaths {
    match kind {
        ClientKind::Claude => ClientPaths {
            mcp: Some(McpConfigKind::JsonMcpServers {
                path: home.join(".claude.json"),
                include_type: true,
            }),
            skill: Some(
                home.join(".claude")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::Codex => ClientPaths {
            mcp: Some(McpConfigKind::CodexToml {
                path: home.join(".codex").join("config.toml"),
            }),
            skill: Some(
                home.join(".codex")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::Cursor => ClientPaths {
            mcp: Some(McpConfigKind::JsonMcpServers {
                path: home.join(".cursor").join("mcp.json"),
                include_type: false,
            }),
            skill: Some(
                home.join(".cursor")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::Kimi => ClientPaths {
            mcp: Some(McpConfigKind::JsonMcpServers {
                path: home.join(".kimi-code").join("mcp.json"),
                include_type: false,
            }),
            skill: Some(
                home.join(".kimi-code")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::OpenCode => ClientPaths {
            mcp: Some(McpConfigKind::JsonOpenCode {
                path: home.join(".config").join("opencode").join("opencode.json"),
            }),
            skill: Some(
                home.join(".config")
                    .join("opencode")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::Windsurf => ClientPaths {
            mcp: Some(McpConfigKind::JsonMcpServers {
                path: home
                    .join(".codeium")
                    .join("windsurf")
                    .join("mcp_config.json"),
                include_type: false,
            }),
            skill: None,
        },
        ClientKind::Gemini => ClientPaths {
            mcp: Some(McpConfigKind::JsonMcpServers {
                path: home.join(".gemini").join("settings.json"),
                include_type: false,
            }),
            skill: Some(
                home.join(".gemini")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
        ClientKind::Agents => ClientPaths {
            mcp: None,
            skill: Some(
                home.join(".agents")
                    .join("skills")
                    .join("grf")
                    .join("SKILL.md"),
            ),
        },
    }
}

#[inline(never)]
fn detect_clients(home: &Path) -> Vec<ClientKind> {
    let checks = [
        (
            ClientKind::Claude,
            home.join(".claude").exists() || home.join(".claude.json").exists(),
        ),
        (ClientKind::Codex, home.join(".codex").exists()),
        (ClientKind::Cursor, home.join(".cursor").exists()),
        (ClientKind::Kimi, home.join(".kimi-code").exists()),
        (
            ClientKind::OpenCode,
            home.join(".config").join("opencode").exists()
                || env::var_os("XDG_CONFIG_HOME")
                    .map(|p| PathBuf::from(p).join("opencode").exists())
                    .unwrap_or(false),
        ),
        (
            ClientKind::Windsurf,
            home.join(".codeium").join("windsurf").exists(),
        ),
        (ClientKind::Gemini, home.join(".gemini").exists()),
        (ClientKind::Agents, true),
    ];
    checks
        .into_iter()
        .filter_map(|(k, yes)| yes.then_some(k))
        .collect()
}

#[cold]
#[inline(never)]
fn io_err(op: &str, path: &Path, e: impl std::fmt::Display) -> String {
    format!("{op} {}: {e}", path.display())
}

#[inline(never)]
fn read_json_object(path: &Path) -> Result<(bool, Value), String> {
    if !path.exists() {
        return Ok((false, json!({})));
    }
    let raw = fs::read_to_string(path).map_err(|e| io_err("read", path, e))?;
    if raw.trim().is_empty() {
        return Ok((true, json!({})));
    }
    let val: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "parse {}: {e} (refusing to overwrite invalid JSON)",
            path.display()
        )
    })?;
    if !val.is_object() {
        return Err(format!("{} is not a JSON object", path.display()));
    }
    Ok((true, val))
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".grf.bak");
    PathBuf::from(name)
}

#[inline(never)]
fn write_text_with_backup(path: &Path, content: &str) -> Result<bool, String> {
    if path.exists() {
        let existing = fs::read_to_string(path).map_err(|e| io_err("read", path, e))?;
        if existing == content {
            return Ok(false);
        }
        let bak = backup_path(path);
        fs::copy(path, &bak)
            .map_err(|e| format!("backup {} -> {}: {e}", path.display(), bak.display()))?;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_err("create dir", parent, e))?;
    }
    fs::write(path, content).map_err(|e| io_err("write", path, e))?;
    Ok(true)
}

fn mcp_entry_json(bin_path: &str, include_type: bool) -> Value {
    let mut pairs = Vec::with_capacity(3);
    if include_type {
        pairs.push(("type", s("stdio")));
    }
    pairs.push(("command", s(bin_path)));
    pairs.push(("args", Value::Array(vec![s("mcp")])));
    obj(pairs)
}

#[inline(never)]
fn merge_json_mcp(
    path: &Path,
    top_key: &str,
    entry: Value,
    dry_run: bool,
) -> Result<String, String> {
    let (_, mut doc) = read_json_object(path)?;
    if !doc.get(top_key).map(|v| v.is_object()).unwrap_or(false) {
        doc[top_key] = json!({});
    }
    let unchanged = doc.get(top_key).and_then(|m| m.get("grf")) == Some(&entry);
    doc[top_key]["grf"] = entry.clone();
    let mut text = json_stringify(&doc);
    text.push('\n');
    if dry_run {
        let preview = json!({ top_key: { "grf": entry } });
        return Ok(format!("would merge {}", json_stringify(&preview)));
    }
    if unchanged && path.exists() {
        return Ok("already configured (idempotent)".to_string());
    }
    write_text_with_backup(path, &text)?;
    Ok(format!(
        "merged {top_key}.grf (backup: {} if pre-existing)",
        backup_path(path).display()
    ))
}

#[inline(never)]
fn remove_json_mcp(path: &Path, top_key: &str, dry_run: bool) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }
    let (_, mut doc) = read_json_object(path)?;
    let removed = doc
        .get_mut(top_key)
        .and_then(|v| v.as_object_mut())
        .and_then(|obj| obj.remove("grf"))
        .is_some();
    if removed && !dry_run {
        let mut text = json_stringify(&doc);
        text.push('\n');
        write_text_with_backup(path, &text)?;
    }
    Ok(removed)
}

fn toml_escape_basic(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn upsert_codex_toml(existing: &str, bin_path: &str) -> String {
    let escaped = toml_escape_basic(bin_path);
    let block = format!("[mcp_servers.grf]\ncommand = \"{escaped}\"\nargs = [\"mcp\"]\n");
    let stripped = remove_codex_toml_section(existing);
    if stripped.trim().is_empty() {
        block
    } else if stripped.ends_with('\n') {
        format!("{stripped}\n{block}")
    } else {
        format!("{stripped}\n\n{block}")
    }
}

pub fn remove_codex_toml_section(existing: &str) -> String {
    let mut out = Vec::new();
    let mut skipping = false;
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let header = trimmed[1..trimmed.len() - 1].trim();
            if header == "mcp_servers.grf" || header.starts_with("mcp_servers.grf.") {
                skipping = true;
                continue;
            }
            skipping = false;
        }
        if !skipping {
            out.push(line);
        }
    }
    while out.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        out.pop();
    }
    if out.is_empty() {
        String::new()
    } else {
        format!("{}\n", out.join("\n"))
    }
}

#[inline(never)]
fn install_skill(path: &Path, dry_run: bool) -> Result<String, String> {
    if dry_run {
        return Ok("would install embedded skills/grf/SKILL.md".to_string());
    }
    let changed = write_text_with_backup(path, SKILL_MARKDOWN)?;
    if changed {
        Ok("installed embedded skills/grf/SKILL.md".to_string())
    } else {
        Ok("already up to date (idempotent)".to_string())
    }
}

#[inline(never)]
fn uninstall_skill(path: &Path, dry_run: bool) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }
    if let Ok(existing) = fs::read_to_string(path) {
        let is_grf_skill = existing == SKILL_MARKDOWN || existing.starts_with("---\nname: grf\n");
        if !is_grf_skill {
            return Err(format!(
                "refusing to remove {}: not recognized as a grf SKILL.md",
                path.display()
            ));
        }
    }
    if !dry_run {
        fs::remove_file(path).map_err(|e| io_err("remove", path, e))?;
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir(parent);
        }
    }
    Ok(true)
}

#[inline(never)]
fn merge_codex_toml(path: &Path, bin_path: &str, dry_run: bool) -> Result<String, String> {
    let existing = if path.exists() {
        fs::read_to_string(path).map_err(|e| io_err("read", path, e))?
    } else {
        String::new()
    };
    let updated = upsert_codex_toml(&existing, bin_path);
    if dry_run {
        return Ok(format!(
            "would merge [mcp_servers.grf] command = \"{}\"",
            toml_escape_basic(bin_path)
        ));
    }
    if updated.trim() == existing.trim() && path.exists() {
        return Ok("already configured (idempotent)".to_string());
    }
    write_text_with_backup(path, &updated)?;
    Ok(format!(
        "merged [mcp_servers.grf] (backup: {} if pre-existing)",
        backup_path(path).display()
    ))
}

#[inline(never)]
fn remove_codex_toml(path: &Path, dry_run: bool) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }
    let raw = fs::read_to_string(path).map_err(|e| io_err("read", path, e))?;
    let updated = remove_codex_toml_section(&raw);
    let changed = updated.trim() != raw.trim();
    if changed && !dry_run {
        write_text_with_backup(path, &updated)?;
    }
    Ok(changed)
}

#[inline(never)]
pub fn run(args: &[String]) -> i32 {
    let mut mode = SetupMode::Both;
    let mut explicit_clients: Vec<String> = Vec::new();
    let mut project = false;
    let mut dry_run = false;
    let mut uninstall = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--all" | "--setup" => mode = SetupMode::Both,
            "--skill" | "--skill-only" => mode = SetupMode::SkillOnly,
            "--mcp" | "--mcp-only" => mode = SetupMode::McpOnly,
            "--mode" => {
                i += 1;
                match args.get(i).map(|s| s.to_ascii_lowercase()).as_deref() {
                    Some("both" | "all") => mode = SetupMode::Both,
                    Some("skill" | "skill-only") => mode = SetupMode::SkillOnly,
                    Some("mcp" | "mcp-only") => mode = SetupMode::McpOnly,
                    other => {
                        eprintln!(
                            "error: invalid --mode '{}' (expected all|both|skill|mcp)",
                            other.unwrap_or("")
                        );
                        return 2;
                    }
                }
            }
            "--client" => {
                i += 1;
                if let Some(c) = args.get(i) {
                    for part in c.split(',') {
                        let p = part.trim().to_ascii_lowercase();
                        if !p.is_empty() {
                            explicit_clients.push(p);
                        }
                    }
                } else {
                    eprintln!("error: missing value for --client");
                    return 2;
                }
            }
            s if s.starts_with("--client=") => {
                for part in s["--client=".len()..].split(',') {
                    let p = part.trim().to_ascii_lowercase();
                    if !p.is_empty() {
                        explicit_clients.push(p);
                    }
                }
            }
            "--project" => project = true,
            "--dry-run" => dry_run = true,
            "--uninstall" => uninstall = true,
            "-h" | "--help" => {
                println!(
                    "Usage: grf setup [--all | --skill | --mcp] [--client auto|claude|codex|cursor|kimi|opencode|windsurf|gemini|agents|all] [--project] [--dry-run] [--uninstall]"
                );
                return 0;
            }
            other => {
                eprintln!("error: unknown setup option `{other}`");
                return 2;
            }
        }
        i += 1;
    }

    let bin_path = resolved_grf_exe();

    if project {
        return run_project_setup(&bin_path, mode, dry_run, uninstall);
    }

    let home = match home_dir() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error: {e}");
            return 2;
        }
    };

    let clients: Vec<ClientKind> = if explicit_clients.is_empty()
        || explicit_clients.iter().any(|c| c == "auto")
    {
        detect_clients(&home)
    } else if explicit_clients.iter().any(|c| c == "all") {
        ClientKind::ALL.to_vec()
    } else {
        let mut parsed = Vec::new();
        for c in &explicit_clients {
            match ClientKind::parse(c) {
                Some(kind) if !parsed.contains(&kind) => parsed.push(kind),
                Some(_) => {}
                None => {
                    eprintln!(
                        "error: unsupported client `{c}` (expected auto|claude|codex|cursor|kimi|opencode|windsurf|gemini|agents|all)"
                    );
                    return 2;
                }
            }
        }
        parsed
    };

    let verb = match (uninstall, dry_run) {
        (true, true) => "Would remove",
        (true, false) => "Removed",
        (false, true) => "Would configure",
        (false, false) => "Configured",
    };

    println!(
        "[grf setup] Binary: {bin_path}{}",
        if dry_run { " (dry-run)" } else { "" }
    );

    let mut errors = 0;
    for kind in clients {
        let paths = client_paths(&home, kind);
        let label = kind.label();
        if uninstall {
            if let Some(mcp) = &paths.mcp {
                let res = match mcp {
                    McpConfigKind::JsonMcpServers { path, .. } => {
                        remove_json_mcp(path, "mcpServers", dry_run)
                    }
                    McpConfigKind::JsonOpenCode { path } => remove_json_mcp(path, "mcp", dry_run),
                    McpConfigKind::CodexToml { path } => remove_codex_toml(path, dry_run),
                };
                match res {
                    Ok(true) => println!("  [OK] {label} MCP: {verb} {}", mcp_path(mcp).display()),
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("  [ERR] {label} MCP: {e}");
                        errors += 1;
                    }
                }
            }
            if let Some(skill) = &paths.skill {
                match uninstall_skill(skill, dry_run) {
                    Ok(true) => println!("  [OK] {label} Skill: {verb} {}", skill.display()),
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("  [ERR] {label} Skill: {e}");
                        errors += 1;
                    }
                }
            }
        } else {
            if mode.wants_mcp() {
                if let Some(mcp) = &paths.mcp {
                    let res = match mcp {
                        McpConfigKind::JsonMcpServers { path, include_type } => merge_json_mcp(
                            path,
                            "mcpServers",
                            mcp_entry_json(&bin_path, *include_type),
                            dry_run,
                        ),
                        McpConfigKind::JsonOpenCode { path } => merge_json_mcp(
                            path,
                            "mcp",
                            json!({ "type": "local", "command": [&bin_path, "mcp"], "enabled": true }),
                            dry_run,
                        ),
                        McpConfigKind::CodexToml { path } => {
                            merge_codex_toml(path, &bin_path, dry_run)
                        }
                    };
                    match res {
                        Ok(detail) => {
                            println!(
                                "  [OK] {label} MCP: {verb} {} — {detail}",
                                mcp_path(mcp).display()
                            );
                        }
                        Err(e) => {
                            eprintln!("  [ERR] {label} MCP: {e}");
                            errors += 1;
                        }
                    }
                }
            }
            if mode.wants_skill() {
                if let Some(skill) = &paths.skill {
                    match install_skill(skill, dry_run) {
                        Ok(detail) => println!(
                            "  [OK] {label} Skill: {verb} {} — {detail}",
                            skill.display()
                        ),
                        Err(e) => {
                            eprintln!("  [ERR] {label} Skill: {e}");
                            errors += 1;
                        }
                    }
                }
            }
        }
    }

    if !uninstall && !dry_run && errors == 0 {
        println!();
        println!("Ready immediately: CLI + Skill work right now in this session.");
        if mode.wants_mcp() {
            println!("MCP tools activate automatically on new or reloaded client sessions. Verify with `grf doctor --verify-handshake`.");
        }
    }

    if errors == 0 {
        0
    } else {
        1
    }
}

fn mcp_path(mcp: &McpConfigKind) -> &Path {
    match mcp {
        McpConfigKind::JsonMcpServers { path, .. }
        | McpConfigKind::JsonOpenCode { path }
        | McpConfigKind::CodexToml { path } => path,
    }
}

#[inline(never)]
fn run_project_setup(bin_path: &str, mode: SetupMode, dry_run: bool, uninstall: bool) -> i32 {
    let mcp_path = PathBuf::from(".mcp.json");
    let skill_path = PathBuf::from(".agents")
        .join("skills")
        .join("grf")
        .join("SKILL.md");
    let mut errors = 0;
    let verb = match (uninstall, dry_run) {
        (true, true) => "Would remove",
        (true, false) => "Removed",
        (false, true) => "Would configure",
        (false, false) => "Configured",
    };
    println!("[grf setup --project] Binary: {bin_path}");
    if uninstall {
        if mode.wants_mcp() {
            match remove_json_mcp(&mcp_path, "mcpServers", dry_run) {
                Ok(true) => println!("  [OK] Project MCP: {verb} {}", mcp_path.display()),
                Ok(false) => {}
                Err(e) => {
                    eprintln!("  [ERR] Project MCP: {e}");
                    errors += 1;
                }
            }
        }
        if mode.wants_skill() {
            match uninstall_skill(&skill_path, dry_run) {
                Ok(true) => println!("  [OK] Project Skill: {verb} {}", skill_path.display()),
                Ok(false) => {}
                Err(e) => {
                    eprintln!("  [ERR] Project Skill: {e}");
                    errors += 1;
                }
            }
        }
    } else {
        if mode.wants_mcp() {
            match merge_json_mcp(
                &mcp_path,
                "mcpServers",
                mcp_entry_json(bin_path, true),
                dry_run,
            ) {
                Ok(detail) => println!(
                    "  [OK] Project MCP: {verb} {} — {detail}",
                    mcp_path.display()
                ),
                Err(e) => {
                    eprintln!("  [ERR] Project MCP: {e}");
                    errors += 1;
                }
            }
        }
        if mode.wants_skill() {
            match install_skill(&skill_path, dry_run) {
                Ok(detail) => println!(
                    "  [OK] Project Skill: {verb} {} — {detail}",
                    skill_path.display()
                ),
                Err(e) => {
                    eprintln!("  [ERR] Project Skill: {e}");
                    errors += 1;
                }
            }
        }
    }
    if errors == 0 {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_toml_preserves_other_sections_and_comments() {
        let existing = "# user comment\nmodel = \"gpt-5\"\n\n[mcp_servers.other]\ncommand = \"other\"\n\n[mcp_servers.grf]\ncommand = \"/old/grf\"\nargs = [\"mcp\"]\n\n[profiles.dev]\nmodel = \"o3\"\n";
        let updated = upsert_codex_toml(existing, "/opt/bin/grf");
        assert!(updated.contains("# user comment"));
        assert!(updated.contains("[mcp_servers.other]\ncommand = \"other\""));
        assert!(updated.contains("[profiles.dev]\nmodel = \"o3\""));
        assert!(updated.contains("[mcp_servers.grf]\ncommand = \"/opt/bin/grf\"\nargs = [\"mcp\"]"));
        assert!(!updated.contains("/old/grf"));
        let removed = remove_codex_toml_section(&updated);
        assert!(!removed.contains("mcp_servers.grf"));
        assert!(removed.contains("[mcp_servers.other]"));
        assert!(removed.contains("[profiles.dev]"));
    }
}
