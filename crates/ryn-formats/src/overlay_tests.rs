use super::*;

#[test]
fn a_clock_value_is_read_in_each_form_of_smil() {
    // Full clock, partial clock, and the timecounts with and without a unit.
    assert_eq!(clock_value("0:00:01.5"), Some(1_500));
    assert_eq!(clock_value("01:02:03.25"), Some(3_723_250));
    assert_eq!(clock_value("02:30"), Some(150_000));
    assert_eq!(clock_value("02:30.075"), Some(150_075));
    assert_eq!(clock_value("4.2s"), Some(4_200));
    assert_eq!(clock_value("4.2"), Some(4_200));
    assert_eq!(clock_value("300ms"), Some(300));
    assert_eq!(clock_value("1.5min"), Some(90_000));
    assert_eq!(clock_value("2h"), Some(7_200_000));
    assert_eq!(clock_value(" 12.0005s "), Some(12_000));
    assert_eq!(clock_value("0"), Some(0));
}

#[test]
fn a_bad_clock_value_gives_none() {
    for bad in [
        "",
        "s",
        "-1s",
        "1:2:3:4",
        "1:60",
        "1:00:60",
        "abc",
        "1.2.3",
        "1e5",
        "NaN",
        "inf",
        "99999999999999999999",
        "1:99999999999999999:00",
    ] {
        assert_eq!(clock_value(bad), None, "{bad}");
    }
}

#[test]
fn a_clock_value_past_the_limit_gives_none() {
    let hours = MAX_CLOCK_MS / 3_600_000;
    assert_eq!(clock_value(&format!("{hours}h")), Some(hours * 3_600_000));
    assert_eq!(clock_value(&format!("{}h", hours + 1)), None);
}

const SMIL: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<smil xmlns="http://www.w3.org/ns/SMIL" xmlns:epub="http://www.idpf.org/2007/ops" version="3.0">
 <body>
  <seq id="seq1" epub:textref="../text/ch1.xhtml" epub:type="bodymatter chapter">
   <par id="p1">
    <text src="../text/ch1.xhtml#h1"/>
    <audio src="../audio/ch1.wav" clipBegin="0s" clipEnd="1.25s"/>
   </par>
   <seq id="seq2" epub:textref="../text/ch1.xhtml#para1">
    <par id="p2">
     <text src="../text/ch1.xhtml#s1"/>
     <audio src="../audio/ch1.wav" clipBegin="0:00:01.250" clipEnd="0:00:03.500"/>
    </par>
    <par id="p3">
     <audio src="../audio/ch1.wav" clipBegin="3.5s"/>
     <text src="../text/ch%201.xhtml#s%C3%A92"/>
    </par>
   </seq>
  </seq>
 </body>
</smil>"##;

#[test]
fn the_pars_of_a_smil_file_give_their_text_and_their_audio_in_order() {
    let clips = parse_smil(SMIL, "OPS/smil/ch1.smil");
    assert_eq!(
        clips,
        vec![
            Clip {
                document: "OPS/text/ch1.xhtml".into(),
                fragment: "h1".into(),
                audio: "OPS/audio/ch1.wav".into(),
                begin: 0,
                end: Some(1_250),
            },
            Clip {
                document: "OPS/text/ch1.xhtml".into(),
                fragment: "s1".into(),
                audio: "OPS/audio/ch1.wav".into(),
                begin: 1_250,
                end: Some(3_500),
            },
            // The child order of a par does not matter. The paths and the fragment are
            // percent-decoded. A clip without clipEnd plays to the end of the audio.
            Clip {
                document: "OPS/text/ch 1.xhtml".into(),
                fragment: "sé2".into(),
                audio: "OPS/audio/ch1.wav".into(),
                begin: 3_500,
                end: None,
            },
        ]
    );
}

#[test]
fn a_par_without_text_audio_or_fragment_or_with_bad_times_is_left_out() {
    let smil = r##"<smil><body>
      <par><text src="a.xhtml#one"/></par>
      <par><audio src="a.wav" clipBegin="0s" clipEnd="1s"/></par>
      <par><text src="a.xhtml"/><audio src="a.wav"/></par>
      <par><text src="a.xhtml#two"/><audio src="a.wav" clipBegin="x"/></par>
      <par><text src="a.xhtml#three"/><audio src="a.wav" clipBegin="2s" clipEnd="1s"/></par>
      <par><text src="a.xhtml#four"/><audio src="a.wav" clipBegin="2s" clipEnd="2s"/></par>
      <par><text src="a.xhtml#five"/><audio src="https://example.com/a.mp3"/></par>
      <par><text src="a.xhtml#six"/><audio src="a.wav" clipEnd="1s"/></par>
    </body></smil>"##;
    let clips = parse_smil(smil, "s.smil");
    let fragments: Vec<&str> = clips.iter().map(|c| c.fragment.as_str()).collect();
    // A missing clipBegin is 0.
    assert_eq!(fragments, ["six"]);
    assert_eq!(clips[0].begin, 0);
    assert_eq!(clips[0].end, Some(1_000));
}

#[test]
fn sec_the_clips_stop_at_the_limit_in_one_smil_file_and_over_the_files_of_a_book() {
    let par = r##"<par><text src="a.xhtml#s"/><audio src="a.wav"/></par>"##;
    let smil = format!("<smil><body>{}</body></smil>", par.repeat(10));
    let mut clips = Vec::new();
    parse_smil_into(&smil, "s.smil", &mut clips, 4);
    assert_eq!(clips.len(), 4);

    let manifest = r#"
      <item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml" media-overlay="m1"/>
      <item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml" media-overlay="m2"/>
      <item id="m1" href="smil/ch1.smil" media-type="application/smil+xml"/>
      <item id="m2" href="smil/ch2.smil" media-type="application/smil+xml"/>"#;
    let (_dir, path) = epub_with(
        manifest,
        &[("OPS/smil/ch1.smil", SMIL), ("OPS/smil/ch2.smil", SMIL)],
    );
    let mut book = crate::epub::Book::open(&path).unwrap();
    assert_eq!(book.media_overlays().unwrap().len(), 6);
    assert_eq!(book.media_overlays_limited(4).unwrap().len(), 4);
}

fn epub_with(
    opf_manifest: &str,
    entries: &[(&str, &str)],
) -> (tempfile::TempDir, std::path::PathBuf) {
    use std::io::Write;
    let opf = format!(
        r#"<package version="3.0"><metadata>
<meta property="media:duration">0:00:05</meta>
<meta property="media:active-class">-epub-media-overlay-active</meta>
</metadata><manifest>{opf_manifest}</manifest>
<spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        br#"<container><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/package.opf", options).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    for (name, text) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    (dir, path)
}

#[test]
fn the_media_overlays_of_a_book_come_from_the_smil_of_each_spine_document() {
    let manifest = r#"
      <item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml" media-overlay="m1"/>
      <item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml"/>
      <item id="m1" href="smil/ch1.smil" media-type="application/smil+xml"/>
      <item id="a1" href="audio/ch1.wav" media-type="audio/wav"/>"#;
    let (_dir, path) = epub_with(
        manifest,
        &[
            ("OPS/smil/ch1.smil", SMIL),
            ("OPS/text/ch1.xhtml", "<html><body><p>x</p></body></html>"),
            ("OPS/text/ch2.xhtml", "<html><body><p>y</p></body></html>"),
        ],
    );
    let clips = read_media_overlays(&path).unwrap();
    assert_eq!(clips.len(), 3);
    assert_eq!(clips[0].fragment, "h1");
    assert_eq!(clips[0].audio, "OPS/audio/ch1.wav");
}

#[test]
fn a_book_without_media_overlays_gives_none() {
    let manifest = r#"
      <item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>
      <item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml"/>"#;
    let (_dir, path) = epub_with(manifest, &[]);
    assert_eq!(read_media_overlays(&path).unwrap(), Vec::new());
}

#[test]
fn a_media_overlay_that_names_a_missing_item_or_another_type_or_a_missing_file_is_skipped() {
    let manifest = r#"
      <item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml" media-overlay="nothing"/>
      <item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml" media-overlay="c1"/>
      <item id="m2" href="smil/gone.smil" media-type="application/smil+xml"/>
      <item id="c3" href="text/ch3.xhtml" media-type="application/xhtml+xml" media-overlay="m2"/>"#;
    let (_dir, path) = epub_with(manifest, &[("OPS/text/ch1.xhtml", "<p>x</p>")]);
    assert_eq!(read_media_overlays(&path).unwrap(), Vec::new());
}

#[test]
fn two_documents_that_share_one_smil_file_read_it_once() {
    let manifest = r#"
      <item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml" media-overlay="m1"/>
      <item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml" media-overlay="m1"/>
      <item id="m1" href="smil/ch1.smil" media-type="application/smil+xml"/>"#;
    let (_dir, path) = epub_with(manifest, &[("OPS/smil/ch1.smil", SMIL)]);
    assert_eq!(read_media_overlays(&path).unwrap().len(), 3);
}

#[test]
fn each_clip_is_placed_on_the_canonical_range_of_its_element() {
    let chapter = ChapterText::parse_for_reading(
        r#"<html><body><h1 id="h1">The Lamp</h1>
<p id="para1"><span id="s1">One sentence here.</span> <span id="sé2">Two.</span></p>
<p><span id="dup">A</span><span id="dup">B</span></p></body></html>"#,
    );
    let clip = |fragment: &str, begin: u64| Clip {
        document: "c.xhtml".into(),
        fragment: fragment.into(),
        audio: "a.wav".into(),
        begin,
        end: Some(begin + 1_000),
    };
    let clips = [
        clip("h1", 0),
        clip("s1", 1_000),
        clip("missing", 2_000),
        clip("sé2", 3_000),
        clip("dup", 4_000),
        // Out of reading order: it starts before the end of the clip before it.
        clip("s1", 5_000),
    ];
    let placed = place_clips(clips.iter(), &chapter);
    let text = chapter.text();
    let spoken: Vec<(String, u64)> = placed
        .iter()
        .map(|p| {
            (
                text.chars()
                    .skip(p.range.start)
                    .take(p.range.len())
                    .collect(),
                p.begin,
            )
        })
        .collect();
    assert_eq!(
        spoken,
        [
            ("The Lamp".to_owned(), 0),
            ("One sentence here.".to_owned(), 1_000),
            ("Two.".to_owned(), 3_000),
        ]
    );
    assert_eq!(placed[1].end, Some(2_000));
    assert_eq!(placed[1].audio, "a.wav");
}
