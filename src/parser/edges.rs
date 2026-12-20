use crate::ast::{ArrowHead, EdgeLine};
use crate::parser::text::decode_label;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedLink {
    pub line: EdgeLine,
    pub head_start: ArrowHead,
    pub head_end: ArrowHead,
    pub label: Option<String>,
    pub consumed: usize,
}

pub fn starts_link(s: &str) -> bool {
    let t = s.trim_start();
    if t.is_empty() {
        return false;
    }
    if t.starts_with("--") || t.starts_with("==") || t.starts_with("-.") || t.starts_with("~~~") {
        return true;
    }
    if t.starts_with("<-") || t.starts_with("<=") {
        return true;
    }
    if (t.starts_with("o-") || t.starts_with("x-") || t.starts_with("o=") || t.starts_with("x="))
        && t.len() >= 3
    {
        return true;
    }
    false
}

pub fn parse_link(s: &str) -> Option<ParsedLink> {
    let trimmed = s.trim_start();
    let lead_ws = s.len() - trimmed.len();
    if !starts_link(trimmed) {
        return None;
    }
    let mut pos = 0usize;
    let bytes = trimmed.as_bytes();

    let mut head_start = ArrowHead::None;
    if bytes[pos] == b'<' {
        head_start = ArrowHead::Arrow;
        pos += 1;
    } else if bytes[pos] == b'o' {
        head_start = ArrowHead::Circle;
        pos += 1;
    } else if bytes[pos] == b'x' {
        head_start = ArrowHead::Cross;
        pos += 1;
    }

    let rest = &trimmed[pos..];
    let (line, inline_label, mut after_body): (EdgeLine, Option<String>, usize) =
        if let Some(r) = rest.strip_prefix("~~~") {
            let n = r.bytes().take_while(|&b| b == b'~').count();
            (EdgeLine::Invisible, None, 3 + n)
        } else if rest.starts_with("-.") {
            parse_dotted_link(rest)
        } else if rest.starts_with("--") {
            parse_dash_link(rest)
        } else if rest.starts_with("==") {
            parse_equals_link(rest)
        } else {
            return None;
        };

    pos += after_body;
    let mut head_end = ArrowHead::None;
    let rem = &trimmed[pos..];
    if let Some(r) = rem.strip_prefix('>') {
        head_end = ArrowHead::Arrow;
        pos = trimmed.len() - r.len();
    } else if let Some(r) = rem.strip_prefix('o') {
        if head_start == ArrowHead::None || !r.starts_with('-') {
            head_end = ArrowHead::Circle;
            pos = trimmed.len() - r.len();
        }
    } else if let Some(r) = rem.strip_prefix('x') {
        if head_start == ArrowHead::None || !r.starts_with('-') {
            head_end = ArrowHead::Cross;
            pos = trimmed.len() - r.len();
        }
    }
    let _ = &mut after_body;

    let after_arrow = &trimmed[pos..];
    let ws_after = after_arrow.len() - after_arrow.trim_start().len();
    let pipe_candidate = after_arrow.trim_start();
    let mut label = inline_label;
    if let Some(pipe_rest) = pipe_candidate.strip_prefix('|') {
        if let Some(end) = pipe_rest.find('|') {
            label = Some(decode_label(&pipe_rest[..end]));
            pos += ws_after + 1 + end + 1;
        }
    }

    Some(ParsedLink {
        line,
        head_start,
        head_end,
        label,
        consumed: lead_ws + pos,
    })
}

fn parse_dash_link(s: &str) -> (EdgeLine, Option<String>, usize) {
    let dashes = s.bytes().take_while(|&b| b == b'-').count();
    if dashes == 2 {
        if let Some((text, used)) = scan_inline_text_link(&s[2..], "--") {
            return (EdgeLine::Solid, Some(decode_label(&text)), 2 + used);
        }
    }
    (EdgeLine::Solid, None, dashes)
}

fn parse_equals_link(s: &str) -> (EdgeLine, Option<String>, usize) {
    let eqs = s.bytes().take_while(|&b| b == b'=').count();
    if eqs == 2 {
        if let Some((text, used)) = scan_inline_text_link(&s[2..], "==") {
            return (EdgeLine::Thick, Some(decode_label(&text)), 2 + used);
        }
    }
    (EdgeLine::Thick, None, eqs)
}

fn parse_dotted_link(s: &str) -> (EdgeLine, Option<String>, usize) {
    if let Some((text, used)) = scan_inline_text_link(&s[2..], ".-") {
        return (EdgeLine::Dotted, Some(decode_label(&text)), 2 + used);
    }
    let mut i = 2;
    let bytes = s.as_bytes();
    while i < bytes.len() && (bytes[i] == b'.' || bytes[i] == b'-') {
        i += 1;
    }
    (EdgeLine::Dotted, None, i)
}

/// Scans ` text --> `, `--text-->`, or `--"text"-->` inline link syntax.
/// `s` starts right after the initial 2-char opener (`--`, `==`, `-.`).
/// `close_base` is `"--"`, `"=="`, or `".-"`.
fn scan_inline_text_link(s: &str, close_base: &str) -> Option<(String, usize)> {
    let trimmed_start = s.trim_start();
    if trimmed_start.is_empty() || trimmed_start.starts_with('|') || trimmed_start.starts_with('>')
    {
        return None;
    }
    if trimmed_start.starts_with('-')
        || trimmed_start.starts_with('=')
        || trimmed_start.starts_with('.')
    {
        return None;
    }
    let mut search_from = s.len() - trimmed_start.len();
    while let Some(rel) = s[search_from..].find(close_base) {
        let idx = search_from + rel;
        let before_ok = idx > 0;
        let after = &s[idx + close_base.len()..];
        let mut extra = 0;
        let sep_byte = if close_base == ".-" {
            b'.'
        } else {
            close_base.as_bytes()[0]
        };
        while extra < after.len() && after.as_bytes()[extra] == sep_byte {
            extra += 1;
        }
        let after_body = &after[extra..];
        let end_ok = after_body.is_empty()
            || after_body.starts_with('>')
            || after_body.starts_with('o')
            || after_body.starts_with('x')
            || after_body.starts_with(' ')
            || after_body.starts_with('\t')
            || after_body.starts_with('|');
        if before_ok && end_ok {
            let label = s[..idx].trim().to_string();
            return Some((label, idx + close_base.len() + extra));
        }
        search_from = idx + close_base.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_variants() {
        let l = parse_link(" --> B").unwrap();
        assert_eq!(
            (l.line, l.head_start, l.head_end),
            (EdgeLine::Solid, ArrowHead::None, ArrowHead::Arrow)
        );

        let l = parse_link("o--o B").unwrap();
        assert_eq!(
            (l.head_start, l.head_end),
            (ArrowHead::Circle, ArrowHead::Circle)
        );

        let l = parse_link("x--x|err| B").unwrap();
        assert_eq!(
            (l.head_start, l.head_end, l.label.as_deref()),
            (ArrowHead::Cross, ArrowHead::Cross, Some("err"))
        );

        let l = parse_link(" -- 批准通过 --> C").unwrap();
        assert_eq!(
            (l.line, l.head_end, l.label.as_deref()),
            (EdgeLine::Solid, ArrowHead::Arrow, Some("批准通过"))
        );

        let l = parse_link(" -. 重试 .-> D").unwrap();
        assert_eq!(
            (l.line, l.head_end, l.label.as_deref()),
            (EdgeLine::Dotted, ArrowHead::Arrow, Some("重试"))
        );

        let l = parse_link(" == fast ==> E").unwrap();
        assert_eq!(
            (l.line, l.head_end, l.label.as_deref()),
            (EdgeLine::Thick, ArrowHead::Arrow, Some("fast"))
        );

        let l = parse_link(" --- PlainNode").unwrap();
        assert_eq!(
            (l.line, l.head_end, l.label.as_deref()),
            (EdgeLine::Solid, ArrowHead::None, None)
        );
    }
}
