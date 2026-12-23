//! The branches that change only documents: the gate and the macOS check do not run for
//! them, and the quick checks (the format and `ryn-repo-rules`) still run.
//!
//! A changed path is a document if it is a Markdown file in `docs/` or in the root of the
//! repository, and no Rust source names it in a string: `"docs/engine/performance.md"` or
//! `"/../../docs/engine/performance.md"`. The tests of `ryn-repo-rules` read every
//! document (the references, the map, the plans), and the quick checks run them. Every
//! other path is code: `locales/`, `design/`, and `site/` are read by builds and tests, and
//! `tools/private-files.commit` names the private files of the tests.

/// True if `path` can be a document: a Markdown file in `docs/` or in the root.
pub fn is_markdown_document(path: &str) -> bool {
    path.ends_with(".md") && (path.starts_with("docs/") || !path.contains('/'))
}

/// The strings by which a Rust source names `path`: `"PATH` or `/PATH`.
pub fn spellings(path: &str) -> [String; 2] {
    [format!("\"{path}"), format!("/{path}")]
}

/// True if each of `changed` is a document. `named_in_code` says whether a Rust source
/// names a path (`spellings`).
pub fn only_documents(changed: &[String], named_in_code: impl Fn(&str) -> bool) -> bool {
    !changed.is_empty()
        && changed
            .iter()
            .all(|p| is_markdown_document(p) && !named_in_code(p))
}

/// True if `git grep -q` with the exit status `code` found a name or failed: a search that
/// fails counts the path as code.
pub fn named_by_status(code: Option<i32>) -> bool {
    code != Some(1)
}

/// True if each changed path of `base..tip` is a document. The search reads the Rust
/// sources of `tip`, without the tests of `ryn-repo-rules` and of this tool, which name
/// documents as data.
pub(crate) fn documents_only(git: &crate::git::Git, base: &str, tip: &str) -> Result<bool, String> {
    let changed = git.nul_lines(&["diff", "-z", "--name-only", "--no-renames", base, tip])?;
    Ok(only_documents(&changed, |path| {
        let mut args = vec!["grep", "-q", "-F"];
        let spellings = spellings(path);
        for s in &spellings {
            args.extend(["-e", s.as_str()]);
        }
        args.extend([
            tip,
            "--",
            "*.rs",
            ":(exclude)tools/repo-rules",
            ":(exclude)tools/land-tool",
        ]);
        named_by_status(git.output(&args).ok().and_then(|o| o.status.code()))
    }))
}
