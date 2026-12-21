use super::*;

#[test]
fn the_count_finds_a_long_function_and_skips_the_tests() {
    let body = "    let x = 1;\n".repeat(10);
    let source = format!(
        "/// Doc.\n#[inline]\nfn short() {{}}\n\nfn long() {{\n{body}}}\n\nstruct S;\n\nimpl S {{\n    fn method(&self) {{\n{body}        fn inner() {{\n{body}        }}\n    }}\n}}\n\ntrait T {{\n    fn needed(&self);\n    fn given(&self) {{\n{body}    }}\n}}\n\n#[cfg(test)]\nmod tests {{\n    fn helper() {{\n{body}    }}\n}}\n"
    );
    let found = functions("sample.rs", &source);
    let summary: Vec<(&str, usize, usize)> = found
        .iter()
        .map(|f| (f.name.as_str(), f.line, f.lines))
        .collect();
    assert_eq!(
        summary,
        [
            ("short", 3, 1),
            ("long", 5, 12),
            ("S::method", 21, 24),
            ("S::inner", 32, 12),
            ("T::given", 49, 12),
        ]
    );
}

#[test]
fn only_the_production_files_count() {
    assert!(is_production_source("crates/ryn-ui/src/book/screen.rs"));
    assert!(!is_production_source(
        "crates/ryn-ui/src/book/screen_tests.rs"
    ));
    assert!(!is_production_source("crates/ryn-ui/src/bin/x/tests.rs"));
    assert!(!is_production_source("crates/ryn-ui/tests/window.rs"));
    assert!(!is_production_source("crates/ryn-ui/src/book/screen.md"));
}

#[test]
fn the_count_reads_the_cfg_and_the_bodies_of_the_macros() {
    let body = "    let x = 1;\n".repeat(10);
    let source = format!(
        "#[cfg(test)]\nfn only_test() {{}}\n#[cfg(all(feature = \"x\", test))]\nfn all_test() {{}}\n#[cfg(any(test, feature = \"x\"))]\nfn any_test_first() {{}}\n#[cfg(any(feature = \"x\", test))]\nfn any_test_last() {{}}\n#[cfg(not(test))]\nfn not_test() {{}}\n\nmacro_rules! make {{\n    ($name:ident) => {{\n        fn $name() {{\n{body}        }}\n        fn fixed() -> u8 {{ 1 }}\n    }};\n}}\n\nmade! {{\n    fn parsed() {{\n{body}    }}\n}}\n\n#[cfg(test)]\nmade! {{\n    fn in_test() {{}}\n}}\n"
    );
    let found = functions("sample.rs", &source);
    let summary: Vec<(&str, usize, usize)> = found
        .iter()
        .map(|f| (f.name.as_str(), f.line, f.lines))
        .collect();
    assert_eq!(
        summary,
        [
            ("any_test_first", 6, 1),
            ("any_test_last", 8, 1),
            ("not_test", 10, 1),
            ("make!::$name", 14, 12),
            ("make!::fixed", 26, 1),
            ("parsed", 31, 12),
        ]
    );
}

#[test]
fn a_test_function_in_a_module_of_calls_does_not_count_and_a_restricted_one_does() {
    let body = "        let x = 1;\n".repeat(12);
    let source = format!(
        "impl Core {{\n    #[cfg(test)]\n    fn only_test(&self) {{\n{body}    }}\n\n    pub(in crate::calls) fn restricted(&self) {{\n{body}    }}\n}}\n"
    );
    let found = functions("calls/book.rs", &source);
    let summary: Vec<(&str, usize, usize)> = found
        .iter()
        .map(|f| (f.name.as_str(), f.line, f.lines))
        .collect();
    assert_eq!(summary, [("Core::restricted", 18, 14)]);
}
