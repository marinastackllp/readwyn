#[test]
fn the_program_converts_an_svg_image_in_a_process_of_its_own() {
    ryn_formats::svg::process::convert_in(
        env!("CARGO_BIN_EXE_ryn-server").into(),
        std::time::Duration::from_secs(30),
    );
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\"/>";
    let size = ryn_formats::svg::check_svg(svg, 1_000_000);
    assert_eq!(size, Ok((18, 18)));
}
