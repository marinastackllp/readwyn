//! `ode` is the Oxford Dictionary of English, `noad` the New Oxford American Dictionary. `cargo run
//! -p ryn-dict --example record -- DIR` records the fixtures again.

use ryn_api::{Derivative, Entry, PartOfSpeech, Sense};
use ryn_dict::parse::{parse, phrase_entry};
use ryn_dict::record::Recorded;

const SOURCE: &str = "macOS Dictionary";

fn fixture(dictionary: &str, name: &str) -> Option<Entry> {
    let dir =
        ryn_test_rules::private::file(&format!("crates/ryn-dict/tests/fixtures/{dictionary}"))?;
    let text = std::fs::read_to_string(dir.join(format!("{name}.txt"))).unwrap();
    let terms = Recorded::load(&dir.join(format!("{name}.terms"))).unwrap();
    Some(parse(&text, SOURCE, &|query: &str| terms.answer(query)).expect("an entry"))
}

fn sense(number: Option<u32>, label: Option<&str>, text: &str, example: Option<&str>) -> Sense {
    Sense {
        number,
        label: label.map(str::to_owned),
        text: text.into(),
        example: example.map(str::to_owned),
        subsenses: Vec::new(),
    }
}

fn with(mut sense: Sense, subsenses: Vec<Sense>) -> Sense {
    sense.subsenses = subsenses;
    sense
}

fn part(name: &str, label: Option<&str>, senses: Vec<Sense>) -> PartOfSpeech {
    PartOfSpeech {
        name: name.into(),
        label: label.map(str::to_owned),
        senses,
    }
}

fn derivative(word: &str, part_of_speech: &str) -> Derivative {
    Derivative {
        word: word.into(),
        part_of_speech: part_of_speech.into(),
    }
}

fn terms(entry: &Entry) -> Vec<&str> {
    entry.phrases.iter().map(|p| p.term.as_str()).collect()
}

#[test]
fn forlornness_gives_forlorn_with_a_phrase_derivatives_and_an_origin() {
    let Some(entry) = fixture("ode", "forlornness") else {
        return;
    };
    assert_eq!(entry.headword, "forlorn");
    assert_eq!(entry.pronunciation.as_deref(), Some("fəˈlɔːn"));
    assert_eq!(entry.source, SOURCE);
    assert_eq!(
        entry.parts,
        vec![part(
            "adjective",
            None,
            vec![
                sense(
                    Some(1),
                    None,
                    "pitifully sad and abandoned or lonely",
                    Some("forlorn figures at bus stops")
                ),
                sense(
                    Some(2),
                    Some("(of an aim or endeavour)"),
                    "unlikely to succeed or be fulfilled",
                    Some("a forlorn attempt to escape")
                ),
            ]
        )]
    );
    assert_eq!(terms(&entry), ["forlorn hope"]);
    let hope = &entry.phrases[0];
    assert_eq!(hope.pronunciation.as_deref(), Some("fəˈlɔːn həʊp"));
    assert_eq!(
        hope.parts,
        vec![part(
            "",
            None,
            vec![sense(
                None,
                None,
                "a persistent or desperate hope that is unlikely to be fulfilled",
                Some("he urged them to stay in the forlorn hope of restoring peace")
            )]
        )]
    );
    let origin = hope.origin.as_deref().unwrap();
    assert!(origin.starts_with("mid 16th century: from Dutch verloren hoop"));
    assert!(origin.ends_with("a misunderstanding of the etymology"));
    assert_eq!(
        entry.derivatives,
        [
            derivative("forlornly", "adverb"),
            derivative("forlornness", "noun")
        ]
    );
    let origin = entry.origin.as_deref().unwrap();
    assert!(origin.starts_with("Old English forloren ‘depraved, morally abandoned’"));
    assert!(origin.ends_with("dates from the 16th century."));
    assert!(entry.parent.is_none());
}

#[test]
fn the_american_forlornness_drops_the_syllables_from_the_headword() {
    let Some(entry) = fixture("noad", "forlornness") else {
        return;
    };
    assert_eq!(entry.headword, "forlorn");
    assert_eq!(entry.pronunciation.as_deref(), Some("fərˈlôrn"));
    assert_eq!(entry.parts[0].senses.len(), 2);
    assert_eq!(
        entry.parts[0].senses[1],
        sense(
            Some(2),
            Some("(of an aim or endeavor)"),
            "unlikely to succeed or be fulfilled; hopeless",
            Some("a forlorn attempt to escape")
        )
    );
    assert_eq!(terms(&entry), ["forlorn hope"]);
    assert_eq!(
        entry.phrases[0].pronunciation.as_deref(),
        Some("fərˈlôrn ˌhōp")
    );
    assert_eq!(entry.derivatives.len(), 2);
    assert!(entry.origin.unwrap().starts_with("Old English forloren"));
}

#[test]
fn wadded_gives_wad_with_sub_senses_labels_and_a_phrase_origin() {
    let Some(entry) = fixture("ode", "wadded") else {
        return;
    };
    assert_eq!(entry.headword, "wad");
    assert_eq!(entry.pronunciation.as_deref(), Some("wɒd"));
    assert_eq!(
        entry.parts,
        vec![
            part(
                "noun",
                None,
                vec![
                    with(
                        sense(
                            Some(1),
                            None,
                            "a mass or lump of a soft material, used for padding, stuffing, or wiping",
                            Some("a wad of lint-free rag")
                        ),
                        vec![
                            sense(
                                None,
                                None,
                                "a portion of tobacco or another narcotic when used for chewing",
                                Some(
                                    "I made a wad out of the young leaves and twigs and tried to masticate slowly"
                                )
                            ),
                            sense(
                                None,
                                Some("mainly historical"),
                                "a disc of felt or another material used to keep powder or shot in place in a gun barrel",
                                None
                            ),
                        ]
                    ),
                    with(
                        sense(
                            Some(2),
                            None,
                            "a bundle or roll of paper or banknotes",
                            Some("she held up a wad of greenbacks")
                        ),
                        vec![sense(
                            None,
                            Some("informal"),
                            "a large amount of something, especially money",
                            Some("she was working on TV and had wads of money")
                        )]
                    ),
                    sense(
                        Some(3),
                        Some("British English informal"),
                        "a bun, cake, sandwich, or other piece of food",
                        Some("tea and wads in some church hall")
                    ),
                ]
            ),
            part(
                "verb",
                Some("[with object]"),
                vec![
                    sense(
                        Some(1),
                        None,
                        "compress (a soft material) into a lump or mass",
                        Some("wad the strips over and over so that they ball up")
                    ),
                    with(
                        sense(
                            Some(2),
                            None,
                            "line or stuff with wadding",
                            Some("the quilts are wadded with thick natural cotton")
                        ),
                        vec![sense(
                            None,
                            None,
                            "stop up (an aperture) with a lump of soft material",
                            None
                        )]
                    ),
                ]
            ),
        ]
    );
    assert_eq!(terms(&entry), ["shoot one's wad"]);
    let shoot = &entry.phrases[0];
    assert_eq!(
        shoot.parts,
        vec![part(
            "",
            None,
            vec![
                sense(Some(1), Some("vulgar slang (of a man)"), "ejaculate", None),
                sense(Some(2), Some("informal"), "do all that one can", None),
            ]
        )]
    );
    assert_eq!(
        shoot.origin.as_deref(),
        Some(
            "originally, to fire one's gun with only the wad for a projectile when one's ammunition is exhausted."
        )
    );
    assert_eq!(
        entry.origin.as_deref(),
        Some(
            "mid 16th century (denoting wadding): perhaps related to Dutch watten, French ouate ‘padding, cotton wool’."
        )
    );
    assert!(entry.derivatives.is_empty());
}

#[test]
fn the_american_wadded_skips_the_forms_of_the_verb() {
    let Some(entry) = fixture("noad", "wadded") else {
        return;
    };
    assert_eq!(entry.headword, "wad");
    assert_eq!(entry.pronunciation.as_deref(), Some("wäd"));
    let names: Vec<&str> = entry.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["noun", "verb"]);
    let verb = &entry.parts[1];
    assert_eq!(verb.label.as_deref(), Some("[with object]"));
    assert_eq!(
        verb.senses[0],
        sense(
            Some(1),
            None,
            "compress (a soft material) into a lump or mass",
            Some("wad the strips over and over so that they ball up")
        )
    );
    assert_eq!(terms(&entry), ["shoot one's wad"]);
    assert!(entry.origin.unwrap().starts_with("mid 16th century"));
}

#[test]
fn crying_has_two_parts_of_speech_and_nothing_else() {
    let Some(entry) = fixture("ode", "crying") else {
        return;
    };
    assert_eq!(entry.headword, "crying");
    assert_eq!(entry.pronunciation.as_deref(), Some("ˈkrʌɪɪŋ"));
    assert_eq!(
        entry.parts,
        vec![
            part(
                "noun",
                Some("[mass noun]"),
                vec![
                    sense(
                        Some(1),
                        None,
                        "the shedding of tears; weeping",
                        Some("the crying of a child was heard")
                    ),
                    sense(
                        Some(2),
                        None,
                        "the making of a loud characteristic call by a bird or other animal",
                        None
                    ),
                ]
            ),
            part(
                "adjective",
                None,
                vec![
                    sense(
                        Some(1),
                        None,
                        "shedding tears; weeping",
                        Some("a crying baby")
                    ),
                    sense(
                        Some(2),
                        None,
                        "very great or extreme",
                        Some("it would be a crying shame to let it all go to waste")
                    ),
                ]
            ),
        ]
    );
    assert!(entry.phrases.is_empty());
    assert!(entry.derivatives.is_empty());
    assert!(entry.origin.is_none());
}

#[test]
fn the_american_crying_drops_the_syllables_from_the_headword() {
    let Some(entry) = fixture("noad", "crying") else {
        return;
    };
    assert_eq!(entry.headword, "crying");
    assert_eq!(entry.pronunciation.as_deref(), Some("ˈkrīiNG"));
    assert_eq!(entry.parts.len(), 2);
    assert_eq!(entry.parts[0].label, None);
    assert_eq!(entry.parts[1].senses.len(), 2);
}

#[test]
fn a_priori_has_two_unnumbered_senses() {
    let Some(entry) = fixture("ode", "a-priori") else {
        return;
    };
    assert_eq!(entry.headword, "a priori");
    assert_eq!(
        entry.pronunciation.as_deref(),
        Some("ˌeɪ prʌɪˈɔːrʌɪ, ˌɑː priˈɔːri")
    );
    assert_eq!(
        entry.parts,
        vec![
            part(
                "adjective",
                None,
                vec![sense(
                    None,
                    None,
                    "relating to or denoting reasoning or knowledge which proceeds from theoretical deduction rather than from observation or experience",
                    Some("a priori assumptions about human nature")
                )]
            ),
            part(
                "adverb",
                None,
                vec![sense(
                    None,
                    None,
                    "in a way based on theoretical deduction rather than empirical observation",
                    Some("sexuality may be a factor but it cannot be assumed a priori")
                )]
            ),
        ]
    );
    assert_eq!(entry.derivatives, [derivative("apriorism", "noun")]);
    assert_eq!(
        entry.origin.as_deref(),
        Some("late 16th century: Latin, ‘from what is before’.")
    );
}

#[test]
fn the_american_a_priori_drops_the_syllables_from_the_headword() {
    let Some(entry) = fixture("noad", "a-priori") else {
        return;
    };
    assert_eq!(entry.headword, "a priori");
    assert_eq!(entry.pronunciation.as_deref(), Some("ˌā prīˈôrī"));
    assert_eq!(entry.parts.len(), 2);
    assert_eq!(entry.derivatives, [derivative("apriorism", "noun")]);
}

#[test]
fn deus_ex_machina_has_one_sense_and_an_origin() {
    let Some(entry) = fixture("ode", "deus-ex-machina") else {
        return;
    };
    assert_eq!(entry.headword, "deus ex machina");
    assert_eq!(
        entry.pronunciation.as_deref(),
        Some("ˌdeɪʊs ɛks ˈmakɪnə, ˌdiːəs ɛks məˈʃiːnə")
    );
    assert_eq!(
        entry.parts,
        vec![part(
            "noun",
            None,
            vec![sense(
                None,
                None,
                "an unexpected power or event saving a seemingly hopeless situation, especially as a contrived plot device in a play or novel",
                Some("there's always some deus ex machina that gets every character off the hook")
            )]
        )]
    );
    let origin = entry.origin.unwrap();
    assert!(origin.starts_with("late 17th century: modern Latin"));
    assert!(origin.ends_with("brought about by their intervention."));
}

#[test]
fn the_american_deus_ex_machina_drops_the_syllables_from_the_headword() {
    let Some(entry) = fixture("noad", "deus-ex-machina") else {
        return;
    };
    assert_eq!(entry.headword, "deus ex machina");
    assert_eq!(
        entry.pronunciation.as_deref(),
        Some("ˌdāəs ˌeks ˈmäkənə, ˌdāəs ˌeks ˈmäakənə")
    );
    assert_eq!(entry.parts[0].senses.len(), 1);
}

const GIVE_PHRASES: [&str; 22] = [
    "give oneself airs",
    "give as good as one gets",
    "give someone five",
    "give the game away",
    "give it to someone",
    "give it up",
    "give me —",
    "give me a break",
    "give someone one",
    "give or take —",
    "give rise to",
    "give someone to understand",
    "give someone what for",
    "what gives?",
    "give away",
    "give for",
    "give in",
    "give on to",
    "give out",
    "give over",
    "give up",
    "give up on",
];

#[test]
fn gave_up_gives_the_entry_give_with_its_phrases_and_phrasal_verbs() {
    let Some(give) = fixture("ode", "gave-up") else {
        return;
    };
    assert_eq!(give.headword, "give");
    assert_eq!(give.pronunciation.as_deref(), Some("ɡɪv"));
    let names: Vec<&str> = give.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["verb", "noun"]);
    let verb = &give.parts[0];
    let numbers: Vec<Option<u32>> = verb.senses.iter().map(|s| s.number).collect();
    assert_eq!(numbers, (1..=7).map(Some).collect::<Vec<_>>());
    assert_eq!(verb.senses[0].label.as_deref(), Some("[with two objects]"));
    assert_eq!(
        verb.senses[0].text,
        "freely transfer the possession of (something) to (someone)"
    );
    assert_eq!(verb.senses[0].subsenses.len(), 8);
    assert_eq!(
        verb.senses[6],
        with(
            sense(
                Some(7),
                Some("[no object]"),
                "alter in shape under pressure rather than resist or break",
                Some("that chair doesn't give")
            ),
            vec![
                sense(
                    None,
                    None,
                    "yield or give way to pressure",
                    Some("the heavy door didn't give until the fifth push")
                ),
                sense(
                    None,
                    Some("[no object] North American English informal"),
                    "concede defeat; surrender",
                    Some("I give!")
                ),
            ]
        )
    );
    assert_eq!(
        give.parts[1],
        part(
            "noun",
            Some("[mass noun]"),
            vec![with(
                sense(
                    None,
                    None,
                    "capacity to bend or alter in shape under pressure",
                    Some("plastic pots that have enough give to accommodate the vigorous roots")
                ),
                vec![sense(
                    None,
                    None,
                    "ability to adapt; flexibility",
                    Some("there is no give at all in the British position")
                )]
            )]
        )
    );
    assert_eq!(terms(&give), GIVE_PHRASES);
    let airs = &give.phrases[0];
    assert_eq!(
        airs.parts,
        vec![part(
            "",
            None,
            vec![sense(None, None, "act pretentiously or snobbishly", None)]
        )]
    );
    let five = &give.phrases[2];
    assert_eq!(
        five.parts[0].senses[0],
        sense(
            None,
            Some("[usually in imperative] informal"),
            "slap one's hands against someone else's as a gesture of celebration or greeting",
            Some("Hail the conquering hero. Give me five, my man!")
        )
    );
    assert_eq!(
        give.origin.as_deref(),
        Some(
            "Old English giefan, gefan, of Germanic origin; related to Dutch geven and German geben."
        )
    );
}

#[test]
fn gave_up_gives_the_phrasal_verb_give_up_inside_give() {
    let Some(give) = fixture("ode", "gave-up") else {
        return;
    };
    let entry = phrase_entry(&give, "give up").expect("give up");
    assert_eq!(entry.headword, "give up");
    assert_eq!(entry.source, SOURCE);
    assert_eq!(
        entry.parts,
        vec![part(
            "phrasal verb",
            None,
            vec![
                sense(
                    Some(1),
                    None,
                    "cease making an effort; admit defeat",
                    Some("he wasn't the kind of man to give up easily")
                ),
                sense(
                    Some(2),
                    Some("(give oneself up, give up oneself)"),
                    "allow oneself to be taken over by an emotion or addiction",
                    Some("he gave himself up to pleasure")
                ),
                with(
                    sense(
                        Some(3),
                        Some("(give something up, give up something)"),
                        "part with something that one would prefer to keep",
                        Some("they have given up everything for their son")
                    ),
                    vec![sense(
                        None,
                        None,
                        "stop doing or consuming something",
                        Some("I've decided to give up drinking")
                    )]
                ),
                sense(
                    Some(4),
                    Some("(give someone up, give up someone)"),
                    "deliver a wanted person to the authorities",
                    Some("Judas gave Jesus up to the Roman soldiers")
                ),
                sense(
                    Some(5),
                    Some("(give someone up, give up someone)"),
                    "stop hoping that someone is still going to arrive",
                    Some("oh, it's you—we'd almost given you up")
                ),
            ]
        )]
    );
    let parent = entry.parent.as_deref().expect("the parent entry");
    assert_eq!(parent.headword, "give");
    assert_eq!(parent.parts.len(), 2);
    assert!(phrase_entry(&give, "give up on").is_some());
    assert!(phrase_entry(&give, "give upon").is_none());
}

#[test]
fn the_american_gave_up_gives_give_up_inside_give() {
    let Some(give) = fixture("noad", "gave-up") else {
        return;
    };
    assert_eq!(give.headword, "give");
    assert_eq!(give.pronunciation.as_deref(), Some("ɡiv"));
    let mut expected = GIVE_PHRASES.to_vec();
    expected.retain(|t| *t != "give someone one");
    let on_to = expected.iter().position(|t| *t == "give on to").unwrap();
    expected[on_to] = "give onto";
    assert_eq!(terms(&give), expected);
    let entry = phrase_entry(&give, "give up").expect("give up");
    let senses = &entry.parts[0].senses;
    assert_eq!(senses.len(), 5);
    assert_eq!(
        senses[0],
        sense(
            Some(1),
            None,
            "cease making an effort; resign oneself to failure",
            Some("he wasn't the kind of man to give up easily")
        )
    );
}

fn made_up(text: &str, known: &[&str]) -> Entry {
    let terms = |query: &str| {
        known
            .iter()
            .filter(|term| query.starts_with(**term))
            .map(|term| term.len())
            .max()
    };
    parse(text, SOURCE, &terms).expect("an entry")
}

#[test]
fn a_number_stays_in_the_headword_if_it_is_part_of_the_term() {
    let headword = |text: &str| made_up(text, &["lead", "record", "Chapter 11"]).headword;
    assert_eq!(
        headword("911 | ˌnʌɪnwʌnˈwʌn | noun the telephone number for emergencies."),
        "911"
    );
    assert_eq!(
        headword("Chapter 11 | ˌtʃaptər ɪˈlɛv(ə)n | noun protection from creditors."),
        "Chapter 11"
    );
    assert_eq!(
        headword("Chapter 11 Chap·ter 11 | ˌCHaptər əˈlevən | noun protection from creditors."),
        "Chapter 11"
    );
    assert_eq!(headword("lead 1 | lɛd | noun a heavy metal."), "lead");
    assert_eq!(
        headword("record 1 rec·ord 1 | ˈrekərd | noun a thing in writing."),
        "record"
    );
    assert_eq!(
        headword("record rec·ord 1 | ˈrekərd | noun a thing in writing."),
        "record"
    );
}

#[test]
fn a_headword_of_one_word_said_twice_stays_whole() {
    let headword = |text: &str| made_up(text, &[]).headword;
    assert_eq!(
        headword("Pago Pago | ˌpɑːɡəʊ ˈpɑːɡəʊ | the chief port of American Samoa."),
        "Pago Pago"
    );
    assert_eq!(
        headword("Walla Walla Wal·la Wal·la | ˌwälə ˈwälə | a city in Washington."),
        "Walla Walla"
    );
    assert_eq!(
        headword("a priori a pri·o·ri | ˌā prīˈôrī | adjective from theory."),
        "a priori"
    );
}

#[test]
fn a_phrase_that_starts_with_a_name_is_a_phrase_of_its_own() {
    let known = [
        "for God's sake",
        "God forbid",
        "God willing",
        "Rome was not built in a day",
        "all roads lead to Rome",
    ];
    let god = made_up(
        "god | ɡɒd | noun a deity. PHRASES for God's sake used to express impatience: hurry up. God willing, we leave soon. God forbid used to express a wish that a thing does not happen. God willing if all goes as one hopes.",
        &known,
    );
    assert_eq!(terms(&god), ["for God's sake", "God forbid", "God willing"]);
    let willing = phrase_entry(&god, "God willing").expect("the phrase");
    assert_eq!(willing.parts[0].senses[0].text, "if all goes as one hopes");

    let first = made_up(
        "god | ɡɒd | noun a deity. PHRASES God forbid used to express a wish. God willing if all goes well.",
        &known,
    );
    assert_eq!(terms(&first), ["God forbid", "God willing"]);

    let rome = made_up(
        "Rome | rəʊm | the capital of Italy. PHRASES all roads lead to Rome there are many ways to a goal. Rome was not built in a day a large task takes time.",
        &known,
    );
    assert_eq!(
        terms(&rome),
        ["all roads lead to Rome", "Rome was not built in a day"]
    );
}

#[test]
fn an_example_that_starts_with_a_capital_is_not_a_phrase() {
    let give = made_up(
        "give | ɡɪv | verb hand over. PHRASES give someone five slap the hands of someone: Hail the hero. Give me five my man. give way yield. USAGE Give me is formal.",
        &["give someone five", "give way", "Give me five"],
    );
    assert_eq!(terms(&give), ["give someone five", "give way"]);
}
