//! The macOS VM keeps the git objects of the tree that it got last, and a send gives it only the
//! objects that it does not have.

const STORE: &str = "$HOME/readwyn-check/objects.git";

/// The reply of `git cat-file --batch-check` for an object that the store does not have.
const MISSING: &str = " missing";

/// It reads the names of the objects from stdin. The reply goes through a file: with a direct
/// reply, a lost connection would look like a damaged store and remove the objects of a cut send.
pub fn ask() -> String {
    format!(
        "mkdir -p {STORE} \
         && {{ git init -q --bare {STORE} || {{ rm -rf {STORE} && git init -q --bare {STORE}; }}; }} \
         && {{ git -C {STORE} cat-file --buffer --batch-check='%(objecttype)' > {STORE}/reply \
         || {{ rm -rf {STORE}; exit 1; }}; }} \
         && cat {STORE}/reply"
    )
}

pub fn missing(reply: &str) -> String {
    reply
        .lines()
        .filter_map(|line| line.trim_end().strip_suffix(MISSING))
        .filter(|name| name.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|name| format!("{name}\n"))
        .collect()
}

/// It reads a pack from stdin, and `script` reads the `tar.gz` of `tree`. `unpack-objects` writes
/// each object at once, so a cut send keeps what came; `index-pack` would keep nothing.
/// `gc` removes each object that is not in `tree`: without it, the store grows with each commit.
pub fn unpack(tree: &str, script: &str) -> String {
    let archive = format!("{STORE}/tree.tar.gz");
    format!(
        "git -C {STORE} unpack-objects -q \
         && {{ git -C {STORE} archive --format=tar.gz -1 -o {archive} {tree} \
         || {{ rm -rf {STORE}; exit 1; }}; }} \
         && ( exec < {archive} && rm -f {archive} \
         && {{ {{ git -C {STORE} update-ref refs/sent/tree {tree} \
         && git -C {STORE} gc -q --force --prune=now; }} </dev/null || rm -rf {STORE}; }} \
         && {script} )"
    )
}
