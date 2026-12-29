use super::*;

fn assert_no_file_differs(largest: u32) {
    let differ = run(true, largest).expect("the run of the check");
    assert!(
        differ.is_empty(),
        "these files differ from what tools/make-brand makes: run cargo run --release -p \
         ryn-make-brand, or change the program: {differ:?}"
    );
}

#[test]
fn the_committed_assets_are_what_the_program_makes() {
    assert_no_file_differs(256);
}

/// Runs each day: the blur of the large icons takes seconds.
#[test]
fn the_committed_large_app_icons_are_what_the_program_makes() {
    assert_no_file_differs(svg::CANVAS);
}
