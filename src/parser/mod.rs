pub(crate) mod edges;
pub(crate) mod text;

use crate::ast::{Diagram, Direction, Edge, Node, StyleProps, Subgraph};
use crate::parser::edges::{parse_link, starts_link};
use crate::parser::text::{decode_label, parse_node_token, split_statements, unquote};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error on line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

struct Parser {
    diagram: Diagram,
    scope_stack: Vec<String>,
    header_seen: bool,
    explicit_nodes: std::collections::BTreeSet<String>,
    default_edge_style: StyleProps,
}

pub fn parse(input: &str) -> Result<Diagram, ParseError> {
    let statements = split_statements(input);
    let mut parser = Parser {
        diagram: Diagram::default(),
        scope_stack: Vec::new(),
        header_seen: false,
        explicit_nodes: std::collections::BTreeSet::new(),
        default_edge_style: StyleProps::default(),
    };

    for (line, stmt) in statements {
        if stmt.starts_with("%%{") {
            parser.parse_init(&stmt, line);
            continue;
        }
        if let Some(dir) = parse_header(&stmt) {
            parser.diagram.direction = dir;
            parser.header_seen = true;
            continue;
        }
        if !parser.header_seen {
            return Err(ParseError {
                line,
                message: format!(
                    "expected `flowchart <dir>` or `graph <dir>` header, found `{stmt}`"
                ),
            });
        }
        parser.parse_statement(&stmt, line)?;
    }

    if !parser.header_seen {
        return Err(ParseError {
            line: 1,
            message: "empty diagram: missing `flowchart` or `graph` header".to_string(),
        });
    }
    if !parser.scope_stack.is_empty() {
        parser.diagram.warnings.push(format!(
            "unclosed subgraph(s): {}",
            parser.scope_stack.join(", ")
        ));
    }

    // Remove implicit forward-referenced nodes that turned out to be subgraph IDs,
    // transferring any enclosing subgraph scope recorded when the bare ID was seen.
    let subgraph_ids: std::collections::BTreeSet<String> = parser
        .diagram
        .subgraphs
        .iter()
        .map(|s| s.id.clone())
        .collect();
    let mut scope_hints: Vec<(String, Option<String>)> = Vec::new();
    parser.diagram.nodes.retain(|n| {
        let is_implicit_sg = subgraph_ids.contains(&n.id) && !parser.explicit_nodes.contains(&n.id);
        if is_implicit_sg && n.parent.is_some() {
            scope_hints.push((n.id.clone(), n.parent.clone()));
        }
        !is_implicit_sg
    });
    for (sg_id, parent) in scope_hints {
        if parent.as_deref() == Some(sg_id.as_str()) {
            continue;
        }
        if let Some(sg) = parser.diagram.subgraphs.iter_mut().find(|s| s.id == sg_id) {
            if sg.parent.is_none() {
                sg.parent = parent;
            }
        }
    }

    if parser.default_edge_style != StyleProps::default() {
        for i in 0..parser.diagram.edges.len() {
            let entry = parser.diagram.edge_styles.entry(i).or_default();
            let mut merged = parser.default_edge_style.clone();
            merged.merge_from(entry);
            *entry = merged;
        }
    }

    // Apply `classDef default` baseline if present.
    if let Some(default_style) = parser.diagram.class_defs.get("default").cloned() {
        for node in &parser.diagram.nodes {
            let entry = parser
                .diagram
                .node_styles
                .entry(node.id.clone())
                .or_default();
            let mut merged = default_style.clone();
            merged.merge_from(entry);
            *entry = merged;
        }
    }

    Ok(parser.diagram)
}

fn parse_header(stmt: &str) -> Option<Direction> {
    let (kw, rest) = split_keyword(stmt)?;
    if kw != "flowchart" && kw != "graph" {
        return None;
    }
    let token = rest.split_whitespace().next().unwrap_or("TB");
    Some(Direction::parse(token).unwrap_or(Direction::TB))
}

fn split_keyword(stmt: &str) -> Option<(&str, &str)> {
    let idx = stmt.find(char::is_whitespace).unwrap_or(stmt.len());
    let kw = &stmt[..idx];
    let rest = stmt[idx..].trim_start();
    Some((kw, rest))
}

impl Parser {
    fn current_scope(&self) -> Option<String> {
        self.scope_stack.last().cloned()
    }

    fn ensure_node(&mut self, id: &str, shape_label: Option<(crate::ast::NodeShape, String)>) {
        let parent = self.current_scope();
        let explicit = shape_label.is_some();
        if explicit {
            self.explicit_nodes.insert(id.to_string());
        }
        if let Some(existing) = self.diagram.nodes.iter_mut().find(|n| n.id == id) {
            if let Some((shape, label)) = shape_label {
                existing.shape = shape;
                existing.label = label;
                // Mermaid assigns an implicitly forward-referenced node to the scope
                // where it first receives an explicit shape/label definition.
                existing.parent = parent;
            } else if existing.parent.is_none() && parent.is_some() {
                existing.parent = parent;
            }
            return;
        }
        let (shape, label) = shape_label.unwrap_or((crate::ast::NodeShape::Rect, id.to_string()));
        self.diagram.nodes.push(Node {
            id: id.to_string(),
            label,
            shape,
            parent,
        });
    }

    fn parse_statement(&mut self, stmt: &str, line: usize) -> Result<(), ParseError> {
        let (kw, rest) = split_keyword(stmt).unwrap_or((stmt, ""));
        match kw {
            "subgraph" => {
                self.parse_subgraph(rest);
                return Ok(());
            }
            "end" => {
                if self.scope_stack.pop().is_none() {
                    self.diagram
                        .warnings
                        .push(format!("line {line}: unmatched `end`"));
                }
                return Ok(());
            }
            "direction" => {
                let dir_token = rest.split_whitespace().next().unwrap_or("");
                if let Some(dir) = Direction::parse(dir_token) {
                    if let Some(sg_id) = self.scope_stack.last() {
                        if let Some(sg) = self.diagram.subgraphs.iter_mut().find(|s| &s.id == sg_id)
                        {
                            sg.direction = Some(dir);
                        }
                    } else {
                        self.diagram.direction = dir;
                    }
                } else {
                    self.diagram
                        .warnings
                        .push(format!("line {line}: unknown direction `{dir_token}`"));
                }
                return Ok(());
            }
            "classDef" => {
                self.parse_class_def(rest, line);
                return Ok(());
            }
            "class" => {
                self.parse_class_assign(rest, line);
                return Ok(());
            }
            "style" => {
                self.parse_style(rest, line);
                return Ok(());
            }
            "linkStyle" => {
                self.parse_link_style(rest, line);
                return Ok(());
            }
            "click" | "accTitle" | "accDescr" => return Ok(()),
            _ => {}
        }
        if stmt.starts_with("accDescr:") || stmt.starts_with("accTitle:") {
            return Ok(());
        }
        self.parse_chain(stmt, line)
    }

    fn parse_subgraph(&mut self, rest: &str) {
        let parent = self.current_scope();
        let (id, title) = parse_subgraph_header(rest);
        if let Some(existing) = self.diagram.subgraphs.iter_mut().find(|s| s.id == id) {
            existing.title = title;
            if existing.parent.is_none() {
                existing.parent = parent;
            }
        } else {
            self.diagram.subgraphs.push(Subgraph {
                id: id.clone(),
                title,
                parent,
                direction: None,
            });
        }
        self.scope_stack.push(id);
    }

    fn parse_chain(&mut self, stmt: &str, line: usize) -> Result<(), ParseError> {
        let mut remaining = stmt;
        let mut lhs = self.parse_endpoint_group(&mut remaining, line)?;
        if lhs.is_empty() {
            return Err(ParseError {
                line,
                message: format!("could not parse statement `{stmt}`"),
            });
        }
        if remaining.trim().is_empty() {
            return Ok(());
        }
        while starts_link(remaining) {
            let link = parse_link(remaining).ok_or_else(|| ParseError {
                line,
                message: format!("invalid link in `{stmt}`"),
            })?;
            remaining = &remaining[link.consumed..];
            let rhs = self.parse_endpoint_group(&mut remaining, line)?;
            if rhs.is_empty() {
                return Err(ParseError {
                    line,
                    message: format!("missing target node after link in `{stmt}`"),
                });
            }
            for from in &lhs {
                for to in &rhs {
                    let id = self.diagram.edges.len();
                    self.diagram.edges.push(Edge {
                        id,
                        from: from.clone(),
                        to: to.clone(),
                        line: link.line,
                        head_start: link.head_start,
                        head_end: link.head_end,
                        label: link.label.clone(),
                    });
                }
            }
            lhs = rhs;
        }
        if !remaining.trim().is_empty() {
            return Err(ParseError {
                line,
                message: format!(
                    "unexpected trailing syntax `{}` in `{stmt}`",
                    remaining.trim()
                ),
            });
        }
        Ok(())
    }

    fn parse_endpoint_group(
        &mut self,
        remaining: &mut &str,
        line: usize,
    ) -> Result<Vec<String>, ParseError> {
        let mut ids = Vec::new();
        loop {
            let (id, shape_label, used) = parse_node_token(remaining)
                .map_err(|message| ParseError { line, message })?
                .ok_or_else(|| ParseError {
                    line,
                    message: format!("expected node identifier near `{remaining}`"),
                })?;
            if !self.diagram.is_subgraph(&id) {
                self.ensure_node(&id, shape_label);
            }
            *remaining = &remaining[used..];
            let after_node = remaining.trim_start();
            if let Some(class_rest) = after_node.strip_prefix(":::") {
                let cls_len = class_rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                    .map(char::len_utf8)
                    .sum::<usize>();
                if cls_len > 0 {
                    let cls = &class_rest[..cls_len];
                    let key = if self.diagram.is_subgraph(&id) {
                        format!("subgraph:{id}")
                    } else {
                        id.clone()
                    };
                    let entry = self.diagram.node_classes.entry(key).or_default();
                    if !entry.iter().any(|c| c == cls) {
                        entry.push(cls.to_string());
                    }
                    *remaining = &class_rest[cls_len..];
                }
            }
            ids.push(id);
            let trimmed = remaining.trim_start();
            if trimmed.starts_with('&') {
                let ws = remaining.len() - trimmed.len();
                *remaining = &remaining[ws + 1..];
            } else {
                break;
            }
        }
        Ok(ids)
    }

    fn parse_class_def(&mut self, rest: &str, line: usize) {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let name = parts.next().unwrap_or("").trim();
        let css = parts.next().unwrap_or("").trim();
        if name.is_empty() || css.is_empty() {
            self.diagram
                .warnings
                .push(format!("line {line}: malformed classDef"));
            return;
        }
        let entry = self.diagram.class_defs.entry(name.to_string()).or_default();
        entry.merge_from(&StyleProps::parse_css(css));
    }

    fn parse_class_assign(&mut self, rest: &str, line: usize) {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let targets = parts.next().unwrap_or("");
        let classes = parts.next().unwrap_or("");
        if targets.is_empty() || classes.is_empty() {
            self.diagram
                .warnings
                .push(format!("line {line}: malformed class statement"));
            return;
        }
        let class_list: Vec<String> = classes
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        for target in targets.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let key = if self.diagram.is_subgraph(target) {
                format!("subgraph:{target}")
            } else {
                self.ensure_node(target, None);
                target.to_string()
            };
            let entry = self.diagram.node_classes.entry(key).or_default();
            for cls in &class_list {
                if !entry.contains(cls) {
                    entry.push(cls.clone());
                }
            }
        }
    }

    fn parse_style(&mut self, rest: &str, line: usize) {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let target = parts.next().unwrap_or("").trim();
        let css = parts.next().unwrap_or("").trim();
        if target.is_empty() || css.is_empty() {
            self.diagram
                .warnings
                .push(format!("line {line}: malformed style statement"));
            return;
        }
        let key = if self.diagram.is_subgraph(target) {
            format!("subgraph:{target}")
        } else {
            self.ensure_node(target, None);
            target.to_string()
        };
        let entry = self.diagram.node_styles.entry(key).or_default();
        entry.merge_from(&StyleProps::parse_css(css));
    }

    fn parse_link_style(&mut self, rest: &str, line: usize) {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let indices = parts.next().unwrap_or("").trim();
        let css = parts.next().unwrap_or("").trim();
        if indices.is_empty() || css.is_empty() {
            self.diagram
                .warnings
                .push(format!("line {line}: malformed linkStyle statement"));
            return;
        }
        let props = StyleProps::parse_css(css);
        if indices.eq_ignore_ascii_case("default") {
            self.default_edge_style.merge_from(&props);
            return;
        }
        for tok in indices.split(',').map(str::trim) {
            if let Ok(idx) = tok.parse::<usize>() {
                self.diagram
                    .edge_styles
                    .entry(idx)
                    .or_default()
                    .merge_from(&props);
            }
        }
    }

    fn parse_init(&mut self, stmt: &str, line: usize) {
        let Some(start) = stmt.find("{") else {
            return;
        };
        let Some(end) = stmt.rfind('}') else {
            return;
        };
        if end <= start {
            return;
        }
        let raw = &stmt[start..=end];
        if let Some(val) = parse_json_value(raw) {
            self.apply_init_value(&val);
        } else {
            let normalized = lenient_json(raw);
            if let Some(val) = parse_json_value(&normalized) {
                self.apply_init_value(&val);
            } else {
                self.diagram
                    .warnings
                    .push(format!("line {line}: could not parse %%{{init}} JSON"));
            }
        }
    }

    fn apply_init_value(&mut self, val: &serde_json::Value) {
        let cfg = val.get("init").unwrap_or(val);
        if let Some(name) = cfg.get("theme").and_then(|v| v.as_str()) {
            let name = name.trim();
            if !name.is_empty() {
                self.diagram.config.theme = Some(name.to_string());
            }
        }
        if let Some(tv) = cfg.get("themeVariables") {
            crate::theme::collect_scalar_vars(tv, &mut self.diagram.config.theme_variables);
        }
        if let Some(grf_ext) = cfg.get("grf") {
            crate::theme::collect_scalar_vars(grf_ext, &mut self.diagram.config.theme_variables);
        }
        if let Some(fc) = cfg.get("flowchart") {
            if let Some(v) = fc.get("nodeSpacing").and_then(|v| v.as_f64()) {
                if v > 0.0 {
                    self.diagram.config.node_spacing = v;
                }
            }
            if let Some(v) = fc.get("rankSpacing").and_then(|v| v.as_f64()) {
                if v > 0.0 {
                    self.diagram.config.rank_spacing = v;
                }
            }
            if let Some(v) = fc.get("curve").and_then(|v| v.as_str()) {
                self.diagram.config.curve = v.to_ascii_lowercase();
            }
            if let Some(v) = fc.get("padding").and_then(|v| v.as_f64()) {
                if v > 0.0 {
                    self.diagram.config.padding = v;
                }
            }
            if let Some(v) = fc.get("diagramPadding").and_then(|v| v.as_f64()) {
                if v >= 0.0 {
                    self.diagram.config.diagram_padding = v;
                }
            }
        }
        if let Some(tv) = cfg.get("themeVariables") {
            if let Some(fs) = tv.get("fontSize") {
                let parsed = fs.as_f64().or_else(|| {
                    fs.as_str()
                        .and_then(|s| crate::geom::parse_decimal(s.trim_end_matches("px")))
                });
                if let Some(size) = parsed {
                    if size > 4.0 {
                        self.diagram.config.font_size = size;
                    }
                }
            }
        }
    }
}

pub(crate) fn parse_json_value(raw: &str) -> Option<serde_json::Value> {
    let mut p = JsonReader {
        s: raw,
        pos: 0,
        depth: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.pos == p.s.len() {
        Some(v)
    } else {
        None
    }
}

struct JsonReader<'a> {
    s: &'a str,
    pos: usize,
    depth: usize,
}

impl<'a> JsonReader<'a> {
    fn ws(&mut self) {
        while let Some(b) = self.s.as_bytes().get(self.pos) {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn value(&mut self) -> Option<serde_json::Value> {
        use serde_json::Value;
        self.ws();
        if self.depth > 32 {
            return None;
        }
        let b = *self.s.as_bytes().get(self.pos)?;
        match b {
            b'{' => {
                self.depth += 1;
                self.pos += 1;
                let mut map = serde_json::Map::new();
                self.ws();
                if self.s.as_bytes().get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    self.depth -= 1;
                    return Some(Value::Object(map));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.ws();
                    if self.s.as_bytes().get(self.pos) != Some(&b':') {
                        return None;
                    }
                    self.pos += 1;
                    let val = self.value()?;
                    map.insert(key, val);
                    self.ws();
                    match self.s.as_bytes().get(self.pos) {
                        Some(&b',') => self.pos += 1,
                        Some(&b'}') => {
                            self.pos += 1;
                            self.depth -= 1;
                            return Some(Value::Object(map));
                        }
                        _ => return None,
                    }
                }
            }
            b'[' => {
                self.depth += 1;
                self.pos += 1;
                let mut arr = Vec::new();
                self.ws();
                if self.s.as_bytes().get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    self.depth -= 1;
                    return Some(Value::Array(arr));
                }
                loop {
                    arr.push(self.value()?);
                    self.ws();
                    match self.s.as_bytes().get(self.pos) {
                        Some(&b',') => self.pos += 1,
                        Some(&b']') => {
                            self.pos += 1;
                            self.depth -= 1;
                            return Some(Value::Array(arr));
                        }
                        _ => return None,
                    }
                }
            }
            b'"' => Some(Value::String(self.string()?)),
            b't' if self.s[self.pos..].starts_with("true") => {
                self.pos += 4;
                Some(Value::Bool(true))
            }
            b'f' if self.s[self.pos..].starts_with("false") => {
                self.pos += 5;
                Some(Value::Bool(false))
            }
            b'n' if self.s[self.pos..].starts_with("null") => {
                self.pos += 4;
                Some(Value::Null)
            }
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.s.as_bytes().get(self.pos) != Some(&b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.s.len() {
            let ch = self.s[self.pos..].chars().next()?;
            self.pos += ch.len_utf8();
            match ch {
                '"' => return Some(out),
                '\\' => {
                    let esc = self.s[self.pos..].chars().next()?;
                    self.pos += esc.len_utf8();
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{08}'),
                        'f' => out.push('\u{0c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let hex = self.s.get(self.pos..self.pos + 4)?;
                            let cp = u32::from_str_radix(hex, 16).ok()?;
                            self.pos += 4;
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        _ => return None,
                    }
                }
                c => out.push(c),
            }
        }
        None
    }

    fn number(&mut self) -> Option<serde_json::Value> {
        let start = self.pos;
        let bytes = self.s.as_bytes();
        let mut is_float = false;
        if bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while let Some(&b) = bytes.get(self.pos) {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else if b == b'.' || b == b'e' || b == b'E' || b == b'+' || b == b'-' {
                is_float = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        let tok = &self.s[start..self.pos];
        if !is_float {
            if let Ok(i) = tok.parse::<i64>() {
                return Some(serde_json::Value::from(i));
            }
            if let Ok(u) = tok.parse::<u64>() {
                return Some(serde_json::Value::from(u));
            }
        }
        let v = crate::geom::parse_decimal(tok)?;
        serde_json::Number::from_f64(v).map(serde_json::Value::Number)
    }
}

fn lenient_json(raw: &str) -> String {
    // Convert single-quoted strings and unquoted object keys into valid JSON.
    let mut out = String::with_capacity(raw.len() + 16);
    let mut chars = raw.chars().peekable();
    let mut in_double = false;
    let mut expect_key = false;
    while let Some(ch) = chars.next() {
        if in_double {
            out.push(ch);
            if ch == '"' {
                in_double = false;
            } else if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            continue;
        }
        match ch {
            '"' => {
                in_double = true;
                expect_key = false;
                out.push(ch);
            }
            '\'' => {
                let mut s = String::new();
                while let Some(&c) = chars.peek() {
                    chars.next();
                    if c == '\'' {
                        break;
                    }
                    s.push(c);
                }
                out.push('"');
                out.push_str(&s.replace('"', "\\\""));
                out.push('"');
                expect_key = false;
            }
            '{' => {
                expect_key = true;
                out.push(ch);
            }
            '}' | ',' | ':' | ' ' | '\n' | '\r' | '\t' => {
                if ch == ',' {
                    expect_key = true;
                }
                out.push(ch);
            }
            c if expect_key && (c.is_ascii_alphabetic() || c == '_') => {
                let mut key = String::from(c);
                while let Some(&nc) = chars.peek() {
                    if nc.is_ascii_alphanumeric() || nc == '_' || nc == '-' {
                        key.push(nc);
                        chars.next();
                    } else {
                        break;
                    }
                }
                out.push('"');
                out.push_str(&key);
                out.push('"');
                expect_key = false;
            }
            _ => out.push(ch),
        }
    }
    out
}

fn parse_subgraph_header(rest: &str) -> (String, String) {
    let s = rest.trim();
    if s.is_empty() {
        return ("subgraph".to_string(), "subgraph".to_string());
    }
    if s.starts_with('"') {
        let title = decode_label(s);
        return (title.clone(), title);
    }
    if let Ok(Some((id, shape_label, _))) = parse_node_token(s) {
        if let Some((_, label)) = shape_label {
            return (id, label);
        }
        if s[id.len()..].trim().is_empty() {
            return (id.clone(), unquote(&id));
        }
    }
    // `subgraph My Cluster Title` without bracket: Mermaid treats entire text as id+title.
    let title = decode_label(s);
    (title.clone(), title)
}
