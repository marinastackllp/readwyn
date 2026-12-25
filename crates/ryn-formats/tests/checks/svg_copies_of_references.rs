use std::sync::mpsc;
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

const LIMIT: Duration = Duration::from_secs(2);

fn all_end(cases: &[(&str, String)]) {
    convert_in(env!("CARGO_BIN_EXE_readwyn-images").into(), LIMIT);
    for (case, body) in cases {
        for (place, body) in [("alone", body.clone()), ("inside", inside_an_image(body))] {
            let (send, answer) = mpsc::channel();
            let start = Instant::now();
            std::thread::spawn(move || send.send(check(&body)));
            let answer = answer.recv_timeout(LIMIT + Duration::from_secs(10));
            eprintln!("{case}, {place}: {answer:?} in {:?}", start.elapsed());
            assert!(
                matches!(answer, Ok(Ok((18, 18)) | Err(SvgRefusal::TooComplex))),
                "{case}, {place}: {answer:?}"
            );
        }
    }
    assert_eq!(check(&format!("{RECT}/>")), Ok((18, 18)), "the next image");
}

const RECT: &str = "<rect width=\"9\" height=\"9\"";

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

fn levels(count: usize, first: &str, next: impl Fn(usize) -> String) -> String {
    let mut body = first.to_owned();
    for level in 1..count {
        body.push_str(&next(level));
    }
    body
}

fn chain(count: usize, element: &str, content: impl Fn(&str) -> String, last: &str) -> String {
    let size = match element {
        "pattern" => "width=\"1\" height=\"1\"",
        "clipPath" => "clipPathUnits=\"objectBoundingBox\"",
        _ => "",
    };
    let elements = levels(
        count,
        &format!("<{element} id=\"n0\" {size}>{RECT}/></{element}>"),
        |level| {
            let link = format!("#n{}", level - 1);
            format!(
                "<{element} id=\"n{level}\" {size}>{}</{element}>",
                content(&link)
            )
        },
    );
    format!("<defs>{elements}</defs>{last}")
}

#[test]
fn sec_svg_references_that_do_not_end_stop() {
    let styled = cycle_of_three("pattern", "class")
        .replace("url(#", "")
        .replace(")\"", "\"");
    all_end(&[
        ("three patterns", cycle_of_three("pattern", "fill")),
        ("three strokes", cycle_of_three("pattern", "stroke")),
        ("three masks", cycle_of_three("mask", "mask")),
        ("three clip paths", cycle_of_three("clipPath", "clip-path")),
        (
            "three patterns of a style sheet",
            format!(
                "<style>.a{{fill:url(#a)}} .b{{fill:url('#b')}} \
                     .c{{fill:red;fill:url( \"#c\" ) !important}}</style>{styled}"
            ),
        ),
        (
            "a pattern inside the group that it fills",
            format!(
                "<g fill=\"url(#p)\"><pattern id=\"p\" width=\"1\" height=\"1\">\
                     {RECT}/></pattern>{RECT}/></g>"
            ),
        ),
        (
            "1,000 patterns in a row",
            chain(
                1_000,
                "pattern",
                |link| format!("{RECT} fill=\"url({link})\"/>"),
                &format!("{RECT} fill=\"url(#n999)\"/>"),
            ),
        ),
        (
            "patterns that take their content from each other",
            format!(
                "<pattern id=\"a\" href=\"#b\"/><pattern id=\"b\" href=\"#c\"/>\
                     <pattern id=\"c\" href=\"#b\"/>{RECT} fill=\"url(#a)\"/>"
            ),
        ),
        (
            "three patterns in a link",
            format!("<a>{}</a>", cycle_of_three("pattern", "fill")),
        ),
        (
            "three patterns, and an ID that a use hides",
            cycle_of_three("pattern", "fill") + "<use><rect id=\"a\"/></use>",
        ),
        (
            "three patterns, and an ID that a reference to a text hides",
            cycle_of_three("pattern", "fill") + "<text><tref><tspan id=\"a\"/></tref></text>",
        ),
        (
            "three patterns, and an ID that a part of a text hides",
            cycle_of_three("pattern", "fill") + "<text><tspan><textPath id=\"a\"/></tspan></text>",
        ),
        (
            "three patterns whose IDs end with a tab",
            cycle_of_three("pattern", "fill")
                .replace("id=\"a\"", "id=\"a&#9;\"")
                .replace("#a)", "#a&#9;)"),
        ),
        (
            "three patterns, one of them in the underline of a text",
            cycle_of_three("pattern", "fill").replace(
                &format!("{RECT} fill=\"url(#b)\"/>"),
                "<text text-decoration=\"underline\" fill=\"url(#b)\">\
                     <tspan text-decoration=\"none\" fill=\"red\">x</tspan></text>",
            ),
        ),
        (
            "three patterns, one of them important in the group of its shape",
            cycle_of_three("pattern", "fill").replace(
                &format!("{RECT} fill=\"url(#b)\"/>"),
                &format!(
                    "<g style=\"fill:url(#b) !important\">\
                         {RECT} fill=\"inherit\" style=\"fill:red\"/></g>"
                ),
            ),
        ),
    ]);
}

fn nested_masks(count: usize) -> String {
    let masks = levels(
        count,
        &format!("<mask id=\"m0\">{RECT} fill=\"#fff\"/></mask>"),
        |level| {
            let rect = format!("{RECT} fill=\"#fff\" mask=\"url(#m{})\"/>", level - 1);
            format!("<mask id=\"m{level}\">{}</mask>", rect.repeat(10))
        },
    );
    format!("{masks}{RECT} mask=\"url(#m{})\"/>", count - 1)
}

#[test]
fn sec_svg_masks_inside_masks_stop() {
    assert_eq!(check(&nested_masks(2)), Ok((18, 18)));
    all_end(&[
        ("12 levels of masks", nested_masks(12)),
        (
            "clip paths of the size of the shape",
            chain(
                40,
                "clipPath",
                |link| format!("{RECT} clip-path=\"url({link})\"/>").repeat(2),
                &format!("{RECT} clip-path=\"url(#n39)\"/>"),
            ),
        ),
        (
            "groups that are used two times",
            chain(
                40,
                "g",
                |link| format!("<use href=\"{link}\"/>").repeat(2),
                "<use href=\"#n39\"/>",
            ),
        ),
        (
            "markers on each vertex",
            chain(
                40,
                "marker",
                |link| format!("<path d=\"M0 0h.5.5 1-1L3 3\" marker-mid=\"url({link})\"/>"),
                "<path d=\"M0 0L1 1L2 2\" marker-mid=\"url(#n39)\"/>",
            ),
        ),
        (
            "markers on each vertex of a circle",
            chain(
                40,
                "marker",
                |link| format!("<circle r=\"3\" points=\"\" marker-mid=\"url({link})\"/>"),
                "<circle r=\"3\" points=\"\" marker-mid=\"url(#n39)\"/>",
            ),
        ),
        (
            "markers where each part of a path starts and ends",
            chain(
                2,
                "marker",
                |link| {
                    let parts = "h1z".repeat(300);
                    format!("<path d=\"M0 0{parts}\" marker-mid=\"url({link})\"/>")
                },
                &format!(
                    "<path d=\"M0 0{}\" marker-mid=\"url(#n1)\"/>",
                    "h1z".repeat(300)
                ),
            ),
        ),
        (
            "images of a filter",
            chain(
                40,
                "g",
                |link| {
                    let id = link.trim_start_matches('#');
                    format!(
                        "<filter id=\"f{id}\"><feImage href=\"{link}\"/></filter>{}",
                        format!("{RECT} filter=\"url(#f{id})\"/>").repeat(2)
                    )
                },
                "<use href=\"#n39\"/>",
            ),
        ),
        (
            "patterns that the shapes inherit",
            chain(
                40,
                "pattern",
                |link| format!("<g fill=\"url({link})\">{RECT}/>{RECT}/></g>"),
                &format!("{RECT} fill=\"url(#n39)\"/>"),
            ),
        ),
        (
            "a long path that is used many times",
            format!(
                "<path id=\"p\" d=\"M0 0{}\"/>{}",
                "h1".repeat(100_000),
                "<use href=\"#p\"/>".repeat(10_000)
            ),
        ),
        (
            "a long style that is used many times",
            format!(
                "<g id=\"p\" style=\"fill:{}\"/>{}",
                "a".repeat(200_000),
                "<use href=\"#p\"/>".repeat(1_000)
            ),
        ),
    ]);
}

fn pattern_of_100(id: &str) -> String {
    let rects = format!("{RECT}/>").repeat(100);
    format!("<pattern id=\"{id}\" width=\"1\" height=\"1\">{rects}</pattern>")
}

#[test]
fn sec_svg_paints_and_lists_that_multiply_stop() {
    let text = |attributes: &str| format!("<text {attributes}>x</text>");
    all_end(&[
        (
            "a long style that is used, but not drawn",
            format!(
                "<defs><g id=\"n0\" style=\"fill:{}\"/>{}</defs>{RECT}/>",
                "a".repeat(90_000),
                levels(14, "", |level| format!(
                    "<g id=\"n{level}\">{}</g>",
                    format!("<use href=\"#n{}\"/>", level - 1).repeat(2)
                ))
            ),
        ),
        (
            "the colours of a gradient",
            format!(
                "<linearGradient id=\"a\">{}</linearGradient>{}",
                "<stop offset=\"0.5\"/>".repeat(5_000),
                format!("{RECT} fill=\"url(#a)\"/>").repeat(8_000)
            ),
        ),
        (
            "the parts of a filter step",
            format!(
                "<filter id=\"a\"><feMerge>{}</feMerge></filter>{}",
                "<feMergeNode/>".repeat(3_000),
                format!("{RECT} filter=\"url(#a)\"/>").repeat(8_000)
            ),
        ),
        (
            "the pattern of a shape in its markers",
            format!(
                "{}<marker id=\"m\">{RECT} fill=\"context-fill\"/></marker>\
                         <path d=\"M0 0{}\" fill=\"url(#a)\" marker-mid=\"url(#m)\"/>",
                pattern_of_100("a"),
                "h1v1".repeat(2_000)
            ),
        ),
        (
            "the pattern of a used shape in its content",
            format!(
                "{}<g id=\"g\">{}</g><use href=\"#g\" stroke=\"url(#a)\"/>",
                pattern_of_100("a"),
                format!("{RECT} fill=\"context-stroke\"/>").repeat(4_000)
            ),
        ),
        (
            "the pattern of a text whose letters have places",
            format!(
                "{}<text fill=\"url(#a)\" x=\"{}\">{}</text>",
                pattern_of_100("a"),
                "1 ".repeat(4_000),
                "x".repeat(4_000)
            ),
        ),
        (
            "the path of many texts",
            format!(
                "<path id=\"p\" d=\"M0 0{}\"/>{}",
                "h1v1".repeat(6_000),
                "<text><textPath href=\"#p\">x</textPath></text>".repeat(4_000)
            ),
        ),
        (
            "the dashes of a group",
            format!(
                "<g stroke=\"red\" stroke-dasharray=\"{}\">{}</g>",
                "1 ".repeat(50_000),
                format!("{RECT}/>").repeat(5_000)
            ),
        ),
        (
            "the fonts of a group",
            format!(
                "<g font-family=\"{}\">{}</g>",
                "a,".repeat(20_000) + "a",
                text("y=\"9\"").repeat(5_000)
            ),
        ),
        (
            "many parts of one line of text",
            format!("<text>{}</text>", "<tspan>x</tspan>".repeat(40_000)),
        ),
    ]);
}

fn doubled(levels_count: usize, content: &str) -> String {
    let groups = levels(
        levels_count,
        &format!("<g id=\"n0\">{content}</g>"),
        |level| {
            let link = format!("<use href=\"#n{}\"/>", level - 1);
            format!("<g id=\"n{level}\">{link}{link}</g>")
        },
    );
    format!(
        "<defs>{groups}</defs><use href=\"#n{}\"/>",
        levels_count - 1
    )
}

#[test]
fn sec_svg_images_styles_and_empty_elements_that_multiply_stop() {
    let rules: String = (0..16_000).map(|i| format!(".a{i}{{}}")).collect();
    let selectors = "a,".repeat(10_000) + "a";
    let declarations = "fill:red;".repeat(8_000);
    all_end(&[
        (
            "an image with 24 levels of groups, 512 times",
            doubled(10, &inside_an_image(&doubled(24, ""))),
        ),
        (
            "16,000 rules of a style for 65,536 copies",
            format!("<style>{rules}</style>{}", doubled(17, "<b/>")),
        ),
        (
            "25,000 unknown elements, 16,384 times",
            doubled(15, &"<b/>".repeat(25_000)),
        ),
        (
            "5,000 levels of groups without a drawing",
            chain(
                5_000,
                "g",
                |link| format!("<b/><use href=\"{link}\"/>"),
                "<use href=\"#n4999\"/>",
            )
            .replace(&format!("{RECT}/>"), ""),
        ),
        (
            "the declarations of a style for each of its selectors",
            format!("<style>{selectors}{{{declarations}}}</style>{RECT}/>"),
        ),
    ]);
}

#[test]
fn sec_svg_drawings_that_do_not_end_stop() {
    convert_in(env!("CARGO_BIN_EXE_readwyn-images").into(), LIMIT);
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
    convert_in(env!("CARGO_BIN_EXE_readwyn-images").into(), LIMIT * 20);
    let mut shapes = String::new();
    for i in 0..2_000 {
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
            "2,000 shapes with one pattern",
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
                format!("<tspan x=\"1\" y=\"1\">{}</tspan>", "word ".repeat(12)).repeat(1_000)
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
