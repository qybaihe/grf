use crate::ast::NodeShape;

pub fn split_statements(input: &str) -> Vec<(usize, String)> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut line_no = 1usize;
    let mut stmt_line = 1usize;
    let mut chars = input.chars().peekable();
    let mut in_quote = false;
    let mut in_comment = false;
    let mut directive_depth = 0usize;
    let mut bracket_depth = 0usize;

    while let Some(ch) = chars.next() {
        if in_comment {
            if ch == '\n' {
                in_comment = false;
                flush_statement(&mut out, &mut buf, stmt_line);
                line_no += 1;
                stmt_line = line_no;
            }
            continue;
        }
        if directive_depth > 0 {
            buf.push(ch);
            if ch == '%' && chars.peek() == Some(&'%') {
                buf.push(chars.next().unwrap());
                directive_depth = 0;
            } else if ch == '\n' {
                line_no += 1;
            }
            continue;
        }
        if ch == '%' && chars.peek() == Some(&'%') && !in_quote {
            chars.next();
            if chars.peek() == Some(&'{') {
                if !buf.trim().is_empty() {
                    flush_statement(&mut out, &mut buf, stmt_line);
                }
                stmt_line = line_no;
                buf.push_str("%%{");
                chars.next();
                directive_depth = 1;
            } else {
                in_comment = true;
            }
            continue;
        }
        if ch == '"' {
            in_quote = !in_quote;
            buf.push(ch);
            continue;
        }
        if !in_quote {
            match ch {
                '[' | '(' | '{' => bracket_depth += 1,
                ']' | ')' | '}' => bracket_depth = bracket_depth.saturating_sub(1),
                _ => {}
            }
            if ch == '&' || ch == '#' {
                // Keep HTML/Mermaid entities such as `&gt;` or `#59;` intact in unquoted labels.
                let mut entity = String::new();
                let mut lookahead = chars.clone();
                let mut ok = false;
                for _ in 0..9 {
                    if let Some(&nc) = lookahead.peek() {
                        lookahead.next();
                        if nc == ';' {
                            ok = !entity.is_empty();
                            break;
                        } else if nc.is_ascii_alphanumeric() || nc == '#' {
                            entity.push(nc);
                        } else {
                            break;
                        }
                    }
                }
                if ok {
                    buf.push(ch);
                    buf.push_str(&entity);
                    buf.push(';');
                    for _ in 0..entity.len() + 1 {
                        chars.next();
                    }
                    continue;
                }
            }
            if ch == '\n' || ch == ';' || ch == '\r' {
                if bracket_depth > 0 {
                    if ch == '\r' {
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        buf.push('\n');
                        line_no += 1;
                        continue;
                    }
                    if ch == '\n' {
                        buf.push('\n');
                        line_no += 1;
                        continue;
                    }
                }
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                flush_statement(&mut out, &mut buf, stmt_line);
                if ch == '\n' || ch == '\r' {
                    line_no += 1;
                }
                stmt_line = line_no;
                continue;
            }
        }
        buf.push(ch);
    }
    flush_statement(&mut out, &mut buf, stmt_line);
    out
}

fn flush_statement(out: &mut Vec<(usize, String)>, buf: &mut String, line: usize) {
    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        out.push((line, trimmed.to_string()));
    }
    buf.clear();
}

pub type ParsedNodeToken = (String, Option<(NodeShape, String)>, usize);

/// Parses a node token such as `A["Hello<br/>world"]`, `B{Decision}`, `C([Go])`, or `BareId`.
/// Returns `Ok(Some((id, Option<(shape, label)>, bytes_consumed)))`, or `Err` when an
/// unquoted shape label swallows an arrow (typically from mismatched delimiters).
pub fn parse_node_token(input: &str) -> Result<Option<ParsedNodeToken>, String> {
    let s = input.trim_start();
    let lead_ws = input.len() - s.len();
    if s.is_empty() {
        return Ok(None);
    }
    let bytes = s.as_bytes();
    let mut id_end = 0usize;
    if bytes[0] == b'"' {
        let mut i = 1;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                i += 1;
                break;
            }
            i += 1;
        }
        let id = unquote(&s[..i]);
        let rest = &s[i..];
        if let Some((shape, label, used)) = parse_shape_suffix(rest)? {
            return Ok(Some((id, Some((shape, label)), lead_ws + i + used)));
        }
        return Ok(Some((id, None, lead_ws + i)));
    }
    while id_end < s.len() {
        let ch = s[id_end..].chars().next().unwrap();
        if ch.is_whitespace()
            || matches!(ch, '[' | '(' | '{' | '>' | '<' | '=' | '~' | '&' | '|')
            || ch == ':' && s[id_end..].starts_with(":::")
        {
            break;
        }
        if ch == '-' && (s[id_end..].starts_with("--") || s[id_end..].starts_with("-.")) {
            break;
        }
        if (ch == 'o' || ch == 'x')
            && (s[id_end + 1..].starts_with("--") || s[id_end + 1..].starts_with("-."))
        {
            break;
        }
        if ch == '.' && s[id_end..].starts_with(".-") {
            break;
        }
        id_end += ch.len_utf8();
    }
    if id_end == 0 {
        return Ok(None);
    }
    let id = s[..id_end].to_string();
    let after_id = &s[id_end..];
    let trimmed_after = after_id.trim_start();
    let ws = after_id.len() - trimmed_after.len();
    if let Some((shape, label, used)) = parse_shape_suffix(trimmed_after)? {
        Ok(Some((
            id,
            Some((shape, label)),
            lead_ws + id_end + ws + used,
        )))
    } else {
        Ok(Some((id, None, lead_ws + id_end)))
    }
}

fn parse_shape_suffix(s: &str) -> Result<Option<(NodeShape, String, usize)>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    let patterns: &[(&str, &str, NodeShape)] = &[
        ("(((", ")))", NodeShape::DoubleCircle),
        ("([", "])", NodeShape::Stadium),
        ("[[", "]]", NodeShape::Subroutine),
        ("[(", ")]", NodeShape::Cylinder),
        ("((", "))", NodeShape::Circle),
        ("{{", "}}", NodeShape::Hexagon),
        ("[/", "\\]", NodeShape::Trapezoid),
        ("[\\", "/]", NodeShape::TrapezoidAlt),
        ("[/", "/]", NodeShape::Parallelogram),
        ("[\\", "\\]", NodeShape::ParallelogramAlt),
        (">", "]", NodeShape::Asymmetric),
        ("[", "]", NodeShape::Rect),
        ("(", ")", NodeShape::Round),
        ("{", "}", NodeShape::Diamond),
    ];
    for (open, close, shape) in patterns {
        if let Some(rest) = s.strip_prefix(open) {
            if let Some(end) = find_closing_delimiter(rest, close) {
                let raw = &rest[..end];
                if !raw.trim_start().starts_with('"')
                    && ["-->", "<--", "-.->", "==>"]
                        .iter()
                        .any(|a| raw.contains(a))
                {
                    return Err(format!(
                        "unquoted {} label contains an arrow (check mismatched shape delimiters `{open}...{close}`)",
                        shape.as_str()
                    ));
                }
                let used = open.len() + end + close.len();
                return Ok(Some((*shape, decode_label(raw), used)));
            }
        }
    }
    Ok(None)
}

fn find_closing_delimiter(s: &str, close: &str) -> Option<usize> {
    if s.starts_with('"') {
        let mut i = 1;
        let bytes = s.as_bytes();
        while i < bytes.len() {
            if bytes[i] == b'"' {
                let after_quote = s[i + 1..].trim_start();
                if let Some(stripped) = after_quote.strip_prefix(close) {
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

pub fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].replace("\\\"", "\"").replace("\\n", "\n")
    } else {
        t.to_string()
    }
}

pub fn decode_label(raw: &str) -> String {
    let trimmed_raw = raw.trim();
    let was_quoted =
        trimmed_raw.len() >= 2 && trimmed_raw.starts_with('"') && trimmed_raw.ends_with('"');
    let unquoted_owned: String = if !was_quoted && trimmed_raw.contains('\n') {
        trimmed_raw
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        unquote(trimmed_raw)
    };
    let unquoted = unquoted_owned.as_str();
    let mut out = String::with_capacity(unquoted.len());
    let mut chars = unquoted.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tag = String::new();
            let mut is_tag = false;
            let mut lookahead = chars.clone();
            for _ in 0..128 {
                if let Some(&c) = lookahead.peek() {
                    if c == '\n' || c == '<' {
                        break;
                    }
                    tag.push(c);
                    lookahead.next();
                    if c == '>' {
                        is_tag = true;
                        break;
                    }
                }
            }
            if is_tag {
                let lower = tag[..tag.len() - 1].trim().to_ascii_lowercase();
                let lower_clean = lower.trim_end_matches('/').trim();
                if matches!(lower.as_str(), "br" | "br/" | "br /" | "/br") || lower_clean == "br" {
                    for _ in 0..tag.len() {
                        chars.next();
                    }
                    out.push('\n');
                    continue;
                }
                let tag_name = lower_clean
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '=')
                    .next()
                    .unwrap_or("");
                if matches!(
                    tag_name,
                    "a" | "i"
                        | "b"
                        | "em"
                        | "strong"
                        | "u"
                        | "s"
                        | "strike"
                        | "del"
                        | "sub"
                        | "sup"
                        | "code"
                        | "span"
                        | "font"
                        | "small"
                        | "div"
                        | "p"
                        | "mark"
                ) {
                    for _ in 0..tag.len() {
                        chars.next();
                    }
                    continue;
                }
            }
        }
        if ch == '&' || ch == '#' {
            let mut name = String::new();
            let mut lookahead = chars.clone();
            let mut consumed = 0usize;
            let mut found = None;
            for _ in 0..10 {
                let Some(&c) = lookahead.peek() else {
                    break;
                };
                lookahead.next();
                if c == ';' {
                    if !name.is_empty() {
                        let key = if ch == '#' {
                            format!("#{name}")
                        } else {
                            name.clone()
                        };
                        found = decode_entity(&key).map(|d| (d, consumed + 1));
                    }
                    break;
                } else if c.is_ascii_alphanumeric() || (ch == '&' && c == '#' && name.is_empty()) {
                    name.push(c);
                    consumed += 1;
                } else {
                    break;
                }
            }
            if let Some((decoded, skip)) = found {
                for _ in 0..skip {
                    chars.next();
                }
                match decoded {
                    DecodedEntity::Static(s) => out.push_str(s),
                    DecodedEntity::Char(c) => out.push(c),
                }
                continue;
            }
        }
        out.push(ch);
    }
    out
}

enum DecodedEntity {
    Static(&'static str),
    Char(char),
}

fn decode_entity(name: &str) -> Option<DecodedEntity> {
    use DecodedEntity::{Char, Static};
    let named = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" | "#39" => "'",
        "nbsp" | "#160" => " ",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "mdash" => "—",
        "ndash" => "–",
        "hellip" => "…",
        "rarr" => "→",
        "larr" => "←",
        "uarr" => "↑",
        "darr" => "↓",
        "hearts" => "♥",
        "spades" => "♠",
        "clubs" => "♣",
        "diams" => "♦",
        "check" => "✓",
        "cross" => "✗",
        _ => {
            let num = name.strip_prefix('#')?;
            let code = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                num.parse::<u32>().ok()?
            };
            return char::from_u32(code).map(Char);
        }
    };
    Some(Static(named))
}
