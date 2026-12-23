//! The end words ("end fraction") stay, also at the end of the formula: without them, (x + 1)/(2 +
//! y) and (x + 1)/2 + y sound alike.

use std::slice;

use ryn_text::Texts;

use crate::intent::{self, Intent};
use crate::layout::{self, Class};
use crate::names;
use crate::symbols::{self, Fence, Operator, Pause};
use crate::tree::{Kind, Node};
use crate::words::{self, Word};

/// The nesting of the elements and the fenced groups. The parts deeper than it say nothing.
pub(crate) const MAX_SPEECH_DEPTH: usize = 2 * crate::MAX_DEPTH;
/// The fenced groups open at one time in one row. A deeper open fence speaks as an operator.
const MAX_FENCE_NESTING: usize = 32;

pub(crate) struct Out {
    texts: &'static Texts,
    has_words: bool,
    pieces: Vec<Piece>,
}

enum Piece {
    Text(String),
    Pause(Pause),
}

impl Out {
    fn new(texts: &'static Texts) -> Out {
        Out {
            texts,
            has_words: false,
            pieces: Vec::new(),
        }
    }

    fn word(&mut self, word: Word) {
        self.has_words = true;
        self.text(word.text_of(self.texts));
    }

    fn fill(&mut self, word: Word, values: &[(&str, &str)]) {
        self.has_words = true;
        self.text(&word.fill_of(self.texts, values));
    }

    fn text(&mut self, text: &str) {
        if !text.is_empty() {
            self.pieces.push(Piece::Text(text.to_owned()));
        }
    }

    fn pause(&mut self, pause: Pause) {
        self.pieces.push(Piece::Pause(pause));
    }

    fn end(&mut self, word: Word) {
        self.pause(Pause::Comma);
        self.word(word);
        self.pause(Pause::Comma);
    }

    fn append(&mut self, other: Out) {
        self.has_words |= other.has_words;
        self.pieces.extend(other.pieces);
    }

    pub(crate) fn render(&self) -> String {
        let mut text = String::new();
        let mut pending: Option<Pause> = None;
        for piece in &self.pieces {
            match piece {
                Piece::Pause(pause) => pending = pending.max(Some(*pause)),
                Piece::Text(words) => {
                    if !text.is_empty() {
                        match pending {
                            Some(Pause::Comma) => text.push(','),
                            Some(Pause::Colon) => text.push(':'),
                            Some(Pause::Semicolon) => text.push(';'),
                            None => {}
                        }
                        text.push(' ');
                    }
                    text.push_str(words);
                    pending = None;
                }
            }
        }
        text
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Ctx {
    depth: usize,
    in_fraction: bool,
    in_matrix: bool,
}

impl Ctx {
    fn deeper(self) -> Ctx {
        Ctx {
            depth: self.depth + 1,
            ..self
        }
    }

    fn too_deep(self) -> bool {
        self.depth > MAX_SPEECH_DEPTH
    }
}

pub(crate) fn row_text(row: &Node, in_matrix: bool) -> String {
    let mut out = Out::new(ryn_text::texts());
    let ctx = Ctx {
        in_matrix,
        ..Ctx::default()
    };
    node_words(row, ctx, &mut out);
    out.render()
}

pub(crate) fn nodes_text(nodes: &[Node]) -> String {
    nodes_text_of(ryn_text::texts(), nodes)
}

pub(crate) fn has_words(nodes: &[Node]) -> bool {
    let mut out = Out::new(ryn_text::texts());
    row_words(nodes, Ctx::default(), &mut out);
    out.has_words
}

pub(crate) fn nodes_text_of(texts: &'static Texts, nodes: &[Node]) -> String {
    let mut out = Out::new(texts);
    row_words(nodes, Ctx::default(), &mut out);
    out.render()
}

pub(crate) fn marks_text(marks: &[Word]) -> String {
    let mut out = Out::new(ryn_text::texts());
    marks.iter().for_each(|mark| out.word(*mark));
    out.render()
}

pub(crate) fn item_text(item: &Item<'_>) -> String {
    let mut out = Out::new(ryn_text::texts());
    item_words(item, Ctx::default(), &mut out);
    out.render()
}

#[derive(Debug)]
pub(crate) enum Item<'a> {
    Node(&'a Node),
    /// A fence without a partner in a closed bracket. As a `Node`, "∣" says "divides".
    Fence(&'a Node),
    Fenced(Fenced<'a>),
}

#[derive(Debug)]
pub(crate) struct Fenced<'a> {
    pub(crate) open: &'a Node,
    pub(crate) close: &'a Node,
    pub(crate) inner: Vec<Item<'a>>,
}

impl Fenced<'_> {
    fn chars(&self) -> (char, char) {
        let first = |node: &Node| node.text.chars().next().unwrap_or(' ');
        (first(self.open), first(self.close))
    }

    fn is_parens(&self) -> bool {
        self.chars() == ('(', ')')
    }

    pub(crate) fn binomial(&self) -> Option<&Node> {
        match self.inner.as_slice() {
            [Item::Node(node)] if self.is_parens() => Some(unwrap(node))
                .filter(|node| is_stack(node) && node.attr(names::INTENT).is_none()),
            _ => None,
        }
    }

    pub(crate) fn table(&self) -> Option<&Node> {
        match self.inner.as_slice() {
            [Item::Node(node)] => Some(unwrap(node)).filter(|node| node.kind == Kind::Table),
            _ => None,
        }
    }
}

pub(crate) fn ignorable(node: &Node) -> bool {
    matches!(
        node.kind,
        Kind::Space
            | Kind::Phantom
            | Kind::NoScript
            | Kind::PreScripts
            | Kind::Annotation
            | Kind::AnnotationXml
    ) || (node.kind == Kind::Operator && node.text.is_empty())
}

fn operator_word(node: &Node) -> Option<Word> {
    if node.kind != Kind::Operator {
        return None;
    }
    match symbols::single(&node.text).and_then(symbols::operator)? {
        Operator::Word(word) => Some(word),
        Operator::Pause(_) | Operator::Silent => None,
    }
}

fn is_sign(node: &Node) -> bool {
    matches!(
        operator_word(node),
        Some(Word::Plus | Word::Minus | Word::PlusOrMinus | Word::MinusOrPlus)
    )
}

fn needs_operand(items: &[Item<'_>]) -> bool {
    let (before, last) = match items {
        [] => return true,
        [.., Item::Fenced(_) | Item::Fence(_)] => return false,
        [before @ .., Item::Node(last)] => (before, unwrap(last)),
    };
    let ends_operand = |item: &Item<'_>| match item {
        Item::Fenced(_) | Item::Fence(_) => true,
        Item::Node(node) => {
            matches!(layout::class(node), Class::Ordinary | Class::Close)
                && operator_word(node) != Some(Word::DividedBy)
        }
    };
    match layout::class(last) {
        // A "·" without a left operand is a placeholder, as in |·| and |x - ·|.
        Class::Binary => is_sign(last) || before.last().is_some_and(ends_operand),
        Class::Relation
        | Class::Punctuation
        | Class::LargeOperator
        | Class::Function
        | Class::Invisible => true,
        Class::Ordinary => operator_word(last) == Some(Word::DividedBy),
        Class::Open | Class::Close | Class::Bar => false,
    }
}

fn starts_operand(node: &Node) -> bool {
    match layout::class(node) {
        Class::Relation | Class::Punctuation | Class::Close => false,
        Class::Binary => operator_word(node) == Some(Word::Minus),
        _ => true,
    }
}

fn is_same_sign(a: &Node, b: &Node) -> bool {
    a.kind == b.kind && a.text == b.text
}

fn is_marked_fence(sign: &Node) -> bool {
    matches!(sign.attr(names::FORM), Some(names::PREFIX | names::POSTFIX))
        || sign.attr(names::FENCE) == Some(names::TRUE)
        // KaTeX writes this attribute on the bars of a norm, and not on \parallel and \mid.
        || sign.attr(names::STRETCHY).is_some()
}

fn is_separator(item: &Item<'_>) -> bool {
    let Item::Node(node) = item else {
        return false;
    };
    let node = unwrap(node);
    match node.kind {
        Kind::Text => true,
        Kind::Operator => matches!(
            symbols::single(&node.text).and_then(symbols::operator),
            Some(
                Operator::Pause(_)
                    | Operator::Word(Word::Implies | Word::ImpliedBy | Word::IfAndOnlyIf)
            )
        ),
        _ => false,
    }
}

fn are_relations(parent: &Frame<'_>, pair: &Frame<'_>, rest: &[&Node]) -> bool {
    let (Some(open), [close, after @ ..]) = (pair.open, rest) else {
        return false;
    };
    let Some(next) = after.first().map(|next| unwrap(next)) else {
        return false;
    };
    let after_operand = parent.items.last().is_some_and(|last| match last {
        Item::Fenced(fenced) => !is_same_sign(fenced.open, open),
        _ => !is_separator(last) && !needs_operand(&parent.items),
    });
    if !matches!(operator_word(open), Some(Word::Divides | Word::Parallel))
        || is_marked_fence(open)
        || is_marked_fence(close)
        || !after_operand
    {
        return false;
    }
    let clause_has = |class: Class| {
        let clause = parent.items.iter().rev();
        clause
            .take_while(|item| !is_separator(item))
            .any(|item| matches!(item, Item::Node(node) if layout::class(node) == class))
    };
    if clause_has(Class::LargeOperator) {
        return false;
    }
    let is_term =
        layout::class(next) == Class::Ordinary && !matches!(next.kind, Kind::Operator | Kind::Text);
    let between = pair.items.get(1..pair.items.len() - 1).unwrap_or_default();
    if between.iter().any(is_separator) {
        return match layout::class(next) {
            Class::Open | Class::Function | Class::LargeOperator => true,
            Class::Binary => operator_word(next) == Some(Word::Minus),
            Class::Bar => {
                !is_same_sign(next, close)
                    && !parent.open.is_some_and(|open| is_same_sign(open, next))
            }
            _ => is_term,
        };
    }
    let after_norm = parent
        .items
        .iter()
        .any(|item| matches!(item, Item::Fenced(fenced) if is_same_sign(fenced.open, open)));
    let last_sign = rest.iter().rposition(|node| is_same_sign(node, close));
    let last_closes = last_sign
        .and_then(|at| rest.get(at + 1))
        .is_none_or(|next| !starts_operand(next));
    is_term && !after_norm && !last_closes && !clause_has(Class::Relation)
}

struct Frame<'a> {
    open: Option<&'a Node>,
    items: Vec<Item<'a>>,
}

impl Frame<'_> {
    fn fence(&self) -> Option<Fence> {
        self.open.and_then(|open| symbols::fence(&open.text))
    }

    fn opens_with(&self, word: Word) -> bool {
        self.open
            .and_then(|open| symbols::single(&open.text))
            .and_then(symbols::fence_word)
            == Some(word)
    }
}

fn frame_of_close(stack: &[Frame<'_>], close: &Node) -> Option<usize> {
    let top = stack.len().checked_sub(1).filter(|top| *top > 0)?;
    let is_bar = |at: usize| stack[at].fence() == Some(Fence::Both);
    let is_angle = |at: usize| stack[at].opens_with(Word::OpenAngle);
    if !is_bar(top) {
        return Some(top);
    }
    let mut brackets = (1..top).rev().filter(|at| !is_bar(*at));
    let bracket =
        if symbols::single(&close.text).and_then(symbols::fence_word) == Some(Word::CloseAngle) {
            brackets.next().filter(|at| {
                let ket = *at + 1 == top && needs_operand(&stack[*at].items);
                is_angle(*at) && !ket
            })
        } else {
            brackets.find(|at| !(is_angle(*at) && is_bar(*at + 1)))
        };
    Some(bracket.unwrap_or(top))
}

fn in_closed_bracket(item: Item<'_>) -> Item<'_> {
    match item {
        Item::Node(node)
            if node.kind == Kind::Operator && symbols::fence(&node.text) == Some(Fence::Both) =>
        {
            Item::Fence(node)
        }
        _ => item,
    }
}

fn leave_open(stack: &mut Vec<Frame<'_>>, keep: usize) {
    while stack.len() > keep {
        if let Some(frame) = stack.pop()
            && let Some(parent) = stack.last_mut()
        {
            parent.items.extend(frame.open.map(Item::Node));
            parent.items.extend(frame.items);
        }
    }
}

pub(crate) fn group(children: &[Node]) -> Vec<Item<'_>> {
    let mut stack = vec![Frame {
        open: None,
        items: Vec::new(),
    }];
    let children: Vec<&Node> = children.iter().filter(|child| !ignorable(child)).collect();
    for (at, &child) in children.iter().enumerate() {
        let fence = (child.kind == Kind::Operator)
            .then(|| symbols::fence(&child.text))
            .flatten();
        let mut closes = match fence {
            Some(Fence::Close) => frame_of_close(&stack, child),
            // No use of the attribute `form`: pandoc writes "postfix" on both bars of \|x\|, and
            // "prefix" on both bars of \bigl|x\bigr|.
            Some(Fence::Both) => {
                let operand_follows = children
                    .get(at + 1)
                    .is_some_and(|next| starts_operand(next));
                stack
                    .last()
                    .filter(|top| {
                        top.open.is_some_and(|open| open.text == child.text)
                            && !top.items.is_empty()
                            && !(operand_follows && needs_operand(&top.items))
                    })
                    .map(|_| stack.len() - 1)
            }
            _ => None,
        };
        if closes.is_some()
            && fence == Some(Fence::Both)
            && let [.., parent, pair] = stack.as_slice()
            && are_relations(parent, pair, &children[at..])
        {
            let keep = stack.len() - 1;
            leave_open(&mut stack, keep);
            closes = None;
        }
        let room = stack.len() <= MAX_FENCE_NESTING;
        if let Some(at) = closes {
            leave_open(&mut stack, at + 1);
            if let Some(frame) = stack.pop()
                && let (Some(open), Some(parent)) = (frame.open, stack.last_mut())
            {
                let inner = match fence {
                    Some(Fence::Close) => frame.items.into_iter().map(in_closed_bracket).collect(),
                    _ => frame.items,
                };
                parent.items.push(Item::Fenced(Fenced {
                    open,
                    close: child,
                    inner,
                }));
            }
        } else if room && matches!(fence, Some(Fence::Open | Fence::Both)) {
            stack.push(Frame {
                open: Some(child),
                items: Vec::new(),
            });
        } else if let Some(frame) = stack.last_mut() {
            frame.items.push(Item::Node(child));
        }
    }
    leave_open(&mut stack, 1);
    stack.pop().map(|frame| frame.items).unwrap_or_default()
}

pub(crate) fn unwrap(node: &Node) -> &Node {
    let mut node = node;
    loop {
        let next = match node.kind {
            Kind::Row | Kind::Style | Kind::Padded | Kind::Math | Kind::Other => {
                let mut meaningful = node.children.iter().filter(|c| !ignorable(c));
                match (meaningful.next(), meaningful.next()) {
                    (Some(only), None) if only.attr(names::INTENT).is_none() => only,
                    _ => return node,
                }
            }
            Kind::Semantics => match node.child(0) {
                Some(first) => first,
                None => return node,
            },
            _ => return node,
        };
        if node.attr(names::INTENT).is_some() {
            return node;
        }
        node = next;
    }
}

fn only(nodes: &[Node]) -> Option<&Node> {
    let mut meaningful = nodes.iter().filter(|c| !ignorable(c));
    match (meaningful.next(), meaningful.next()) {
        (Some(only), None) => Some(unwrap(only)),
        _ => None,
    }
}

fn digits(node: &Node) -> Option<u32> {
    let text = symbols::plain_text(&node.text);
    (node.kind == Kind::Number && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

pub(crate) fn is_stack(node: &Node) -> bool {
    node.kind == Kind::Fraction && !layout::has_bar(node)
}

fn common_fraction(node: &Node) -> Option<(Word, Word)> {
    if node.kind != Kind::Fraction || is_stack(node) {
        return None;
    }
    let numerator = digits(unwrap(node.child(0)?))?;
    let denominator = digits(unwrap(node.child(1)?))?;
    Some((
        Word::numerator(numerator)?,
        Word::denominator(denominator, numerator > 1)?,
    ))
}

fn is_minus(node: &Node) -> bool {
    node.kind == Kind::Operator && matches!(node.text.as_str(), "-" | "\u{2212}")
}

pub(crate) fn is_simple(node: &Node) -> bool {
    let node = unwrap(node);
    if node.attr(names::INTENT).is_some() {
        return false;
    }
    match node.kind {
        Kind::Identifier | Kind::Number | Kind::Text | Kind::StringLiteral => true,
        Kind::Fraction => common_fraction(node).is_some(),
        Kind::Row => {
            let meaningful: Vec<&Node> = node.children.iter().filter(|c| !ignorable(c)).collect();
            matches!(meaningful.as_slice(), [minus, item]
                if is_minus(minus) && matches!(unwrap(item).kind, Kind::Identifier | Kind::Number))
        }
        _ => false,
    }
}

fn is_negative(node: &Node) -> bool {
    let item = unwrap(node);
    match item.kind {
        Kind::Row => is_simple(item),
        Kind::Number => item.text.starts_with(['-', '\u{2212}']),
        _ => false,
    }
}

fn is_simple_content(nodes: &[Node]) -> bool {
    only(nodes).is_some_and(is_simple)
}

fn node_words(node: &Node, ctx: Ctx, out: &mut Out) {
    if ctx.too_deep() {
        return;
    }
    let ctx = ctx.deeper();
    if let Some(text) = node.attr(names::INTENT)
        && intent_words(node, text, ctx, out)
    {
        return;
    }
    if let Some(large) = large(node) {
        large_words(&large, ctx, out);
        return;
    }
    if !ignorable(node)
        && let Some(letter) = symbols::single(&node.text).and_then(symbols::double_struck)
    {
        double_struck_words(letter, out);
        return;
    }
    match node.kind {
        Kind::Math
        | Kind::Row
        | Kind::Style
        | Kind::Padded
        | Kind::Error
        | Kind::Other
        | Kind::TableCell
        | Kind::Fenced => row_words(&node.children, ctx, out),
        Kind::Semantics => {
            if let Some(first) = node.child(0) {
                node_words(first, ctx, out);
            }
        }
        Kind::Annotation
        | Kind::AnnotationXml
        | Kind::Phantom
        | Kind::Space
        | Kind::NoScript
        | Kind::PreScripts => {}
        Kind::Identifier => identifier_words(node, out),
        Kind::Number | Kind::Text | Kind::StringLiteral => {
            out.text(&symbols::plain_text(&node.text));
        }
        Kind::Operator => operator_words(&node.text, out),
        Kind::Fraction if is_stack(node) => stack_words(node, Word::OnTopOf, ctx, out),
        Kind::Fraction => fraction_words(node, ctx, out),
        Kind::SquareRoot => root_words(&node.children, None, ctx, out),
        Kind::Root => root_words(
            node.child(0).map(slice::from_ref).unwrap_or_default(),
            node.child(1),
            ctx,
            out,
        ),
        Kind::Sub | Kind::Sup | Kind::SubSup => script_words(node, ctx, out),
        Kind::Under | Kind::Over | Kind::UnderOver => under_over_words(node, ctx, out),
        Kind::Multiscripts => multiscript_words(node, ctx, out),
        Kind::Table => table_words(node, TableKind::Table, ctx, out),
        Kind::TableRow | Kind::LabeledRow => {
            for (index, cell) in table_cells(node).enumerate() {
                if index > 0 {
                    out.pause(Pause::Comma);
                }
                cell_words(cell, ctx, out);
            }
        }
        Kind::Enclose => enclose_words(node, ctx, out),
    }
}

fn cell_words(cell: &Node, ctx: Ctx, out: &mut Out) {
    let start = out.pieces.len();
    node_words(cell, ctx, out);
    let is_blank = out.pieces[start..].iter().all(|piece| match piece {
        Piece::Text(text) => symbols::is_blank(text),
        Piece::Pause(_) => true,
    });
    if ctx.in_matrix && is_blank {
        out.pieces.truncate(start);
        out.word(Word::Blank);
    }
}

fn row_words(children: &[Node], ctx: Ctx, out: &mut Out) {
    items_words(&group(children), ctx, out);
}

fn item_words(item: &Item<'_>, ctx: Ctx, out: &mut Out) {
    match item {
        Item::Node(node) => node_words(node, ctx, out),
        Item::Fence(node) => fence_words(node, out),
        Item::Fenced(fenced) => fenced_words(fenced, ctx.deeper(), out),
    }
}

fn is_operand(item: &Item<'_>) -> bool {
    match item {
        Item::Fenced(_) => true,
        Item::Fence(_) => false,
        Item::Node(node) => unwrap(node).kind != Kind::Operator,
    }
}

fn is_apply_function(item: Option<&Item<'_>>) -> bool {
    matches!(item, Some(Item::Node(node))
        if node.kind == Kind::Operator && node.text == symbols::APPLY_FUNCTION.to_string())
}

fn is_simple_list(items: &[Item<'_>]) -> bool {
    items.len() % 2 == 1
        && items.iter().enumerate().all(|(index, item)| match item {
            Item::Node(node) if index % 2 == 0 => is_simple(node),
            Item::Node(node) => {
                node.kind == Kind::Operator
                    && symbols::single(&node.text)
                        .and_then(symbols::operator)
                        .is_some_and(|op| op == Operator::Pause(Pause::Comma))
            }
            Item::Fence(_) | Item::Fenced(_) => false,
        })
}

fn only_fenced(node: &Node) -> Option<Fenced<'_>> {
    let row = unwrap(node);
    if row.kind != Kind::Row {
        return None;
    }
    let mut items = group(&row.children);
    match items.pop() {
        Some(Item::Fenced(fenced)) if items.is_empty() => Some(fenced),
        _ => None,
    }
}

fn function_name(node: &Node) -> Option<&Node> {
    let node = unwrap(node);
    let name = match node.kind {
        Kind::Sub | Kind::Sup | Kind::SubSup => unwrap(node.child(0)?),
        _ => node,
    };
    (name.kind == Kind::Identifier).then_some(name)
}

fn is_function_head(items: &[Item<'_>]) -> bool {
    let Some(Item::Node(node)) = items.first() else {
        return false;
    };
    let Some(name) = function_name(node) else {
        return false;
    };
    if names::function(&name.text).is_some() || is_apply_function(items.get(1)) {
        return true;
    }
    let letter = symbols::single(&name.text).is_some_and(char::is_alphabetic);
    letter
        && matches!(items.get(1), Some(Item::Fenced(fenced))
            if fenced.is_parens() && is_simple_list(&fenced.inner))
}

fn items_words(items: &[Item<'_>], ctx: Ctx, out: &mut Out) {
    let mut at = 0;
    while at < items.len() {
        let rest = &items[at..];
        if let Some(Item::Node(node)) = rest.first()
            && large(node).is_some()
        {
            item_words(&rest[0], ctx, out);
            if rest.get(1).is_some_and(is_operand) {
                out.word(Word::Of);
            }
            at += 1;
            continue;
        }
        if is_function_head(rest) {
            item_words(&rest[0], ctx, out);
            let mut next = 1;
            if is_apply_function(rest.get(next)) {
                next += 1;
            }
            if let Some(argument) = rest.get(next).filter(|item| is_operand(item)) {
                out.word(Word::Of);
                let nested = match argument {
                    Item::Node(node) if unwrap(node).attr(names::INTENT).is_none() => {
                        only_fenced(node)
                    }
                    _ => None,
                };
                let fenced = match argument {
                    Item::Fenced(fenced) => Some(fenced),
                    Item::Node(_) | Item::Fence(_) => nested.as_ref(),
                };
                match fenced.filter(|f| f.is_parens() && is_simple_list(&f.inner)) {
                    Some(fenced) => items_words(&fenced.inner, ctx, out),
                    None => item_words(argument, ctx, out),
                }
                next += 1;
            }
            at += next;
            continue;
        }
        item_words(&rest[0], ctx, out);
        at += 1;
    }
}

fn fenced_words(fenced: &Fenced<'_>, ctx: Ctx, out: &mut Out) {
    if ctx.too_deep() {
        return;
    }
    let (open, close) = fenced.chars();
    if let Some(table) = fenced.table() {
        let kind = if symbols::is_bar(open) && symbols::is_bar(close) {
            TableKind::Determinant
        } else {
            TableKind::Matrix
        };
        table_words(table, kind, ctx, out);
        return;
    }
    if let Some(stack) = fenced.binomial() {
        stack_words(stack, Word::Choose, ctx, out);
        return;
    }
    let simple = matches!(fenced.inner.as_slice(), [Item::Node(node)] if is_simple(node));
    if let Some((start, end)) = symbols::named_pair(open, close) {
        if simple {
            out.word(start);
            items_words(&fenced.inner, ctx, out);
        } else {
            out.word(Word::The);
            out.word(start);
            items_words(&fenced.inner, ctx, out);
            out.end(end);
        }
        return;
    }
    let negative = matches!(fenced.inner.as_slice(), [Item::Node(node)] if is_negative(node));
    if simple && !negative && fenced.is_parens() {
        items_words(&fenced.inner, ctx, out);
        return;
    }
    fence_words(fenced.open, out);
    items_words(&fenced.inner, ctx, out);
    fence_words(fenced.close, out);
}

fn fence_words(node: &Node, out: &mut Out) {
    match symbols::single(&node.text).and_then(symbols::fence_word) {
        Some(word) => out.word(word),
        None => out.text(&node.text),
    }
}

fn double_struck_words(capital: char, out: &mut Out) {
    let letter = capital.to_string();
    let letter = Word::Capital.fill_of(out.texts, &[(words::LETTER, &letter)]);
    out.fill(Word::DoubleStruck, &[(words::LETTER, &letter)]);
}

fn identifier_words(node: &Node, out: &mut Out) {
    let text = symbols::plain_text(&node.text);
    let text = text.as_str();
    if let Some(word) = names::function(text) {
        out.word(word);
        return;
    }
    let Some(c) = symbols::single(text) else {
        out.text(text);
        return;
    };
    let texts = out.texts;
    if let Some((word, is_capital)) = symbols::greek(c) {
        if is_capital {
            out.fill(Word::Capital, &[(words::LETTER, word.text_of(texts))]);
        } else {
            out.word(word);
        }
    } else if c.is_ascii_uppercase() {
        if node.attr(names::MATHVARIANT) == Some(names::DOUBLE_STRUCK) {
            double_struck_words(c, out);
        } else {
            out.fill(Word::Capital, &[(words::LETTER, text)]);
        }
    } else if let Some(word) = symbols::symbol(c) {
        out.word(word);
    } else {
        out.text(text);
    }
}

fn operator_words(text: &str, out: &mut Out) {
    let text = symbols::plain_text(text);
    let text = text.as_str();
    if let Some(c) = symbols::single(text) {
        match symbols::operator(c) {
            Some(Operator::Word(word)) => out.word(word),
            Some(Operator::Pause(pause)) => out.pause(pause),
            Some(Operator::Silent) => {}
            None => match symbols::fence_word(c) {
                Some(word) => out.word(word),
                None => out.text(text),
            },
        }
        return;
    }
    if let Some(word) = names::operator_name(text)
        .or_else(|| names::function(text))
        .or_else(|| symbols::superscript_mark(text))
    {
        out.word(word);
        return;
    }
    out.text(text);
}

fn fraction_words(node: &Node, ctx: Ctx, out: &mut Out) {
    if let Some((numerator, denominator)) = common_fraction(node) {
        out.word(numerator);
        out.word(denominator);
        return;
    }
    let (numerator, denominator) = (node.child(0), node.child(1));
    let simple =
        !ctx.in_fraction && numerator.is_some_and(is_simple) && denominator.is_some_and(is_simple);
    if simple {
        numerator.inspect(|n| node_words(n, ctx, out));
        out.word(Word::Over);
        denominator.inspect(|d| node_words(d, ctx, out));
        return;
    }
    let inner = Ctx {
        in_fraction: true,
        ..ctx
    };
    out.word(Word::TheFraction);
    numerator.inspect(|n| node_words(n, inner, out));
    out.pause(Pause::Comma);
    out.word(Word::Over);
    denominator.inspect(|d| node_words(d, inner, out));
    out.end(Word::EndFraction);
}

fn stack_words(stack: &Node, between: Word, ctx: Ctx, out: &mut Out) {
    let part = |node: Option<&Node>, out: &mut Out| {
        if let Some(node) = node.filter(|node| is_negative(node)) {
            quantity_words(node, ctx, out);
        } else {
            base_words(node, ctx, out);
        }
    };
    part(stack.child(0), out);
    out.word(between);
    part(stack.child(1), out);
}

fn root_words(radicand: &[Node], index: Option<&Node>, ctx: Ctx, out: &mut Out) {
    let simple = is_simple_content(radicand);
    let index = index.map(unwrap);
    let texts = out.texts;
    let head = match index {
        None => Some(Word::SquareRootOf.text_of(texts).to_owned()),
        Some(index) => match digits(index) {
            Some(2) => Some(Word::SquareRootOf.text_of(texts).to_owned()),
            Some(3) => Some(Word::CubeRootOf.text_of(texts).to_owned()),
            Some(n) => Word::ordinal(n).map(|ordinal| {
                format!(
                    "{} {}",
                    ordinal.text_of(texts),
                    Word::OrdinalRootOf.text_of(texts)
                )
            }),
            None => None,
        }
        .or_else(|| {
            is_simple(index).then(|| {
                let mut number = Out::new(texts);
                node_words(index, Ctx::default(), &mut number);
                Word::IndexRootOf.fill_of(texts, &[(words::NUMBER, &number.render())])
            })
        }),
    };
    match (head, index) {
        (Some(head), _) => {
            if !simple {
                out.word(Word::The);
            }
            out.has_words = true;
            out.text(&head);
            row_words(radicand, ctx, out);
            if !simple {
                out.end(Word::EndRoot);
            }
        }
        (None, index) => {
            out.word(Word::RootWithIndex);
            index.inspect(|i| node_words(i, ctx, out));
            out.pause(Pause::Comma);
            out.word(Word::Of);
            row_words(radicand, ctx, out);
            out.end(Word::EndRoot);
        }
    }
}

fn is_bounded(node: &Node) -> bool {
    let node = unwrap(node);
    if is_simple(node) {
        return true;
    }
    match node.kind {
        Kind::Sub | Kind::Sup | Kind::SubSup | Kind::Under | Kind::Over | Kind::UnderOver => {
            node.child(0).is_some_and(is_bounded)
        }
        Kind::SquareRoot | Kind::Root | Kind::Table | Kind::Enclose => true,
        Kind::Fraction => !is_stack(node),
        Kind::Row => only_fenced(node).is_some_and(|fenced| fenced.binomial().is_none()),
        Kind::Operator => true,
        _ => false,
    }
}

fn base_words(base: Option<&Node>, ctx: Ctx, out: &mut Out) {
    let Some(base) = base else { return };
    let base_is_simple_fraction = unwrap(base).kind == Kind::Fraction
        && common_fraction(unwrap(base)).is_none()
        && !ctx.in_fraction
        && unwrap(base).children.iter().all(is_simple);
    if is_bounded(base) && !base_is_simple_fraction {
        node_words(base, ctx, out);
    } else {
        quantity_words(base, ctx, out);
    }
}

fn quantity_words(node: &Node, ctx: Ctx, out: &mut Out) {
    out.word(Word::Quantity);
    node_words(node, ctx, out);
    out.end(Word::EndQuantity);
}

pub(crate) fn script_marks(script: &Node) -> Option<Vec<Word>> {
    let inner = unwrap(script);
    let mark = |node: &Node| {
        (node.kind.is_token() && node.attr(names::INTENT).is_none())
            .then(|| symbols::script_mark(&node.text))
            .flatten()
    };
    if inner.kind != Kind::Row || inner.attr(names::INTENT).is_some() {
        return mark(inner).map(|word| vec![word]);
    }
    let tokens = inner.children.iter().filter(|child| !ignorable(child));
    let marks: Vec<Word> = tokens.map(mark).collect::<Option<_>>()?;
    (!marks.is_empty()).then_some(marks)
}

pub(crate) fn superscript_marks(script: &Node) -> Option<Vec<Word>> {
    let inner = unwrap(script);
    inner
        .kind
        .is_token()
        .then(|| symbols::superscript_mark(&inner.text))
        .flatten()
        .map(|word| vec![word])
        .or_else(|| script_marks(script))
}

fn mark_or_node_words(script: &Node, ctx: Ctx, out: &mut Out) {
    match script_marks(script) {
        Some(marks) => marks.into_iter().for_each(|mark| out.word(mark)),
        None => node_words(script, ctx, out),
    }
}

fn is_simple_script(script: &Node) -> bool {
    is_simple(script) || script_marks(script).is_some()
}

fn subscript_words(script: &Node, ctx: Ctx, out: &mut Out) {
    if is_simple_script(script) {
        out.word(Word::Sub);
        mark_or_node_words(script, ctx, out);
    } else {
        out.word(Word::WithSubscript);
        node_words(script, ctx, out);
        out.end(Word::EndSubscript);
    }
}

fn superscript_words(script: &Node, ctx: Ctx, out: &mut Out) {
    if let Some(marks) = superscript_marks(script) {
        marks.into_iter().for_each(|mark| out.word(mark));
        return;
    }
    match digits(unwrap(script)) {
        Some(2) => return out.word(Word::Squared),
        Some(3) => return out.word(Word::Cubed),
        Some(n) => {
            if let Some(ordinal) = Word::ordinal(n) {
                out.word(Word::ToThe);
                out.word(ordinal);
                out.word(Word::OrdinalPower);
                return;
            }
        }
        None => {}
    }
    if is_simple(script) {
        out.word(Word::ToThe);
        node_words(script, ctx, out);
    } else {
        out.word(Word::ToThePower);
        node_words(script, ctx, out);
        out.end(Word::EndPower);
    }
}

fn script_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let base = node.child(0);
    let (sub, sup) = match node.kind {
        Kind::Sub => (node.child(1), None),
        Kind::Sup => (None, node.child(1)),
        _ => (node.child(1), node.child(2)),
    };
    let function = base
        .map(unwrap)
        .filter(|b| b.kind == Kind::Identifier && names::function(&b.text).is_some());
    if let (Some(function), Some(sub)) = (function, sub) {
        identifier_words(function, out);
        out.word(Word::Base);
        mark_or_node_words(sub, ctx, out);
    } else {
        base_words(base, ctx, out);
        sub.inspect(|sub| subscript_words(sub, ctx, out));
    }
    sup.inspect(|sup| superscript_words(sup, ctx, out));
}

pub(crate) struct Large<'a> {
    word: Word,
    lower: Option<&'a Node>,
    upper: Option<&'a Node>,
    range: bool,
}

pub(crate) fn large(node: &Node) -> Option<Large<'_>> {
    let (base, lower, upper) = match node.kind {
        Kind::Operator => (node, None, None),
        Kind::Sub | Kind::Under => (node.child(0)?, node.child(1), None),
        Kind::Sup | Kind::Over => (node.child(0)?, None, node.child(1)),
        Kind::SubSup | Kind::UnderOver => (node.child(0)?, node.child(1), node.child(2)),
        _ => return None,
    };
    let base = unwrap(base);
    match base.kind {
        Kind::Operator => Some(Large {
            word: symbols::single(&base.text).and_then(symbols::large_operator)?,
            lower,
            upper,
            range: false,
        }),
        Kind::Identifier if lower.is_some() && matches!(node.kind, Kind::Under | Kind::Sub) => {
            Some(Large {
                word: names::limit(&base.text)?,
                lower,
                upper,
                range: true,
            })
        }
        _ => None,
    }
}

fn large_words(large: &Large<'_>, ctx: Ctx, out: &mut Out) {
    out.word(large.word);
    match (large.lower, large.upper) {
        (Some(lower), Some(upper)) if !large.range => {
            out.word(Word::From);
            mark_or_node_words(lower, ctx, out);
            out.word(Word::To);
            mark_or_node_words(upper, ctx, out);
        }
        (Some(lower), _) => {
            out.word(if large.word == Word::Limit {
                Word::As
            } else {
                Word::OverSet
            });
            mark_or_node_words(lower, ctx, out);
        }
        (None, Some(upper)) => {
            out.word(Word::To);
            mark_or_node_words(upper, ctx, out);
        }
        (None, None) => {}
    }
}

fn under_over_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let base = node.child(0);
    let (under, over) = match node.kind {
        Kind::Under => (node.child(1), None),
        Kind::Over => (None, node.child(1)),
        _ => (node.child(1), node.child(2)),
    };
    let accent = |script: Option<&Node>, table: fn(char) -> Option<Word>| {
        script
            .map(unwrap)
            .filter(|s| s.kind.is_token())
            .and_then(|s| symbols::single(&s.text))
            .and_then(table)
    };
    let above = accent(over, symbols::accent_above);
    let below = accent(under, symbols::accent_below);
    base_words(base, ctx, out);
    match (under, below) {
        (Some(_), Some(word)) => out.word(word),
        (Some(under), None) => {
            out.word(Word::With);
            mark_or_node_words(under, ctx, out);
            out.word(Word::Below);
        }
        _ => {}
    }
    match (over, above) {
        (Some(_), Some(word)) => out.word(word),
        (Some(over), None) => {
            if under.is_some() && below.is_none() {
                out.word(Word::And);
            } else {
                out.word(Word::With);
            }
            mark_or_node_words(over, ctx, out);
            out.word(Word::Above);
        }
        _ => {}
    }
}

fn multiscript_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let mut children = node.children.iter();
    base_words(children.next(), ctx, out);
    let mut post: Vec<&Node> = Vec::new();
    let mut pre: Vec<&Node> = Vec::new();
    let mut in_pre = false;
    for child in children {
        if child.kind == Kind::PreScripts {
            in_pre = true;
        } else if in_pre {
            pre.push(child);
        } else {
            post.push(child);
        }
    }
    for (index, script) in pre.iter().enumerate() {
        if script.kind == Kind::NoScript {
            continue;
        }
        let (start, end) = if index % 2 == 0 {
            (Word::LeftSub, Word::EndSubscript)
        } else {
            (Word::LeftSuper, Word::EndSuperscript)
        };
        out.word(start);
        mark_or_node_words(script, ctx, out);
        if !is_simple_script(script) {
            out.end(end);
        }
    }
    for (index, script) in post.iter().enumerate() {
        if script.kind == Kind::NoScript {
            continue;
        }
        if index % 2 == 0 {
            subscript_words(script, ctx, out);
        } else {
            superscript_words(script, ctx, out);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableKind {
    Matrix,
    Determinant,
    Table,
}

pub(crate) fn table_rows(table: &Node) -> impl Iterator<Item = &Node> {
    table
        .children
        .iter()
        .filter(|row| matches!(row.kind, Kind::TableRow | Kind::LabeledRow))
}

pub(crate) fn table_cells(row: &Node) -> impl Iterator<Item = &Node> {
    let skip = usize::from(row.kind == Kind::LabeledRow);
    row.children
        .iter()
        .filter(|cell| !ignorable(cell))
        .skip(skip)
}

fn table_words(table: &Node, kind: TableKind, ctx: Ctx, out: &mut Out) {
    let rows: Vec<&Node> = table_rows(table).collect();
    let columns = rows
        .iter()
        .map(|row| table_cells(row).count())
        .max()
        .unwrap_or(0);
    let (start, end) = match kind {
        TableKind::Matrix => (Word::Matrix, Word::EndMatrix),
        TableKind::Determinant => (Word::DeterminantOfSize, Word::EndDeterminant),
        TableKind::Table => (Word::Table, Word::EndTable),
    };
    out.fill(
        start,
        &[
            (words::ROWS, &rows.len().to_string()),
            (words::COLUMNS, &columns.to_string()),
        ],
    );
    out.pause(Pause::Semicolon);
    let ctx = Ctx {
        in_matrix: kind != TableKind::Table,
        ..ctx
    };
    for (index, row) in rows.iter().enumerate() {
        out.fill(Word::Row, &[(words::NUMBER, &(index + 1).to_string())]);
        out.pause(Pause::Colon);
        node_words(row, ctx, out);
        out.pause(Pause::Semicolon);
    }
    out.end(end);
}

fn enclose_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let notation = node.attr(names::NOTATION).unwrap_or_default();
    let mut notations = notation.split_whitespace();
    if notations.clone().any(|n| n == names::RADICAL) {
        root_words(&node.children, None, ctx, out);
    } else if notations.any(|n| names::STRIKES.contains(&n)) {
        out.word(Word::CrossedOut);
        row_words(&node.children, ctx, out);
        out.end(Word::EndCrossedOut);
    } else {
        row_words(&node.children, ctx, out);
    }
}

fn intent_words(node: &Node, text: &str, ctx: Ctx, out: &mut Out) -> bool {
    let Some(intent) = intent::parse(text) else {
        return false;
    };
    let mut words = Out::new(out.texts);
    if !intent_part_words(node, &intent, ctx, &mut words) {
        return false;
    }
    out.append(words);
    true
}

fn intent_part_words(node: &Node, intent: &Intent, ctx: Ctx, out: &mut Out) -> bool {
    if ctx.too_deep() {
        return false;
    }
    match intent {
        Intent::Properties => false,
        Intent::Name(name) => {
            out.text(name);
            true
        }
        Intent::Number(number) => {
            match number.strip_prefix('-') {
                Some(positive) => {
                    out.word(Word::Minus);
                    out.text(positive);
                }
                None => out.text(number),
            }
            true
        }
        Intent::Reference(name) => match find_argument(node, name) {
            Some(argument) => {
                node_words(argument, ctx.deeper(), out);
                true
            }
            None => false,
        },
        Intent::Apply(head, arguments) => {
            if !intent_part_words(node, head, ctx.deeper(), out) {
                return false;
            }
            if arguments.is_empty() {
                return true;
            }
            out.word(Word::Of);
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    out.pause(Pause::Comma);
                }
                if !intent_part_words(node, argument, ctx.deeper(), out) {
                    return false;
                }
            }
            true
        }
    }
}

fn find_argument<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let mut stack: Vec<&Node> = node.children.iter().rev().collect();
    while let Some(next) = stack.pop() {
        if next.attr(names::ARG) == Some(name) {
            return Some(next);
        }
        stack.extend(next.children.iter().rev());
    }
    None
}
