//! Maths in a book: a MathML formula as a tree ([`parse`]), its words for speech
//! ([`Formula::words`]), and its parts for navigation ([`Formula::parts`]).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod intent;
pub mod layout;
mod names;
mod parse;
mod parts;
mod speech;
mod symbols;
mod tree;
pub mod words;

pub use parts::{Part, Role};
pub use tree::{Kind, Node};
pub use words::Word;

/// The markup of one formula, in bytes. A longer formula is an error.
pub const MAX_SOURCE: usize = 1 << 20;
/// The nesting of elements. A deeper formula is an error.
pub const MAX_DEPTH: usize = 128;
/// The elements and text nodes of a formula. A larger formula is an error.
pub const MAX_NODES: usize = 10_000;
/// The most attributes of one element that the tree keeps.
pub const MAX_ATTRIBUTES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    NotMath,
    Malformed,
    TooDeep,
    TooLarge,
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let word = match self {
            MathError::NotMath => Word::ErrorNotMath,
            MathError::Malformed => Word::ErrorMalformed,
            MathError::TooDeep => Word::ErrorTooDeep,
            MathError::TooLarge => Word::ErrorTooLarge,
        };
        f.write_str(word.text())
    }
}

impl std::error::Error for MathError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Inline,
    Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    root: Node,
    description: Option<String>,
}

pub fn parse(source: &str) -> Result<Formula, MathError> {
    let mut root = parse::math_element(source)?;
    let description = description(&root);
    intent::remove_costly(&mut root);
    Ok(Formula { root, description })
}

/// `None`: the formula keeps its characters.
pub fn words_of(description: Option<&str>, mathml: &str) -> Option<String> {
    description
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(str::to_owned)
        .or_else(|| parse(mathml).ok().map(|f| f.words()))
        .filter(|w| !w.trim().is_empty())
}

fn description(root: &Node) -> Option<String> {
    let clean = |text: &str| Some(parse::collapse(text)).filter(|text| !text.is_empty());
    root.attr(names::ARIA_LABEL)
        .and_then(clean)
        .or_else(|| root.attr(names::ALTTEXT).and_then(clean))
        .or_else(|| {
            let semantics = speech::unwrap(root);
            let semantics = match semantics.kind {
                Kind::Semantics => semantics,
                _ => root
                    .children
                    .iter()
                    .find(|child| child.kind == Kind::Semantics)?,
            };
            semantics
                .children
                .iter()
                .filter(|child| child.kind == Kind::Annotation)
                .find(|child| {
                    child
                        .attr(names::ENCODING)
                        .is_some_and(|encoding| encoding.eq_ignore_ascii_case(names::TEXT_PLAIN))
                })
                .and_then(|annotation| clean(&annotation.text))
        })
        .or_else(|| root.attr(names::INTENT).and_then(intent::literal))
}

impl Formula {
    pub fn root(&self) -> &Node {
        &self.root
    }

    pub fn display(&self) -> Display {
        let block = self.root.attr(names::DISPLAY) == Some(names::BLOCK)
            || self.root.attr(names::MODE) == Some(names::DISPLAY);
        if block {
            Display::Block
        } else {
            Display::Inline
        }
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn words(&self) -> String {
        match &self.description {
            Some(description) => description.clone(),
            None => self.structure_words(),
        }
    }

    /// `language` is a folder of `locales/`. Another tag (`de-AT`) gives English words.
    pub fn words_in(&self, language: &str) -> String {
        match &self.description {
            Some(description) => description.clone(),
            None => speech::nodes_text_of(ryn_text::texts_of(language), &self.root.children),
        }
    }

    pub fn has_words(&self) -> bool {
        self.description.is_none() && speech::has_words(&self.root.children)
    }

    pub fn structure_words(&self) -> String {
        speech::nodes_text(&self.root.children)
    }

    pub fn parts(&self) -> Part {
        Part {
            role: Role::Math,
            words: self.words(),
            children: parts::content(&self.root.children, 0),
        }
    }
}
