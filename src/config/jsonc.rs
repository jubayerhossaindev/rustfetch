//! JSONC parser: JSON with `//` and `/* */` comments plus trailing commas.
//!
//! Errors carry line/column (byte column within the line). Limits: input
//! already bounded to 1 MiB by the loader; nesting depth 64.

#[derive(Debug, Clone)]
pub struct JsoncError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for JsoncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "line {} column {}: {}",
            self.line, self.column, self.message
        )
    }
}

/// A parsed value with its source position (for schema error reporting).
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub val: JVal,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Node>),
    Obj(Vec<(String, Node)>),
}

impl Node {
    pub fn type_name(&self) -> &'static str {
        match self.val {
            JVal::Null => "null",
            JVal::Bool(_) => "bool",
            JVal::Num(_) => "number",
            JVal::Str(_) => "string",
            JVal::Arr(_) => "array",
            JVal::Obj(_) => "object",
        }
    }

    pub fn get(&self, key: &str) -> Option<&Node> {
        match &self.val {
            JVal::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match &self.val {
            JVal::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[Node]> {
        match &self.val {
            JVal::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_obj(&self) -> Option<&[(String, Node)]> {
        match &self.val {
            JVal::Obj(entries) => Some(entries),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Parsed {
    pub root: Node,
    pub warnings: Vec<String>,
}

pub const MAX_CONFIG_BYTES: u64 = 1024 * 1024;
const MAX_DEPTH: usize = 64;

pub fn parse(text: &str) -> Result<Parsed, JsoncError> {
    let mut p = Parser {
        b: text.as_bytes(),
        i: 0,
        line: 1,
        col: 1,
        warnings: Vec::new(),
    };
    // Skip a UTF-8 BOM if present.
    if text.starts_with('\u{feff}') {
        p.i = 3;
        p.col = 3;
    }
    p.skip_ws()?;
    let root = p.parse_value(MAX_DEPTH)?;
    p.skip_ws()?;
    if p.i < p.b.len() {
        return Err(p.err("unexpected trailing data after top-level value"));
    }
    Ok(Parsed {
        root,
        warnings: p.warnings,
    })
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    line: usize,
    col: usize,
    warnings: Vec<String>,
}

impl Parser<'_> {
    fn err(&self, msg: impl Into<String>) -> JsoncError {
        JsoncError {
            message: msg.into(),
            line: self.line,
            column: self.col,
        }
    }

    fn bump(&mut self) {
        if self.b[self.i] == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        self.i += 1;
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn skip_ws(&mut self) -> Result<(), JsoncError> {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\r' | b'\n') => self.bump(),
                Some(b'/') if self.b.get(self.i + 1) == Some(&b'/') => {
                    self.bump();
                    self.bump();
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some(b'/') if self.b.get(self.i + 1) == Some(&b'*') => {
                    self.bump();
                    self.bump();
                    let mut closed = false;
                    while self.i < self.b.len() {
                        if self.b[self.i] == b'*' && self.b.get(self.i + 1) == Some(&b'/') {
                            self.bump();
                            self.bump();
                            closed = true;
                            break;
                        }
                        self.bump();
                    }
                    if !closed {
                        return Err(self.err("unterminated block comment"));
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<Node, JsoncError> {
        if depth == 0 {
            return Err(self.err("nesting too deep"));
        }
        let (line, column) = (self.line, self.col);
        match self.peek() {
            None => Err(self.err("unexpected end of input")),
            Some(b'{') => self.parse_object(depth),
            Some(b'[') => self.parse_array(depth),
            Some(b'"') => {
                let s = self.parse_string()?;
                Ok(Node {
                    val: JVal::Str(s),
                    line,
                    column,
                })
            }
            Some(b't') => self.expect_word("true", JVal::Bool(true), line, column),
            Some(b'f') => self.expect_word("false", JVal::Bool(false), line, column),
            Some(b'n') => self.expect_word("null", JVal::Null, line, column),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(line, column),
            Some(_) => Err(self.err("unexpected character; expected a JSON value")),
        }
    }

    fn expect_word(
        &mut self,
        word: &str,
        val: JVal,
        line: usize,
        column: usize,
    ) -> Result<Node, JsoncError> {
        for expected in word.bytes() {
            if self.peek() != Some(expected) {
                return Err(self.err(format!("expected '{word}'")));
            }
            self.bump();
        }
        Ok(Node { val, line, column })
    }

    fn parse_number(&mut self, line: usize, column: usize) -> Result<Node, JsoncError> {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.bump();
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.b[start..self.i]).unwrap_or("");
        match text.parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(Node {
                val: JVal::Num(v),
                line,
                column,
            }),
            _ => Err(self.err(format!("invalid number '{text}'"))),
        }
    }

    fn parse_string(&mut self) -> Result<String, JsoncError> {
        self.bump(); // opening quote
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(self.err("unterminated string"));
            };
            match c {
                b'"' => {
                    self.bump();
                    return Ok(String::from_utf8_lossy(&out).into_owned());
                }
                b'\\' => {
                    self.bump();
                    let Some(esc) = self.peek() else {
                        return Err(self.err("unterminated escape"));
                    };
                    self.bump();
                    match esc {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(0x08),
                        b'f' => out.push(0x0c),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            let cp = if (0xD800..=0xDBFF).contains(&hi) {
                                // High surrogate: expect a low surrogate.
                                if self.peek() == Some(b'\\')
                                    && self.b.get(self.i + 1) == Some(&b'u')
                                {
                                    self.bump();
                                    self.bump();
                                    let lo = self.parse_hex4()?;
                                    if !(0xDC00..=0xDFFF).contains(&lo) {
                                        return Err(self.err("invalid low surrogate in \\u escape"));
                                    }
                                    0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                                } else {
                                    return Err(self.err("unpaired surrogate in \\u escape"));
                                }
                            } else if (0xDC00..=0xDFFF).contains(&hi) {
                                return Err(self.err("unexpected low surrogate in \\u escape"));
                            } else {
                                hi
                            };
                            match char::from_u32(cp) {
                                Some(ch) => {
                                    let mut tmp = [0u8; 4];
                                    out.extend_from_slice(ch.encode_utf8(&mut tmp).as_bytes());
                                }
                                None => return Err(self.err("invalid code point in \\u escape")),
                            }
                        }
                        other => {
                            return Err(self.err(format!("invalid escape '\\{}'", other as char)));
                        }
                    }
                }
                c if c < 0x20 => {
                    return Err(self.err("unescaped control character inside string"));
                }
                _ => {
                    out.push(c);
                    self.bump();
                }
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u32, JsoncError> {
        let mut v = 0u32;
        for _ in 0..4 {
            let Some(c) = self.peek() else {
                return Err(self.err("truncated \\u escape"));
            };
            let d = (c as char)
                .to_digit(16)
                .ok_or_else(|| self.err("invalid hex digit in \\u escape"))?;
            v = v * 16 + d;
            self.bump();
        }
        Ok(v)
    }

    fn parse_array(&mut self, depth: usize) -> Result<Node, JsoncError> {
        let (line, column) = (self.line, self.col);
        self.bump(); // '['
        let mut items = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(b']') {
            self.bump();
            return Ok(Node {
                val: JVal::Arr(items),
                line,
                column,
            });
        }
        loop {
            self.skip_ws()?;
            items.push(self.parse_value(depth - 1)?);
            self.skip_ws()?;
            match self.peek() {
                Some(b',') => {
                    self.bump();
                    // Trailing comma allowed.
                    self.skip_ws()?;
                    if self.peek() == Some(b']') {
                        self.bump();
                        return Ok(Node {
                            val: JVal::Arr(items),
                            line,
                            column,
                        });
                    }
                }
                Some(b']') => {
                    self.bump();
                    return Ok(Node {
                        val: JVal::Arr(items),
                        line,
                        column,
                    });
                }
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<Node, JsoncError> {
        let (line, column) = (self.line, self.col);
        self.bump(); // '{'
        let mut entries: Vec<(String, Node)> = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(b'}') {
            self.bump();
            return Ok(Node {
                val: JVal::Obj(entries),
                line,
                column,
            });
        }
        loop {
            self.skip_ws()?;
            if self.peek() != Some(b'"') {
                return Err(self.err("expected string key in object"));
            }
            let key = self.parse_string()?;
            self.skip_ws()?;
            if self.peek() != Some(b':') {
                return Err(self.err("expected ':' after object key"));
            }
            self.bump();
            self.skip_ws()?;
            let value = self.parse_value(depth - 1)?;
            let (vline, vcol) = (value.line, value.column);
            if let Some(existing) = entries.iter_mut().find(|(k, _)| *k == key) {
                // Last value wins (upstream behaviour); keep the warning.
                self.warnings.push(format!(
                    "duplicate key '{key}' (line {vline}, column {vcol}); the last value wins"
                ));
                existing.1 = value;
            } else {
                entries.push((key, value));
            }
            self.skip_ws()?;
            match self.peek() {
                Some(b',') => {
                    self.bump();
                    self.skip_ws()?;
                    if self.peek() == Some(b'}') {
                        self.bump();
                        return Ok(Node {
                            val: JVal::Obj(entries),
                            line,
                            column,
                        });
                    }
                }
                Some(b'}') => {
                    self.bump();
                    return Ok(Node {
                        val: JVal::Obj(entries),
                        line,
                        column,
                    });
                }
                _ => return Err(self.err("expected ',' or '}' in object")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err_of(text: &str) -> String {
        parse(text).err().unwrap().to_string()
    }

    #[test]
    fn parses_comments_and_trailing_commas() {
        let src = "{\n  // line comment\n  \"a\": 1, /* block */\n  \"b\": [1, 2,],\n}";
        let parsed = parse(src).unwrap();
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.root.get("a").unwrap().val, JVal::Num(1.0));
        assert_eq!(parsed.root.get("b").unwrap().as_arr().unwrap().len(), 2);
    }

    #[test]
    fn bom_and_deep_nesting() {
        assert!(parse("\u{feff}{\"a\":true}").is_ok());
        let deep = "[".repeat(70) + &"]".repeat(70);
        assert!(parse(&deep).is_err());
    }

    #[test]
    fn errors_carry_line_column() {
        let e = err_of("{\n  \"a\": tru}");
        assert!(e.contains("line 2"), "{e}");
        let e = err_of("{\"a\": 1 \"b\": 2}");
        assert!(e.contains("expected"), "{e}");
        let e = err_of("/* open");
        assert!(e.contains("unterminated block comment"), "{e}");
    }

    #[test]
    fn surrogate_pairs() {
        let parsed = parse("\"\\ud83d\\ude00\"").unwrap();
        assert_eq!(parsed.root.as_str(), Some("\u{1f600}"));
        assert!(parse("\"\\ud83d abc\"").is_err());
    }

    #[test]
    fn duplicate_keys_warn() {
        let parsed = parse("{\"a\": 1, \"a\": 2}").unwrap();
        assert_eq!(parsed.warnings.len(), 1);
        assert_eq!(parsed.root.get("a").unwrap().val, JVal::Num(2.0));
    }

    #[test]
    fn control_chars_rejected() {
        assert!(err_of("\"a\u{1}b\"").contains("control"));
    }
}
