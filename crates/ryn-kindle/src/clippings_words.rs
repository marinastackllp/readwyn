use super::ClipKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Label {
    Kind(ClipKind),
    Clipping,
}

const HIGHLIGHT: Label = Label::Kind(ClipKind::Highlight);
const NOTE: Label = Label::Kind(ClipKind::Note);
const BOOKMARK: Label = Label::Kind(ClipKind::Bookmark);
const CLIPPING: Label = Label::Clipping;

// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
const LABEL_STARTS: &[(&str, Label)] = &[
    ("highlight", HIGHLIGHT),
    ("your highlight", HIGHLIGHT),
    ("note", NOTE),
    ("your note", NOTE),
    ("bookmark", BOOKMARK),
    ("your bookmark", BOOKMARK),
    ("clipping", CLIPPING),
    ("clip this article", CLIPPING),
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
    ("surlignement", HIGHLIGHT),
    ("votre surlignement", HIGHLIGHT),
    ("votre note", NOTE),
    ("signet", BOOKMARK),
    ("votre signet", BOOKMARK),
    ("extrait", CLIPPING),
    ("découper cet article", CLIPPING),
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
    ("destaque", HIGHLIGHT),
    ("seu destaque", HIGHLIGHT),
    ("sua nota", NOTE),
    ("seu marcador", BOOKMARK),
    ("recortar este artigo", CLIPPING),
    ("je highlight", HIGHLIGHT),
    ("je notitie", NOTE),
    ("je bladwijzer", BOOKMARK),
    ("dit artikel uitknippen", CLIPPING),
    ("ваш выделенный отрывок", HIGHLIGHT),
    ("ваша заметка", NOTE),
    ("ваша закладка", BOOKMARK),
    ("вырезка статьи", CLIPPING),
];

// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
const LABEL_MARKS: &[(&str, Label)] = &[
    ("記事クリップ", CLIPPING),
    ("にクリップ", CLIPPING),
    ("ハイライト", HIGHLIGHT),
    ("メモ", NOTE),
    ("ブックマーク", BOOKMARK),
    ("文章剪切", CLIPPING),
    ("剪贴", CLIPPING),
    ("标注", HIGHLIGHT),
    ("笔记", NOTE),
    ("书签", BOOKMARK),
];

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

// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const PAGE_AFTER: &[&str] = &["ページ", "页"];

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

pub(super) fn month(word: &str) -> Option<i8> {
    MONTHS
        .iter()
        .find_map(|names| names.iter().position(|name| *name == word))
        .and_then(|i| i8::try_from(i + 1).ok())
}

// Not UI text: the words of the clippings file of a Kindle, a file format that Readwyn reads.
pub(super) const LIMIT_MARKS: &[&str] = &[
    "You have reached the clipping limit",
    "This item is password protected",
    "This item is copy protected",
    "Sie haben die maximale Anzahl an ",
    "Sie haben die vom Herausgeber festgelegte maximale Anzahl an ",
    "Du hast die maximale Anzahl an ",
    "Du hast die vom Herausgeber festgelegte maximale Anzahl an ",
    // The apostrophe after "d" is U+02BC.
    "Vous avez atteint la limite maximale d",
    // Firmware 5.4 to 5.6 writes "llego".
    "Has llegado al límite de recortes",
    "Has llego al límite de recortes",
    "Hai raggiunto il limite di ritagli",
    "Você alcançou o limite de recortes",
    "このアイテムのクリップの上限に達しました",
    "出版社が設定したクリップの上限",
    "您已达到本内容的剪贴上限",
    "您已达到出版方设置的剪贴上限",
    "Je hebt de knipsellimiet bereikt",
    "Je hebt de door de uitgever ingestelde knipsellimiet bereikt",
    "Достигнут предел вырезок",
];
