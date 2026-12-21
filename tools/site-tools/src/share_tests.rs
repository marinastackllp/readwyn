use super::fit;

#[test]
fn a_wide_capture_is_cut_and_a_narrow_one_stands_on_the_page() {
    assert_eq!(fit(2400, 1000)[..2], ["-resize", "1200x"]);
    assert_eq!(fit(1280, 800)[..2], ["-resize", "x570"]);
    assert_eq!(
        fit(936, 1000),
        [
            "-resize",
            "x570",
            "-background",
            "#ffffff",
            "-gravity",
            "center",
            "-extent",
            "1200x630"
        ]
    );
}
