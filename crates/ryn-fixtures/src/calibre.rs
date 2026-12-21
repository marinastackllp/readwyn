//! A builder for a synthetic calibre library: `metadata.db`, book folders, files, and
//! covers. The schema is the subset of calibre's schema that the importer reads.

use std::fs;
use std::path::Path;

use rusqlite::{Connection, params};

use crate::books::{self, BookSpec, MobiCompression};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    Epub,
    Mobi,
    Pdf,
}

impl FileFormat {
    pub fn calibre_name(self) -> &'static str {
        match self {
            FileFormat::Epub => "EPUB",
            FileFormat::Mobi => "MOBI",
            FileFormat::Pdf => "PDF",
        }
    }

    pub fn build(self, spec: &BookSpec) -> Vec<u8> {
        match self {
            FileFormat::Epub => books::epub(spec),
            FileFormat::Mobi => books::mobi(spec, MobiCompression::PalmDoc),
            FileFormat::Pdf => {
                // The PDF page font is Helvetica, so page text must be ASCII.
                let mut ascii = spec.clone();
                ascii.chapters = spec
                    .chapters
                    .iter()
                    .map(|c| {
                        c.iter()
                            .map(|p| {
                                if p.is_ascii() {
                                    p.clone()
                                } else {
                                    "Page text.".to_owned()
                                }
                            })
                            .collect()
                    })
                    .collect();
                books::pdf(&ascii)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct CustomColumn {
    /// The lookup name without `#`, for example `kobo_percent_read`.
    pub label: String,
    pub name: String,
    /// One of calibre's datatypes: `int`, `float`, `datetime`, `comments`, `bool`,
    /// `text`, `rating`, `enumeration`.
    pub datatype: String,
    pub is_multiple: bool,
}

impl CustomColumn {
    pub fn new(label: &str, name: &str, datatype: &str, is_multiple: bool) -> CustomColumn {
        CustomColumn {
            label: label.to_owned(),
            name: name.to_owned(),
            datatype: datatype.to_owned(),
            is_multiple,
        }
    }

    pub fn normalized(&self) -> bool {
        matches!(
            self.datatype.as_str(),
            "text" | "series" | "enumeration" | "rating"
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CustomValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    /// A calibre timestamp, for example `2024-03-01 20:15:00+00:00`.
    Datetime(String),
    Text(String),
    Texts(Vec<String>),
    /// A value of a series column with its number, for example "Foo [3]". calibre keeps
    /// the number in the `extra` column of the link table.
    Series(String, f64),
}

#[derive(Debug, Clone)]
pub struct CalibreBook {
    pub id: i64,
    pub spec: BookSpec,
    /// The book folder relative to the library root, for example `Frank Herbert/Dune (1)`.
    pub path: String,
    /// The file name without extension, for example `Dune - Frank Herbert`.
    pub file_stem: String,
    pub formats: Vec<FileFormat>,
    /// Date added, as a calibre timestamp.
    pub timestamp: String,
    /// Publication date, as a calibre timestamp. `0101-01-01 00:00:00+00:00` is unknown.
    pub pubdate: String,
    /// 0 to 10.
    pub rating: Option<i64>,
    pub tags: Vec<String>,
    pub identifiers: Vec<(String, String)>,
    pub comments: Option<String>,
    /// ISO 639-2 codes, for example `eng` or `tam`.
    pub languages: Vec<String>,
    pub publisher: Option<String>,
    pub custom: Vec<(String, CustomValue)>,
}

pub const UNDEFINED_DATE: &str = "0101-01-01 00:00:00+00:00";

const SCHEMA: &str = r#"
CREATE TABLE books (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL DEFAULT 'Unknown',
    sort TEXT, timestamp TIMESTAMP, pubdate TIMESTAMP, series_index REAL NOT NULL DEFAULT 1.0,
    author_sort TEXT, isbn TEXT DEFAULT '', lccn TEXT DEFAULT '', path TEXT NOT NULL DEFAULT '',
    flags INTEGER NOT NULL DEFAULT 1, uuid TEXT, has_cover BOOL DEFAULT 0, last_modified TIMESTAMP);
CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT NOT NULL COLLATE NOCASE, sort TEXT, link TEXT NOT NULL DEFAULT '', UNIQUE(name));
CREATE TABLE books_authors_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, author INTEGER NOT NULL, UNIQUE(book, author));
CREATE TABLE series (id INTEGER PRIMARY KEY, name TEXT NOT NULL COLLATE NOCASE, sort TEXT, link TEXT NOT NULL DEFAULT '', UNIQUE (name));
CREATE TABLE books_series_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, series INTEGER NOT NULL, UNIQUE(book));
CREATE TABLE publishers (id INTEGER PRIMARY KEY, name TEXT NOT NULL COLLATE NOCASE, sort TEXT, link TEXT NOT NULL DEFAULT '', UNIQUE(name));
CREATE TABLE books_publishers_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, publisher INTEGER NOT NULL, UNIQUE(book));
CREATE TABLE tags (id INTEGER PRIMARY KEY, name TEXT NOT NULL COLLATE NOCASE, link TEXT NOT NULL DEFAULT '', UNIQUE (name));
CREATE TABLE books_tags_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, tag INTEGER NOT NULL, UNIQUE(book, tag));
CREATE TABLE ratings (id INTEGER PRIMARY KEY, rating INTEGER CHECK(rating > -1 AND rating < 11), link TEXT NOT NULL DEFAULT '', UNIQUE (rating));
CREATE TABLE books_ratings_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, rating INTEGER NOT NULL, UNIQUE(book, rating));
CREATE TABLE languages (id INTEGER PRIMARY KEY, lang_code TEXT NOT NULL COLLATE NOCASE, link TEXT NOT NULL DEFAULT '', UNIQUE(lang_code));
CREATE TABLE books_languages_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, lang_code INTEGER NOT NULL, item_order INTEGER NOT NULL DEFAULT 0, UNIQUE(book, lang_code));
CREATE TABLE identifiers (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, type TEXT NOT NULL DEFAULT 'isbn' COLLATE NOCASE, val TEXT NOT NULL COLLATE NOCASE, UNIQUE(book, type));
CREATE TABLE comments (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, text TEXT NOT NULL COLLATE NOCASE, UNIQUE(book));
CREATE TABLE data (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, format TEXT NOT NULL COLLATE NOCASE, uncompressed_size INTEGER NOT NULL, name TEXT NOT NULL, UNIQUE(book, format));
CREATE TABLE custom_columns (id INTEGER PRIMARY KEY AUTOINCREMENT, label TEXT NOT NULL, name TEXT NOT NULL,
    datatype TEXT NOT NULL, mark_for_delete BOOL DEFAULT 0 NOT NULL, editable BOOL DEFAULT 1 NOT NULL,
    display TEXT DEFAULT '{}' NOT NULL, is_multiple BOOL DEFAULT 0 NOT NULL, normalized BOOL NOT NULL,
    UNIQUE(label));
CREATE TABLE preferences (id INTEGER PRIMARY KEY, key TEXT NOT NULL, val TEXT NOT NULL, UNIQUE(key));
"#;

fn sql_type(datatype: &str) -> &'static str {
    match datatype {
        "int" | "rating" => "INTEGER",
        "float" => "REAL",
        "datetime" => "timestamp",
        "bool" => "BOOL",
        _ => "TEXT",
    }
}

fn get_or_insert(conn: &Connection, table: &str, column: &str, value: &str) -> i64 {
    conn.execute(
        &format!("INSERT OR IGNORE INTO {table} ({column}) VALUES (?1)"),
        [value],
    )
    .unwrap();
    conn.query_row(
        &format!("SELECT id FROM {table} WHERE {column} = ?1"),
        [value],
        |r| r.get(0),
    )
    .unwrap()
}

pub fn write_library(root: &Path, columns: &[CustomColumn], books: &[CalibreBook]) {
    fs::create_dir_all(root).unwrap();
    let conn = Connection::open(root.join("metadata.db")).unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    for (index, column) in columns.iter().enumerate() {
        let id = index as i64 + 1;
        conn.execute(
            "INSERT INTO custom_columns (id, label, name, datatype, is_multiple, normalized)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                column.label,
                column.name,
                column.datatype,
                column.is_multiple,
                column.normalized()
            ],
        )
        .unwrap();
        let ty = sql_type(&column.datatype);
        if column.normalized() {
            conn.execute_batch(&format!(
                "CREATE TABLE custom_column_{id} (id INTEGER PRIMARY KEY AUTOINCREMENT, value {ty} NOT NULL, link TEXT NOT NULL DEFAULT '', UNIQUE(value));
                 CREATE TABLE books_custom_column_{id}_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL, value INTEGER NOT NULL, extra REAL, UNIQUE(book, value));"
            ))
            .unwrap();
        } else {
            conn.execute_batch(&format!(
                "CREATE TABLE custom_column_{id} (id INTEGER PRIMARY KEY AUTOINCREMENT, book INTEGER, value {ty}, UNIQUE(book));"
            ))
            .unwrap();
        }
    }
    for book in books {
        let spec = &book.spec;
        conn.execute(
            "INSERT INTO books (id, title, sort, timestamp, pubdate, series_index, author_sort, path,
                 uuid, has_cover, last_modified)
             VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?3)",
            params![
                book.id,
                spec.title,
                book.timestamp,
                book.pubdate,
                spec.series.as_ref().map(|s| s.1).unwrap_or(1.0),
                spec.authors.join(" & "),
                book.path,
                format!("00000000-0000-4000-8000-{:012}", book.id),
                spec.cover.is_some(),
            ],
        )
        .unwrap();
        for author in &spec.authors {
            // calibre keeps each comma of an author name as "|".
            let stored = author.replace(',', "|");
            let author_id = get_or_insert(&conn, "authors", "name", &stored);
            conn.execute(
                "INSERT INTO books_authors_link (book, author) VALUES (?1, ?2)",
                params![book.id, author_id],
            )
            .unwrap();
        }
        if let Some((series, _)) = &spec.series {
            let series_id = get_or_insert(&conn, "series", "name", series);
            conn.execute(
                "INSERT INTO books_series_link (book, series) VALUES (?1, ?2)",
                params![book.id, series_id],
            )
            .unwrap();
        }
        if let Some(publisher) = &book.publisher {
            let publisher_id = get_or_insert(&conn, "publishers", "name", publisher);
            conn.execute(
                "INSERT INTO books_publishers_link (book, publisher) VALUES (?1, ?2)",
                params![book.id, publisher_id],
            )
            .unwrap();
        }
        for tag in &book.tags {
            let tag_id = get_or_insert(&conn, "tags", "name", tag);
            conn.execute(
                "INSERT INTO books_tags_link (book, tag) VALUES (?1, ?2)",
                params![book.id, tag_id],
            )
            .unwrap();
        }
        if let Some(rating) = book.rating {
            conn.execute(
                "INSERT OR IGNORE INTO ratings (rating) VALUES (?1)",
                [rating],
            )
            .unwrap();
            let rating_id: i64 = conn
                .query_row("SELECT id FROM ratings WHERE rating = ?1", [rating], |r| {
                    r.get(0)
                })
                .unwrap();
            conn.execute(
                "INSERT INTO books_ratings_link (book, rating) VALUES (?1, ?2)",
                params![book.id, rating_id],
            )
            .unwrap();
        }
        for (order, lang) in book.languages.iter().enumerate() {
            let lang_id = get_or_insert(&conn, "languages", "lang_code", lang);
            conn.execute(
                "INSERT INTO books_languages_link (book, lang_code, item_order) VALUES (?1, ?2, ?3)",
                params![book.id, lang_id, order as i64],
            )
            .unwrap();
        }
        for (kind, value) in &book.identifiers {
            conn.execute(
                "INSERT INTO identifiers (book, type, val) VALUES (?1, ?2, ?3)",
                params![book.id, kind, value],
            )
            .unwrap();
        }
        if let Some(comments) = &book.comments {
            conn.execute(
                "INSERT INTO comments (book, text) VALUES (?1, ?2)",
                params![book.id, comments],
            )
            .unwrap();
        }
        for (label, value) in &book.custom {
            let (index, column) = columns
                .iter()
                .enumerate()
                .find(|(_, c)| &c.label == label)
                .unwrap_or_else(|| panic!("no custom column `{label}`"));
            let id = index as i64 + 1;
            if column.normalized() {
                let (values, extra): (Vec<String>, Option<f64>) = match value {
                    CustomValue::Text(text) => (vec![text.clone()], None),
                    CustomValue::Texts(texts) => (texts.clone(), None),
                    CustomValue::Int(n) => (vec![n.to_string()], None),
                    CustomValue::Series(name, number) => (vec![name.clone()], Some(*number)),
                    other => panic!("{other:?} is not a normalized value"),
                };
                for text in values {
                    let value_id =
                        get_or_insert(&conn, &format!("custom_column_{id}"), "value", &text);
                    conn.execute(
                        &format!("INSERT INTO books_custom_column_{id}_link (book, value, extra) VALUES (?1, ?2, ?3)"),
                        params![book.id, value_id, extra],
                    )
                    .unwrap();
                }
            } else {
                let sql = format!("INSERT INTO custom_column_{id} (book, value) VALUES (?1, ?2)");
                match value {
                    CustomValue::Int(n) => conn.execute(&sql, params![book.id, n]),
                    CustomValue::Float(f) => conn.execute(&sql, params![book.id, f]),
                    CustomValue::Bool(b) => conn.execute(&sql, params![book.id, b]),
                    CustomValue::Datetime(t) | CustomValue::Text(t) => {
                        conn.execute(&sql, params![book.id, t])
                    }
                    CustomValue::Texts(_) => panic!("`{label}` is not multiple"),
                    CustomValue::Series(..) => panic!("`{label}` is not a series column"),
                }
                .unwrap();
            }
        }

        let folder = root.join(&book.path);
        fs::create_dir_all(&folder).unwrap();
        if let Some(cover) = &spec.cover {
            fs::write(folder.join("cover.jpg"), cover).unwrap();
        }
        for format in &book.formats {
            let bytes = format.build(spec);
            let file = folder.join(format!(
                "{}.{}",
                book.file_stem,
                format.calibre_name().to_lowercase()
            ));
            fs::write(&file, &bytes).unwrap();
            conn.execute(
                "INSERT INTO data (book, format, uncompressed_size, name) VALUES (?1, ?2, ?3, ?4)",
                params![
                    book.id,
                    format.calibre_name(),
                    bytes.len() as i64,
                    book.file_stem
                ],
            )
            .unwrap();
        }
    }
}

/// The custom columns of the owner's setup, plus one unrelated column.
pub fn standard_columns() -> Vec<CustomColumn> {
    vec![
        CustomColumn::new("kobo_percent_read", "Kobo % read", "int", false),
        CustomColumn::new("kobo_last_read", "Kobo last read", "datetime", false),
        CustomColumn::new("kobo_time_spent_reading", "Kobo time spent", "int", false),
        CustomColumn::new(
            "kobo_rest_of_book_estimate",
            "Kobo rest of book",
            "int",
            false,
        ),
        CustomColumn::new("goodreads_review", "Goodreads review", "comments", false),
        CustomColumn::new("goodreads_shelves", "Goodreads shelves", "text", true),
        CustomColumn::new("page_count", "Pages", "int", false),
        CustomColumn::new("word_count", "Words", "int", false),
        CustomColumn::new("source", "Source", "text", false),
    ]
}

fn book(
    id: i64,
    spec: BookSpec,
    path: &str,
    file_stem: &str,
    formats: &[FileFormat],
) -> CalibreBook {
    CalibreBook {
        id,
        languages: vec![if spec.language == "ta" { "tam" } else { "eng" }.to_owned()],
        spec,
        path: path.to_owned(),
        file_stem: file_stem.to_owned(),
        formats: formats.to_vec(),
        timestamp: format!("2023-01-{:02} 10:00:00+00:00", id),
        pubdate: UNDEFINED_DATE.to_owned(),
        rating: None,
        tags: Vec::new(),
        identifiers: Vec::new(),
        comments: None,
        publisher: None,
        custom: Vec::new(),
    }
}

fn shelves(names: &[&str]) -> (String, CustomValue) {
    (
        "goodreads_shelves".to_owned(),
        CustomValue::Texts(names.iter().map(|s| s.to_string()).collect()),
    )
}

fn int(label: &str, value: i64) -> (String, CustomValue) {
    (label.to_owned(), CustomValue::Int(value))
}

fn date(label: &str, value: &str) -> (String, CustomValue) {
    (label.to_owned(), CustomValue::Datetime(value.to_owned()))
}

/// The books of the standard synthetic library. IDs have gaps, as in a real library.
pub fn standard_books() -> Vec<CalibreBook> {
    use FileFormat::{Epub, Mobi, Pdf};
    let mut dune_spec = BookSpec::new("Dune", "Frank Herbert");
    dune_spec.isbn = Some("9780441013593".into());
    dune_spec.series = Some(("Dune".into(), 1.0));
    dune_spec.description = Some("A desert planet.".into());
    dune_spec.chapters = vec![
        books::paragraphs(30, 25, "spice"),
        books::paragraphs(30, 25, "sand"),
    ];
    // A wide cover and a tall cover: real covers are not all 2:3.
    dune_spec.cover = Some(books::cover_jpeg_sized(
        [214, 160, 72],
        [120, 60, 20],
        180,
        180,
    ));
    let mut dune = book(
        1,
        dune_spec,
        "Frank Herbert/Dune (1)",
        "Dune - Frank Herbert",
        &[Epub],
    );
    dune.rating = Some(10);
    dune.tags = vec!["Science Fiction".into(), "Novela".into()];
    dune.identifiers = vec![
        ("goodreads".into(), "234225".into()),
        ("isbn".into(), "9780441013593".into()),
    ];
    dune.comments = Some("<p>A desert planet.</p>".into());
    dune.pubdate = "1965-08-01 00:00:00+00:00".into();
    dune.publisher = Some("Chilton Books".into());
    dune.custom = vec![
        shelves(&["read", "favorites", "owned"]),
        int("kobo_percent_read", 100),
        date("kobo_last_read", "2024-03-01 20:15:00+00:00"),
        int("kobo_time_spent_reading", 36000),
        (
            "goodreads_review".into(),
            CustomValue::Text("<p>A classic.</p>".into()),
        ),
        int("page_count", 412),
        int("word_count", 186000),
        ("source".into(), CustomValue::Text("Gift".into())),
    ];

    let mut children_spec = BookSpec::new("Children of Dune", "Frank Herbert");
    children_spec.series = Some(("Dune".into(), 3.0));
    // A reader is in the middle of this book: it has pages to go on reading.
    children_spec.chapters = (0..3).map(|c| books::prose(c * 40, 40, 6)).collect();
    children_spec.cover = Some(books::cover_jpeg([90, 140, 200], [20, 40, 90]));
    let mut children = book(
        2,
        children_spec,
        "Frank Herbert/Children of Dune (2)",
        "Children of Dune - Frank Herbert",
        &[Epub, Mobi],
    );
    children.identifiers = vec![("goodreads".into(), "44492285".into())];
    children.custom = vec![
        shelves(&["currently-reading", "owned"]),
        int("kobo_percent_read", 45),
        date("kobo_last_read", "2024-06-10 08:00:00+00:00"),
        int("kobo_time_spent_reading", 7200),
        int("kobo_rest_of_book_estimate", 9000),
    ];

    let mut emma_spec = BookSpec::new("Emma", "Jane Austen");
    emma_spec.cover = Some(books::cover_jpeg_sized(
        [230, 200, 210],
        [150, 80, 110],
        100,
        200,
    ));
    let mut emma = book(
        3,
        emma_spec,
        "Jane Austen/Emma (3)",
        "Emma - Jane Austen",
        &[Epub],
    );
    emma.tags = vec!["Ciencia ficción".into()];
    emma.identifiers = vec![
        ("goodreads".into(), "6969".into()),
        ("isbn".into(), "9780141439587".into()),
    ];
    emma.custom = vec![shelves(&["to-read"])];

    let mut left_spec = BookSpec::new("The Left Hand of Darkness", "Ursula K. Le Guin");
    left_spec.cover = Some(books::cover_jpeg([220, 230, 240], [60, 70, 90]));
    let mut left = book(
        4,
        left_spec,
        "Ursula K. Le Guin/The Left Hand of Darkness (4)",
        "The Left Hand of Darkness - Ursula K. Le Guin",
        &[Epub, Pdf],
    );
    left.rating = Some(6);
    left.identifiers = vec![("goodreads".into(), "18423".into())];
    left.custom = vec![
        shelves(&["did-not-finish"]),
        int("kobo_percent_read", 20),
        date("kobo_last_read", "2024-05-01 12:00:00+00:00"),
    ];

    let mut piranesi_spec = books::showcase("Piranesi", "Susanna Clarke");
    piranesi_spec.cover = Some(books::cover_jpeg([120, 170, 160], [30, 70, 80]));
    let mut piranesi = book(
        7,
        piranesi_spec,
        "Susanna Clarke/Piranesi (7)",
        "Piranesi - Susanna Clarke",
        &[Epub],
    );
    piranesi.identifiers = vec![
        ("goodreads".into(), "50202953".into()),
        ("isbn".into(), "9781635575637".into()),
    ];
    piranesi.custom = vec![shelves(&["next-up", "favorites"])];

    let mut aram_spec = BookSpec::new("அறம்", "ஜெயமோகன்");
    aram_spec.language = "ta".into();
    aram_spec.chapters = vec![vec!["அறம் என்பது ஒரு கதை".into(), "இது இரண்டாம் பத்தி".into()]];
    aram_spec.cover = Some(books::cover_jpeg([180, 40, 40], [80, 10, 10]));
    let mut aram = book(
        9,
        aram_spec,
        "jeymooknnn/arrm (9)",
        "arrm - jeymooknnn",
        &[Epub, Mobi, Pdf],
    );
    aram.identifiers = vec![("goodreads".into(), "25446478".into())];
    aram.custom = vec![shelves(&["owned"])];

    let mut ponniyin_spec = BookSpec::new("பொன்னியின் செல்வன்", "கல்கி");
    ponniyin_spec.language = "ta".into();
    ponniyin_spec.series = Some(("பொன்னியின் செல்வன்".into(), 1.0));
    ponniyin_spec.chapters = vec![vec!["ஆடித் திருநாள்".into()]];
    let mut ponniyin = book(
        10,
        ponniyin_spec,
        "klki/ponnniyinn celvnn (10)",
        "ponnniyinn celvnn - klki",
        &[Epub],
    );
    ponniyin.custom = vec![
        shelves(&["read"]),
        date("kobo_last_read", "2022-11-20 18:30:00+00:00"),
        int("kobo_percent_read", 100),
    ];

    let plain_spec = BookSpec::new("Untitled Notes", "Unknown");
    let plain = book(
        12,
        plain_spec,
        "Unknown/Untitled Notes (12)",
        "Untitled Notes - Unknown",
        &[Epub],
    );

    vec![dune, children, emma, left, piranesi, aram, ponniyin, plain]
}

pub fn write_standard_library(root: &Path) -> Vec<CalibreBook> {
    let books = standard_books();
    write_library(root, &standard_columns(), &books);
    books
}

#[cfg(test)]
#[path = "calibre_tests.rs"]
mod tests;
