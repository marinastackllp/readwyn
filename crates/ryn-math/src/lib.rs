//! Maths in a book: a MathML formula as a tree ([`parse`]), its words for speech
//! ([`Formula::words`]), and its parts for navigation ([`Formula::parts`]).
//!
//! The crate has no UI and no I/O. The module doc of `speech.rs` gives the speech style.
//! `docs/engine/maths.md` gives the parts and what AccessKit carries. Every English word is
//! in one table, [`words`].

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

/// The longest markup of one formula, in bytes. A longer formula is an error
/// (`docs/security.md`).
pub const MAX_SOURCE: usize = 1 << 20;
/// The deepest nesting of elements of a formula. A deeper formula is an error.
pub const MAX_DEPTH: usize = 128;
/// The most elements and text nodes of a formula. A larger formula is an error.
pub const MAX_NODES: usize = 10_000;
/// The most attributes of one element that the tree keeps.
pub const MAX_ATTRIBUTES: usize = 64;

/// Why a formula did not parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    /// The markup has no `math` element.
    NotMath,
    /// The markup is broken: for example, it ends inside a tag.
    Malformed,
    /// The formula nests deeper than [`MAX_DEPTH`].
    TooDeep,
    /// The formula is longer than [`MAX_SOURCE`] or has more than [`MAX_NODES`] nodes.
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

/// Where a formula shows: in a line of text, or as a block of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Inline,
    /// `display="block"` (or the legacy `mode="display"`).
    Block,
}

/// A parsed formula.
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    root: Node,
    description: Option<String>,
}

/// Parses the markup of one formula: a `math` element, with or without a namespace
/// prefix. Text and other elements around it are skipped.
pub fn parse(source: &str) -> Result<Formula, MathError> {
    let root = parse::math_element(source)?;
    let description = description(&root);
    Ok(Formula { root, description })
}

/// The description of the publisher: `aria-label`, else `alttext`, else an `annotation`
/// with the encoding `text/plain`, else an `intent` of the root that is a name alone.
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
    /// The `math` element.
    pub fn root(&self) -> &Node {
        &self.root
    }

    /// Whether the formula shows in a line or as a block.
    pub fn display(&self) -> Display {
        let block = self.root.attr(names::DISPLAY) == Some(names::BLOCK)
            || self.root.attr(names::MODE) == Some(names::DISPLAY);
        if block {
            Display::Block
        } else {
            Display::Inline
        }
    }

    /// The description of the publisher, if the formula has one: `aria-label`, `alttext`,
    /// an `annotation` in plain text, or an `intent` that is a name.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The words to speak: the description of the publisher if the formula has one, else
    /// the words made from the structure ([`Formula::structure_words`]). With a
    /// description, [`Formula::structure_words`] and [`Formula::parts`] still give the
    /// structure.
    pub fn words(&self) -> String {
        match &self.description {
            Some(description) => description.clone(),
            None => self.structure_words(),
        }
    }

    /// The words made from the structure, for example "the fraction x plus 1, over 2, end
    /// fraction". A pause is a comma, a colon, or a semicolon.
    pub fn structure_words(&self) -> String {
        speech::nodes_text(&self.root.children)
    }

    /// The parts of the formula for navigation and for braille: a tree of [`Part`]s, each
    /// with its [`Role`] and the words of the part alone. The root has the role
    /// [`Role::Math`] and the words of [`Formula::words`]; the parts under it come from the
    /// structure, also when the formula has a description of the publisher.
    pub fn parts(&self) -> Part {
        Part {
            role: Role::Math,
            words: self.words(),
            children: parts::content(&self.root.children, 0),
        }
    }
}
