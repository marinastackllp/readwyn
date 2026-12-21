//! Writes `docs/map.md` again from the tree (`ryn_repo_rules::map`).

use std::process::ExitCode;

use ryn_repo_rules::{map, root};

fn main() -> ExitCode {
    let Some(root) = root() else {
        return ExitCode::FAILURE;
    };
    let path = root.join(map::PATH);
    match std::fs::write(&path, map::text(&root)) {
        Ok(()) => {
            println!("wrote {}", map::PATH);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            ExitCode::FAILURE
        }
    }
}
