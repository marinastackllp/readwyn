//! The functions of a source file and their lines, for the rule of the length of a function
//! (`tests/functions.rs`, `docs/architecture.md`, "The length of a function") and the rule of
//! the long functions of `ryn-core` (`tests/crates.rs`). A function counts from the line of
//! `fn` to the line of its closing brace; an item that only a test build has does not count.

use syn::visit::Visit;

/// A function of a source file: its name (`Type::method` for a method) and its lines.
#[derive(Debug, PartialEq)]
pub struct Function {
    /// The name: `Type::method` for a method, `macro!::name` in the rules of a macro.
    pub name: String,
    /// The line of `fn`.
    pub line: usize,
    /// The lines from the line of `fn` to the line of the closing brace.
    pub lines: usize,
}

/// Collects the functions with a body, also the nested ones and the ones in the body of a
/// macro, and skips each item that only a test build has ([`is_test_only`]).
#[derive(Default)]
struct Functions {
    owner: Vec<String>,
    found: Vec<Function>,
}

/// True if an attribute `cfg` keeps the item out of each build without `test`:
/// `cfg(test)`, or `cfg(all(.., test, ..))`. `cfg(any(test, ..))` and `cfg(not(test))` also
/// build without `test`, so their items count.
fn is_test_only(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && a.parse_args::<syn::Meta>().is_ok_and(|m| needs_test(&m))
    })
}

/// True if the predicate of a `cfg` holds only with `test`.
fn needs_test(meta: &syn::Meta) -> bool {
    match meta {
        syn::Meta::Path(p) => p.is_ident("test"),
        syn::Meta::List(l) if l.path.is_ident("all") => l
            .parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            )
            .is_ok_and(|all| all.iter().any(needs_test)),
        _ => false,
    }
}

/// The name of the function after `fn` in a token stream of a macro: an identifier, or
/// `$name`.
fn fn_name(after: &[proc_macro2::TokenTree]) -> Option<String> {
    use proc_macro2::TokenTree;
    match after {
        [TokenTree::Ident(name), ..] => Some(name.to_string()),
        [TokenTree::Punct(p), TokenTree::Ident(name), ..] if p.as_char() == '$' => {
            Some(format!("${name}"))
        }
        _ => None,
    }
}

impl Functions {
    /// The functions in the tokens of a macro. If the tokens parse as items, they count as
    /// items of the file. Otherwise (the rules of `macro_rules!`, with `$` variables) each
    /// `fn NAME` counts from `fn` to the end of the first `{ .. }` after it before a `;`.
    /// `name` is the name of a macro that `macro_rules!` defines, else `None`.
    fn add_macro(&mut self, mac: &syn::Macro, name: Option<&syn::Ident>) {
        if let Ok(file) = syn::parse2::<syn::File>(mac.tokens.clone()) {
            for item in &file.items {
                self.visit_item(item);
            }
            return;
        }
        let owner = name
            .or_else(|| mac.path.segments.last().map(|s| &s.ident))
            .map_or_else(String::new, |name| format!("{name}!"));
        self.owner.push(owner);
        self.scan(mac.tokens.clone());
        self.owner.pop();
    }

    fn scan(&mut self, tokens: proc_macro2::TokenStream) {
        use proc_macro2::{Delimiter, TokenTree};
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        for (i, tree) in trees.iter().enumerate() {
            match tree {
                TokenTree::Ident(word) if word == "fn" => {
                    let Some(name) = fn_name(&trees[i + 1..]) else {
                        continue;
                    };
                    let body = trees[i + 1..]
                        .iter()
                        .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ';'))
                        .find_map(|t| match t {
                            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => Some(g),
                            _ => None,
                        });
                    if let Some(body) = body {
                        let first = word.span().start().line;
                        let last = body.span_close().end().line;
                        let name = match self.owner.last() {
                            Some(owner) => format!("{owner}::{name}"),
                            None => name,
                        };
                        self.found.push(Function {
                            name,
                            line: first,
                            lines: last + 1 - first,
                        });
                    }
                }
                TokenTree::Group(g) => self.scan(g.stream()),
                _ => {}
            }
        }
    }

    fn add(&mut self, ident: &syn::Ident, fn_token: &syn::token::Fn, block: &syn::Block) {
        let first = fn_token.span.start().line;
        let last = block.brace_token.span.close().end().line;
        let name = match self.owner.last() {
            Some(owner) => format!("{owner}::{ident}"),
            None => ident.to_string(),
        };
        self.found.push(Function {
            name,
            line: first,
            lines: last + 1 - first,
        });
    }
}

impl<'a> Visit<'a> for Functions {
    fn visit_item(&mut self, item: &'a syn::Item) {
        let attrs = match item {
            syn::Item::Fn(i) => &i.attrs,
            syn::Item::Impl(i) => &i.attrs,
            syn::Item::Mod(i) => &i.attrs,
            syn::Item::Trait(i) => &i.attrs,
            syn::Item::Macro(i) => &i.attrs,
            _ => return syn::visit::visit_item(self, item),
        };
        if !is_test_only(attrs) {
            syn::visit::visit_item(self, item);
        }
    }

    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        self.add(&f.sig.ident, &f.sig.fn_token, &f.block);
        syn::visit::visit_item_fn(self, f);
    }

    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        let owner = match &*i.self_ty {
            syn::Type::Path(p) => p
                .path
                .segments
                .last()
                .map_or_else(String::new, |s| s.ident.to_string()),
            _ => String::new(),
        };
        self.owner.push(owner);
        syn::visit::visit_item_impl(self, i);
        self.owner.pop();
    }

    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if !is_test_only(&f.attrs) {
            self.add(&f.sig.ident, &f.sig.fn_token, &f.block);
            syn::visit::visit_impl_item_fn(self, f);
        }
    }

    fn visit_item_macro(&mut self, m: &'a syn::ItemMacro) {
        self.add_macro(&m.mac, m.ident.as_ref());
    }

    fn visit_impl_item_macro(&mut self, m: &'a syn::ImplItemMacro) {
        if !is_test_only(&m.attrs) {
            self.add_macro(&m.mac, None);
        }
    }

    fn visit_item_trait(&mut self, t: &'a syn::ItemTrait) {
        self.owner.push(t.ident.to_string());
        syn::visit::visit_item_trait(self, t);
        self.owner.pop();
    }

    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.add(&f.sig.ident, &f.sig.fn_token, block);
        }
        syn::visit::visit_trait_item_fn(self, f);
    }
}

/// The functions of a source file. Panics with the path if the file does not parse.
pub fn functions(path: &str, source: &str) -> Vec<Function> {
    let file = syn::parse_file(source).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut v = Functions::default();
    v.visit_file(&file);
    v.found
}

/// A file of the production code: not a test file (`docs/map.md`, "The search").
pub fn is_production_source(path: &str) -> bool {
    path.ends_with(".rs")
        && !path.ends_with("_tests.rs")
        && !path.ends_with("/tests.rs")
        && !path.contains("/tests/")
}

#[cfg(test)]
#[path = "functions_tests.rs"]
mod tests;
