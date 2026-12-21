//! The fixed words of the lines of `My Clippings.txt` in each language and firmware
//! version that Readwyn reads (the private note `kindle-clippings.md`), and the names of
//! the months.
//!
//! Not UI text: the words of the clippings file of a Kindle, data that the app reads.

use super::ClipKind;

/// What the label of a line of facts says about its clipping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Label {
    Kind(ClipKind),
    /// A clipping of firmware 1.2 and 4.1, or a clipped article. Firmware 5.20.x may
    /// write the clipped-article label for every kind, so the label does not say the
    /// kind.
    Clipping,
}

const HIGHLIGHT: Label = Label::Kind(ClipKind::Highlight);
const NOTE: Label = Label::Kind(ClipKind::Note);
const BOOKMARK: Label = Label::Kind(ClipKind::Bookmark);
const CLIPPING: Label = Label::Clipping;

/// The words at the start of a label, in lower case. Japanese and Chinese put the kind
/// after the place: [`LABEL_MARKS`].
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
const LABEL_STARTS: &[(&str, Label)] = &[
    // English.
    ("highlight", HIGHLIGHT),
    ("your highlight", HIGHLIGHT),
    ("note", NOTE),
    ("your note", NOTE),
    ("bookmark", BOOKMARK),
    ("your bookmark", BOOKMARK),
    ("clipping", CLIPPING),
    ("clip this article", CLIPPING),
    // German.
    ("markierung", HIGHLIGHT),
    ("ihre markierung", HIGHLIGHT),
    ("deine markierung", HIGHLIGHT),
    ("notiz", NOTE),
    ("ihre notiz", NOTE),
    ("deine notiz", NOTE),
    ("lesezeichen", BOOKMARK),
    ("ihr lesezeichen", BOOKMARK),
    ("dein lesezeichen", BOOKMARK),
    ("diesen artikel speichern", CLIPPING),
    ("artikel", CLIPPING),
    // French.
    ("surlignement", HIGHLIGHT),
    ("votre surlignement", HIGHLIGHT),
    ("votre note", NOTE),
    ("signet", BOOKMARK),
    ("votre signet", BOOKMARK),
    ("extrait", CLIPPING),
    ("découper cet article", CLIPPING),
    // Spanish.
    ("subrayado", HIGHLIGHT),
    ("mi subrayado", HIGHLIGHT),
    ("tu subrayado", HIGHLIGHT),
    ("la subrayado", HIGHLIGHT),
    ("tu resaltado", HIGHLIGHT),
    ("nota", NOTE),
    ("mi nota", NOTE),
    ("tu nota", NOTE),
    ("la nota", NOTE),
    ("marcador", BOOKMARK),
    ("mi marcador", BOOKMARK),
    ("tu marcador", BOOKMARK),
    ("el marcador", BOOKMARK),
    ("recorte", CLIPPING),
    ("recortar este artículo", CLIPPING),
    // Italian.
    ("evidenziazione", HIGHLIGHT),
    ("la mia evidenziazione", HIGHLIGHT),
    ("la tua evidenziazione", HIGHLIGHT),
    ("le mie note", NOTE),
    ("la tua nota", NOTE),
    ("segnalibro", BOOKMARK),
    ("il mio segnalibro", BOOKMARK),
    ("il tuo segnalibro", BOOKMARK),
    ("ritaglio", CLIPPING),
    ("ritaglia questo articolo", CLIPPING),
    // Portuguese (Brazil).
    ("destaque", HIGHLIGHT),
    ("seu destaque", HIGHLIGHT),
    ("sua nota", NOTE),
    ("seu marcador", BOOKMARK),
    ("recortar este artigo", CLIPPING),
    // Dutch.
    ("je highlight", HIGHLIGHT),
    ("je notitie", NOTE),
    ("je bladwijzer", BOOKMARK),
    ("dit artikel uitknippen", CLIPPING),
    // Russian.
    ("ваш выделенный отрывок", HIGHLIGHT),
    ("ваша заметка", NOTE),
    ("ваша закладка", BOOKMARK),
    ("вырезка статьи", CLIPPING),
];

/// The words anywhere in a Japanese or Chinese label.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
const LABEL_MARKS: &[(&str, Label)] = &[
    // Japanese.
    ("記事クリップ", CLIPPING),
    ("にクリップ", CLIPPING),
    ("ハイライト", HIGHLIGHT),
    ("メモ", NOTE),
    ("ブックマーク", BOOKMARK),
    // Chinese.
    ("文章剪切", CLIPPING),
    ("剪贴", CLIPPING),
    ("标注", HIGHLIGHT),
    ("笔记", NOTE),
    ("书签", BOOKMARK),
];

/// What the label `places` (the places of a line of facts, in lower case) says.
pub(super) fn label(places: &str) -> Option<Label> {
    let places = places.trim_start();
    LABEL_STARTS
        .iter()
        .filter(|(words, _)| {
            places
                .strip_prefix(words)
                .is_some_and(|rest| !rest.chars().next().is_some_and(char::is_alphanumeric))
        })
        .max_by_key(|(words, _)| words.len())
        .or_else(|| LABEL_MARKS.iter().find(|(words, _)| places.contains(words)))
        .map(|(_, label)| *label)
}

/// The words directly before the number of a page, in lower case.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const PAGE_BEFORE: &[&str] = &[
    "page",
    "seite",
    "página",
    "pagina",
    "странице",
    "ページ",
    "第",
];

/// The words directly after the number of a page.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const PAGE_AFTER: &[&str] = &["ページ", "页"];

/// The words before the date, in lower case, without the colon or the space after them.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const DATE_WORDS: &[&str] = &[
    "added on",
    "hinzugefügt am",
    "ajouté le",
    "ajouté",
    "añadido el",
    "añadida el",
    "aggiunto in data",
    "aggiunto il",
    "aggiunta il",
    "data de adição",
    "adicionado na data",
    "adicionado em",
    "adicionado",
    "toegevoegd op",
    "добавлено",
    "追加日",
    "作成日",
    "已添加至",
    "添加于",
];

/// The full names of the months in lower case, in each language of the clippings with
/// month names. Russian has the genitive form, which follows a day.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
const MONTHS: [[&str; 12]; 8] = [
    [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ],
    [
        "januar",
        "februar",
        "märz",
        "april",
        "mai",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "dezember",
    ],
    [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ],
];

/// The number of the month that the word `word` (in lower case) names, from 1.
pub(super) fn month(word: &str) -> Option<i8> {
    MONTHS
        .iter()
        .find_map(|names| names.iter().position(|name| *name == word))
        .and_then(|i| i8::try_from(i + 1).ok())
}

/// The words that start a mark of the clipping limit or of a protected item, after its
/// `<`. A mark can end with the name of the publisher.
// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const LIMIT_MARKS: &[&str] = &[
    // English.
    "You have reached the clipping limit",
    "This item is password protected",
    "This item is copy protected",
    // German.
    "Sie haben die maximale Anzahl an ",
    "Sie haben die vom Herausgeber festgelegte maximale Anzahl an ",
    "Du hast die maximale Anzahl an ",
    "Du hast die vom Herausgeber festgelegte maximale Anzahl an ",
    // French: the apostrophe after "d" is U+02BC.
    "Vous avez atteint la limite maximale d",
    // Spanish: firmware 5.4 to 5.6 writes "llego".
    "Has llegado al límite de recortes",
    "Has llego al límite de recortes",
    // Italian: "ritaglio" before 5.7.2, "ritagli" from 5.7.2.
    "Hai raggiunto il limite di ritagli",
    // Portuguese (Brazil).
    "Você alcançou o limite de recortes",
    // Japanese.
    "このアイテムのクリップの上限に達しました",
    "出版社が設定したクリップの上限",
    // Chinese.
    "您已达到本内容的剪贴上限",
    "您已达到出版方设置的剪贴上限",
    // Dutch.
    "Je hebt de knipsellimiet bereikt",
    "Je hebt de door de uitgever ingestelde knipsellimiet bereikt",
    // Russian.
    "Достигнут предел вырезок",
];
