//! The tree of a formula: one [`Node`] for each element of presentation MathML that
//! `crates/ryn-math/src/names.rs` names. Another element is [`Kind::Other`] and keeps its
//! children.

/// The kind of an element of MathML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// `math`, the root.
    Math,
    /// `mrow`, and `mfenced` after the parse (its fences become `mo` children).
    #[default]
    Row,
    /// `mi`.
    Identifier,
    /// `mn`.
    Number,
    /// `mo`.
    Operator,
    /// `mtext`, and text outside a token element.
    Text,
    /// `mspace`.
    Space,
    /// `ms`.
    StringLiteral,
    /// `mfrac`.
    Fraction,
    /// `msqrt`.
    SquareRoot,
    /// `mroot`: the base, then the index.
    Root,
    /// `msub`.
    Sub,
    /// `msup`.
    Sup,
    /// `msubsup`.
    SubSup,
    /// `munder`.
    Under,
    /// `mover`.
    Over,
    /// `munderover`.
    UnderOver,
    /// `mmultiscripts`.
    Multiscripts,
    /// `mprescripts`: the scripts after it are on the left of the base.
    PreScripts,
    /// `none`: an empty place of `mmultiscripts`.
    NoScript,
    /// `mtable`.
    Table,
    /// `mtr`.
    TableRow,
    /// `mlabeledtr`: its first cell is the label.
    LabeledRow,
    /// `mtd`.
    TableCell,
    /// `mstyle`.
    Style,
    /// `mpadded`.
    Padded,
    /// `mphantom`: it takes room and shows nothing.
    Phantom,
    /// `merror`.
    Error,
    /// `semantics`: its first child is the presentation.
    Semantics,
    /// `annotation`: its text.
    Annotation,
    /// `annotation-xml`.
    AnnotationXml,
    /// `menclose`.
    Enclose,
    /// `mfenced` during the parse only.
    Fenced,
    /// Another element, for example HTML in `annotation-xml`. It keeps its children.
    Other,
}

impl Kind {
    /// Whether the element holds text: `mi`, `mn`, `mo`, `mtext`, `ms`, and `annotation`.
    pub fn is_token(self) -> bool {
        matches!(
            self,
            Kind::Identifier
                | Kind::Number
                | Kind::Operator
                | Kind::Text
                | Kind::StringLiteral
                | Kind::Annotation
        )
    }
}

/// An element of a formula.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    pub kind: Kind,
    /// The text of a token element, with its references decoded, trimmed, and with each
    /// run of white space as one space. Empty for the other elements.
    pub text: String,
    /// The attributes, by local name in ASCII lowercase, with references decoded.
    pub attrs: Vec<(String, String)>,
    /// The child elements. A token element has none.
    pub children: Vec<Node>,
}

impl Node {
    /// The value of the attribute `name` (a local name in ASCII lowercase).
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The child at `index`, if the element has it.
    pub fn child(&self, index: usize) -> Option<&Node> {
        self.children.get(index)
    }

    pub(crate) fn token(kind: Kind, text: &str) -> Node {
        Node {
            kind,
            text: text.to_owned(),
            ..Node::default()
        }
    }
}
