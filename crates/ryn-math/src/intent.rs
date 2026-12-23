use std::collections::HashMap;

use crate::names;
use crate::tree::Node;

/// A longer intent is ignored.
const MAX_INTENT: usize = 512;
/// The deepest nesting of arguments; a deeper intent is ignored.
const MAX_INTENT_DEPTH: usize = 8;
/// The most arguments of one application.
const MAX_ARGUMENTS: usize = 16;
/// In elements and bytes of text that the words of all parts read again. An argument can repeat at
/// each level, so without this limit a small formula has words without end.
const MAX_REPEATED: usize = 200_000;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Intent {
    Name(String),
    Number(String),
    Reference(String),
    Apply(Box<Intent>, Vec<Intent>),
    Properties,
}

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

pub(crate) fn literal(text: &str) -> Option<String> {
    match parse(text)? {
        Intent::Name(name) => Some(name),
        _ => None,
    }
}

pub(crate) fn find_argument<'a>(node: &'a Node, name: &str) -> (Option<&'a Node>, usize) {
    let mut searched = 0;
    let mut stack: Vec<&Node> = node.children.iter().rev().collect();
    while let Some(next) = stack.pop() {
        searched += 1;
        if next.attr(names::ARG) == Some(name) {
            return (Some(next), searched);
        }
        stack.extend(next.children.iter().rev());
    }
    (None, searched)
}

pub(crate) fn remove_costly(root: &mut Node) {
    if Speech::default().work(root).is_none() {
        remove(root);
    }
}

fn remove(node: &mut Node) {
    node.attrs.retain(|(name, _)| name != names::INTENT);
    node.children.iter_mut().for_each(remove);
}

struct Work {
    once: usize,
    spoken: usize,
}

#[derive(Default)]
struct Speech {
    arguments: HashMap<*const Node, usize>,
    repeated: usize,
}

impl Speech {
    fn work(&mut self, node: &Node) -> Option<Work> {
        let intent = node.attr(names::INTENT).unwrap_or_default();
        let own = 1 + node.text.len() + intent.len();
        let mut work = Work {
            once: own,
            spoken: own,
        };
        for child in &node.children {
            let child = self.work(child)?;
            work.once += child.once;
            work.spoken += child.spoken;
        }
        if let Some(intent) = parse(intent) {
            let mut arguments = 0;
            // The speech finds a missing argument only after it said the arguments before it, and
            // then says the element without the intent.
            if self.has_arguments(node, &intent, &mut arguments) {
                // The elements behind the intent say nothing, but the words around it depend on
                // them, so the speech reads them each time.
                work.spoken = work.once;
            }
            work.spoken += arguments;
        }
        self.repeated += work.spoken - work.once;
        if self.repeated > MAX_REPEATED {
            return None;
        }
        if node.attr(names::ARG).is_some() {
            self.arguments.insert(node, work.spoken);
        }
        Some(work)
    }

    fn has_arguments(&self, node: &Node, intent: &Intent, work: &mut usize) -> bool {
        match intent {
            Intent::Properties => false,
            Intent::Name(_) | Intent::Number(_) => true,
            Intent::Reference(name) => {
                let (argument, searched) = find_argument(node, name);
                *work += searched;
                let Some(argument) = argument else {
                    return false;
                };
                let argument: *const Node = argument;
                *work += self.arguments.get(&argument).copied().unwrap_or(0);
                true
            }
            Intent::Apply(head, arguments) => {
                self.has_arguments(node, head, work)
                    && arguments
                        .iter()
                        .all(|argument| self.has_arguments(node, argument, work))
            }
        }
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

    fn at_number(&self) -> bool {
        let rest = &self.bytes[self.at..];
        rest.strip_prefix(b"-")
            .unwrap_or(rest)
            .first()
            .is_some_and(u8::is_ascii_digit)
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
            _ if self.at_number() => Intent::Number(self.name()?.to_owned()),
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

fn words_of_name(name: &str) -> String {
    let spaced: String = name
        .chars()
        .map(|c| if matches!(c, '_' | '-' | '.') { ' ' } else { c })
        .collect();
    crate::parse::collapse(&spaced)
}
