use std::sync::OnceLock;
use std::time::{Duration, Instant};

use ryn_formats::MAX_COVER_PIXELS;
use ryn_formats::svg::process::convert_in;
use ryn_formats::svg::{SvgRefusal, check_svg};

fn svg(body: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{body}</svg>")
}

fn check(body: &str) -> Result<(u32, u32), SvgRefusal> {
    check_svg(svg(body).as_bytes(), MAX_COVER_PIXELS)
}

fn inside_an_image(body: &str) -> String {
    let encoded: String = svg(body).bytes().map(|b| format!("%{b:02X}")).collect();
    format!("<image width=\"9\" height=\"9\" href=\"data:image/svg+xml,{encoded}\"/>")
}

const RECT: &str = "<rect width=\"9\" height=\"9\"";

const LONG: Duration = Duration::from_secs(60);

/// The first limit of a process stays, so each test needs a process of its own.
fn convert_within(time: Duration) {
    static LIMIT: OnceLock<Duration> = OnceLock::new();
    assert_eq!(LIMIT.set(time), Ok(()), "another test set the limit");
    convert_in(env!("CARGO_BIN_EXE_readwyn-images").into(), time);
}

fn assert_the_next_image_shows() {
    assert_eq!(check(&format!("{RECT}/>")), Ok((18, 18)), "the next image");
}

fn cycle_of_three(element: &str, attribute: &str) -> String {
    let link = |from: &str, to: &str| {
        format!(
            "<{element} id=\"{from}\" width=\"1\" height=\"1\">\
             {RECT} {attribute}=\"url(#{to})\"/></{element}>"
        )
    };
    format!(
        "{}{}{}{RECT} {attribute}=\"url(#a)\"/>",
        link("a", "b"),
        link("b", "c"),
        link("c", "a")
    )
}

#[test]
fn sec_svg_references_that_do_not_end_stop() {
    ryn_test_rules::own_process!();
    convert_within(LONG);
    let start = Instant::now();
    for (case, body) in [
        ("three patterns", cycle_of_three("pattern", "fill")),
        ("three masks", cycle_of_three("mask", "mask")),
        ("three clip paths", cycle_of_three("clipPath", "clip-path")),
        (
            "three patterns of an image",
            inside_an_image(&cycle_of_three("pattern", "fill")),
        ),
    ] {
        assert_eq!(check(&body), Err(SvgRefusal::TooComplex), "{case}");
        assert_the_next_image_shows();
    }
    assert!(start.elapsed() < LONG, "only the limit of time stopped one");
}

fn pattern_of_100(id: &str) -> String {
    let rects = format!("{RECT}/>").repeat(100);
    format!("<pattern id=\"{id}\" width=\"1\" height=\"1\">{rects}</pattern>")
}

#[test]
fn sec_an_svg_that_takes_too_much_memory_stops() {
    ryn_test_rules::own_process!();
    convert_within(LONG);
    let body = format!(
        "{}<marker id=\"m\">{RECT} fill=\"context-fill\"/></marker>\
         <path d=\"M0 0{}\" fill=\"url(#a)\" marker-mid=\"url(#m)\"/>",
        pattern_of_100("a"),
        "h1v1".repeat(20_000)
    );
    let start = Instant::now();
    assert_eq!(check(&body), Err(SvgRefusal::TooComplex));
    assert!(start.elapsed() < LONG, "only the limit of time stopped it");
    // The process that refuses an image waits for the next one. Only a limit ends it.
    #[cfg(target_os = "linux")]
    assert_no_process_stays();
    assert_the_next_image_shows();
}

#[cfg(target_os = "linux")]
fn children() -> String {
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        .filter_map(|task| std::fs::read_to_string(task.ok()?.path().join("children")).ok())
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
fn one_process_converts_the_images_that_come_one_after_another() {
    ryn_test_rules::own_process!();
    convert_within(LONG);
    assert_the_next_image_shows();
    let first = children();
    assert_eq!(first.split_whitespace().count(), 1, "{first}");
    assert_the_next_image_shows();
    assert_eq!(children(), first);
}

#[cfg(target_os = "linux")]
fn assert_no_process_stays() {
    let start = Instant::now();
    while !children().is_empty() {
        let waited = start.elapsed();
        assert!(waited < Duration::from_secs(5), "{} runs", children());
        std::thread::yield_now();
    }
}

#[test]
fn sec_an_svg_that_takes_too_much_time_stops_and_its_process_ends() {
    ryn_test_rules::own_process!();
    convert_within(Duration::from_secs(1));
    let endless = format!(
        "<pattern id=\"a\" href=\"#b\"/><pattern id=\"b\" href=\"#c\"/>\
         <pattern id=\"c\" href=\"#b\"/>{RECT} fill=\"url(#a)\"/>"
    );
    assert_eq!(check(&endless), Err(SvgRefusal::TooComplex));
    #[cfg(target_os = "linux")]
    assert_no_process_stays();
    assert_the_next_image_shows();
}

#[test]
fn sec_svg_drawings_that_do_not_end_stop() {
    ryn_test_rules::own_process!();
    convert_within(Duration::from_millis(300));
    let layer = "<rect x=\"-1400\" y=\"-1400\" width=\"3500\" height=\"3500\"/>";
    let image = inside_an_image(&format!("{RECT}/>")).replace("<image", "<image id=\"i\"");
    let clipped = format!(
        "<clipPath id=\"b\"><rect width=\"1\" height=\"1\"/></clipPath>\
         <clipPath id=\"c\">{}</clipPath>\
         <rect width=\"700\" height=\"700\" clip-path=\"url(#c)\"/>",
        format!("{RECT} clip-path=\"url(#b)\"/>").repeat(3_000)
    );
    let zigzag: String = (0..10_000)
        .map(|i| format!("L{} 700L{} 0", i % 700, (i * 7) % 700))
        .collect();
    let turns: String = (0..49_000)
        .map(|i| (i as f32 * 2.4).sin_cos())
        .map(|(x, y)| format!("l{x:.2} {y:.2}"))
        .collect();
    let cases = [
        (
            "short lines with a wide stroke",
            format!(
                "<path d=\"M350 350{turns}\" fill=\"none\" stroke=\"red\" stroke-width=\"300\" \
                 stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
            ),
        ),
        (
            "images in a layer larger than the canvas",
            format!(
                "<g opacity=\".9\">{layer}{image}{}</g>",
                "<use href=\"#i\"/>".repeat(350)
            ),
        ),
        ("clipped shapes inside a clip path", clipped),
        (
            "lines that cross all rows",
            format!(
                "<path id=\"p\" d=\"M0 0{zigzag}\"/>{}",
                "<use href=\"#p\"/>".repeat(100)
            ),
        ),
    ];
    for (case, body) in cases {
        let svg = svg(&body).replacen(
            "width=\"9\" height=\"9\"",
            "width=\"700\" height=\"700\"",
            1,
        );
        let answer = check_svg(svg.as_bytes(), MAX_COVER_PIXELS);
        assert_eq!(answer, Err(SvgRefusal::TooComplex), "{case}");
    }
}

#[test]
fn an_svg_with_usual_references_passes() {
    ryn_test_rules::own_process!();
    convert_within(LONG);
    let mut shapes = String::new();
    for i in 0..500 {
        shapes.push_str(&format!(
            "<path d=\"M0 {i}L1 1L2 2z\" fill=\"url(#hatch)\"/>"
        ));
    }
    for (case, body) in [
        (
            "250 levels of groups with a drawing",
            format!("{}{RECT}/>{}", "<g>".repeat(250), "</g>".repeat(250)),
        ),
        (
            "a style of all paths also names the marker that holds a path",
            "<style>path{marker-end:url(#arrow);marker-mid:url(#arrow)}</style>\
             <marker id=\"arrow\"><path d=\"M0 0L1 1L0 2z\"/></marker><path d=\"M0 0h5v5\"/>"
                .to_owned(),
        ),
        (
            "a style of all shapes also names the pattern that holds a shape",
            format!(
                "<style>rect{{fill:url(#p)}}</style>\
                 <pattern id=\"p\" width=\"1\" height=\"1\">{RECT}/></pattern>{RECT}/>"
            ),
        ),
        (
            "a style of all shapes also names the mask that holds a shape",
            format!("<style>rect{{mask:url(#m)}}</style><mask id=\"m\">{RECT}/></mask>{RECT}/>"),
        ),
        (
            "500 shapes with one pattern",
            format!(
                "<pattern id=\"hatch\" width=\"1\" height=\"1\"><path d=\"M0 0h1v1z\"/>\
                 </pattern>{shapes}"
            ),
        ),
        (
            "gradients that share their colours",
            format!(
                "<linearGradient id=\"a\"><stop offset=\"0\"/><stop offset=\"1\"/>\
                 </linearGradient><radialGradient id=\"b\" href=\"#a\"/>\
                 <linearGradient id=\"c\" href=\"#b\"/>{RECT} fill=\"url(#c)\"/>"
            ),
        ),
        (
            "a page of text whose lines have places",
            format!(
                "<text font-family=\"Lato, 'Segoe UI', Helvetica, Arial, 'Noto Sans', sans-serif\">\
                 {}</text>",
                format!("<tspan x=\"1\" y=\"1\">{}</tspan>", "word ".repeat(12)).repeat(100)
            ),
        ),
        (
            "texts and markers with the paints of their shapes",
            format!(
                "{}<marker id=\"m\"><path d=\"M0 0h1v1z\" fill=\"context-fill\"/></marker>\
                 <path id=\"p\" d=\"M0 0h1v1h1v1\" fill=\"url(#a)\" marker-mid=\"url(#m)\"/>\
                 <text fill=\"url(#a)\" x=\"1 2 3\" text-decoration=\"underline\">abc\
                 <textPath href=\"#p\">def</textPath></text>",
                pattern_of_100("a")
            ),
        ),
        (
            "markers on round shapes",
            "<marker id=\"dot\"><circle r=\"1\"/></marker><g marker-mid=\"url(#dot)\">\
             <circle r=\"4\"/><rect width=\"9\" height=\"9\" rx=\"0.1in\"/>\
             <path d=\"M1 1a4 4 0 0 1 4 4a.1.2 0 0 1 3 3a0 0 0 0 1 1 1zh1z\"/></g>"
                .to_owned(),
        ),
    ] {
        assert_eq!(check(&body), Ok((18, 18)), "{case}");
    }
}
