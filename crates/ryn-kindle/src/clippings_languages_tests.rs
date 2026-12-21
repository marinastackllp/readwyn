//! The lines of `My Clippings.txt` in each language and firmware version that the words of
//! `clippings_words.rs` cover. The lines follow the private note `kindle-clippings.md`. The
//! sample dates are 2014-03-05 22:43:05 and 2014-12-01 09:05:07.

use super::*;

fn local(year: i16, month: i8, day: i8, hour: i8, minute: i8, second: i8) -> Option<Timestamp> {
    let zoned = jiff::civil::date(year, month, day)
        .at(hour, minute, second, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    Some(Timestamp(zoned.timestamp().as_millisecond()))
}

/// The one clipping of an entry with this line of facts and this text.
fn one(facts: &str, text: &str) -> Clipping {
    let clips = parse(&format!(
        "\u{feff}Book (Author)\r\n{facts}\r\n\r\n{text}\r\n==========\r\n"
    ));
    assert_eq!(clips.len(), 1, "{facts}");
    clips.into_iter().next().unwrap()
}

fn highlight(location: (u32, u32), text: &str) -> Clipping {
    Clipping {
        title: "Book".into(),
        author: None,
        kind: ClipKind::Highlight,
        page: None,
        location: Some(location),
        added: None,
        text: text.into(),
    }
}

#[test]
fn a_short_range_of_firmware_1_2_and_4_1_keeps_its_end() {
    let cases = [
        ("1234-36", (1234, 1236)),
        ("1203-5", (1203, 1205)),
        ("150-52", (150, 152)),
        ("1234-1567", (1234, 1567)),
        ("1200-1205", (1200, 1205)),
        ("12345-999", (12345, 12999)),
        ("98-105", (98, 105)),
        ("999-1003", (999, 1003)),
    ];
    for (written, range) in cases {
        let old = one(
            &format!("- Highlight Loc. {written} | Added on Wednesday, March 05, 2014, 10:43 PM"),
            "Text",
        );
        assert_eq!(old.location, Some(range), "1.2: {written}");
        let paged = one(
            &format!(
                "- Highlight on Page 12 | Loc. {written}  | Added on Wednesday, March 5, 2014 10:43:05 PM PST"
            ),
            "Text",
        );
        assert_eq!(
            (paged.page, paged.location),
            (Some(12), Some(range)),
            "4.1: {written}"
        );
    }
}

#[test]
fn an_en_dash_t_m_and_a_with_thousands_dots_join_a_range() {
    let russian = one(
        "\u{2013} Ваш выделенный отрывок в месте 1234\u{2013}1236 | Добавлено: среда, 5 марта 2014 г. в 22:43:05",
        "Текст",
    );
    assert_eq!(russian.location, Some((1234, 1236)));
    let paged = one(
        "\u{2013} Ваш выделенный отрывок на странице 12 | Место 1234\u{2013}1236 | Добавлено: среда, 5 марта 2014 г. в 22:43:05",
        "Текст",
    );
    assert_eq!((paged.page, paged.location), (Some(12), Some((1234, 1236))));
    let dutch = one(
        "- Je highlight op locatie 1234 t/m 1236 | Toegevoegd op woensdag 5 maart 2014 22:43:05",
        "Tekst",
    );
    assert_eq!(dutch.location, Some((1234, 1236)));
    let portuguese = one(
        "- Destaque Pos. 1.234 a 1.236  | Data de adição: quarta-feira, 5 de março de 2014 22h43min05s BRT",
        "Texto",
    );
    assert_eq!(portuguese.location, Some((1234, 1236)));
    let single = one(
        "- Nota Pos. 1.234  | Data de adição: quarta-feira, 5 de março de 2014 22h43min05s BRT",
        "Nota",
    );
    assert_eq!(single.location, Some((1234, 1234)));
}

#[test]
fn the_kind_comes_from_the_words_of_every_language_and_version() {
    use ClipKind::{Bookmark, Highlight, Note};
    let cases = [
        // 1.2 and 4.1.x.
        ("- Highlight Loc. 1234-36 | Added on x", "Text", Highlight),
        ("- Note Loc. 1234-36 | Added on x", "Text", Note),
        ("- Bookmark Loc. 1234 | Added on x", "", Bookmark),
        (
            "- Markierung Pos. 1234  | Hinzugefügt am x",
            "Text",
            Highlight,
        ),
        ("- Notiz Pos. 1234-36  | Hinzugefügt am x", "Text", Note),
        ("- Lesezeichen Pos. 1234  | Hinzugefügt am x", "", Bookmark),
        (
            "- Surlignement Emplac. 1234  | ajouté\u{a0}: x",
            "Text",
            Highlight,
        ),
        ("- Note Emplac. 1234-36  | ajouté\u{a0}: x", "Text", Note),
        ("- Signet Emplac. 1234  | ajouté\u{a0}: x", "", Bookmark),
        ("- Subrayado Pos. 1234  | Añadido el x", "Text", Highlight),
        ("- Nota Pos. 1234-36  | Añadida el x", "Text", Note),
        ("- Marcador Pos. 1234  | Añadido el x", "", Bookmark),
        (
            "- Evidenziazione Pos. 1234  | Aggiunta il x",
            "Text",
            Highlight,
        ),
        ("- Nota Pos. 1234-36  | Aggiunta il x", "Text", Note),
        ("- Segnalibro Pos. 1234  | Aggiunto il x", "", Bookmark),
        (
            "- Destaque Pos. 1.234  | Data de adição: x",
            "Text",
            Highlight,
        ),
        (
            "- Nota Pos. 1.234 a 1.236  | Data de adição: x",
            "Text",
            Note,
        ),
        // 5.0 to 5.3: a highlight shows only its start location.
        (
            "- Your Highlight Location 1234 | Added on x",
            "Text",
            Highlight,
        ),
        (
            "- Ihre Markierung Position 1234 | Hinzugefügt am x",
            "Text",
            Highlight,
        ),
        (
            "- Ihr Lesezeichen Position 1234 | Hinzugefügt am x",
            "",
            Bookmark,
        ),
        (
            "- Votre surlignement Emplacement 1234 | Ajouté le x",
            "Text",
            Highlight,
        ),
        ("- Votre note Emplacement 1234 | Ajouté le x", "Text", Note),
        (
            "- Mi subrayado Posición 1234 | Añadido el x",
            "Text",
            Highlight,
        ),
        ("- Mi nota Posición 1234 | Añadido el x", "Text", Note),
        (
            "- La mia evidenziazione Posizione 1234 | Aggiunto il x",
            "Text",
            Highlight,
        ),
        ("- Le mie note Posizione 1234 | Aggiunto il x", "Text", Note),
        (
            "- Seu destaque Posição 1234 | Adicionado na data x",
            "Text",
            Highlight,
        ),
        (
            "- Seu marcador de página Posição 1234 | Adicionado na data x",
            "",
            Bookmark,
        ),
        (
            "- ハイライト 位置No. 1234 | 追加日： x",
            "テキスト",
            Highlight,
        ),
        ("- メモ 位置No. 1234 | 追加日： x", "テキスト", Note),
        ("- 我的标注 位置1234 | 已添加至 x", "文本", Highlight),
        ("- 我的笔记 位置1234 | 已添加至 x", "文本", Note),
        // 5.4 to 5.19.x.
        (
            "- Ihre Markierung bei Position 1234 | Hinzugefügt am x",
            "Text",
            Highlight,
        ),
        (
            "- Deine Markierung bei Position 1234 | Hinzugefügt am x",
            "Text",
            Highlight,
        ),
        (
            "- Deine Notiz bei Position 1234-1236 | Hinzugefügt am x",
            "Text",
            Note,
        ),
        (
            "- Votre surlignement à lʼemplacement 1234 | Ajouté le x",
            "Text",
            Highlight,
        ),
        (
            "- Votre note à lʼemplacement 1234-1236 | Ajouté le x",
            "Text",
            Note,
        ),
        (
            "- Tu subrayado en la posición 1234 | Añadido el x",
            "Text",
            Highlight,
        ),
        (
            "- La subrayado en la posición 1234 | Añadido el x",
            "Text",
            Highlight,
        ),
        (
            "- Tu resaltado en la posición 1234 | Añadido el x",
            "Text",
            Highlight,
        ),
        (
            "- La nota en la posición 1234-1236 | Añadido el x",
            "Text",
            Note,
        ),
        (
            "- El marcador en la posición 1234 | Añadido el x",
            "",
            Bookmark,
        ),
        (
            "-  La tua evidenziazione alla posizione 1234 | Aggiunto in data x",
            "Text",
            Highlight,
        ),
        (
            "-  La tua nota alla posizione 1234-1236 | Aggiunto in data x",
            "Text",
            Note,
        ),
        (
            "- Seu destaque ou posição 1234 | Adicionado: x",
            "Text",
            Highlight,
        ),
        (
            "- Sua nota ou posição 1234-1236 | Adicionado: x",
            "Text",
            Note,
        ),
        (
            "- 位置No. 1234のハイライト |作成日: x",
            "テキスト",
            Highlight,
        ),
        ("- 位置No. 1234-1236のメモ |作成日: x", "テキスト", Note),
        ("- 位置 No. 1234のブックマーク |作成日: x", "", Bookmark),
        ("- 您在位置 #1234的标注 | 添加于 x", "文本", Highlight),
        ("- 您在位置 #1234-1236 的笔记 | 添加于 x", "文本", Note),
        (
            "- Je highlight op locatie 1234 | Toegevoegd op x",
            "Tekst",
            Highlight,
        ),
        (
            "- Je notitie op locatie 1234 t/m 1236 | Toegevoegd op x",
            "Tekst",
            Note,
        ),
        (
            "- Je bladwijzer op locatie 1234 | Toegevoegd op x",
            "",
            Bookmark,
        ),
        (
            "\u{2013} Ваш выделенный отрывок в месте 1234 | Добавлено: x",
            "Текст",
            Highlight,
        ),
        (
            "\u{2013} Ваша заметка в месте 1234\u{2013}1236 | Добавлено: x",
            "Текст",
            Note,
        ),
        (
            "\u{2013} Ваша закладка в месте 1234 | Добавлено: x",
            "",
            Bookmark,
        ),
    ];
    for (facts, text, kind) in cases {
        assert_eq!(one(facts, text).kind, kind, "{facts}");
    }
}

#[test]
fn a_clipped_article_or_a_clipping_has_the_kind_of_its_place_and_text() {
    use ClipKind::{Bookmark, Highlight, Note};
    // The label of a clipped article, which 5.20.x may write for every kind, does not
    // say the kind: a range is a highlight, one location a note, no text a bookmark.
    let cases = [
        ("- Clipping Loc. 1234-36 | Added on x", "Text", Highlight),
        (
            "- Clip This Article on Location 1234-1236 | Added on x",
            "Text",
            Highlight,
        ),
        (
            "- Clip This Article on Location 1234 | Added on x",
            "Text",
            Note,
        ),
        (
            "- Clip This Article on Location 1234 | Added on x",
            "",
            Bookmark,
        ),
        (
            "- Artikel bei Position 1234-1236 speichern | Hinzugefügt am x",
            "Text",
            Highlight,
        ),
        (
            "- Découper cet article à l'emplacement 1234 | Ajouté le x",
            "Text",
            Note,
        ),
        (
            "- 位置No. 1234-1236の記事クリップ |作成日: x",
            "テキスト",
            Highlight,
        ),
        (
            "- この記事を位置No.1234にクリップ | 作成日: x",
            "テキスト",
            Note,
        ),
        ("- 剪贴 1234 位置的文章 | 添加于 x", "", Bookmark),
        ("- Вырезка статьи в месте 1234 | Добавлено x", "Текст", Note),
    ];
    for (facts, text, kind) in cases {
        assert_eq!(one(facts, text).kind, kind, "{facts}");
    }
}

#[test]
fn a_highlight_of_firmware_5_3_in_another_language_keeps_its_note() {
    let file = "Buch (Autor)\r\n- Ihre Markierung Position 1234 | Hinzugefügt am Mittwoch, 5. März 2014 um 22:43:05 Uhr\r\n\r\nDer Text\r\n==========\r\n\
                Buch (Autor)\r\n- Ihre Notiz Position 1234 | Hinzugefügt am Mittwoch, 5. März 2014 um 22:44:00 Uhr\r\n\r\nEine Notiz\r\n==========\r\n";
    let clips = parse(file);
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = annotations("documents/Buch.kfx", &refs);
    assert_eq!(found.len(), 1, "{clips:?}");
    assert_eq!(found[0].text, "Der Text");
    assert_eq!(found[0].note.as_deref(), Some("Eine Notiz"));
}

#[test]
fn a_page_word_of_any_language_gives_the_page() {
    // Only a page: a PDF book.
    let pdf = [
        "- Highlight on Page 3 | Added on x",
        "- Markierung auf Seite 3 | Hinzugefügt am x",
        "- Ihre Markierung auf Seite 3 | Hinzugefügt am x",
        "- Deine Markierung auf Seite 3 | Hinzugefügt am x",
        "- Surlignement sur Page 3 | ajouté\u{a0}: x",
        "- Votre surlignement sur la page 3 | Ajouté le x",
        "- Subrayado el Página 3 | Añadido el x",
        "- Tu subrayado en la página 3 | Añadido el x",
        "- Evidenziazione di Pagina 3 | Aggiunta il x",
        "- La tua evidenziazione a pagina 3 | Aggiunto in data x",
        "- Destaque em Página 3 | Data de adição: x",
        "- Seu destaque na página 3 | Adicionado: x",
        "- 3ページのハイライト |作成日: x",
        "- 您在第 3 页的标注 | 添加于 x",
        "- Je highlight op pagina 3 | Toegevoegd op x",
        "\u{2013} Ваш выделенный отрывок на странице 3 | Добавлено: x",
        "- Découper cet article à la page\u{a0}3 | Ajouté le x",
        "- この記事を3ページにクリップ | 作成日: x",
        "- 剪贴第 3 页的文章 | 添加于 x",
    ];
    for facts in pdf {
        let clip = one(facts, "Text");
        assert_eq!((clip.page, clip.location), (Some(3), None), "{facts}");
    }
    // A page and a location.
    let both = [
        "- ハイライト ページ12 | 位置No. 1234 | 追加日： x",
        "- 我的标注 第12页 | 位置1234 | 已添加至 x",
        "- 您在第 12 页（位置 #1234）的标注 | 添加于 x",
        "- この記事を12ページにクリップ | 位置No.1234 | 作成日: x",
        "- 剪贴第 12 页的文章 | 位置 1234 | 添加于 x",
        "- Artikel auf Seite 12 | bei Position 1234 speichern | Hinzugefügt am x",
    ];
    for facts in both {
        let clip = one(facts, "Text");
        assert_eq!(
            (clip.page, clip.location),
            (Some(12), Some((1234, 1234))),
            "{facts}"
        );
    }
    let unnumbered = one(
        "- Your Highlight on Unnumbered Page | Location 1234 | Added on x",
        "Text",
    );
    assert_eq!(
        (unnumbered.page, unnumbered.location),
        (None, Some((1234, 1234)))
    );
    let chinese = one("- 剪贴 1234 位置的文章 | 添加于 x", "Text");
    assert_eq!((chinese.page, chinese.location), (None, Some((1234, 1234))));
}

#[test]
fn a_japanese_line_without_spaces_at_the_bar_gives_its_page_place_and_time() {
    let paged = one(
        "- 12ページ|位置No. 1234-1236のハイライト |作成日: 2014年3月5日水曜日 22:43:05",
        "テキスト",
    );
    assert_eq!(paged.kind, ClipKind::Highlight);
    assert_eq!((paged.page, paged.location), (Some(12), Some((1234, 1236))));
    assert_eq!(paged.added, local(2014, 3, 5, 22, 43, 5));
    let located = one(
        "- 位置No. 1234-1236のハイライト |作成日: 2014年3月5日水曜日 22:43:05",
        "テキスト",
    );
    assert_eq!((located.page, located.location), (None, Some((1234, 1236))));
    assert_eq!(located.added, local(2014, 3, 5, 22, 43, 5));
}

#[test]
fn the_date_forms_of_every_language_and_version_give_the_time() {
    let evening = local(2014, 3, 5, 22, 43, 5);
    let evening_minute = local(2014, 3, 5, 22, 43, 0);
    let morning = local(2014, 12, 1, 9, 5, 7);
    let cases = [
        // 1.2.
        (
            "Added on Wednesday, March 05, 2014, 10:43 PM",
            evening_minute,
        ),
        (
            "Added on Monday, December 01, 2014, 09:05 AM",
            local(2014, 12, 1, 9, 5, 0),
        ),
        // 4.1.x.
        ("Added on Wednesday, March 5, 2014 10:43:05 PM PST", evening),
        (
            "Added on Wednesday, 5 March 2014 22:43:05 Greenwich Mean Time",
            evening,
        ),
        (
            "Hinzugefügt am Mittwoch, 5. März 2014 22.43 Uhr MEZ",
            evening_minute,
        ),
        (
            "ajouté\u{a0}: mercredi 5 mars 2014 22 h 43 CET",
            evening_minute,
        ),
        (
            "Añadido el miércoles 5 de marzo de 2014 22H43' CET",
            evening_minute,
        ),
        (
            "Aggiunta il mercoledì 5 marzo 2014 22:43:05 Ora standard dell'Europa centrale",
            evening,
        ),
        (
            "Data de adição: quarta-feira, 5 de março de 2014 22h43min05s BRT",
            evening,
        ),
        // 5.0 to 5.3.
        (
            "Hinzugefügt am Mittwoch, 5. März 2014 um 22:43:05 Uhr",
            evening,
        ),
        ("Ajouté le mercredi 5 mars 2014 à 22:43:05", evening),
        ("Añadido el miércoles 5 de marzo de 2014, 22:43:05", evening),
        ("Aggiunto il mercoledì 5 marzo 2014, 22:43:05", evening),
        (
            "Adicionado na data quarta-feira, 5 de março de 2014, 22:43:05",
            evening,
        ),
        ("追加日： 2014年3月5日 (水曜日) 22:43:05", evening),
        ("已添加至 2014年3月5日 星期三 22:43:05", evening),
        // 5.4 to 5.19.x, and the native writer.
        ("Added on Wednesday, March 5, 2014 10:43:05 PM", evening),
        ("Added on Monday, December 1, 2014 9:05:07 AM", morning),
        ("Added on Wednesday, 5 March 2014 22:43:05", evening),
        ("Hinzugefügt am Mittwoch, 5. März 2014 22:43:05", evening),
        ("Hinzugefügt am Montag, 1. Dezember 2014 09:05:07", morning),
        ("Ajouté le mercredi 5 mars 2014 22:43:05", evening),
        ("Ajouté le lundi 1 décembre 2014 09:05:07", morning),
        ("Añadido el miércoles, 5 de marzo de 2014 22:43:05", evening),
        ("Añadido el lunes, 1 de diciembre de 2014 9:05:07", morning),
        ("Aggiunto in data mercoledì 5 marzo 2014 22:43:05", evening),
        ("Aggiunto in data lunedì 1 dicembre 2014 09:05:07", morning),
        (
            "Adicionado em quarta-feira, 5 de março de 2014 22:43:05",
            evening,
        ),
        (
            "Adicionado: segunda-feira, 1 de dezembro de 2014 09:05:07",
            morning,
        ),
        ("作成日: 2014年3月5日水曜日 22:43:05", evening),
        ("作成日: 2014年12月1日月曜日 9:05:07", morning),
        ("添加于 2014年3月5日星期三 下午10:43:05", evening),
        ("添加于 2014年12月1日星期一 上午9:05:07", morning),
        ("Toegevoegd op woensdag 5 maart 2014 22:43:05", evening),
        ("Toegevoegd op maandag 1 december 2014 09:05:07", morning),
        ("Добавлено: среда, 5 марта 2014 г. в 22:43:05", evening),
        (
            "Добавлено: понедельник, 1 декабря 2014 г. в 9:05:07",
            morning,
        ),
        ("Добавлено среда, 5 марта 2014 г. 22:43:05", evening),
    ];
    for (part, time) in cases {
        assert_eq!(added(part), time, "{part}");
    }
}

#[test]
fn the_month_names_of_each_language_give_their_month() {
    let cases = [
        ("Added on Friday, February 7, 2014 10:00:00 AM", 2),
        ("Hinzugefügt am Freitag, 7. Februar 2014 10:00:00", 2),
        ("Ajouté le jeudi 7 août 2014 10:00:00", 8),
        ("Añadido el sábado, 7 de junio de 2014 10:00:00", 6),
        ("Aggiunto in data venerdì 7 novembre 2014 10:00:00", 11),
        ("Adicionado: terça-feira, 7 de outubro de 2014 10:00:00", 10),
        ("Toegevoegd op woensdag 7 mei 2014 10:00:00", 5),
        ("Добавлено: понедельник, 7 июля 2014 г. в 10:00:00", 7),
        ("Добавлено: суббота, 7 сентября 2014 г. в 10:00:00", 9),
    ];
    for (part, month) in cases {
        assert_eq!(added(part), local(2014, month, 7, 10, 0, 0), "{part}");
    }
}

#[test]
fn the_clipping_limit_mark_of_every_language_ends_the_text() {
    let marks = [
        "You have reached the clipping limit for this item",
        "You have reached the clipping limit set by the publisher",
        "You have reached the clipping limit set by the publisher Publisher",
        "You have reached the clipping limit set by the publisher, Publisher",
        "This item is password protected",
        "This item is copy protected",
        "Sie haben die maximale Anzahl an gespeicherten Einträgen für diesen Inhalt erreicht",
        "Sie haben die maximale Anzahl an Clipboard-Einträgen für diesen Inhalt erreicht",
        "Sie haben die vom Herausgeber festgelegte maximale Anzahl an Clipboard-Einträgen erreicht, Verlag",
        "Du hast die maximale Anzahl an Clipboard-Einträgen für diesen Inhalt erreicht",
        "Du hast die vom Herausgeber festgelegte maximale Anzahl an Clipboard-Einträgen erreicht, Verlag",
        "Vous avez atteint la limite maximale dʼextraits pour cet élément",
        "Vous avez atteint la limite maximale dʼextraits autorisés par lʼéditeur, Éditeur",
        "Has llegado al límite de recortes para este elemento",
        "Has llego al límite de recortes establecidos por el editor, Editorial",
        "Has llegado al límite de recortes establecidos por el editor, Editorial",
        "Hai raggiunto il limite di ritaglio per questo elemento",
        "Hai raggiunto il limite di ritaglio impostato dallʼeditore, Editore",
        "Hai raggiunto il limite di ritagli per questo elemento",
        "Hai raggiunto il limite di ritagli impostato dallʼeditore, Editore",
        "Você alcançou o limite de recortes para este item",
        "Você alcançou o limite de recortes definido pela editora, Editora",
        "このアイテムのクリップの上限に達しました",
        "出版社が設定したクリップの上限出版社に達しました",
        "您已达到本内容的剪贴上限",
        "您已达到出版方设置的剪贴上限，出版社",
        "Je hebt de knipsellimiet bereikt voor dit item",
        "Je hebt de door de uitgever ingestelde knipsellimiet bereikt, Uitgever",
        "Достигнут предел вырезок для этого элемента",
        "Достигнут предел вырезок, установленный издателем, Издатель",
    ];
    for mark in marks {
        let cut = highlight((10, 12), &format!("The cut text <{mark}>"));
        let only = highlight((20, 22), &format!(" <{mark}>"));
        let found = annotations("documents/Book.kfx", &[&cut, &only]);
        let texts: Vec<&str> = found.iter().map(|a| a.text.as_str()).collect();
        assert_eq!(texts, ["The cut text"], "{mark}");
    }
}
