use crate::geom::Size;
use std::fmt;
use std::sync::{Arc, OnceLock};

const LATIN_FONT_ZLIB: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Regular.ttf.zlib");
const LATIN_FONT_LEN: usize = 73_508;
#[cfg(feature = "cjk-font")]
const CJK_FONT_ZLIB: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Common2500.ttf.zlib");
#[cfg(feature = "cjk-font")]
const CJK_FONT_LEN: usize = 811_520;

static LATIN_FONT_DATA: OnceLock<Arc<Vec<u8>>> = OnceLock::new();
#[cfg(feature = "cjk-font")]
static CJK_FONT_DATA: OnceLock<Arc<Vec<u8>>> = OnceLock::new();

fn embedded_font_data(
    compressed: &[u8],
    raw_len: usize,
    cache: &'static OnceLock<Arc<Vec<u8>>>,
) -> Arc<Vec<u8>> {
    cache
        .get_or_init(|| {
            let mut decoder = fdeflate::Decompressor::new();
            let mut bytes = vec![0u8; raw_len];
            let (_, produced) = decoder
                .read(compressed, &mut bytes, 0, true)
                .expect("embedded font zlib stream must be valid");
            assert_eq!(produced, raw_len, "embedded font length mismatch");
            Arc::new(bytes)
        })
        .clone()
}

#[derive(Debug, Clone)]
pub struct FontError(pub String);

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "font error: {}", self.0)
    }
}

impl std::error::Error for FontError {}

#[derive(Clone)]
struct FontFace {
    data: Arc<Vec<u8>>,
    index: u32,
}

/// Deterministic font collection used identically on native and WASM targets.
///
/// Resolution order:
/// 1. User-supplied fonts (in registration order, optional)
/// 2. Bundled Liberation Sans (Latin, Greek, Cyrillic, arrows, math)
/// 3. Bundled Noto Sans SC common-2500 subset (when `cjk-font` feature is enabled)
/// 4. Deterministic East Asian Width advance fallback for uncovered glyphs
#[derive(Clone)]
pub struct FontSet {
    faces: Vec<FontFace>,
    line_height_ratio: f64,
}

#[inline(never)]
fn parse_face(data: &[u8], index: u32) -> Option<ttf_parser::Face<'_>> {
    ttf_parser::Face::parse(data, index).ok()
}

impl Default for FontSet {
    fn default() -> Self {
        Self::embedded()
    }
}

impl FontSet {
    pub fn embedded() -> Self {
        let mut set = Self {
            faces: Vec::new(),
            line_height_ratio: 1.3,
        };
        let _ = set.add_font_arc(embedded_font_data(
            LATIN_FONT_ZLIB,
            LATIN_FONT_LEN,
            &LATIN_FONT_DATA,
        ));
        #[cfg(feature = "cjk-font")]
        let _ = set.add_font_arc(embedded_font_data(
            CJK_FONT_ZLIB,
            CJK_FONT_LEN,
            &CJK_FONT_DATA,
        ));
        set
    }

    /// Creates an empty font set that relies purely on deterministic East Asian
    /// Width metrics (useful for size-constrained WASM builds).
    pub fn empty() -> Self {
        Self {
            faces: Vec::new(),
            line_height_ratio: 1.3,
        }
    }

    /// Returns a copy of this font set using the given line-height multiplier
    /// (default `1.3`; CJK editorial themes use `1.5`–`1.6`).
    pub fn with_line_height(mut self, ratio: f64) -> Self {
        if ratio.is_finite() {
            self.line_height_ratio = ratio.clamp(1.0, 3.0);
        }
        self
    }

    pub fn line_height_ratio(&self) -> f64 {
        self.line_height_ratio
    }

    /// Loads a `.ttf`, `.otf`, or `.ttc` font and prepends it to the fallback chain.
    pub fn add_font_bytes(&mut self, bytes: &[u8]) -> Result<usize, FontError> {
        self.add_font_arc(Arc::new(bytes.to_vec()))
    }

    fn add_font_arc(&mut self, data: Arc<Vec<u8>>) -> Result<usize, FontError> {
        let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
        let mut added = 0;
        let mut loaded = Vec::new();
        for index in 0..count {
            if ttf_parser::Face::parse(&data, index).is_ok() {
                loaded.push(FontFace {
                    data: data.clone(),
                    index,
                });
                added += 1;
            }
        }
        if added == 0 {
            return Err(FontError(
                "no valid TrueType/OpenType faces found".to_string(),
            ));
        }
        self.faces.splice(0..0, loaded);
        Ok(added)
    }

    pub fn with_font_bytes(mut self, bytes: &[u8]) -> Result<Self, FontError> {
        self.add_font_bytes(bytes)?;
        Ok(self)
    }

    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    fn with_parsed_face<R>(
        &self,
        idx: usize,
        f: impl FnOnce(&ttf_parser::Face<'_>) -> R,
    ) -> Option<R> {
        let face = self.faces.get(idx)?;
        let parsed = parse_face(&face.data, face.index)?;
        Some(f(&parsed))
    }

    pub(crate) fn glyph_for(&self, ch: char) -> Option<(usize, ttf_parser::GlyphId, f64)> {
        for (idx, _) in self.faces.iter().enumerate() {
            let found = self.with_parsed_face(idx, |face| {
                let gid = face.glyph_index(ch)?;
                let upm = face.units_per_em() as f64;
                let adv = face.glyph_hor_advance(gid).unwrap_or(0) as f64 / upm;
                Some((gid, adv))
            });
            if let Some((gid, adv)) = found.flatten() {
                if adv > 0.0 || is_zero_width(ch) {
                    return Some((idx, gid, adv));
                }
            }
        }
        None
    }

    pub(crate) fn kerning_em(
        &self,
        face_idx: usize,
        left: ttf_parser::GlyphId,
        right: ttf_parser::GlyphId,
    ) -> f64 {
        self.with_parsed_face(face_idx, |face| {
            let upm = face.units_per_em() as f64;
            let mut kern = 0.0;
            if let Some(kern_table) = face.tables().kern {
                for sub in kern_table.subtables {
                    if sub.horizontal && !sub.variable {
                        if let Some(val) = sub.glyphs_kerning(left, right) {
                            kern += val as f64 / upm;
                        }
                    }
                }
            }
            kern
        })
        .unwrap_or(0.0)
    }

    pub(crate) fn outline_glyph<R>(
        &self,
        face_idx: usize,
        gid: ttf_parser::GlyphId,
        f: impl FnOnce(&ttf_parser::Face<'_>, ttf_parser::GlyphId, f64) -> R,
    ) -> Option<R> {
        self.with_parsed_face(face_idx, |face| {
            let scale = 1.0 / face.units_per_em() as f64;
            f(face, gid, scale)
        })
    }

    /// Returns true if any loaded font face contains an outline glyph for `ch`.
    pub fn has_glyph(&self, ch: char) -> bool {
        self.glyph_for(ch).is_some()
    }

    pub fn glyph_advance_em(&self, ch: char) -> f64 {
        if is_zero_width(ch) {
            return 0.0;
        }
        if let Some((_, _, adv)) = self.glyph_for(ch) {
            return adv;
        }
        fallback_advance_em(ch)
    }

    pub fn measure_str(&self, text: &str, font_size: f64) -> f64 {
        let mut width = 0.0;
        let mut prev: Option<(usize, ttf_parser::GlyphId)> = None;
        for ch in text.chars() {
            if ch == '\t' {
                width += 4.0 * self.glyph_advance_em(' ') * font_size;
                prev = None;
                continue;
            }
            if let Some((idx, gid, adv)) = self.glyph_for(ch) {
                if let Some((pidx, pgid)) = prev {
                    if pidx == idx {
                        width += self.kerning_em(idx, pgid, gid) * font_size;
                    }
                }
                width += adv * font_size;
                prev = Some((idx, gid));
            } else {
                width += fallback_advance_em(ch) * font_size;
                prev = None;
            }
        }
        width
    }

    pub fn layout_text(&self, text: &str, font_size: f64, max_width: f64) -> TextLayout {
        let line_height = (font_size * self.line_height_ratio * 100.0).round() / 100.0;
        // Keep the historical 1.0em baseline at the default 1.3x line height, and shift
        // half of any extra leading below the baseline so CJK + Latin stay optically centered.
        let baseline_ratio = (1.0 + (self.line_height_ratio - 1.3) * 0.5).max(0.88);
        let baseline = (font_size * baseline_ratio * 100.0).round() / 100.0;
        let paragraphs: Vec<&str> = text.split('\n').collect();
        let mut raw_lines = Vec::new();
        for para in paragraphs {
            if max_width > 0.0 && self.measure_str(para, font_size) > max_width {
                raw_lines.extend(self.wrap_paragraph(para, font_size, max_width));
            } else {
                raw_lines.push(para.trim_end().to_string());
            }
        }
        if raw_lines.is_empty() {
            raw_lines.push(String::new());
        }
        let mut lines = Vec::with_capacity(raw_lines.len());
        let mut max_w: f64 = 0.0;
        for (i, line) in raw_lines.into_iter().enumerate() {
            let w = self.measure_str(&line, font_size);
            max_w = max_w.max(w);
            lines.push(MeasuredLine {
                text: line,
                width: w,
                top_y: i as f64 * line_height,
                baseline_y: i as f64 * line_height + baseline,
            });
        }
        let height = line_height * lines.len() as f64;
        TextLayout {
            lines,
            width: max_w,
            height,
            font_size,
            line_height,
        }
    }

    fn wrap_paragraph(&self, para: &str, font_size: f64, max_width: f64) -> Vec<String> {
        let tokens = tokenize_for_wrap(para);
        let mut lines = Vec::new();
        let mut current = String::new();
        let mut current_w = 0.0;

        let space_w = self.glyph_advance_em(' ') * font_size;
        let mut idx = 0;
        while idx < tokens.len() {
            let tok = &tokens[idx];
            if tok.kind == TokenKind::Space {
                if current.is_empty() {
                    idx += 1;
                    continue;
                }
                // Peek next visible token: break at space if it would overflow.
                let next_tok = tokens[idx + 1..]
                    .iter()
                    .find(|t| t.kind != TokenKind::Space);
                if let Some(next) = next_tok {
                    let next_w = self.measure_str(next.text, font_size);
                    if current_w + space_w + next_w > max_width && current_w > 0.0 {
                        lines.push(current.trim_end().to_string());
                        current.clear();
                        current_w = 0.0;
                    } else {
                        current.push(' ');
                        current_w = self.measure_str(&current, font_size);
                    }
                }
                idx += 1;
                continue;
            }

            let tok_w = self.measure_str(tok.text, font_size);
            if current_w + tok_w > max_width && current_w > 0.0 {
                // Kinsoku: avoid starting a line with closing punctuation.
                if tok.no_line_start {
                    current.push_str(tok.text);
                    current_w += tok_w;
                    idx += 1;
                    continue;
                }
                // Kinsoku: avoid ending a line with opening punctuation.
                if current.chars().last().map(is_no_line_end).unwrap_or(false) {
                    let opener = current.pop().unwrap();
                    lines.push(current.trim_end().to_string());
                    current = opener.to_string();
                    current_w = self.measure_str(&current, font_size);
                } else {
                    lines.push(current.trim_end().to_string());
                    current.clear();
                    current_w = 0.0;
                }
            }

            if tok_w > max_width && tok.kind != TokenKind::Space && current_w == 0.0 {
                for ch in tok.text.chars() {
                    let cw = self.glyph_advance_em(ch) * font_size;
                    if current_w + cw > max_width && !current.is_empty() {
                        lines.push(current);
                        current = String::new();
                        current_w = 0.0;
                    }
                    current.push(ch);
                    current_w += cw;
                }
            } else {
                current.push_str(tok.text);
                current_w = self.measure_str(&current, font_size);
            }
            idx += 1;
        }
        if !current.trim().is_empty() || lines.is_empty() {
            lines.push(current.trim_end().to_string());
        }
        lines
    }
}

#[derive(Debug, Clone)]
pub struct MeasuredLine {
    pub text: String,
    pub width: f64,
    pub top_y: f64,
    pub baseline_y: f64,
}

#[derive(Debug, Clone)]
pub struct TextLayout {
    pub lines: Vec<MeasuredLine>,
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
    pub line_height: f64,
}

impl TextLayout {
    pub fn size(&self) -> Size {
        Size {
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum TokenKind {
    Space,
    Word,
    Cjk,
}

struct WrapToken<'a> {
    text: &'a str,
    kind: TokenKind,
    no_line_start: bool,
}

// Sorted UTF-8 packed compounds (each Han ideograph is exactly 3 bytes) used for
// deterministic maximal-munch word-aware CJK line breaking without external crates.
const CJK_TRIGRAMS: &str = "初始化单细胞基因组客户端工作流微服务控制台数据库服务器浏览器转录组";
const CJK_BIGRAMS: &str = "上报上限下游事实交付交易仍然令牌任务优惠会话保存保留停止共享共同关闭内容写入分析创建初始删除加密加载匹配协议原始原路参数发布发现发送变化合并同步启动告警响应售后商品回补回调地址基因填写声明处理备份复核失败字段存储安全完成完整定义定量审核审计客户容器密码密钥展示差异库存开始异常引擎当前恢复成功打包执行技术拒绝拣货授权接口接收控制提示携带支付数据文件日志是否更新替换有效服务权限来源查询校验检查模块比对比较注册流水测序浏览消息熔断版本状态生成用户申请登录监控矩阵确认移除签名管理精确系统组件组装细胞结束结果统计继承缓存网关网络聚合聚类自然节点表达角色解密解析警告计数计算订单订阅认证记录证书请求读取调度调用贡献账户质控质量购物超时超过路由转录过滤运单运行返回连接追踪退款选择通知通过邮件部署配置采集释放重查重试鉴权链路锁定错误队列降级降维限流集群顺序额度验证";

fn packed_contains(packed: &str, width: usize, key: &str) -> bool {
    if key.len() != width || !key.is_char_boundary(width) {
        return false;
    }
    let bytes = packed.as_bytes();
    let n = bytes.len() / width;
    let kb = key.as_bytes();
    let mut lo = 0usize;
    let mut hi = n;
    while lo < hi {
        let mid = (lo + hi) / 2;
        match bytes[mid * width..(mid + 1) * width].cmp(kb) {
            std::cmp::Ordering::Equal => return true,
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    false
}

fn is_han(ch: char) -> bool {
    matches!(ch as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

fn tokenize_for_wrap<'a>(para: &'a str) -> Vec<WrapToken<'a>> {
    let mut out = Vec::new();
    let mut word_start: Option<usize> = None;
    let mut prev_cjk = false;
    let mut chars = para.char_indices().peekable();
    let flush_word = |out: &mut Vec<WrapToken<'a>>, ws: &mut Option<usize>, end: usize| {
        if let Some(s) = ws.take() {
            if s < end {
                out.push(WrapToken {
                    text: &para[s..end],
                    kind: TokenKind::Word,
                    no_line_start: false,
                });
            }
        }
    };

    while let Some((i, ch)) = chars.next() {
        if ch.is_whitespace() {
            flush_word(&mut out, &mut word_start, i);
            if !matches!(out.last(), Some(t) if t.kind == TokenKind::Space) {
                out.push(WrapToken {
                    text: " ",
                    kind: TokenKind::Space,
                    no_line_start: false,
                });
            }
            prev_cjk = false;
        } else if is_han(ch) {
            flush_word(&mut out, &mut word_start, i);
            let rem = &para[i..];
            let mut len = ch.len_utf8();
            if rem.len() >= 9
                && rem.is_char_boundary(9)
                && packed_contains(CJK_TRIGRAMS, 9, &rem[..9])
            {
                len = 9;
            } else if rem.len() >= 6
                && rem.is_char_boundary(6)
                && packed_contains(CJK_BIGRAMS, 6, &rem[..6])
            {
                len = 6;
            }
            if len > 3 {
                let extra = rem[3..len].chars().count();
                for _ in 0..extra {
                    chars.next();
                }
            }
            out.push(WrapToken {
                text: &para[i..i + len],
                kind: TokenKind::Cjk,
                no_line_start: false,
            });
            prev_cjk = true;
        } else if is_cjk_breakable(ch) {
            flush_word(&mut out, &mut word_start, i);
            out.push(WrapToken {
                text: &para[i..i + ch.len_utf8()],
                kind: TokenKind::Cjk,
                no_line_start: is_no_line_start(ch),
            });
            prev_cjk = true;
        } else if prev_cjk && is_ascii_closing_punct(ch) {
            flush_word(&mut out, &mut word_start, i);
            out.push(WrapToken {
                text: &para[i..i + 1],
                kind: TokenKind::Cjk,
                no_line_start: true,
            });
            prev_cjk = false;
        } else if prev_cjk && matches!(ch, '(' | '[' | '{') {
            flush_word(&mut out, &mut word_start, i);
            out.push(WrapToken {
                text: &para[i..i + 1],
                kind: TokenKind::Cjk,
                no_line_start: false,
            });
            prev_cjk = false;
        } else {
            if word_start.is_none() {
                word_start = Some(i);
            }
            prev_cjk = false;
        }
    }
    flush_word(&mut out, &mut word_start, para.len());
    out
}

fn is_ascii_closing_punct(ch: char) -> bool {
    matches!(ch, ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '%')
}

pub fn is_wide_char(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x1100..=0x115F
            | 0x2329..=0x232A
            | 0x2E80..=0x303E
            | 0x3040..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF01..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1F9FF
            | 0x20000..=0x3FFFD
    )
}

fn is_zero_width(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F
            | 0x0483..=0x0489
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x2064
            | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0xFEFF
    )
}

fn fallback_advance_em(ch: char) -> f64 {
    if is_zero_width(ch) {
        0.0
    } else if is_wide_char(ch) {
        1.0
    } else {
        0.6
    }
}

fn is_cjk_breakable(ch: char) -> bool {
    is_wide_char(ch) || is_no_line_start(ch) || is_no_line_end(ch)
}

fn is_no_line_start(ch: char) -> bool {
    matches!(
        ch,
        '，' | '。'
            | '、'
            | '；'
            | '：'
            | '？'
            | '！'
            | '）'
            | '》'
            | '」'
            | '』'
            | '】'
            | '〕'
            | '”'
            | '’'
            | '…'
            | '—'
            | '·'
            | 'ー'
            | '々'
            | 'ぁ'
            | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'っ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ッ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
    )
}

fn is_no_line_end(ch: char) -> bool {
    matches!(
        ch,
        '（' | '《' | '「' | '『' | '【' | '〔' | '“' | '‘' | '(' | '[' | '{'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_zlib_fonts_match_ttf_sources_byte_for_byte() {
        let latin = embedded_font_data(LATIN_FONT_ZLIB, LATIN_FONT_LEN, &LATIN_FONT_DATA);
        assert_eq!(
            latin.as_slice(),
            include_bytes!("../assets/fonts/LiberationSans-Regular.ttf").as_slice()
        );
        #[cfg(feature = "cjk-font")]
        {
            let cjk = embedded_font_data(CJK_FONT_ZLIB, CJK_FONT_LEN, &CJK_FONT_DATA);
            assert_eq!(
                cjk.as_slice(),
                include_bytes!("../assets/fonts/NotoSansSC-Common2500.ttf").as_slice()
            );
        }
    }

    #[test]
    fn measures_latin_and_cjk() {
        let fonts = FontSet::embedded();
        let w_a = fonts.measure_str("AAAA", 16.0);
        let w_i = fonts.measure_str("iiii", 16.0);
        assert!(
            w_a > w_i * 1.3,
            "proportional advances expected: {w_a} vs {w_i}"
        );
        let w_cjk = fonts.measure_str("中文测试", 16.0);
        assert!(
            (w_cjk - 64.0).abs() < 0.5,
            "4 CJK chars at 16px = 64px, got {w_cjk}"
        );
    }

    #[test]
    fn wraps_english_and_cjk() {
        let fonts = FontSet::embedded();
        let layout = fonts.layout_text("用户登录认证服务 Authentication Service", 16.0, 140.0);
        assert!(layout.lines.len() >= 2);
        for line in &layout.lines {
            assert!(!line.text.starts_with('，'));
        }
    }

    #[test]
    fn deterministic_repeated_measurement() {
        let f1 = FontSet::embedded();
        let f2 = FontSet::embedded();
        let a = f1.layout_text("Hello 世界<br>test", 16.0, 200.0);
        let b = f2.layout_text("Hello 世界<br>test", 16.0, 200.0);
        assert_eq!(a.width, b.width);
        assert_eq!(a.height, b.height);
    }
}
