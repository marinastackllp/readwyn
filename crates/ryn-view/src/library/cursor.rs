pub fn cursor_step(
    at: usize,
    count: usize,
    columns: usize,
    grid: bool,
    key: &str,
) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let columns = columns.max(1);
    let page = columns * 4;
    let at = at.min(last);
    Some(match key {
        "left" if grid => at.saturating_sub(1),
        "right" if grid => (at + 1).min(last),
        "up" => at.saturating_sub(columns),
        "down" => (at + columns).min(last),
        "home" => 0,
        "end" => last,
        "pageup" => at.saturating_sub(page),
        "pagedown" => (at + page).min(last),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "cursor_tests.rs"]
mod tests;
