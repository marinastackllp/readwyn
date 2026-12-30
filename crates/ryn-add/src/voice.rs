use ryn_api::{ApiResult, BookDetail};
use ryn_host::voice::detect_later;
use ryn_store::Event;

pub fn detect(detail: &BookDetail) -> ApiResult<Event> {
    ryn_host::voice::detect(detail, crate::books::text_file(detail).ok())
}

/// None: the events change no language.
pub fn voice_after(mut detail: BookDetail, events: &[Event]) -> Option<Event> {
    let languages = events.iter().find_map(|event| match event {
        Event::LanguagesSet { languages, .. } => Some(languages.clone()),
        _ => None,
    })?;
    detail.row.languages = languages;
    for event in events {
        if let Event::IdentifierSet { scheme, value, .. } = event {
            match value.clone() {
                Some(value) => detail.identifiers.insert(scheme.clone(), value),
                None => detail.identifiers.remove(scheme),
            };
        }
    }
    Some(detect_again(&detail))
}

pub fn detect_again(detail: &BookDetail) -> Event {
    detect(detail).unwrap_or_else(|_| detect_later(detail))
}
