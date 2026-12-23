//! PDF objects, and a lexer and parser for them.

/// The maximum nesting depth of arrays and dictionaries.
const MAX_DEPTH: usize = 64;
/// The operands of one operator of a content stream. A longer list is dropped.
pub const MAX_OPERANDS: usize = 4096;
/// The items of all arrays and dictionaries in the operands of one operator. The items
/// after it are left out. A real `TJ` array has at most some thousand.
const MAX_OPERAND_ITEMS: usize = 1 << 18;

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Null,
    Bool(bool),
    Int(i64),
    Real(f64),
    String(Vec<u8>),
    Name(Vec<u8>),
    Array(Vec<Object>),
    Dict(Dict),
    Stream(Stream),
    Ref(u32, u16),
}

/// A dictionary. Keys are names without the leading `/`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dict(pub Vec<(Vec<u8>, Object)>);

#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    pub dict: Dict,
    /// The raw (still encoded) stream data.
    pub data: Vec<u8>,
}

impl Dict {
    pub fn get(&self, key: &[u8]) -> Option<&Object> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

impl Object {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Object::Int(i) => Some(*i as f64),
            Object::Real(r) => Some(*r),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Object::Int(i) => Some(*i),
            Object::Real(r) if r.is_finite() => Some(*r as i64),
            _ => None,
        }
    }

    pub fn as_name(&self) -> Option<&[u8]> {
        match self {
            Object::Name(n) => Some(n),
            _ => None,
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Object::String(s) => Some(s),
            _ => None,
        }
    }

    /// Returns the dictionary of a dictionary or a stream.
    pub fn as_dict(&self) -> Option<&Dict> {
        match self {
            Object::Dict(d) => Some(d),
            Object::Stream(s) => Some(&s.dict),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Object]> {
        match self {
            Object::Array(a) => Some(a),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    Int(i64),
    Real(f64),
    String(Vec<u8>),
    Name(Vec<u8>),
    ArrayOpen,
    ArrayClose,
    DictOpen,
    DictClose,
    /// An operator or another bare word, for example `obj`, `R`, or `Tj`.
    Keyword(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError;

pub fn is_whitespace(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

pub fn is_delimiter(b: u8) -> bool {
    matches!(
        b,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

pub fn is_regular(b: u8) -> bool {
    !is_whitespace(b) && !is_delimiter(b)
}

pub struct Lexer<'a> {
    pub data: &'a [u8],
    pub pos: usize,
    /// The items of arrays and dictionaries that the lexer still keeps.
    items_left: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8], pos: usize) -> Lexer<'a> {
        Lexer {
            data,
            pos,
            items_left: usize::MAX,
        }
    }

    /// Reads the operands before the next operator into `operands`, and returns the
    /// operator: `None` at the end or at an unterminated string. More than `max` operands
    /// are dropped.
    pub fn next_operator(&mut self, operands: &mut Vec<Object>, max: usize) -> Option<&'a [u8]> {
        operands.clear();
        self.items_left = MAX_OPERAND_ITEMS;
        loop {
            let operand = match self.next_token()?.ok()? {
                Token::Keyword(operator) => return Some(operator),
                Token::Int(i) => Ok(Object::Int(i)),
                token => self.object_from(token, 1),
            };
            match operand {
                Ok(object) if operands.len() < max => operands.push(object),
                _ => {
                    operands.clear();
                    self.items_left = MAX_OPERAND_ITEMS;
                }
            }
        }
    }

    /// Adds an item of an array or a dictionary to `items`, if the lexer still keeps one.
    pub fn keep_item<T>(&mut self, items: &mut Vec<T>, item: T) {
        if self.items_left > 0 {
            self.items_left -= 1;
            items.push(item);
        }
    }

    /// Skips whitespace and comments.
    pub fn skip_whitespace(&mut self) {
        while let Some(&b) = self.data.get(self.pos) {
            if is_whitespace(b) {
                self.pos += 1;
            } else if b == b'%' {
                while let Some(&c) = self.data.get(self.pos) {
                    if c == b'\n' || c == b'\r' {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn regular_run(&mut self) -> &'a [u8] {
        let start = self.pos;
        while self.data.get(self.pos).is_some_and(|&b| is_regular(b)) {
            self.pos += 1;
        }
        &self.data[start..self.pos]
    }

    /// Returns the next token, `None` at the end, or an error for an unterminated
    /// string.
    pub fn next_token(&mut self) -> Option<Result<Token<'a>, ParseError>> {
        self.skip_whitespace();
        let &b = self.data.get(self.pos)?;
        let next = self.data.get(self.pos + 1).copied();
        let token = match b {
            b'(' => return Some(self.literal_string().map(Token::String)),
            b'<' if next == Some(b'<') => {
                self.pos += 2;
                Token::DictOpen
            }
            b'<' => return Some(self.hex_string().map(Token::String)),
            b'>' if next == Some(b'>') => {
                self.pos += 2;
                Token::DictClose
            }
            b'[' => {
                self.pos += 1;
                Token::ArrayOpen
            }
            b']' => {
                self.pos += 1;
                Token::ArrayClose
            }
            b'/' => {
                self.pos += 1;
                Token::Name(decode_name(self.regular_run()))
            }
            b'>' | b')' | b'{' | b'}' => {
                self.pos += 1;
                Token::Keyword(&self.data[self.pos - 1..self.pos])
            }
            _ => {
                let word = self.regular_run();
                parse_number(word).unwrap_or(Token::Keyword(word))
            }
        };
        Some(Ok(token))
    }

    fn literal_string(&mut self) -> Result<Vec<u8>, ParseError> {
        // The current byte is `(`.
        self.pos += 1;
        // A string without escapes, nested parentheses, or carriage returns is a copy of
        // its bytes.
        let rest = &self.data[self.pos..];
        if let Some(end) = rest
            .iter()
            .position(|&b| matches!(b, b'(' | b')' | b'\\' | b'\r'))
            && rest[end] == b')'
        {
            self.pos += end + 1;
            return Ok(rest[..end].to_vec());
        }
        let mut out = Vec::new();
        let mut depth = 1usize;
        while let Some(&b) = self.data.get(self.pos) {
            self.pos += 1;
            match b {
                b'(' => {
                    depth += 1;
                    out.push(b);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(out);
                    }
                    out.push(b);
                }
                b'\r' => {
                    // An end of line in a string is a line feed.
                    if self.data.get(self.pos) == Some(&b'\n') {
                        self.pos += 1;
                    }
                    out.push(b'\n');
                }
                b'\\' => {
                    let Some(&e) = self.data.get(self.pos) else {
                        break;
                    };
                    self.pos += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'0'..=b'7' => {
                            let mut value = u32::from(e - b'0');
                            for _ in 0..2 {
                                match self.data.get(self.pos) {
                                    Some(&d @ b'0'..=b'7') => {
                                        value = value * 8 + u32::from(d - b'0');
                                        self.pos += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push((value & 0xFF) as u8);
                        }
                        b'\r' => {
                            // A line continuation.
                            if self.data.get(self.pos) == Some(&b'\n') {
                                self.pos += 1;
                            }
                        }
                        b'\n' => {}
                        other => out.push(other),
                    }
                }
                _ => out.push(b),
            }
        }
        Err(ParseError)
    }

    fn hex_string(&mut self) -> Result<Vec<u8>, ParseError> {
        // The current byte is `<`.
        self.pos += 1;
        let mut out = Vec::new();
        let mut high: Option<u8> = None;
        while let Some(&b) = self.data.get(self.pos) {
            self.pos += 1;
            if b == b'>' {
                if let Some(h) = high {
                    out.push(h << 4);
                }
                return Ok(out);
            }
            let Some(digit) = (b as char).to_digit(16) else {
                continue;
            };
            match high.take() {
                Some(h) => out.push(h << 4 | digit as u8),
                None => high = Some(digit as u8),
            }
        }
        Err(ParseError)
    }

    /// Parses one object. A bare keyword other than `true`, `false`, or `null` is an
    /// error at the top level and `null` inside an array or a dictionary.
    pub fn parse_object(&mut self) -> Result<Object, ParseError> {
        let token = self.next_token().ok_or(ParseError)??;
        self.object_from(token, 0)
    }

    pub fn object_from(&mut self, token: Token<'a>, depth: usize) -> Result<Object, ParseError> {
        if depth > MAX_DEPTH {
            return Err(ParseError);
        }
        Ok(match token {
            Token::Int(n) => self.reference_after(n).unwrap_or(Object::Int(n)),
            Token::Real(r) => Object::Real(r),
            Token::String(s) => Object::String(s),
            Token::Name(n) => Object::Name(n),
            Token::ArrayOpen => {
                let mut items = Vec::new();
                loop {
                    match self.next_token().ok_or(ParseError)?? {
                        Token::ArrayClose => break,
                        Token::DictClose => return Err(ParseError),
                        token => {
                            let item = self.object_from(token, depth + 1)?;
                            self.keep_item(&mut items, item);
                        }
                    }
                }
                Object::Array(items)
            }
            Token::DictOpen => {
                let mut entries = Vec::new();
                loop {
                    match self.next_token().ok_or(ParseError)?? {
                        Token::DictClose => break,
                        Token::Name(key) => {
                            let value_token = self.next_token().ok_or(ParseError)??;
                            if value_token == Token::DictClose {
                                self.keep_item(&mut entries, (key, Object::Null));
                                break;
                            }
                            let value = self.object_from(value_token, depth + 1)?;
                            self.keep_item(&mut entries, (key, value));
                        }
                        Token::ArrayClose => return Err(ParseError),
                        // A key that is not a name is skipped.
                        token => {
                            self.object_from(token, depth + 1)?;
                        }
                    }
                }
                Object::Dict(Dict(entries))
            }
            Token::Keyword(b"true") => Object::Bool(true),
            Token::Keyword(b"false") => Object::Bool(false),
            Token::Keyword(b"null") => Object::Null,
            Token::Keyword(_) if depth > 0 => Object::Null,
            Token::Keyword(_) | Token::ArrayClose | Token::DictClose => return Err(ParseError),
        })
    }

    /// Reads `G R` after the integer `n`, if it follows. Otherwise does not move.
    fn reference_after(&mut self, n: i64) -> Option<Object> {
        let start = self.pos;
        let result = (|| {
            let id = u32::try_from(n).ok()?;
            // Only a number can follow; do not read a string ahead for nothing.
            self.skip_whitespace();
            if !self
                .data
                .get(self.pos)
                .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-'))
            {
                return None;
            }
            let Some(Ok(Token::Int(generation))) = self.next_token() else {
                return None;
            };
            let generation = u16::try_from(generation).ok()?;
            let Some(Ok(Token::Keyword(b"R"))) = self.next_token() else {
                return None;
            };
            Some(Object::Ref(id, generation))
        })();
        if result.is_none() {
            self.pos = start;
        }
        result
    }
}

fn parse_number(word: &[u8]) -> Option<Token<'static>> {
    let first = *word.first()?;
    if !(first.is_ascii_digit() || matches!(first, b'+' | b'-' | b'.')) {
        return None;
    }
    if let Some(token) = parse_plain_number(word) {
        return Some(token);
    }
    let text = std::str::from_utf8(word).ok()?;
    if !text.contains('.')
        && let Ok(i) = text.parse::<i64>()
    {
        return Some(Token::Int(i));
    }
    let r = text.parse::<f64>().ok()?;
    r.is_finite().then_some(Token::Real(r))
}

/// Parses a number of at most 15 digits with at most one point, without a string
/// conversion. The value is the same as the standard parser gives: the digits and the
/// power of ten are exact in an `f64`, so their quotient is correctly rounded.
fn parse_plain_number(word: &[u8]) -> Option<Token<'static>> {
    const POWERS: [f64; 16] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
    ];
    let (negative, digits) = match word.first()? {
        b'-' => (true, &word[1..]),
        b'+' => (false, &word[1..]),
        _ => (false, word),
    };
    let mut mantissa: u64 = 0;
    let mut count = 0usize;
    let mut point: Option<usize> = None;
    for (i, &b) in digits.iter().enumerate() {
        match b {
            b'0'..=b'9' => {
                // More than 15 digits leave the fast path below, so a wrapped value is
                // never used.
                mantissa = mantissa.wrapping_mul(10).wrapping_add(u64::from(b - b'0'));
                count += 1;
            }
            b'.' if point.is_none() => point = Some(i),
            _ => return None,
        }
    }
    if count == 0 || count > 15 {
        return None;
    }
    match point {
        None => {
            let value = mantissa as i64;
            Some(Token::Int(if negative { -value } else { value }))
        }
        Some(at) => {
            let value = mantissa as f64 / POWERS[digits.len() - at - 1];
            Some(Token::Real(if negative { -value } else { value }))
        }
    }
}

fn decode_name(raw: &[u8]) -> Vec<u8> {
    ryn_parse::percent::decode_marked(raw, b'#')
}

#[cfg(test)]
#[path = "object_tests.rs"]
mod tests;
