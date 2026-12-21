use super::*;

const FULL: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<ComicInfo xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
  <Title>The Long Night</Title>
  <Series>Harbour Tales</Series>
  <Number>3.5</Number>
  <Count>12</Count>
  <Volume>2</Volume>
  <AlternateSeries>Ignored</AlternateSeries>
  <Summary>  A ship &amp; a storm.&#10;The end. </Summary>
  <Notes>Not read.</Notes>
  <Year>2019</Year>
  <Month>4</Month>
  <Day>7</Day>
  <Writer>Ann Writer, Bo Writer, </Writer>
  <Penciller>Cy Pencil</Penciller>
  <Inker>Di Ink</Inker>
  <Colorist>Ed Colour, Fa Colour</Colorist>
  <Letterer>Gi Letter</Letterer>
  <CoverArtist>Ha Cover</CoverArtist>
  <Editor>Io Edit</Editor>
  <Translator>Jo Translate</Translator>
  <Publisher>Quay Press</Publisher>
  <Imprint>Tide</Imprint>
  <Genre>Adventure,Fantasy</Genre>
  <Tags>sea, storm</Tags>
  <Web>https://example.com/3</Web>
  <PageCount>24</PageCount>
  <LanguageISO>en</LanguageISO>
  <Manga>YesAndRightToLeft</Manga>
  <Pages>
    <Page Image="0" Type="FrontCover" ImageWidth="1000" ImageHeight="1500"/>
    <Page Image="3" Type="Story Advertisement" DoublePage="true"></Page>
    <Page Type="Story"/>
    <Page Image="5" Type="Deleted" DoublePage="False"/>
  </Pages>
  <GTIN>9780306406157</GTIN>
</ComicInfo>"#;

#[test]
fn every_field_parses() {
    let info = parse_comic_info(FULL.as_bytes()).unwrap();
    assert_eq!(info.title.as_deref(), Some("The Long Night"));
    assert_eq!(info.series.as_deref(), Some("Harbour Tales"));
    assert_eq!(info.number.as_deref(), Some("3.5"));
    assert_eq!(info.count, Some(12));
    assert_eq!(info.volume, Some(2));
    assert_eq!(info.summary.as_deref(), Some("A ship & a storm.\nThe end."));
    assert_eq!(
        (info.year, info.month, info.day),
        (Some(2019), Some(4), Some(7))
    );
    assert_eq!(info.writers, ["Ann Writer", "Bo Writer"]);
    assert_eq!(info.pencillers, ["Cy Pencil"]);
    assert_eq!(info.inkers, ["Di Ink"]);
    assert_eq!(info.colorists, ["Ed Colour", "Fa Colour"]);
    assert_eq!(info.letterers, ["Gi Letter"]);
    assert_eq!(info.cover_artists, ["Ha Cover"]);
    assert_eq!(info.editors, ["Io Edit"]);
    assert_eq!(info.translators, ["Jo Translate"]);
    assert_eq!(info.publisher.as_deref(), Some("Quay Press"));
    assert_eq!(info.imprint.as_deref(), Some("Tide"));
    assert_eq!(info.genres, ["Adventure", "Fantasy"]);
    assert_eq!(info.tags, ["sea", "storm"]);
    assert_eq!(info.web.as_deref(), Some("https://example.com/3"));
    assert_eq!(info.gtin.as_deref(), Some("9780306406157"));
    assert_eq!(info.language.as_deref(), Some("en"));
    assert_eq!(info.manga, Manga::YesAndRightToLeft);
    assert_eq!(info.page_count, Some(24));
    assert_eq!(
        info.pages,
        [
            ComicInfoPage {
                image: 0,
                kinds: vec!["FrontCover".into()],
                double: false,
                width: Some(1000),
                height: Some(1500),
            },
            ComicInfoPage {
                image: 3,
                kinds: vec!["Story".into(), "Advertisement".into()],
                double: true,
                width: None,
                height: None,
            },
            ComicInfoPage {
                image: 5,
                kinds: vec!["Deleted".into()],
                double: false,
                width: None,
                height: None,
            },
        ]
    );
    assert!(info.page(3).unwrap().is("advertisement"));
    assert!(info.page(5).unwrap().is("Deleted"));
    assert_eq!(info.page(1), None);
}

#[test]
fn a_version_1_file_and_unknown_values_parse() {
    let info = parse_comic_info(
        b"<ComicInfo><Title>Old</Title><Count>-1</Count><Year>-1</Year>\
              <Manga>maybe</Manga><Unknown><Deep>x</Deep></Unknown><Volume>two</Volume>\
              <Writer></Writer><Publisher/></ComicInfo>",
    )
    .unwrap();
    assert_eq!(info.title.as_deref(), Some("Old"));
    assert_eq!(info.count, None);
    assert_eq!(info.year, None);
    assert_eq!(info.volume, None);
    assert_eq!(info.manga, Manga::Unknown);
    assert!(info.writers.is_empty());
    assert_eq!(info.publisher, None);
    assert_eq!(
        parse_comic_info(b"<ComicInfo><Manga>Yes</Manga></ComicInfo>")
            .unwrap()
            .manga,
        Manga::Yes
    );
    assert_eq!(
        parse_comic_info(b"<ComicInfo/>"),
        Some(ComicInfo::default())
    );
}

#[test]
fn a_utf16_file_parses() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "<ComicInfo><Title>Ünder</Title></ComicInfo>".encode_utf16() {
        bytes.extend(unit.to_le_bytes());
    }
    assert_eq!(
        parse_comic_info(&bytes).unwrap().title.as_deref(),
        Some("Ünder")
    );
}

#[test]
fn malformed_or_other_xml_gives_none() {
    for bad in [
        &b""[..],
        b"not xml at all",
        b"\x00\x01\x02\xFF",
        b"<ComicInfo><Title>Cut",
        b"<ComicInfo><Title>Bad</Series></ComicInfo>",
        b"<package><title>An EPUB</title></package>",
        b"<ComicInfo></ComicInfo><ComicInfo></ComicInfo>",
    ] {
        assert_eq!(
            parse_comic_info(bad),
            None,
            "{}",
            String::from_utf8_lossy(bad)
        );
    }
}
