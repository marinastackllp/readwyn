use ryn_api::{
    Annotation, BookDetail, BookRow, Bookmark, LibraryInfo, ReadingStatus, SeriesRef, Timestamp,
};
use serde::Serialize;
use serde_json::{Value, json};

pub(crate) fn value<T: Serialize>(answer: &T) -> Value {
    serde_json::to_value(answer).unwrap_or(Value::Null)
}

pub(crate) fn time(time: Option<Timestamp>) -> Value {
    time.map_or(Value::Null, |t| Value::String(t.to_rfc3339()))
}

pub(crate) fn stars(rating: Option<u8>) -> Value {
    rating.map_or(Value::Null, |r| {
        json!(f64::from(r) / f64::from(ryn_api::rating::QUARTERS))
    })
}

pub(crate) fn status(status: Option<ReadingStatus>) -> Value {
    status.map_or(Value::Null, |s| Value::String(s.as_str().to_owned()))
}

pub(crate) fn series(series: &Option<SeriesRef>) -> Value {
    series
        .as_ref()
        .map_or(Value::Null, |s| json!({ "name": s.name, "index": s.index }))
}

pub(crate) fn library(library: &LibraryInfo) -> Value {
    json!({ "id": library.id, "name": library.name, "folder": library.data_folder })
}

pub(crate) fn row(row: &BookRow) -> Value {
    json!({
        "id": row.id.0,
        "title": row.title,
        "authors": row.authors,
        "series": series(&row.series),
        "status": status(row.status),
        "shelves": row.shelves,
        "stars": stars(row.rating),
        "progress": row.percent_read,
        "last_read": time(row.last_read),
        "added": time(Some(row.date_added)),
        "languages": row.languages,
        "formats": row.formats,
        "readable": row.readable,
        "highlights": row.highlights,
        "notes": row.notes,
    })
}

pub(crate) fn detail(detail: &BookDetail) -> Value {
    let mut out = row(&detail.row);
    let fields = json!({
        "description": detail.description,
        "publisher": detail.publisher,
        "published": detail.pubdate,
        "identifiers": detail.identifiers,
        "genres": detail.genres,
        "tags": detail.tags,
        "pages": detail.page_count,
        "pages_estimated": detail.page_count_estimated,
        "words": detail.word_count,
        "time_read_seconds": detail.time_spent_seconds,
        "review": detail.review,
        "review_spoilers": detail.review_spoilers,
        "reads": detail.reads.iter().map(|r| json!({
            "number": r.number,
            "started": time(r.started),
            "finished": time(r.finished),
            "outcome": value(&r.outcome),
            "stars": stars(r.rating),
        })).collect::<Vec<_>>(),
        "bookmarks": detail.bookmarks.len(),
        "files": detail.files.iter().map(|f| json!({
            "format": f.format,
            "path": f.path,
            "size": f.size,
            "original_name": f.original_name,
        })).collect::<Vec<_>>(),
        "cover": detail.row.cover_path,
        "extra": detail.extra,
    });
    if let (Value::Object(target), Value::Object(more)) = (&mut out, fields) {
        target.extend(more);
    }
    out
}

pub(crate) fn highlight(annotation: &Annotation) -> Value {
    json!({
        "id": annotation.id,
        "kind": value(&annotation.kind),
        "color": annotation.color,
        "text": annotation.text,
        "note": annotation.note,
        "chapter_title": annotation.chapter_title,
        "chapter_index": annotation.chapter_index,
        "progress": annotation.chapter_progress,
        "created": time(annotation.created),
        "modified": time(annotation.modified),
    })
}

pub(crate) fn bookmark(bookmark: &Bookmark) -> Value {
    json!({
        "id": bookmark.id,
        "chapter": bookmark.position.chapter,
        "offset": bookmark.position.offset,
        "block": bookmark.position.block,
        "title": bookmark.title,
        "text": bookmark.text,
        "created": time(Some(bookmark.created)),
    })
}

pub(crate) fn book_ref(id: u64, title: &str, authors: &[String]) -> Value {
    json!({ "id": id, "title": title, "authors": authors })
}

#[cfg(test)]
#[path = "json_tests.rs"]
mod tests;
