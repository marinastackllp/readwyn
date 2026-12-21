use super::*;
use std::collections::BTreeSet;

fn repo() -> std::path::PathBuf {
    crate::repo()
}

#[test]
fn tokens_keep_the_order_of_the_file() {
    let json = r##"{"name":"Quire",
            "appearance":{"light":{"win":"#fff","ink":"#000"},"dark":{"win":"#000","ink":"#fff"}},
            "shadow":{"light":{"sh":"0 1px red","ink":"#111"},"dark":{"sh":"none"}},
            "accent":{"mint":{"name":"Mint"},"cobalt":{"name":"Cobalt","light":{"accent":"#00f"},"dark":{"accent":"#33f"}}},
            "highlight":{"yellow":"#ff0","blue":"#00f"},
            "radius":{"cover":4,"card":12}}"##;
    assert_eq!(
        tokens_css(json).unwrap(),
        "/* Made by tools/site assets from tokens.json of Quire. Do not edit. */\n\
             :root{--win:#fff;--ink:#111;--sh:0 1px red;--accent:#00f;--color-scheme:light}\n\
             @media (prefers-color-scheme: dark){:root{--win:#000;--ink:#fff;--sh:none;--accent:#33f;--color-scheme:dark}}\n\
             :root{--hl-yellow:#ff0;--hl-blue:#00f;--r-cover:4px;--r-card:12px;\
             --font-ui:Geist,\"Geist fallback\",\"Helvetica Neue\",Arial,sans-serif;\
             --font-book:Literata,\"Literata fallback\",\"Literata fallback 2\",Georgia,serif}\n"
    );
}

#[test]
fn the_tokens_of_the_app_make_the_committed_css() {
    let json =
        std::fs::read_to_string(repo().join("crates/ryn-ui/assets/design/tokens.json")).unwrap();
    let committed = std::fs::read_to_string(repo().join("site/static/css/tokens.css")).unwrap();
    assert_eq!(tokens_css(&json).unwrap(), committed);
}

#[test]
fn a_fallback_face_takes_the_width_and_the_lines_of_the_web_face() {
    let web = Metrics {
        advance: 180.0,
        ascent: 0.9,
        descent: 0.3,
        gap: 0.0,
    };
    let stand_in = Metrics {
        advance: 200.0,
        ascent: 1.0,
        descent: 0.2,
        gap: 0.1,
    };
    assert_eq!(
        fallback_rule(
            "Geist fallback",
            400,
            "normal",
            &["Arial", "ArialMT"],
            &web,
            &stand_in
        ),
        "@font-face{font-family:\"Geist fallback\";src:local(\"Arial\"),local(\"ArialMT\");\
             font-weight:400;font-style:normal;size-adjust:90.00%;ascent-override:100.00%;\
             descent-override:33.33%;line-gap-override:0.00%}"
    );
}

#[test]
fn the_short_hash_is_ten_hexadecimal_digits() {
    assert_eq!(short_hash(b"abc"), "ba7816bf8f");
}

fn table_tags(font: &FontRef) -> BTreeSet<String> {
    font.table_directory()
        .table_records()
        .iter()
        .map(|r| r.tag().to_string())
        .collect()
}

fn feature_tags(font: &FontRef) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if let Ok(gsub) = font.gsub()
        && let Ok(list) = gsub.feature_list()
    {
        out.extend(
            list.feature_records()
                .iter()
                .map(|r| r.feature_tag().to_string()),
        );
    }
    if let Ok(gpos) = font.gpos()
        && let Ok(list) = gpos.feature_list()
    {
        out.extend(
            list.feature_records()
                .iter()
                .map(|r| r.feature_tag().to_string()),
        );
    }
    out
}

fn mapped(font: &FontRef) -> BTreeSet<u32> {
    font.charmap().mappings().map(|(c, _)| c).collect()
}

#[test]
fn a_subset_keeps_the_characters_and_the_features_of_the_pages() {
    let src = repo().join("crates/ryn-ui/assets/fonts");
    let wanted: BTreeSet<u32> = parse_unicodes(UNICODES).unwrap().iter().collect();
    let features: BTreeSet<String> = FEATURES.split(',').map(str::to_string).collect();
    for (_, name, _, _) in FONTS {
        let ttf = std::fs::read(src.join(format!("{name}.ttf"))).unwrap();
        let source = FontRef::new(&ttf).unwrap();
        let out = subset(&ttf).unwrap();
        let font = FontRef::new(&out).unwrap();
        let expected: BTreeSet<u32> = mapped(&source).intersection(&wanted).copied().collect();
        assert_eq!(mapped(&font), expected, "{name}: the characters");
        let kept: BTreeSet<String> = feature_tags(&source)
            .intersection(&features)
            .cloned()
            .collect();
        // A feature without a lookup for the glyphs of the subset goes (mark and mkmk of
        // Geist, which has no combining marks in UNICODES; lnum of Literata, whose figures
        // are lining already).
        let found = feature_tags(&font);
        assert!(found.is_subset(&kept), "{name}: the features {found:?}");
        for feature in ["kern", "liga", "tnum", "smcp", "c2sc"] {
            if kept.contains(feature) {
                assert!(found.contains(feature), "{name}: no {feature}");
            }
        }
        let tables = table_tags(&font);
        for dropped in DROP_TABLES {
            assert!(!tables.contains(*dropped), "{name}: {dropped} is left");
        }
        for needed in [
            "cmap", "glyf", "loca", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "GSUB",
            "GPOS",
        ] {
            assert!(tables.contains(needed), "{name}: no {needed}");
        }
        let web = woff2(&out).unwrap();
        assert_eq!(&web[..4], b"wOF2", "{name}: not WOFF2");
        // The decoder rebuilds glyf and loca: the font differs in bytes, not in content.
        let decoded = woofwoof::decompress(&web).expect("the WOFF2 decodes");
        let decoded = FontRef::new(&decoded).unwrap();
        assert_eq!(
            mapped(&decoded),
            expected,
            "{name}: the characters of the WOFF2"
        );
        assert_eq!(
            table_tags(&decoded),
            tables,
            "{name}: the tables of the WOFF2"
        );
    }
}

/// The advance and the offsets of each glyph of `text`, shaped with `features`.
fn positions(ttf: &[u8], text: &str, features: &str) -> Vec<(i32, i32, i32)> {
    let font = harfrust::Font::new(ttf.to_vec(), 0).expect("a font");
    let shaper = harfrust::ShaperFont::new(&font);
    let features: Vec<harfrust::Feature> = features
        .split(',')
        .filter(|f| !f.is_empty())
        .map(|f| f.parse().expect("a feature"))
        .collect();
    let mut buffer = harfrust::Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    harfrust::shape(
        &shaper,
        &mut buffer,
        harfrust::ShapeOptions::new().features(&features),
    )
    .expect("shaped");
    buffer
        .glyph_positions()
        .iter()
        .map(|p| (p.x_advance, p.x_offset, p.y_offset))
        .collect()
}

/// A subset sets text as its source font does: the same advances, kerning, and marks,
/// with the default features and with small capitals and tabular figures. (A subsetter
/// that wrote an extension lookup without its extension subtables lost the kerning of
/// Literata and kept its feature list.)
#[test]
fn a_subset_sets_text_as_its_source_font() {
    let src = repo().join("crates/ryn-ui/assets/fonts");
    let all: String = parse_unicodes(UNICODES)
        .unwrap()
        .iter()
        .filter_map(char::from_u32)
        .filter(|c| !c.is_control())
        .collect();
    let texts = [
        SAMPLE,
        all.as_str(),
        "AVATAR Type, To, We, Yo, fi, fl, ffi, 10:45, 1/2, “Quote” — L’été",
    ];
    for (_, name, _, _) in FONTS {
        let ttf = std::fs::read(src.join(format!("{name}.ttf"))).unwrap();
        let out = subset(&ttf).unwrap();
        for text in texts {
            for features in ["", "smcp,c2sc", "tnum", "-kern"] {
                assert_eq!(
                    positions(&out, text, features),
                    positions(&ttf, text, features),
                    "{name}: {features}: {text}"
                );
            }
        }
    }
}

/// Compares the subsets with the fonts of another subsetter in `RYN_FONTS_BEFORE` (for
/// example the fonts of `site/static/fonts/` before a change of the subsetter): the
/// characters, the features, and the tables.
#[test]
#[ignore = "on request, the fonts of a change: needs RYN_FONTS_BEFORE"]
fn the_subsets_match_the_fonts_before() {
    let before = std::path::PathBuf::from(std::env::var_os("RYN_FONTS_BEFORE").unwrap());
    let src = repo().join("crates/ryn-ui/assets/fonts");
    for (_, name, _, _) in FONTS {
        let old =
            woofwoof::decompress(&std::fs::read(before.join(format!("{name}.woff2"))).unwrap())
                .unwrap();
        let new = subset(&std::fs::read(src.join(format!("{name}.ttf"))).unwrap()).unwrap();
        if let Some(dump) = std::env::var_os("RYN_FONTS_DUMP") {
            // The two fonts as TrueType files, for a shaper or another viewer.
            let dump = std::path::PathBuf::from(dump);
            std::fs::write(dump.join(format!("{name}-before.ttf")), &old).unwrap();
            std::fs::write(dump.join(format!("{name}-new.ttf")), &new).unwrap();
        }
        let (old, new) = (FontRef::new(&old).unwrap(), FontRef::new(&new).unwrap());
        println!(
            "{name}: glyphs {} -> {}, tables {:?} -> {:?}",
            old.maxp().unwrap().num_glyphs(),
            new.maxp().unwrap().num_glyphs(),
            table_tags(&old),
            table_tags(&new)
        );
        for record in old.table_directory().table_records() {
            let tag = record.tag();
            let size = new.table_data(tag).map_or(0, |d| d.len());
            if size != record.length() as usize {
                println!("  {tag}: {} -> {size}", record.length());
            }
        }
        assert_eq!(mapped(&old), mapped(&new), "{name}: the characters");
        assert_eq!(
            feature_tags(&old),
            feature_tags(&new),
            "{name}: the features"
        );
        let mut old_tables = table_tags(&old);
        old_tables.retain(|t| !DROP_TABLES.contains(&t.as_str()));
        assert_eq!(old_tables, table_tags(&new), "{name}: the tables");
    }
}

/// The screens of the plates in the pages of the manual (`docs/website/site.md`, "The screenshots
/// of the manual"). Each plate of a page of the manual shows a capture of `captures/help/`.
fn screens_of_the_pages() -> BTreeSet<String> {
    let dir = repo().join("site/content/help");
    let mut screens = BTreeSet::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for part in text.split("{{<plate screen=\"").skip(1) {
            let plate = part.split("/>}}").next().unwrap();
            assert!(
                plate.contains("system=\"help\""),
                "{}: a plate without system=\"help\"",
                path.display()
            );
            let screen = plate.split('"').next().unwrap();
            screens.insert(screen.to_string());
        }
    }
    screens
}

#[test]
fn the_list_of_the_manual_is_the_screens_of_its_pages() {
    let list: BTreeSet<String> = HELP_SCREENS.iter().map(|s| s.to_string()).collect();
    assert_eq!(
        list.len(),
        HELP_SCREENS.len(),
        "a screen is twice in HELP_SCREENS"
    );
    assert_eq!(list, screens_of_the_pages());
}

#[test]
fn the_screens_of_the_manual_are_capture_screens() {
    // The capture names its screens in `capture.rs` and in the files of its parts.
    let tests = repo().join("crates/ryn-ui/tests");
    let mut capture = std::fs::read_to_string(tests.join("capture.rs")).unwrap();
    for folder in ["capture", "capture_parts"] {
        for entry in std::fs::read_dir(tests.join(folder)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                capture.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    // A screen is named whole ("library"), or by a prefix of `starts_with` ("introduction-").
    let prefixes: Vec<&str> = capture
        .split("starts_with(\"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .collect();
    for screen in HELP_SCREENS {
        assert!(
            capture.contains(&format!("\"{screen}\""))
                || prefixes.iter().any(|prefix| screen.starts_with(prefix)),
            "{screen} is no screen of the capture (crates/ryn-ui/tests/capture.rs)"
        );
    }
}
