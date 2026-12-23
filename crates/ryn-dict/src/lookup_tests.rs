use super::*;
use std::collections::BTreeMap;

const GIVE: &str = "give | ɡɪv | verb (past gave | ɡeɪv |) 1 [with two objects] hand something to someone: she gave him a book. 2 [no object] bend or break under pressure: the old floor gave under his weight. PHRASAL VERBS give up 1 stop trying; accept defeat: she refused to give up. 2 [with object] stop doing or having something: he gave up the house in town. give up on stop hoping that someone will change or succeed: her friends had given up on him. ORIGIN Old English giefan, of Germanic origin.";
const UP: &str = "up | ʌp | adverb towards a higher place: he jumped up.";
const FORLORN: &str = "forlorn | fəˈlɔːn | adjective sad and alone: a forlorn figure. PHRASES forlorn hope a faint hope that is unlikely to come true. DERIVATIVES forlornness | fəˈlɔːnnəs | noun";
const A_PRIORI: &str =
    "a priori | ˌeɪ prʌɪˈɔːrʌɪ | adjective from theoretical deduction: a priori assumptions.";
const DEUS: &str =
    "deus ex machina | ˌdeɪʊs ɛks ˈmakɪnə | noun an unexpected power saving a situation.";
const EX: &str = "ex | ɛks | noun a former partner: my ex.";
const CHAPTER: &str = "chapter | ˈtʃaptə | noun a main division of a book.";
const CHAPTER_11: &str = "Chapter 11 | ˌtʃaptər ɪˈlɛv(ə)n | noun protection from creditors.";
const EMERGENCY: &str = "911 | ˌnʌɪnwʌnˈwʌn | noun the telephone number for emergencies.";
const PAGO_PAGO: &str = "Pago Pago | ˌpɑːɡəʊ ˈpɑːɡəʊ | the chief port of American Samoa.";
const GOD: &str = "god | ɡɒd | noun a deity. PHRASES for God's sake used to express impatience. God willing if all goes as one hopes.";
const CAFE: &str = "cafe | ˈkafeɪ | noun a small restaurant.";
const CAFE_NOIR: &str = "café noir | ˌkafeɪ ˈnwɑː | noun black coffee.";

struct Fake {
    definitions: BTreeMap<&'static str, &'static str>,
}

impl Fake {
    fn new() -> Fake {
        let definitions = BTreeMap::from([
            ("give", GIVE),
            ("gave", GIVE),
            ("give up", GIVE),
            ("give up on", GIVE),
            ("up", UP),
            ("forlorn", FORLORN),
            ("forlornness", FORLORN),
            ("forlorn hope", FORLORN),
            ("a priori", A_PRIORI),
            ("deus ex machina", DEUS),
            ("ex", EX),
            ("café", CAFE),
            ("cafe\u{301} noir", CAFE_NOIR),
            ("chapter", CHAPTER),
            ("chapter 11", CHAPTER_11),
            ("911", EMERGENCY),
            ("pago pago", PAGO_PAGO),
            ("god", GOD),
            ("for god's sake", GOD),
            ("god willing", GOD),
        ]);
        Fake { definitions }
    }
}

impl Lexicon for Fake {
    fn name(&self) -> &str {
        "Fake"
    }

    fn term_at(&self, text: &str, position: usize) -> Option<Range<usize>> {
        let chars: Vec<char> = text.to_lowercase().chars().collect();
        let mut best: Option<Range<usize>> = None;
        for term in self.definitions.keys() {
            let term: Vec<char> = term.chars().collect();
            for start in 0..chars.len() {
                let end = start + term.len();
                let bounded = (start == 0 || !chars[start - 1].is_alphanumeric())
                    && chars.get(end).is_none_or(|c| !c.is_alphanumeric());
                if end <= chars.len()
                    && chars[start..end] == term[..]
                    && bounded
                    && (start..end.max(start + 1)).contains(&position)
                    && best.as_ref().is_none_or(|b| b.len() < term.len())
                {
                    best = Some(start..end);
                }
            }
        }
        best
    }

    fn definition(&self, term: &str) -> Option<String> {
        self.definitions
            .get(term.to_lowercase().as_str())
            .map(|d| d.to_string())
    }
}

fn at(paragraph: &str, word: &str) -> usize {
    paragraph[..paragraph.find(word).unwrap()].chars().count()
}

fn readings(paragraph: &str, word: &str) -> Vec<(String, u32, u32, Option<String>)> {
    look_up(&Fake::new(), paragraph, at(paragraph, word) + 1)
        .unwrap()
        .readings
        .into_iter()
        .map(|r| (r.text, r.start, r.end, r.entry.map(|e| e.headword)))
        .collect()
}

fn reading(text: &str, start: u32, headword: Option<&str>) -> (String, u32, u32, Option<String>) {
    (
        text.into(),
        start,
        start + text.chars().count() as u32,
        headword.map(str::to_owned),
    )
}

#[test]
fn a_hold_on_gave_looks_up_give_up_and_give() {
    let paragraph = "In the end she gave up and went home.";
    assert_eq!(
        readings(paragraph, "gave"),
        [
            reading("gave up", 15, Some("give up")),
            reading("gave", 15, Some("give")),
        ]
    );
    let lookup = look_up(&Fake::new(), paragraph, 16).unwrap();
    assert_eq!(lookup.source, "Fake");
    let entry = lookup.readings[0].entry.as_ref().unwrap();
    assert_eq!(entry.parent.as_ref().unwrap().headword, "give");
    assert_eq!(entry.parts[0].senses.len(), 2);
}

#[test]
fn the_longest_phrase_wins() {
    assert_eq!(
        readings("she gave up on him", "gave")[0],
        reading("gave up on", 4, Some("give up on"))
    );
    assert_eq!(
        readings("In the end she gave up and went home.", "up")[0],
        reading("gave up", 15, Some("give up"))
    );
}

#[test]
fn a_word_in_another_form_gives_the_entry_of_its_headword() {
    assert_eq!(
        readings(
            "in certain states of dull forlornness Dorothea",
            "forlornness"
        ),
        [reading("forlornness", 26, Some("forlorn"))]
    );
}

#[test]
fn a_phrase_inside_an_entry_and_its_word_are_two_readings() {
    assert_eq!(
        readings("in the forlorn hope of peace", "forlorn"),
        [
            reading("forlorn hope", 7, Some("forlorn hope")),
            reading("forlorn", 7, Some("forlorn")),
        ]
    );
}

#[test]
fn a_phrase_entry_without_an_entry_for_the_word_is_one_reading() {
    assert_eq!(
        readings("it was assumed a priori that", "priori"),
        [reading("a priori", 15, Some("a priori"))]
    );
    assert_eq!(
        readings("a deus ex machina saved them", "ex"),
        [
            reading("deus ex machina", 2, Some("deus ex machina")),
            reading("ex", 7, Some("ex")),
        ]
    );
}

#[test]
fn a_word_without_an_entry_is_a_reading_without_an_entry() {
    assert_eq!(
        readings("when Mrs. Casaubon is discovered", "Casaubon"),
        [reading("Casaubon", 10, None)]
    );
}

#[test]
fn white_space_and_punctuation_look_up_nothing() {
    let paragraph = "she gave up, and wept.";
    assert!(look_up(&Fake::new(), paragraph, 3).is_none());
    assert!(look_up(&Fake::new(), paragraph, 11).is_none());
    assert_eq!(
        readings("she gave, up there", "gave"),
        [reading("gave", 4, Some("give"))]
    );
}

#[test]
fn a_saved_term_gives_the_entry_of_its_headword() {
    let headword = |term: &str| entry(&Fake::new(), term).map(|e| e.headword);
    assert_eq!(headword("forlornness").as_deref(), Some("forlorn"));
    assert_eq!(headword("Gave").as_deref(), Some("give"));
    assert_eq!(headword("gave up").as_deref(), Some("give up"));
    assert_eq!(headword(" forlorn  hope ").as_deref(), Some("forlorn hope"));
    assert_eq!(headword("Casaubon"), None);
    assert_eq!(headword(""), None);
}

#[test]
fn a_term_over_the_cap_of_words_has_no_entry() {
    let headword = |term: &str| entry(&Fake::new(), term).map(|e| e.headword);
    let at_cap = format!("{} gave up", "x ".repeat(TERM_WORDS - 2));
    assert_eq!(at_cap.split_whitespace().count(), TERM_WORDS);
    assert!(!too_long(&at_cap));
    assert!(too_long(&format!("{at_cap} x")));
    assert_eq!(headword(&"gave up ".repeat(100_000)), None);
    assert_eq!(headword("gave up").as_deref(), Some("give up"));
}

#[test]
fn positions_and_ranges_count_characters() {
    assert_eq!(
        readings("a naïve café owner", "café"),
        [reading("café", 8, Some("cafe"))]
    );
}

#[test]
fn a_phrase_with_a_combining_accent_gives_the_entry_of_the_composed_phrase() {
    assert_eq!(
        readings("a cafe\u{301} noir please", "noir"),
        [reading("cafe\u{301} noir", 2, Some("café noir"))]
    );
}

#[test]
fn a_term_with_a_number_gives_its_own_entry() {
    assert_eq!(
        readings("the firm filed for Chapter 11 in May", "Chapter"),
        [
            reading("Chapter 11", 19, Some("Chapter 11")),
            reading("Chapter", 19, Some("chapter")),
        ]
    );
    assert_eq!(
        readings("she called 911 at once", "911"),
        [reading("911", 11, Some("911"))]
    );
}

#[test]
fn a_name_of_one_word_said_twice_gives_its_entry() {
    assert_eq!(
        readings("the ship left Pago Pago at dawn", "Pago"),
        [reading("Pago Pago", 14, Some("Pago Pago"))]
    );
}

#[test]
fn a_phrase_with_a_capital_gives_its_own_entry() {
    assert_eq!(
        readings("we sail tomorrow, God willing", "God"),
        [
            reading("God willing", 18, Some("God willing")),
            reading("God", 18, Some("god")),
        ]
    );
}
