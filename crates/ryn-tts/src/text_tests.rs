use ryn_api::{
    BlockRole, Inline, LinkTarget, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock,
};

use super::*;

fn run(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start,
        style: RunStyle::default(),
        link: None,
        ..Default::default()
    })
}

fn block(role: BlockRole, inlines: Vec<Inline>) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role,
        inlines,
        ..TextBlock::default()
    })
}

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        index: 3,
        path: "c3.xhtml".to_owned(),
        blocks,
        highlights: Vec::new(),
        length: 10_000,
        ..Default::default()
    }
}

fn run_in(text: &str, start: u32, lang: &str) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start,
        lang: Some(lang.to_owned()),
        ..Default::default()
    })
}

fn langs(sentences: &[Sentence]) -> Vec<Option<&str>> {
    sentences.iter().map(|s| s.lang.as_deref()).collect()
}

fn texts(sentences: &[Sentence]) -> Vec<&str> {
    sentences.iter().map(|s| s.text.as_str()).collect()
}

#[test]
fn a_paragraph_splits_at_the_end_of_each_sentence() {
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run("It was late. Was it? Yes! He left…  She stayed.", 100)],
    )]);
    let s = chapter_sentences(&ch);
    assert_eq!(
        texts(&s),
        ["It was late.", "Was it?", "Yes!", "He left…", "She stayed."]
    );
    assert_eq!((s[0].chapter, s[0].start, s[0].end), (3, 100, 112));
    assert_eq!((s[1].start, s[1].end), (113, 120));
    // Two spaces in the text: the offsets of the canonical text still match.
    assert_eq!(s[4].start, 100 + 36);
}

#[test]
fn a_quote_and_a_bracket_stay_with_their_sentence() {
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run("“Come here.” He came. (It was cold.) Then “no?”", 0)],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["“Come here.”", "He came.", "(It was cold.)", "Then “no?”"]
    );
}

#[test]
fn a_title_an_initial_and_a_lower_case_word_do_not_end_a_sentence() {
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Mr. Lorry met Dr. J. R. Smith at St. Paul’s. It was 3 p.m. on the dot, e.g. at tea.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Mr. Lorry met Dr. J. R. Smith at St. Paul’s.",
            "It was 3 p.m. on the dot, e.g. at tea."
        ]
    );
}

#[test]
fn a_paragraph_of_one_printed_line_goes_on_in_the_next() {
    // Sklepy cynamonowe, Bruno Schulz, Project Gutenberg #8119: each line is a paragraph.
    let ch = chapter(vec![
        block(
            BlockRole::Paragraph,
            vec![run("Z półmroku sieni wstępowało się od razu w", 0)],
        ),
        block(
            BlockRole::Paragraph,
            vec![run(
                "słoneczną kąpiel dnia. Przechodnie, brodząc w złocie, mieli oczy",
                100,
            )],
        ),
        block(BlockRole::Paragraph, vec![run("zmrużone od żaru.", 200)]),
        block(BlockRole::Paragraph, vec![run("Rynek był pusty", 300)]),
        block(BlockRole::Paragraph, vec![run("i żółty od żaru.", 400)]),
    ]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        [
            "Z półmroku sieni wstępowało się od razu w słoneczną kąpiel dnia.",
            "Przechodnie, brodząc w złocie, mieli oczy zmrużone od żaru.",
            "Rynek był pusty i żółty od żaru.",
        ]
    );
    let joined = &sentences[0];
    assert_eq!((joined.start, joined.end), (0, 122));
    assert_eq!(joined.offsets.len(), joined.text.chars().count());
    // More text of the second paragraph follows; the next sentence ends it.
    assert!(!joined.ends_paragraph);
    assert!(sentences[1].ends_paragraph);
}

#[test]
fn a_chinese_paragraph_of_one_printed_line_goes_on_in_the_next() {
    // 吶喊, Lu Xun, Project Gutenberg #27166: each line is a paragraph, and Chinese has
    // no capitals. A short line ("《吶喊》自序", a title) does not go on.
    let ch = chapter(vec![
        block(BlockRole::Paragraph, vec![run("《吶喊》自序", 0)]),
        block(
            BlockRole::Paragraph,
            vec![run(
                "所謂回憶者，雖說可以使人歡欣，有時也不免使人寂寞，使精神的絲縷還牽著己逝",
                100,
            )],
        ),
        block(
            BlockRole::Paragraph,
            vec![run(
                "的寂寞的時光，又有什麼意味呢，而我偏苦于不能全忘卻，這不能全忘的一部分，",
                200,
            )],
        ),
        block(
            BlockRole::Paragraph,
            vec![run("到現在便成了《吶喊》的來由。", 300)],
        ),
    ]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        [
            "《吶喊》自序",
            "所謂回憶者，雖說可以使人歡欣，有時也不免使人寂寞，使精神的絲縷還牽著己逝\
             的寂寞的時光，又有什麼意味呢，而我偏苦于不能全忘卻，這不能全忘的一部分，\
             到現在便成了《吶喊》的來由。",
        ]
    );
    let joined = &sentences[1];
    assert_eq!(joined.offsets.len(), joined.text.chars().count());
    assert_eq!((joined.start, joined.end), (100, 314));
}

#[test]
fn a_chinese_line_goes_on_by_the_length_of_the_line_not_of_its_last_sentence() {
    // 吶喊, Project Gutenberg #27166: the line ends with a sentence of one character ("客"),
    // whose word goes on in the next line ("客中").
    let ch = chapter(vec![
        block(
            BlockRole::Paragraph,
            vec![run("我住在這裡已經很久了，只在院子裡鈔古碑。客", 0)],
        ),
        block(
            BlockRole::Paragraph,
            vec![run("中少有人來，古碑中也遇不到什麼問題。", 100)],
        ),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "我住在這裡已經很久了，只在院子裡鈔古碑。",
            "客中少有人來，古碑中也遇不到什麼問題。"
        ]
    );
}

#[test]
fn a_chinese_full_stop_ends_a_sentence_without_a_space() {
    // 歐遊雜記, Zhu Ziqing, Project Gutenberg #24110: the line of the printed page ends
    // in "那" and "兒" starts the next, with a space between them.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "威尼斯是一個別致地方。出了火車站，你立刻便會覺得；這裏沒有汽車，要到那 兒，不是搭小火輪，便是雇”剛朵拉”。他說：「好。」羅馬（Rome）是都城。",
            0,
        )],
    )]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        [
            "威尼斯是一個別致地方。",
            "出了火車站，你立刻便會覺得；這裏沒有汽車，要到那兒，不是搭小火輪，便是雇”剛朵拉”。",
            "他說：「好。」",
            "羅馬（Rome）是都城。",
        ]
    );
    let s = &sentences[1];
    assert_eq!(s.offsets.len(), s.text.chars().count());
    // "兒" keeps its place in the chapter, after the space.
    let at = s.text.chars().position(|c| c == '兒').unwrap();
    assert_eq!(s.offsets[at], 36);
}

#[test]
fn a_long_chinese_sentence_splits_at_a_chinese_comma() {
    let clause = "我在年青時候也曾經做過許多夢，";
    let text = clause.repeat(20);
    let ch = chapter(vec![block(BlockRole::Paragraph, vec![run(&text, 0)])]);
    let sentences = chapter_sentences(&ch);
    assert!(sentences.len() > 1);
    for s in &sentences {
        assert!(s.text.ends_with('，'), "{}", s.text);
        assert!(s.text.chars().count() <= MAX_CHARS);
    }
}

#[test]
fn a_paragraph_that_ends_a_sentence_or_a_heading_does_not_go_on() {
    let ch = chapter(vec![
        block(BlockRole::Paragraph, vec![run("He left.", 0)]),
        block(BlockRole::Paragraph, vec![run("then he came back", 100)]),
        block(BlockRole::Heading(2), vec![run("Chapter one", 200)]),
        block(BlockRole::Paragraph, vec![run("it was late", 300)]),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "He left.",
            "then he came back",
            "Chapter one",
            "it was late"
        ]
    );
}

#[test]
fn a_portuguese_title_does_not_end_a_sentence() {
    // O crime do padre Amaro, Eça de Queirós, Project Gutenberg #31971.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Era uma imitação do romance do snr. Zola. A snr.a Joaneira e a Sra. Dona Maria.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Era uma imitação do romance do snr. Zola.",
            "A snr.a Joaneira e a Sra. Dona Maria."
        ]
    );
}

#[test]
fn rubles_before_kopecks_do_not_end_a_sentence() {
    // Project Gutenberg #16527: "руб." ended the sentence, and the voice read "25 коп."
    // as a sentence of its own.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Я купил 32 десятины земли, и каждая обошлась мне в 31 руб. 25 коп. Сколько я заплатил? Я дал 5 руб. 10 десятин осталось.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Я купил 32 десятины земли, и каждая обошлась мне в 31 руб. 25 коп.",
            "Сколько я заплатил?",
            "Я дал 5 руб.",
            "10 десятин осталось."
        ]
    );
}

#[test]
fn a_day_before_a_german_month_does_not_end_a_sentence() {
    // Aus der Jugendzeit, Project Gutenberg #60703.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Psalm 127, 3. Am 12. Oktober 1613, morgens drei Uhr, ward unser erster Sohn geboren. Es war der 30. Mai.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Psalm 127, 3.",
            "Am 12. Oktober 1613, morgens drei Uhr, ward unser erster Sohn geboren.",
            "Es war der 30. Mai."
        ]
    );
    // A number that is no day ("1851.") ends the sentence.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run("Das war 1851. Mai und Juni kamen.", 0)],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["Das war 1851.", "Mai und Juni kamen."]
    );
}

#[test]
fn a_dash_of_dialogue_before_a_title_does_not_end_a_sentence() {
    // Dom Casmurro, Machado de Assis, Project Gutenberg #55752; O crime do padre Amaro,
    // Project Gutenberg #31971.
    let ch = chapter(vec![
        block(
            BlockRole::Paragraph,
            vec![run(
                "—D. Gloria, a senhora persiste na ideia de metter o nosso Bentinho no seminario?",
                0,
            )],
        ),
        block(
            BlockRole::Paragraph,
            vec![run("—Snr. Correia, disse Thereza, está entendido.", 100)],
        ),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "—D. Gloria, a senhora persiste na ideia de metter o nosso Bentinho no seminario?",
            "—Snr. Correia, disse Thereza, está entendido."
        ]
    );
}

#[test]
fn letters_with_stops_are_one_abbreviation() {
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "He was born on April 26, A.D. 121. The U.S.S.R. ended. His real name was M. Annius.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "He was born on April 26, A.D. 121.",
            "The U.S.S.R. ended.",
            "His real name was M. Annius."
        ]
    );
}

#[test]
fn runs_join_into_one_paragraph_and_each_block_is_its_own() {
    let ch = chapter(vec![
        block(BlockRole::Heading(1), vec![run("Chapter One", 0)]),
        block(
            BlockRole::Paragraph,
            vec![run("The night ", 12), run("was", 22), run(" dark.", 25)],
        ),
    ]);
    let s = chapter_sentences(&ch);
    assert_eq!(texts(&s), ["Chapter One", "The night was dark."]);
    assert!(s[0].heading);
    assert_eq!((s[1].start, s[1].end), (12, 31));
}

#[test]
fn a_footnote_mark_and_text_without_letters_are_not_read() {
    let mut mark = StyledRun {
        text: "12".to_owned(),
        start: 9,
        style: RunStyle {
            superscript: true,
            ..RunStyle::default()
        },
        link: None,
        ..Default::default()
    };
    mark.link = Some(std::sync::Arc::new(LinkTarget {
        chapter: 9,
        offset: 0,
        footnote: Some("A note.".to_owned()),
        web: None,
    }));
    let ch = chapter(vec![
        block(
            BlockRole::Paragraph,
            vec![run("He spoke.", 0), Inline::Text(mark), run(" Then...", 11)],
        ),
        block(BlockRole::Paragraph, vec![run("* * *", 20)]),
    ]);
    assert_eq!(texts(&chapter_sentences(&ch)), ["He spoke.", "Then..."]);
}

#[test]
fn a_short_link_to_a_footnote_is_a_mark_without_superscript() {
    // Project Gutenberg #30774: `Adventures.<a><span class="footnote">1</span></a>`, a
    // link that is not superscript.
    let link = || {
        Some(std::sync::Arc::new(LinkTarget {
            chapter: 9,
            offset: 0,
            footnote: Some("A note.".to_owned()),
            web: None,
        }))
    };
    let mark = StyledRun {
        text: "1".to_owned(),
        start: 25,
        link: link(),
        ..Default::default()
    };
    // A link of words to a footnote is text.
    let words = StyledRun {
        text: "see the note".to_owned(),
        start: 40,
        link: link(),
        ..Default::default()
    };
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![
            run("Travels and Adventures.", 0),
            Inline::Text(mark),
            run(" And then ", 26),
            Inline::Text(words),
            run(".", 52),
        ],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["Travels and Adventures.", "And then see the note."]
    );
}

#[test]
fn a_line_break_is_a_space() {
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![
            run("Roses are red", 0),
            Inline::LineBreak,
            run("violets are blue.", 13),
        ],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["Roses are red violets are blue."]
    );
}

#[test]
fn the_cells_of_a_table_are_read_in_order() {
    let cell = |t: &str, start| {
        vec![TextBlock {
            inlines: vec![run(t, start)],
            ..TextBlock::default()
        }]
    };
    let ch = chapter(vec![RenderBlock::Table {
        headers: Vec::new(),
        rows: vec![
            vec![cell("Name", 0), cell("Age", 5)],
            vec![cell("Ann", 9), cell("9", 13)],
        ],
        style: ryn_api::TableStyle::default(),
    }]);
    assert_eq!(texts(&chapter_sentences(&ch)), ["Name", "Age", "Ann", "9"]);
}

#[test]
fn a_long_sentence_splits_at_a_comma_near_the_limit() {
    let clause = "and the rain came down on the roofs of the town";
    let long = format!("{clause}, {clause}, {clause}, {clause}, {clause}, {clause}, {clause}.");
    let ch = chapter(vec![block(BlockRole::Paragraph, vec![run(&long, 0)])]);
    let s = chapter_sentences(&ch);
    assert!(s.len() > 1, "{s:?}");
    for part in &s {
        assert!(part.text.chars().count() <= MAX_CHARS, "{}", part.text);
    }
    assert!(s[0].text.ends_with(','));
    // The parts cover the sentence without a gap.
    assert_eq!(s[0].start, 0);
    assert_eq!(s.last().map(|p| p.end), Some(long.chars().count() as u32));
}

#[test]
fn a_long_sentence_does_not_split_inside_a_number() {
    // Project Gutenberg #11287: a long sentence with "30,000" near the limit.
    let head = "en de troepen marcheerden door het land en over de heuvels ".repeat(3);
    let long = format!(
        "{head}met hun kanonnen en 30,000 man naar de stad aan de rivier en over de brug naar het oude kasteel."
    );
    let at = long.find("30,000").expect("number");
    assert!(at < MAX_CHARS && at + 6 > MAX_CHARS / 3, "{at}");
    let ch = chapter(vec![block(BlockRole::Paragraph, vec![run(&long, 0)])]);
    let s = chapter_sentences(&ch);
    assert!(s.len() > 1, "{s:?}");
    assert!(s.iter().any(|p| p.text.contains("30,000")), "{s:?}");
}

#[test]
fn a_long_sentence_without_a_comma_splits_at_a_space() {
    let long = "word ".repeat(120);
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(long.trim_end(), 0)],
    )]);
    let s = chapter_sentences(&ch);
    assert!(s.len() > 1);
    for part in &s {
        assert!(part.text.chars().count() <= MAX_CHARS);
        assert!(!part.text.starts_with(' ') && !part.text.ends_with(' '));
        assert!(part.text.split(' ').all(|w| w == "word"));
    }
}

#[test]
fn a_sentence_key_depends_on_the_text_the_voice_and_the_revision() {
    let a = audio_key("He left.", "natural-heart", "rev1");
    assert_eq!(a, audio_key("He left.", "natural-heart", "rev1"));
    assert_ne!(a, audio_key("He left!", "natural-heart", "rev1"));
    assert_ne!(a, audio_key("He left.", "natural-emma", "rev1"));
    assert_ne!(a, audio_key("He left.", "natural-heart", "rev2"));
    assert_eq!(a.len(), 64);
}

#[test]
fn the_last_sentence_of_a_paragraph_ends_it() {
    let ch = chapter(vec![
        block(BlockRole::Paragraph, vec![run("One. Two.", 0)]),
        block(BlockRole::Paragraph, vec![run("Three.", 10)]),
    ]);
    let ends: Vec<bool> = chapter_sentences(&ch)
        .iter()
        .map(|s| s.ends_paragraph)
        .collect();
    assert_eq!(ends, [false, true, true]);
}

fn sentence(text: &str, start: u32, heading: bool, ends_paragraph: bool) -> Sentence {
    Sentence {
        heading,
        ends_paragraph,
        ..Sentence::from_text(0, start, text)
    }
}

#[test]
fn a_short_sentence_joins_the_next_ones_until_the_unit_has_its_words() {
    let sentences = vec![
        sentence("Chapter One", 0, true, true),
        sentence("„Ja.“", 12, false, true),
        sentence("„Komm schnell!“", 18, false, true),
        sentence("Er lief zur Tür und öffnete sie.", 34, false, true),
        sentence("Nein.", 67, false, true),
    ];
    let joined = join_short(sentences, 5);
    assert_eq!(
        texts(&joined),
        [
            "Chapter One",
            "„Ja, „Komm schnell, Er lief zur Tür und öffnete sie.",
            "Nein."
        ]
    );
    assert_eq!((joined[1].start, joined[1].end), (12, 66));
    assert!(joined[1].ends_paragraph && !joined[1].heading);
    // A heading never joins, and the last short sentence stays alone.
    assert!(joined[0].heading);
    // Without a minimum, nothing joins.
    let alone = vec![
        sentence("Ja.", 0, false, true),
        sentence("Nein.", 4, false, true),
    ];
    assert_eq!(join_short(alone.clone(), 0), alone);
}

#[test]
fn an_offset_maps_to_the_start_of_its_word() {
    // "Alpha beta gamma." at offset 100: "beta" is at 106.
    let s = sentence("Alpha beta gamma.", 100, false, true);
    assert_eq!(word_start(&s, 100), 0);
    assert_eq!(word_start(&s, 103), 0);
    assert_eq!(word_start(&s, 106), 6);
    assert_eq!(word_start(&s, 108), 6);
    // A space starts the word after it.
    assert_eq!(word_start(&s, 105), 6);
    // Before the sentence: its first word. After it: its last word.
    assert_eq!(word_start(&s, 0), 0);
    assert_eq!(word_start(&s, 999), 11);
    // Each Chinese character is a word.
    let zh = sentence("他走进了房间。", 0, false, true);
    assert_eq!(word_start(&zh, 3), 3);
    // The inverse: the offset of a character, inside the sentence.
    assert_eq!(word_offset(&s, 6), 106);
    assert_eq!(word_offset(&s, 0), 100);
    assert_eq!(word_offset(&s, 99), 116);
    // The round trip keeps the word.
    assert_eq!(word_start(&s, word_offset(&s, 11)), 11);
}

#[test]
fn words_count_by_the_rule_of_word_start() {
    assert_eq!(word_count("eta theta."), 2);
    assert_eq!(word_count(" Alpha  beta, gamma "), 3);
    assert_eq!(word_count(""), 0);
    // Each Chinese character is a word.
    assert_eq!(word_count("房间。"), 3);
    assert_eq!(word_count("他走 进"), 3);
}

#[test]
fn the_word_at_a_part_of_the_audio() {
    // 16 characters of one unit of time, and a full stop of six.
    let t = "Alpha beta gamma.";
    assert_eq!(word_at(t, 0.0), 0..5);
    assert_eq!(word_at(t, 0.4), 6..10);
    // The last word keeps its stop.
    assert_eq!(word_at(t, 1.0), 11..17);
    // A comma takes the time of a pause: at 35 %, "One," still plays. By characters
    // alone, it would be "two".
    assert_eq!(word_at("One, two three", 0.35), 0..4);
    // Each Chinese character is a word, and a mark stays with the word before it.
    let zh = "他走进了房间。";
    assert_eq!(word_at(zh, 0.3), 3..4);
    assert_eq!(word_at(zh, 0.95), 5..7);
    assert_eq!(word_at("", 0.5), 0..0);
}

fn formula_run(text: &str, start: u32, formula: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start,
        style: RunStyle::default(),
        formula: Some(formula),
        ..Default::default()
    })
}

/// "Halfway lies x+12, and more. Then 3.": "x+12" (100 to 104) is the formula "x plus 1, over
/// 2"... as a fraction, without a description; the second formula has one.
fn maths_chapter() -> RenderChapter {
    let mut ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![
            run("Halfway lies ", 87),
            formula_run("x+1", 100, 0),
            formula_run("2", 103, 0),
            run(", and more. Then ", 104),
            formula_run("3", 121, 1),
            run(".", 122),
        ],
    )]);
    ch.formulas = vec![
        ryn_api::Formula {
            start: 100,
            end: 104,
            mathml:
                "<math><mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac></math>"
                    .to_owned(),
            description: None,
            block: false,
        },
        ryn_api::Formula {
            start: 121,
            end: 122,
            mathml: "<math><mn>3</mn></math>".to_owned(),
            description: Some("three apples".to_owned()),
            block: false,
        },
    ];
    ch
}

#[test]
fn a_formula_speaks_its_words_in_place_of_its_characters() {
    let s = chapter_sentences(&maths_chapter());
    assert_eq!(
        texts(&s),
        [
            "Halfway lies the fraction x plus 1, over 2, end fraction, and more.",
            "Then three apples."
        ]
    );
    // The sentences keep the canonical ranges of the page.
    assert_eq!((s[0].start, s[0].end), (87, 115));
    assert_eq!((s[1].start, s[1].end), (116, 123));
    let words = "the fraction x plus 1, over 2, end fraction";
    assert_eq!(
        s[0].formulas,
        [FormulaSpan {
            text: 13..13 + words.chars().count(),
            range: 100..104,
        }]
    );
}

#[test]
fn a_word_of_a_formula_marks_the_whole_formula() {
    let s = &chapter_sentences(&maths_chapter())[0];
    let plus = s.text.find("plus").expect("plus");
    // Each word of the formula maps to the formula: its start, and its end.
    assert_eq!(word_offset(s, plus), 100);
    assert_eq!(word_end_offset(s, plus + 4), 104);
    // A word after the formula maps back to its own offset.
    let and = s.text.find("and").expect("and");
    assert_eq!(word_offset(s, and), 106);
    assert_eq!(word_end_offset(s, and + 3), 109);
    // A word before it is as before.
    assert_eq!(word_offset(s, 8), 95);
    // The inverse: an offset in the formula starts at its first word, and an offset after
    // it at its own word.
    assert_eq!(word_start(s, 102), 13);
    assert_eq!(word_start(s, 107), and);
    assert_eq!(word_start(s, 95), 8);
}

#[test]
fn a_joined_sentence_keeps_the_place_of_its_formulas() {
    let s = chapter_sentences(&maths_chapter());
    let joined = join_short(s, 20);
    assert_eq!(joined.len(), 1);
    let unit = &joined[0];
    assert_eq!(unit.formulas.len(), 2);
    let three = unit.text.find("three").expect("three");
    assert_eq!(unit.formulas[1].text.start, three);
    assert_eq!(word_offset(unit, three), 121);
}

fn image(alt: Option<&str>, offset: u32) -> RenderBlock {
    RenderBlock::Image(ryn_api::ImageBlock {
        path: "i_035_b.png".into(),
        alt: alt.map(str::to_owned),
        offset,
        ..Default::default()
    })
}

#[test]
fn the_letter_of_a_drop_cap_starts_its_paragraph() {
    // Pride and Prejudice, Project Gutenberg #1342: `<img alt="M"/>R. BENNET was among`.
    let ch = chapter(vec![
        block(BlockRole::Heading(2), vec![run("CHAPTER II.", 0)]),
        image(Some("M"), 12),
        block(
            BlockRole::Paragraph,
            vec![run("R. BENNET was among the earliest.", 13)],
        ),
    ]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        ["CHAPTER II.", "MR. BENNET was among the earliest."]
    );
    assert_eq!(sentences[1].start, 12);
    assert_eq!(sentences[1].offsets[..3], [12, 13, 14]);
}

#[test]
fn the_first_word_after_a_drop_cap_in_capitals_is_a_word() {
    // Pride and Prejudice, Project Gutenberg #1342: `<img alt="I"/>T is a truth`. The
    // rest of the first word is in small capitals.
    let ch = chapter(vec![
        image(Some("I"), 0),
        block(
            BlockRole::Paragraph,
            vec![run("T is a truth universally acknowledged.", 1)],
        ),
        image(Some("M"), 40),
        block(
            BlockRole::Paragraph,
            vec![run("R. BENNET was among the earliest.", 41)],
        ),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "It is a truth universally acknowledged.",
            "MR. BENNET was among the earliest."
        ]
    );
}

#[test]
fn the_sign_of_a_number_does_not_end_a_sentence() {
    // Max Havelaar, Project Gutenberg #11024.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Ik woon op de Lauriergracht N°. 37. Het is een huis.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["Ik woon op de Lauriergracht N°. 37.", "Het is een huis."]
    );
}

#[test]
fn a_german_closing_quote_ends_a_sentence() {
    // Die Verwandlung, Project Gutenberg #22367: German quotes close with "«".
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run("»Was ist mit mir geschehen?« Es war kein Traum.", 0)],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["»Was ist mit mir geschehen?«", "Es war kein Traum."]
    );
}

#[test]
fn the_first_word_of_a_chapter_in_small_capitals_is_a_word() {
    // Pride and Prejudice, Project Gutenberg #1342: `<span class="letra">I</span>T is`.
    let ch = chapter(vec![
        block(BlockRole::Heading(2), vec![run("Chapter I.", 0)]),
        block(
            BlockRole::Paragraph,
            vec![run("IT is a truth universally acknowledged.", 11)],
        ),
        block(BlockRole::Paragraph, vec![run("IT is the same.", 51)]),
        block(BlockRole::Heading(2), vec![run("Chapter II.", 67)]),
        block(BlockRole::Paragraph, vec![run("BBC is a word.", 79)]),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Chapter I.",
            "It is a truth universally acknowledged.",
            "IT is the same.",
            "Chapter II.",
            "BBC is a word."
        ]
    );
}

#[test]
fn an_abbreviation_at_the_start_of_a_chapter_keeps_its_capitals() {
    let first = |lang: Option<&str>, text: &str| {
        let mut ch = chapter(vec![
            block(BlockRole::Heading(2), vec![run("Chapter 1", 0)]),
            block(BlockRole::Paragraph, vec![run(text, 10)]),
        ]);
        ch.lang = lang.map(str::to_owned);
        chapter_sentences(&ch)[1].text.clone()
    };
    for (lang, text) in [
        (None, "US forces landed at dawn."),
        (Some("en"), "US forces landed at dawn."),
        (Some("en-GB"), "AI is changing the way we work."),
        (Some("en"), "UN troops arrived."),
        (Some("de"), "EU und Schweiz einigen sich."),
        (Some("es"), "EEUU es un gran país."),
    ] {
        assert_eq!(first(lang, text), text);
    }
    // The same letters are a word of another language in small capitals.
    for (lang, text, spoken) in [
        ("en", "IT is a truth.", "It is a truth."),
        ("fr", "UN jour, il partit.", "Un jour, il partit."),
        ("es", "UN hombre entró.", "Un hombre entró."),
        ("pt", "EU nasci no mar.", "Eu nasci no mar."),
        ("it", "AI tempi di Roma.", "Ai tempi di Roma."),
        ("pt", "AI de mim!", "Ai de mim!"),
        ("fi", "AI niin, hän sanoi.", "Ai niin, hän sanoi."),
        ("it", "USA la forza.", "Usa la forza."),
    ] {
        assert_eq!(first(Some(lang), text), spoken);
    }
}

#[test]
fn messieurs_in_capitals_does_not_end_a_sentence() {
    // Le tour du monde en quatre-vingts jours, Project Gutenberg #800.
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Il était inscrit sur la recommandation de MM. Baring frères. Il partit.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Il était inscrit sur la recommandation de MM. Baring frères.",
            "Il partit."
        ]
    );
}

#[test]
fn a_drop_cap_with_words_before_its_letter_starts_a_word_in_lower_case() {
    // Project Gutenberg #30774: `<img alt="Декоративная буква Б">` before "лагодаря", and
    // `<img alt="Декоративная буква В">` before "ъ Вербное".
    let ch = chapter(vec![
        image(Some("Декоративная буква Б"), 0),
        block(
            BlockRole::Paragraph,
            vec![run("лагодаря произведенію Олеарія.", 1)],
        ),
        image(Some("Декоративная буква В"), 31),
        block(
            BlockRole::Paragraph,
            vec![run("ъ Вербное Воскресеніе.", 32)],
        ),
    ]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        ["Благодаря произведенію Олеарія.", "Въ Вербное Воскресеніе."]
    );
    assert_eq!(sentences[0].offsets[..2], [0, 1]);
}

#[test]
fn an_image_that_is_no_drop_cap_gives_no_letter() {
    let ch = chapter(vec![
        image(Some("A map of the town"), 0),
        block(BlockRole::Paragraph, vec![run("Rain fell.", 1)]),
        // A description of words before a paragraph that starts with a capital.
        image(Some("Plate A"), 11),
        block(BlockRole::Paragraph, vec![run("The town.", 11)]),
        image(Some("M"), 11),
        block(BlockRole::Paragraph, vec![run("“Who?”", 12)]),
        image(None, 18),
        block(BlockRole::Paragraph, vec![run("Then.", 19)]),
    ]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        ["Rain fell.", "The town.", "“Who?”", "Then."]
    );
}

#[test]
fn a_note_mark_in_brackets_after_a_word_is_not_read() {
    // Ricordi del 1870-71 (Project Gutenberg #42541) and Max Havelaar (#11024).
    let ch = chapter(vec![
        block(
            BlockRole::Heading(2),
            vec![run("LA BATTAGLIA DI SOLFERINO E SAN MARTINO[1]", 0)],
        ),
        block(
            BlockRole::Paragraph,
            vec![run("Hy was gegaan[2] liet me pen. Zie [3] en [12a].", 100)],
        ),
    ]);
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        [
            "LA BATTAGLIA DI SOLFERINO E SAN MARTINO",
            "Hy was gegaan liet me pen.",
            "Zie [3] en [12a]."
        ]
    );
    // The words after the mark keep their places.
    let liet = sentences[1].text.find("liet").unwrap();
    assert_eq!(sentences[1].offsets[liet], 100 + 17);
}

#[test]
fn a_note_mark_of_one_capital_letter_after_a_word_is_not_read() {
    // Pies Baskerville'ów, Project Gutenberg #34079: the notes are "[A]", "[B]".
    let ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run(
            "Tylko jedno słowo było wypisane atramentem.[A] Plan [B] i punkt [AB] zostają.",
            0,
        )],
    )]);
    assert_eq!(
        texts(&chapter_sentences(&ch)),
        [
            "Tylko jedno słowo było wypisane atramentem.",
            "Plan [B] i punkt [AB] zostają."
        ]
    );
}

#[test]
fn a_passage_of_another_language_is_a_sentence_of_its_own() {
    // Eline Vere, Louis Couperus, Project Gutenberg #19563.
    let mut ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![
            run("—Maar ik verveel je met mijn klachten, ", 0),
            run_in("parlons autre chose", 39, "fr"),
            run(
                "! viel hij zichzelven met veranderde stem in de rede. Niet te vergelijken met Faust of ",
                58,
            ),
            run_in("Romeo et Juliette", 145, "fr"),
            run(".", 162),
        ],
    )]);
    ch.lang = Some("nl".to_owned());
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        [
            "—Maar ik verveel je met mijn klachten,",
            "parlons autre chose!",
            "viel hij zichzelven met veranderde stem in de rede.",
            "Niet te vergelijken met Faust of",
            "Romeo et Juliette."
        ]
    );
    assert_eq!(
        langs(&sentences),
        [None, Some("fr"), None, None, Some("fr")]
    );
    // The offsets of a part stay those of its characters.
    assert_eq!(sentences[1].start, 39);
    assert_eq!(sentences[1].offsets[0], 39);
}

#[test]
fn a_language_code_of_three_letters_names_its_language() {
    for code in ["fra", "fre", "FRA", "fra-FR"] {
        let mut ch = chapter(vec![block(
            BlockRole::Paragraph,
            vec![run("Hij zeide: ", 0), run_in("mais non!", 11, code)],
        )]);
        ch.lang = Some("dut".to_owned());
        let sentences = chapter_sentences(&ch);
        assert_eq!(langs(&sentences), [None, Some("fr")], "{code}");
    }
    let mut ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![run("It was ", 0), run_in("late", 7, "en"), run(".", 11)],
    )]);
    ch.lang = Some("eng".to_owned());
    assert_eq!(texts(&chapter_sentences(&ch)), ["It was late."]);
}

#[test]
fn a_quote_mark_goes_with_its_passage_and_the_language_of_the_chapter_is_no_passage() {
    // Eline Vere, Project Gutenberg #19563: the quote of a dialogue in French.
    let mut ch = chapter(vec![block(
        BlockRole::Paragraph,
        vec![
            run("—", 0),
            run_in("Allons, chante, ma belle!", 1, "fr"),
            run(" Wat moet het ", 26),
            run_in("zijn", 40, "nl-NL"),
            run("?", 44),
        ],
    )]);
    ch.lang = Some("nl".to_owned());
    let sentences = chapter_sentences(&ch);
    assert_eq!(
        texts(&sentences),
        ["—Allons, chante, ma belle!", "Wat moet het zijn?"]
    );
    assert_eq!(langs(&sentences), [Some("fr"), None]);
}

/// The chapter in German of a paragraph of `parts`, each with its language, joined for a
/// voice of the book and a French voice of 5 words at least, and an English, a Russian, and
/// a Chinese voice of any count.
fn joined_for_voices(parts: &[(&str, Option<&str>)]) -> Vec<Sentence> {
    let mut start = 0;
    let inlines = parts
        .iter()
        .map(|(text, lang)| {
            let at = start;
            start += text.chars().count() as u32;
            match lang {
                Some(lang) => run_in(text, at, lang),
                None => run(text, at),
            }
        })
        .collect();
    let mut ch = chapter(vec![block(BlockRole::Paragraph, inlines)]);
    ch.lang = Some("de".to_owned());
    let others = ["en", "ru", "zh"]
        .map(|lang| (lang.to_owned(), 0))
        .into_iter()
        .chain([("fr".to_owned(), 5)])
        .collect();
    join_for_voices(chapter_sentences(&ch), 5, &others)
}

#[test]
fn a_short_passage_reads_in_the_voice_of_the_book() {
    // Too short for the French voice, and a language without a voice.
    let units = joined_for_voices(&[
        ("Er sagte dem Mann an der Tür ", None),
        ("bonjour", Some("fr")),
        (" und ging mit einem ", None),
        ("arrivederci", Some("it")),
        (" weiter.", None),
    ]);
    assert_eq!(
        texts(&units),
        [
            "Er sagte dem Mann an der Tür",
            "bonjour und ging mit einem",
            "arrivederci weiter."
        ]
    );
    assert_eq!(langs(&units), [None, None, None]);
    // The words keep their places.
    let und = char_place(&units[1], "und");
    assert_eq!(units[1].offsets[und], 37);
}

#[test]
fn short_text_beside_a_passage_joins_the_text_before_it() {
    let units = joined_for_voices(&[
        ("Er kam an dem Abend spät. Das ", None),
        ("rocking chair by the window", Some("en")),
        (" stand still in dem Zimmer.", None),
    ]);
    assert_eq!(
        texts(&units),
        [
            "Er kam an dem Abend spät, Das",
            "rocking chair by the window",
            "stand still in dem Zimmer."
        ]
    );
    assert_eq!(langs(&units), [None, Some("en"), None]);
    let das = char_place(&units[0], "Das");
    assert_eq!(units[0].offsets[das], 26);
}

#[test]
fn a_short_passage_keeps_its_voice_if_the_text_before_it_joins() {
    for (lang, passage) in [("ru", "тоска"), ("zh", "他走进了房间。")] {
        let units = joined_for_voices(&[
            ("Er kam an dem Abend sehr spät. Das Wort ", None),
            (passage, Some(lang)),
            (" kennt man in dem Dorf.", None),
        ]);
        assert_eq!(
            texts(&units),
            [
                "Er kam an dem Abend sehr spät, Das Wort",
                passage,
                "kennt man in dem Dorf."
            ]
        );
        assert_eq!(langs(&units), [None, Some(lang), None]);
    }
}

#[test]
fn short_text_that_no_text_can_join_takes_the_passage_after_it() {
    let units = joined_for_voices(&[
        ("Das ", None),
        ("rocking chair by the window", Some("en")),
        (" stand still in dem Zimmer. ", None),
        ("I will never go back there.", Some("en")),
        (" sagte er. ", None),
        ("There is nothing left for me.", Some("en")),
    ]);
    assert_eq!(
        texts(&units),
        [
            "Das rocking chair by the window",
            "stand still in dem Zimmer.",
            "I will never go back there.",
            "sagte er, There is nothing left for me."
        ]
    );
    assert_eq!(langs(&units), [None, None, Some("en"), None]);
}

/// The character index of `word` in the text of `sentence`.
fn char_place(sentence: &Sentence, word: &str) -> usize {
    let byte = sentence.text.find(word).expect("the word");
    sentence.text[..byte].chars().count()
}

#[test]
fn sentences_of_two_languages_do_not_join() {
    // A printed line as a paragraph does not go on in a line of another language.
    let mut ch = chapter(vec![
        block(BlockRole::Paragraph, vec![run("Hij zeide", 0)]),
        block(BlockRole::Paragraph, vec![run_in("mais non", 20, "fr")]),
    ]);
    ch.lang = Some("nl".to_owned());
    let sentences = chapter_sentences(&ch);
    assert_eq!(texts(&sentences), ["Hij zeide", "mais non"]);
    // A short sentence joins the next only in its own language.
    let joined = join_short(sentences, 5);
    assert_eq!(texts(&joined), ["Hij zeide", "mais non"]);
}

#[test]
fn a_hesitation_has_no_number() {
    for text in [
        "“No... I... I can’t do it.”",
        "“No . . . I . . . I can’t do it.”",
        "“No. . . . I. . . . I can’t do it.”",
    ] {
        let ch = chapter(vec![block(BlockRole::Paragraph, vec![run(text, 0)])]);
        for unit in texts(&chapter_sentences(&ch)) {
            let spoken = crate::phonemes::book_text(unit, "en-US");
            assert!(!spoken.contains(|c: char| c.is_ascii_digit()), "{spoken}");
        }
    }
}
