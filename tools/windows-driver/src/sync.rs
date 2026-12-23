use std::collections::BTreeMap;
use std::path::Path;

pub type Sums = BTreeMap<String, String>;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub send: Vec<String>,
    pub remove: Vec<String>,
}

pub fn parse_sums(text: &str) -> Sums {
    let mut sums = Sums::new();
    for line in text.lines() {
        let Some((sum, path)) = line.split_once(' ') else {
            continue;
        };
        if sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()) && !path.is_empty() {
            sums.insert(path.to_string(), sum.to_ascii_lowercase());
        }
    }
    sums
}

pub fn render_sums(sums: &Sums) -> String {
    let mut out = String::new();
    for (path, sum) in sums {
        out.push_str(sum);
        out.push(' ');
        out.push_str(path);
        out.push('\n');
    }
    out
}

pub fn plan(old: &Sums, new: &Sums) -> Plan {
    let send = new
        .iter()
        .filter(|(path, sum)| old.get(*path) != Some(*sum))
        .map(|(path, _)| path.clone())
        .collect();
    let remove = old
        .keys()
        .filter(|path| !new.contains_key(*path))
        .cloned()
        .collect();
    Plan { send, remove }
}

pub fn file_sum(path: &Path) -> std::io::Result<String> {
    ryn_hash::sha256_hex_of(std::fs::File::open(path)?)
}

/// Git also lists a removed file that is not yet staged.
pub fn tree_files(root: &Path, ls_files: &[u8]) -> Vec<String> {
    ls_files
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| root.join(p).is_file())
        .map(str::to_string)
        .collect()
}

pub const CACHE: &str = "target/ryn-convert-cache";

/// The VMs do not have the writers of MOBI files and epubcheck, so they get their results. The
/// tests write the other files of the cache (about 600 MB) again.
const CACHE_PREFIXES: [&str; 2] = ["writer-", "epubcheck-"];

pub fn cache_files(root: &Path) -> Vec<String> {
    folder_files(root, CACHE)
        .into_iter()
        .filter(|path| {
            path.strip_prefix(CACHE)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|name| CACHE_PREFIXES.iter().any(|p| name.starts_with(p)))
        })
        .collect()
}

pub fn folder_files(root: &Path, folder: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.join(folder)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file()
                && let Ok(relative) = path.strip_prefix(root)
                && let Some(text) = relative.to_str()
            {
                out.push(text.replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
