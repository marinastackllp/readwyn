//! The `intent` attribute of MathML 4: a name, a number, or a reference to a part
//! (`$name`), with arguments in parentheses, for example `binomial($n,$k)`.

/// The longest intent that the parser reads. A longer intent is ignored.
const MAX_INTENT: usize = 512;
/// The deepest nesting of arguments that the parser reads.
const MAX_INTENT_DEPTH: usize = 8;
/// The most arguments of one application.
const MAX_ARGUMENTS: usize = 16;

/// A parsed intent.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Intent {
    /// A concept or a literal, as words: `x-coordinate` gives `x coordinate`.
    Name(String),
    /// A number.
    Number(String),
    /// A reference to the descendant with the attribute `arg` of this name.
    Reference(String),
    /// A head with its arguments.
    Apply(Box<Intent>, Vec<Intent>),
    /// Properties only (`:unit`): the element speaks as it would without an intent.
    Properties,
}

/// Parses an intent. Gives `None` if the text is not an intent.
pub(crate) fn parse(text: &str) -> Option<Intent> {
    if text.len() > MAX_INTENT {
        return None;
    }
    let mut parser = Parser {
        bytes: text.as_bytes(),
        text,
        at: 0,
    };
    parser.space();
    let intent = if parser.peek() == Some(b':') {
        parser.properties();
        Intent::Properties
    } else {
        parser.expression(0)?
    };
    parser.space();
    (parser.at == parser.bytes.len()).then_some(intent)
}

/// The words of an intent that is a name alone, for the description of a formula.
pub(crate) fn literal(text: &str) -> Option<String> {
    match parse(text)? {
        Intent::Name(name) => Some(name),
        _ => None,
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    text: &'a str,
    at: usize,
}

fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.') || b >= 0x80
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn name(&mut self) -> Option<&str> {
        let start = self.at;
        while self.peek().is_some_and(is_name_byte) {
            self.at += 1;
        }
        (self.at > start).then(|| &self.text[start..self.at])
    }

    fn properties(&mut self) {
        while self.peek() == Some(b':') {
            self.at += 1;
            let _ = self.name();
            self.space();
        }
    }

    fn expression(&mut self, depth: usize) -> Option<Intent> {
        if depth > MAX_INTENT_DEPTH {
            return None;
        }
        self.space();
        let head = match self.peek()? {
            b'$' => {
                self.at += 1;
                Intent::Reference(self.name()?.to_owned())
            }
            b'(' => {
                self.at += 1;
                let inner = self.expression(depth + 1)?;
                self.space();
                (self.peek() == Some(b')')).then_some(())?;
                self.at += 1;
                inner
            }
            b if b.is_ascii_digit() => Intent::Number(self.name()?.to_owned()),
            b if is_name_byte(b) => Intent::Name(words_of_name(self.name()?)),
            _ => return None,
        };
        self.space();
        self.properties();
        if self.peek() != Some(b'(') {
            return Some(head);
        }
        self.at += 1;
        let mut arguments = Vec::new();
        self.space();
        if self.peek() == Some(b')') {
            self.at += 1;
            return Some(Intent::Apply(Box::new(head), arguments));
        }
        loop {
            if arguments.len() >= MAX_ARGUMENTS {
                return None;
            }
            arguments.push(self.expression(depth + 1)?);
            self.space();
            match self.peek()? {
                b',' => self.at += 1,
                b')' => {
                    self.at += 1;
                    break;
                }
                _ => return None,
            }
        }
        self.space();
        self.properties();
        Some(Intent::Apply(Box::new(head), arguments))
    }
}

/// A name as words: `_`, `-`, and `.` are spaces.
fn words_of_name(name: &str) -> String {
    let spaced: String = name
        .chars()
        .map(|c| if matches!(c, '_' | '-' | '.') { ' ' } else { c })
        .collect();
    crate::parse::collapse(&spaced)
}
