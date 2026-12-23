use super::*;

#[test]
fn parses_a_tounicode_cmap() {
    let cmap = CMap::parse(
        b"begincmap 2 begincodespacerange <00> <7F> <8000> <FFFF> endcodespacerange\n\
              2 beginbfchar <41> <0042> <8001> <00660069> endbfchar\n\
              2 beginbfrange <8010> <8012> <0B85> <8020> <8021> [<0041> <D83DDE00>] endbfrange",
    );
    assert_eq!(cmap.code_length(b"\x41\x80"), Some(1));
    assert_eq!(cmap.code_length(b"\x80\x01"), Some(2));
    assert_eq!(cmap.lookup(b"\x41").as_deref(), Some("B"));
    assert_eq!(cmap.lookup(b"\x80\x01").as_deref(), Some("fi"));
    assert_eq!(cmap.lookup(b"\x80\x12").as_deref(), Some("இ"));
    assert_eq!(cmap.lookup(b"\x80\x21").as_deref(), Some("😀"));
    assert_eq!(cmap.lookup(b"\x80\x13"), None);
}

#[test]
fn reads_every_section_of_a_cmap() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
              1 beginbfrange <0004> <0006> <0023> endbfrange\n\
              2 beginbfchar <06DF> <2019> <0936> <00660069> endbfchar\n\
              1 beginbfrange <0707> <070C> <2074> endbfrange\n\
              1 beginbfchar <0001> /A endbfchar",
    );
    assert_eq!(cmap.lookup(b"\x00\x05").as_deref(), Some("$"));
    assert_eq!(cmap.lookup(b"\x06\xDF").as_deref(), Some("\u{2019}"));
    assert_eq!(cmap.lookup(b"\x09\x36").as_deref(), Some("fi"));
    assert_eq!(cmap.lookup(b"\x07\x08").as_deref(), Some("\u{2075}"));
    assert_eq!(cmap.lookup(b"\x00\x01").as_deref(), Some("A"));
}

#[test]
fn a_destination_of_one_byte_is_a_whole_character() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <00> <FF> endcodespacerange\n\
              1 beginbfchar <01> <41> endbfchar\n\
              2 beginbfrange <20> <7E> <20> <80> <81> [<42> <43>] endbfrange",
    );
    assert_eq!(cmap.lookup(b"\x01").as_deref(), Some("A"));
    assert_eq!(cmap.lookup(b"\x20").as_deref(), Some(" "));
    assert_eq!(cmap.lookup(b"a").as_deref(), Some("a"));
    assert_eq!(cmap.lookup(b"\x80").as_deref(), Some("B"));
    assert_eq!(cmap.lookup(b"\x81").as_deref(), Some("C"));
}

#[test]
fn maps_codes_to_cids() {
    let cmap = CMap::parse(
        b"/Identity-H usecmap 1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
              1 begincidchar <0005> 77 endcidchar 1 begincidrange <0010> <0020> 300 endcidrange",
    );
    assert_eq!(cmap.cid(b"\x00\x05"), Some(77));
    assert_eq!(cmap.cid(b"\x00\x12"), Some(302));
    assert_eq!(cmap.cid(b"\x01\x00"), Some(256));
    assert_eq!(CMap::parse(b"").cid(b"\x00\x01"), None);
}

#[test]
fn the_first_range_that_holds_a_code_decides() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
              3 beginbfrange <0010> <0012> <0041> <0000> <0020> <0061> \
              <0011> <0030> [<0058>] endbfrange\n\
              2 begincidrange <0010> <0012> 100 <0000> <0020> 0 endcidrange",
    );
    assert!(cmap.range_texts.is_some());
    assert_eq!(cmap.lookup(b"\x00\x05").as_deref(), Some("f"));
    assert_eq!(cmap.lookup(b"\x00\x11").as_deref(), Some("B"));
    assert_eq!(cmap.lookup(b"\x00\x13").as_deref(), Some("t"));
    assert_eq!(cmap.lookup(b"\x00\x21"), None);
    assert_eq!(cmap.lookup(b"\x11"), None);
    assert_eq!(cmap.cid(b"\x00\x11"), Some(101));
    assert_eq!(cmap.cid(b"\x00\x13"), Some(19));
    assert_eq!(cmap.cid(b"\x00\x21"), None);
}

#[test]
fn looks_up_ranges_too_large_to_expand() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <000000> <FFFFFF> endcodespacerange\n\
              2 beginbfrange <000010> <000020> <0061> <000000> <02FFFF> <0041> endbfrange",
    );
    assert!(cmap.range_texts.is_none());
    assert_eq!(cmap.lookup(b"\x00\x00\x02").as_deref(), Some("C"));
    assert_eq!(cmap.lookup(b"\x00\x00\x11").as_deref(), Some("b"));
    assert_eq!(cmap.lookup(b"\x00\x00\x21").as_deref(), Some("b"));
    assert_eq!(cmap.lookup(b"\x03\x00\x00"), None);
}

#[test]
fn a_cid_past_u32_is_no_cid() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <00> <FF> endcodespacerange\n\
              1 begincidrange <00> <FF> 4294967295 endcidrange",
    );
    assert_eq!(cmap.cid(b"\x00"), Some(u32::MAX));
    assert_eq!(cmap.cid(b"\x01"), None);
}

#[test]
fn without_a_codespace_range_each_code_has_the_length_of_its_mapping() {
    let cmap = CMap::parse(
        b"2 beginbfchar <41> <0041> <8140> <3042> endbfchar\n\
              1 beginbfrange <8210> <8212> <3044> endbfrange",
    );
    assert_eq!(cmap.code_length(b"\x41\x81"), Some(1));
    assert_eq!(cmap.code_length(b"\x81\x40"), Some(2));
    assert_eq!(cmap.code_length(b"\x82\x11"), Some(2));
    assert_eq!(cmap.code_length(b"\x99\x99"), Some(1));
    assert_eq!(cmap.code_length(b"\x81"), Some(1));
    let empty_code = CMap::parse(b"2 beginbfchar <> <0041> <8140> <3042> endbfchar");
    assert_eq!(empty_code.code_length(b"\x99\x99"), Some(2));
    assert_eq!(CMap::parse(b"").code_length(b"\x41"), None);
}
