pub fn is_suffix(word: &str) -> bool {
    ryn_parse::names::is_name_suffix(word)
}

pub fn first_name_first(name: &str) -> String {
    let parts: Vec<&str> = name.split(',').map(str::trim).collect();
    if parts.iter().any(|part| part.is_empty()) {
        return name.to_owned();
    }
    match parts.as_slice() {
        [last, first] if !is_suffix(first) => format!("{first} {last}"),
        [last, first, suffix] if !is_suffix(first) && is_suffix(suffix) => {
            format!("{first} {last}, {suffix}")
        }
        _ => name.to_owned(),
    }
}

#[cfg(test)]
#[path = "author_name_tests.rs"]
mod tests;
