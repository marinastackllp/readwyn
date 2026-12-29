use std::collections::HashMap;

use ryn_api::{BookId, Format, Timestamp};
use ryn_store::HealthRow;

pub(crate) fn complete_row(id: u64, title: &str, authors: &[&str]) -> HealthRow {
    HealthRow {
        id: BookId(id),
        title: title.into(),
        authors: authors.iter().map(|a| (*a).into()).collect(),
        series: None,
        pubdate: None,
        languages: vec!["eng".into()],
        identifiers: HashMap::new(),
        cover: None,
        description: true,
        publisher: true,
        genre: true,
        page_count: Some(100),
        formats: vec![Format::Epub],
        size: 0,
        volume: None,
        print: None,
        cover_height: None,
        cover_chosen: false,
        cover_settled: false,
        added_at: Timestamp(0),
    }
}
