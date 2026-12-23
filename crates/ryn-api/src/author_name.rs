use ryn_parse::names::first_last;
pub use ryn_parse::names::is_whole_name;

pub fn is_suffix(word: &str) -> bool {
    ryn_parse::names::is_name_suffix(word)
}

pub fn first_name_first(name: &str) -> String {
    let parts: Vec<&str> = name.split(',').map(str::trim).collect();
    if parts.iter().any(|part| part.is_empty()) {
        return name.to_owned();
    }
    let shown = match parts.as_slice() {
        [_, _] => first_last(name),
        [last, first, suffix] if is_suffix(suffix) => {
            first_last(&format!("{last}, {first}")).map(|shown| format!("{shown}, {suffix}"))
        }
        _ => None,
    };
    shown.unwrap_or_else(|| name.to_owned())
}

pub fn each_name_once(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut once: Vec<String> = Vec::new();
    for name in names {
        if !once.contains(&name) {
            once.push(name);
        }
    }
    once
}

#[cfg(test)]
#[path = "author_name_tests.rs"]
mod tests;
