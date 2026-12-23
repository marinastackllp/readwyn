#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    Math,
    #[default]
    Row,
    Identifier,
    Number,
    Operator,
    Text,
    Space,
    StringLiteral,
    Fraction,
    SquareRoot,
    Root,
    Sub,
    Sup,
    SubSup,
    Under,
    Over,
    UnderOver,
    Multiscripts,
    PreScripts,
    NoScript,
    Table,
    TableRow,
    LabeledRow,
    TableCell,
    Style,
    Padded,
    Phantom,
    Error,
    Semantics,
    Annotation,
    AnnotationXml,
    Enclose,
    Fenced,
    Other,
}

impl Kind {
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

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    pub kind: Kind,
    pub text: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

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
