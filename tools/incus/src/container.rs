pub const TREE: &str = "/work/readwyn";
/// The espeak-ng of Ubuntu is older than the pinned version and gives other pinyin for Mandarin.
const ESPEAK: &str = ".tools/espeak/out";

/// The default profile of nextest runs tests that a work container cannot pass.
pub fn cargo_words(rest: &[String]) -> Vec<String> {
    let mut words = vec!["cargo".to_owned()];
    words.extend(rest.iter().cloned());
    let names_a_profile = rest
        .iter()
        .any(|w| w == "--profile" || w.starts_with("--profile="));
    if let (Some(at), false) = (nextest_run(&words), names_a_profile) {
        words.splice(
            at + 2..at + 2,
            ["--profile".to_owned(), "container".to_owned()],
        );
    }
    let mut words = test_run_words(words);
    if words.first().is_some_and(|w| w == "env") {
        words.splice(
            2..2,
            [
                format!(
                    "{}={TREE}/{ESPEAK}/container/espeak-ng",
                    ryn_knobs::ESPEAK.name()
                ),
                format!("{}={TREE}/{ESPEAK}", ryn_knobs::ESPEAK_DATA.name()),
            ],
        );
    }
    words
}

fn cargo_subcommand(rest: &[String]) -> Option<&str> {
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        if matches!(word.as_str(), "--config" | "-Z" | "-C" | "--color") {
            words.next();
        } else if !word.starts_with('-') && !word.starts_with('+') {
            return Some(word.as_str());
        }
    }
    None
}

fn nextest_run(words: &[String]) -> Option<usize> {
    words
        .windows(2)
        .position(|p| p[0] == "nextest" && matches!(p[1].as_str(), "run" | "r"))
}

pub fn test_run_words(mut words: Vec<String>) -> Vec<String> {
    let rest = words.get(1..).unwrap_or_default();
    let run = nextest_run(&words);
    if run.is_none() && !matches!(cargo_subcommand(rest), Some("test" | "t")) {
        return words;
    }
    let names_no_tests = rest
        .iter()
        .any(|w| w == "--no-tests" || w.starts_with("--no-tests="));
    if let (Some(at), false) = (run, names_no_tests) {
        words.insert(at + 2, "--no-tests=fail".to_owned());
    }
    words.splice(
        0..0,
        [
            "env".to_owned(),
            format!("{}=1", ryn_test_rules::REQUIRE_ALL),
        ],
    );
    words
}

#[cfg(test)]
#[path = "container_tests.rs"]
mod tests;
