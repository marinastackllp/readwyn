pub fn is_markdown_document(path: &str) -> bool {
    path.ends_with(".md") && (path.starts_with("docs/") || !path.contains('/'))
}

pub fn spellings(path: &str) -> [String; 2] {
    [format!("\"{path}"), format!("/{path}")]
}

pub fn only_documents(changed: &[String], named_in_code: impl Fn(&str) -> bool) -> bool {
    !changed.is_empty()
        && changed
            .iter()
            .all(|p| is_markdown_document(p) && !named_in_code(p))
}

pub fn named_by_status(code: Option<i32>) -> bool {
    code != Some(1)
}

/// The tests of `ryn-repo-rules` and of this tool name documents as data.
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
