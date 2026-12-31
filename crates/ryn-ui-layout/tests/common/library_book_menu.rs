use super::*;

pub fn goodreads() -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        unreadable: false,
        last_synced: None,
        developer_key: Default::default(),
    }
}

pub fn reading_on_goodreads() -> Fake {
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.service_progress = vec![ServiceProgress {
        service: "goodreads".into(),
        currently_reading: true,
        last_sent: None,
    }];
    let mut books = Fake::new(vec![
        middlemarch,
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books
}
