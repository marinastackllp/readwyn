use super::*;

#[test]
fn a_book_decodes_names_and_numbers() {
    assert_eq!(decode(""), "");
    assert_eq!(decode("no reference"), "no reference");
    assert_eq!(decode("&amp;&lt;&gt;&quot;&apos;"), "&<>\"'");
    assert_eq!(decode("&eacute;&mdash;&hellip;&nbsp;"), "é—…\u{a0}");
    assert_eq!(decode("&#2949;&#x0B85;&#X0b85;"), "அஅஅ");
    assert_eq!(decode("&amp;lt;"), "&lt;");
    assert_eq!(decode("&#+65;"), "A");
}

#[test]
fn a_book_gives_a_replacement_for_a_number_that_is_no_character() {
    for broken in [
        "&#0;",
        "&#x0;",
        "&#xD800;",
        "&#x110000;",
        "&#xZZ;",
        "&#x;",
        "&#X;",
    ] {
        assert_eq!(decode(broken), "\u{FFFD}", "{broken}");
    }
    assert_eq!(decode("&#99999999999;"), "\u{FFFD}");
    assert_eq!(decode("&#-1;"), "\u{FFFD}");
}

#[test]
fn a_book_keeps_what_is_no_reference() {
    for kept in [
        "&", "a & b", "&amp", "&#", "&#;", "&bogus;", "&;", "&é;", "&&",
    ] {
        assert_eq!(decode(kept), kept);
    }
    assert_eq!(decode("&&amp;"), "&&");
}

#[test]
fn a_book_looks_for_the_semicolon_at_31_characters_after_the_ampersand_at_most() {
    let near = format!("&#{};", "0".repeat(30));
    assert_eq!(decode(&near), "\u{FFFD}");
    let far = format!("&#{};", "0".repeat(31));
    assert_eq!(decode(&far), far);
    let wide = format!("&{};", "é".repeat(30));
    assert_eq!(decode(&wide), wide);
}

#[test]
fn each_character_has_the_offset_of_its_source() {
    let (text, offsets) = decode_with_offsets("a&amp;é&#65;b");
    assert_eq!(text, "a&éAb");
    assert_eq!(offsets, [0, 1, 6, 8, 13]);
    assert_eq!(decode_with_offsets(""), (String::new(), Vec::new()));
    assert_eq!(decode_with_offsets("&x"), ("&x".to_owned(), vec![0, 1]));
    assert_eq!(decode_with_offsets("a&amp;").1, [0, 1]);
}

#[test]
fn the_offsets_match_the_text_without_offsets() {
    for text in ["", "&amp;", "&#xZZ;&bogus;&", "a&mdash;அ&#2949;"] {
        let (with_offsets, offsets) = decode_with_offsets(text);
        assert_eq!(with_offsets, decode(text));
        assert_eq!(offsets.len(), with_offsets.chars().count());
        assert!(
            offsets
                .iter()
                .all(|&at| text.is_char_boundary(at) && at < text.len())
        );
    }
}

#[test]
fn a_description_knows_the_common_names_and_every_character_number() {
    assert_eq!(
        decode_description("&amp;&lt;&gt;&quot;&apos;&nbsp;&#39;&#x2014;"),
        "&<>\"' '—"
    );
    assert_eq!(decode_description("caf&eacute;&rsquo;s&hellip;"), "café’s…");
    assert_eq!(decode_description("&amp;lt;"), "&lt;");
    assert_eq!(decode_description("a&#0;b"), "a\0b");
    assert_eq!(decode_description("&#+65;"), "A");
}

#[test]
fn a_description_keeps_every_other_reference() {
    for kept in [
        "&",
        "&amp",
        "&#;",
        "&#x;",
        "&#xZZ;",
        "&#xD800;",
        "&#x110000;",
        "&bogus;",
    ] {
        assert_eq!(decode_description(kept), kept);
    }
}

#[test]
fn a_description_looks_for_the_semicolon_at_10_bytes_after_the_ampersand_at_most() {
    assert_eq!(decode_description("&#000000065;"), "A");
    assert_eq!(decode_description("&#0000000065;"), "&#0000000065;");
    assert_eq!(decode_description("&ééééééééééé;"), "&ééééééééééé;");
}

#[test]
fn a_sheet_knows_only_its_references() {
    assert_eq!(decode_sheet("&lt;&gt;&quot;&#39;&amp;"), "<>\"'&");
    assert_eq!(decode_sheet("&nbsp;"), "&nbsp;");
    for kept in [
        "&", "&apos;", "&#039;", "&#x27;", "&#40;", "&eacute;", "&amp", "&#39",
    ] {
        assert_eq!(decode_sheet(kept), kept);
    }
}

fn texts(pieces: &[&str], length: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..length {
        last = last
            .iter()
            .flat_map(|text| pieces.iter().map(move |piece| format!("{text}{piece}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

#[test]
fn one_pass_decodes_each_reference_as_a_chain_of_replacements_does() {
    let pieces = [
        "&", ";", "amp", "lt", "gt", "quot", "#39", "nbsp", "&amp;", "&lt;", "&nbsp;", "#", "x",
        "é",
    ];
    for text in texts(&pieces, 4) {
        let sheet = text
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        assert_eq!(decode_sheet(&text), sheet, "{text}");
    }
}

#[test]
fn latin_1_names_cover_their_whole_range_in_order() {
    assert_eq!(named("nbsp"), Some('\u{A0}'));
    assert_eq!(named("yuml"), Some('\u{FF}'));
    assert_eq!(named("minus"), Some('\u{2212}'));
    assert_eq!(named("ll"), None);
    assert_eq!(named("bogus"), None);
}

#[test]
fn a_book_decodes_the_names_of_greek_letters_operators_and_invisible_operators() {
    assert_eq!(
        decode("&alpha;&Omega;&sum;&int;&le;&ne;&infin;&rarr;"),
        "αΩ∑∫≤≠∞→"
    );
    assert_eq!(
        decode("&InvisibleTimes;&ApplyFunction;&InvisibleComma;&it;&af;&ic;"),
        "\u{2062}\u{2061}\u{2063}\u{2062}\u{2061}\u{2063}"
    );
    assert_eq!(decode("&PlusMinus;&pm;&times;&minus;"), "±±×−");
}

#[test]
fn the_numbers_of_windows_1252_give_its_characters() {
    let text = "don&#146;t &#147;stop&#148; &#x97; now &#128;5";
    assert_eq!(decode(text), "don’t “stop” — now €5");
    assert_eq!(decode_description(text), "don’t “stop” — now €5");
    assert_eq!(decode("&#127;&#129;&#159;&#160;"), "\u{7F}\u{81}Ÿ\u{A0}");
}

const HTML_4_NAMES_AFTER_LATIN_1: &str = "\
    quot=22 amp=26 lt=3C gt=3E OElig=152 oelig=153 Scaron=160 scaron=161 Yuml=178 fnof=192 \
    circ=2C6 tilde=2DC Alpha=391 Beta=392 Gamma=393 Delta=394 Epsilon=395 Zeta=396 Eta=397 \
    Theta=398 Iota=399 Kappa=39A Lambda=39B Mu=39C Nu=39D Xi=39E Omicron=39F Pi=3A0 Rho=3A1 \
    Sigma=3A3 Tau=3A4 Upsilon=3A5 Phi=3A6 Chi=3A7 Psi=3A8 Omega=3A9 alpha=3B1 beta=3B2 gamma=3B3 \
    delta=3B4 epsilon=3B5 zeta=3B6 eta=3B7 theta=3B8 iota=3B9 kappa=3BA lambda=3BB mu=3BC nu=3BD \
    xi=3BE omicron=3BF pi=3C0 rho=3C1 sigmaf=3C2 sigma=3C3 tau=3C4 upsilon=3C5 phi=3C6 chi=3C7 \
    psi=3C8 omega=3C9 thetasym=3D1 upsih=3D2 piv=3D6 ensp=2002 emsp=2003 thinsp=2009 zwnj=200C \
    zwj=200D lrm=200E rlm=200F ndash=2013 mdash=2014 lsquo=2018 rsquo=2019 sbquo=201A ldquo=201C \
    rdquo=201D bdquo=201E dagger=2020 Dagger=2021 bull=2022 hellip=2026 permil=2030 prime=2032 \
    Prime=2033 lsaquo=2039 rsaquo=203A oline=203E frasl=2044 euro=20AC image=2111 weierp=2118 \
    real=211C trade=2122 alefsym=2135 larr=2190 uarr=2191 rarr=2192 darr=2193 harr=2194 \
    crarr=21B5 lArr=21D0 uArr=21D1 rArr=21D2 dArr=21D3 hArr=21D4 forall=2200 part=2202 \
    exist=2203 empty=2205 nabla=2207 isin=2208 notin=2209 ni=220B prod=220F sum=2211 minus=2212 \
    lowast=2217 radic=221A prop=221D infin=221E ang=2220 and=2227 or=2228 cap=2229 cup=222A \
    int=222B there4=2234 sim=223C cong=2245 asymp=2248 ne=2260 equiv=2261 le=2264 ge=2265 \
    sub=2282 sup=2283 nsub=2284 sube=2286 supe=2287 oplus=2295 otimes=2297 perp=22A5 sdot=22C5 \
    lceil=2308 rceil=2309 lfloor=230A rfloor=230B lang=27E8 rang=27E9 loz=25CA spades=2660 \
    clubs=2663 hearts=2665 diams=2666";

#[test]
fn a_book_and_a_description_decode_each_name_of_html_4() {
    for entry in HTML_4_NAMES_AFTER_LATIN_1.split_whitespace() {
        let (name, code) = entry.split_once('=').unwrap();
        let c = u32::from_str_radix(code, 16).ok().and_then(char::from_u32);
        let reference = format!("&{name};");
        assert_eq!(decode(&reference), c.unwrap().to_string(), "{name}");
        assert_eq!(decode_description(&reference), decode(&reference), "{name}");
    }
}
