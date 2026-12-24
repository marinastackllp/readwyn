pub fn split(spec: &str) -> (Vec<&str>, &str) {
    if spec == "-" {
        return (Vec::new(), "-");
    }
    if let Some(modifiers) = spec.strip_suffix("--") {
        return (modifiers.split('-').collect(), "-");
    }
    let mut parts: Vec<&str> = spec.split('-').collect();
    let key = parts.pop().unwrap_or_default();
    (parts, key)
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
