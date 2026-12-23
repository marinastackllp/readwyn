use super::source::Source;
use crate::xml::XmlElement;

/// Each property with its values other than the default.
const PROPERTIES: [(&str, &[&str]); 4] = [
    ("rendition:layout", &["pre-paginated"]),
    ("rendition:orientation", &["landscape", "portrait"]),
    (
        "rendition:spread",
        &["none", "landscape", "portrait", "both"],
    ),
    (
        "rendition:flow",
        &["paginated", "scrolled-continuous", "scrolled-doc"],
    ),
];

pub(super) type Rendition = (&'static str, &'static str);

pub(super) fn read(metadata: Option<&XmlElement>) -> Vec<Rendition> {
    let elements = metadata.map(XmlElement::descendants).unwrap_or_default();
    let value_of = |property: &str| {
        let meta = elements.iter().find(|e| {
            e.local() == "meta"
                && e.attr("property").map(str::trim) == Some(property)
                && e.attr("refines").is_none()
        });
        meta.map(|e| e.text())
    };
    PROPERTIES
        .iter()
        .filter_map(|(property, values)| {
            let value = value_of(property)?;
            let value = values.iter().find(|v| **v == value.trim())?;
            Some((*property, *value))
        })
        .collect()
}

pub(super) fn common(sources: &[Source]) -> Vec<Rendition> {
    let Some((first, others)) = sources.split_first() else {
        return Vec::new();
    };
    let in_all = |r: &&Rendition| others.iter().all(|s| s.rendition.contains(r));
    first.rendition.iter().filter(in_all).copied().collect()
}

pub(super) fn of_page(own: Option<&str>, book: &[Rendition]) -> Option<String> {
    let mut properties: Vec<String> = own
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    for (property, value) in book {
        let prefix = format!("{property}-");
        if !properties.iter().any(|p| p.starts_with(&prefix)) {
            properties.push(format!("{prefix}{value}"));
        }
    }
    (!properties.is_empty()).then(|| properties.join(" "))
}
