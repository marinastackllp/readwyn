use super::*;

/// Each committed asset of `design/brand/` and the rail icon is what the program makes: no
/// file is edited by hand (`design/brand/README.md`). The `.icns` files need macOS and stay
/// out of the check.
#[test]
fn the_committed_assets_are_what_the_program_makes() {
    let differ = run(true).expect("the run of the check");
    assert!(
        differ.is_empty(),
        "these files differ from what tools/make-brand makes: run cargo run --release -p \
         ryn-make-brand, or change the program: {differ:?}"
    );
}
