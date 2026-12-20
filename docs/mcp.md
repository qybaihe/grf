# grf MCP Server & Agent Setup

`grf` ships a built-in, zero-dependency synchronous stdio MCP (Model Context Protocol) server, an Agent Skill, and 1-shot client registration + live handshake diagnostics.

## 1-Shot Setup

### macOS / Linux

```sh
curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup
```

### Windows (PowerShell)

```powershell
$env:GRF_SETUP_ARGS="--setup"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex
```

### From crates.io / source

```sh
cargo install --locked grf
grf setup --all
grf doctor --verify-handshake
```

Or install only the Agent Skill:

```sh
npx skills add qybaihe/grf
```

## `grf setup`

```text
grf setup [--all | --skill | --mcp] [--client <name>] [--project] [--dry-run] [--uninstall]
```

- **Idempotent**: running `grf setup` repeatedly leaves unchanged files untouched.
- **Absolute binary path**: registers the canonicalized path of the running `grf` executable, so MCP clients do not depend on shell `PATH`.
- **Fail-safe backups**: before modifying an existing config file, `grf` saves `<file>.grf.bak` and merges only the `grf` key/section. Unrelated keys, comments, and TOML sections are preserved.
- **Embedded Skill**: writes the embedded `skills/grf/SKILL.md` so setup works identically from a standalone release binary or `cargo install`.

### Supported clients (`--client auto` default, or comma-separated list / `all`)

| Client | `--client` | MCP config | Skill path |
| --- | --- | --- | --- |
| Claude Code | `claude` | `~/.claude.json` (`mcpServers.grf`) | `~/.claude/skills/grf/SKILL.md` |
| Codex CLI | `codex` | `~/.codex/config.toml` (`[mcp_servers.grf]`) | `~/.codex/skills/grf/SKILL.md` |
| Cursor | `cursor` | `~/.cursor/mcp.json` (`mcpServers.grf`) | `~/.cursor/skills/grf/SKILL.md` |
| Kimi Code | `kimi` | `~/.kimi-code/mcp.json` (`mcpServers.grf`) | `~/.kimi-code/skills/grf/SKILL.md` |
| OpenCode | `opencode` | `~/.config/opencode/opencode.json` (`mcp.grf`) | `~/.config/opencode/skills/grf/SKILL.md` |
| Windsurf | `windsurf` | `~/.codeium/windsurf/mcp_config.json` | — (uses universal skill) |
| Gemini CLI | `gemini` | `~/.gemini/settings.json` (`mcpServers.grf`) | `~/.gemini/skills/grf/SKILL.md` |
| Universal Agent Skills | `agents` | — | `~/.agents/skills/grf/SKILL.md` |

`--project` writes repo-local `.mcp.json` and `.agents/skills/grf/SKILL.md` instead of user-level files.

## `grf doctor`

```text
grf doctor [--verify-handshake] [--json]
```

Checks:
1. Binary version and resolved executable path.
2. Embedded fonts (Liberation Sans + Noto Sans SC common-2500 CJK subset when `cjk-font` is enabled).
3. Core parse/layout/SVG/PNG + lint self-test across the 22 built-in themes.
4. MCP JSON-RPC schema self-test (4 tools).
5. Detected client MCP and Skill registrations.
6. With `--verify-handshake`: spawns `grf mcp` as a child process and performs a real stdio `initialize` + `notifications/initialized` + `tools/list` + sample `tools/call` (`grf_render`) + `resources/read` (`grf://skill/SKILL.md`) handshake.

## Manual MCP Client Configuration

If you prefer editing config manually:

### Claude Code / Cursor / Kimi Code / Gemini CLI / Windsurf

```json
{
  "mcpServers": {
    "grf": {
      "command": "/absolute/path/to/grf",
      "args": ["mcp"]
    }
  }
}
```

### Codex CLI (`~/.codex/config.toml`)

```toml
[mcp_servers.grf]
command = "/absolute/path/to/grf"
args = ["mcp"]
```

### OpenCode (`~/.config/opencode/opencode.json`)

```json
{
  "mcp": {
    "grf": {
      "type": "local",
      "command": ["/absolute/path/to/grf", "mcp"],
      "enabled": true
    }
  }
}
```

## Transport & Lifecycle

`grf mcp` speaks **JSON-RPC 2.0 over stdio using newline-delimited JSON** (standard MCP stdio framing: one UTF-8 JSON message per line, `\n`-terminated, no `Content-Length` headers).

Supported methods:
- `initialize` → returns `protocolVersion` (`2024-11-05` by default, also negotiates `2025-03-26`, `2025-06-18`, `2025-11-25`), `capabilities.tools`, `capabilities.resources`, `serverInfo`, and a concise `instructions` string teaching the high-aesthetic theme + lint/autofix workflow.
- `notifications/initialized` → accepted silently (no response).
- `ping` → returns `{}`.
- `tools/list` → returns the 4 tool schemas.
- `tools/call` → invokes a tool.
- `resources/list` / `resources/read` → exposes `grf://skill/SKILL.md` (`text/markdown`).

## Tool Schemas

### 1. `grf_render`

Render a Mermaid flowchart to SVG text or base64 PNG image content, with optional verified autofix and a lint summary.

| Argument | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `mermaid` | `string` | yes | — | Mermaid `flowchart`/`graph` source |
| `theme` | `string` | no | `"default"` (or diagram `%%{init}%%` theme) | Built-in theme name or alias. Recommended: `editorial`, `zinc-light`, `tokyo-night`, `github-dark`, `sketch`, `cjk-ink` |
| `format` | `"svg" \| "png_base64"` | no | `"svg"` | Output encoding |
| `scale` | `number` | no | `2.0` | PNG scale factor in `[0.25, 8.0]` |
| `autofix` | `boolean` | no | `false` | Apply verified semantics-preserving autofix before rendering |

Returns:
- For `svg`: `content[0]` is `{ "type": "text", "text": "<svg ...>" }`, `content[1]` is a JSON lint summary (`theme`, `applied_fixes`, `lint`).
- For `png_base64`: `content[0]` is `{ "type": "image", "mimeType": "image/png", "data": "<base64>" }`, `content[1]` is the JSON lint summary.
- `structuredContent` mirrors the summary object.

### 2. `grf_lint`

| Argument | Type | Required | Description |
| --- | --- | --- | --- |
| `mermaid` | `string` | yes | Mermaid `flowchart`/`graph` source |
| `theme` | `string` | no | Theme used for WCAG contrast checks |

Returns the full structured JSON lint report (`clean`, `summary` with `errors`/`warnings`/`infos`/`total_edge_crossings`/`bounds`, and `issues[]` with `rule`, `severity`, `location`, `fix` hints). Rules include `node_overlap`, `text_overflow`, `edge_crossing`, `edge_node_collision`, `edge_label_overlap`, `edge_cluster_title_collision`, `subgraph_overlap`, `aspect_ratio`, `awkward_line_break`, `disconnected_components`, `canvas_void`, `excessive_spacing`, `deep_chain_ranks`, and `low_contrast` (WCAG 2.x AA).

### 3. `grf_autofix`

| Argument | Type | Required | Description |
| --- | --- | --- | --- |
| `mermaid` | `string` | yes | Mermaid `flowchart`/`graph` source |
| `theme` | `string` | no | Built-in theme override |

Runs verified autofix with the built-in semantic guard (exact node IDs, normalized labels, directed edges, and no `~~~` invisible-edge gaming). Returns:

```json
{
  "changed": true,
  "semantics_preserved": true,
  "semantic_errors": [],
  "mermaid": "flowchart LR\n  ...",
  "applied": [{ "rule": "label_wrap", "description": "..." }],
  "before": { "clean": false, "summary": { "...": "..." } },
  "after": { "clean": true, "summary": { "...": "..." } }
}
```

### 4. `grf_themes`

No arguments. Returns all **22 canonical themes** grouped into the 4 families (`editorial_minimal`, `developer_ide`, `material_sketch`, `cjk`) with aliases, light/dark mode, crisp/hand-drawn style, English + Chinese descriptions, `wcag_aa` status, and exact contrast ratios (`node_text`, `edge_text`, `cluster_text`, `node_border`, `connector`).

## Recommended Agent Workflow

1. Browse `grf_themes` and pick an intentional theme (`editorial` for documentation, `sketch` for informal diagrams, `cjk-ink` for Chinese/CJK).
2. Run `grf_lint` on your draft Mermaid source.
3. Run `grf_autofix` until `after.summary.errors == 0` and `warnings == 0`. Never use `~~~` invisible edges to hide crossings.
4. Call `grf_render` with `autofix: true` for final SVG or PNG output.
