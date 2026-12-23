use quick_xml::events::{BytesStart, Event};

use crate::epub::MAX_METADATA_LIST;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Manga {
    #[default]
    Unknown,
    No,
    Yes,
    YesAndRightToLeft,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ComicInfoPage {
    /// 0-based, in the natural order of the page images, before the removal of deleted pages.
    pub image: i64,
    pub kinds: Vec<String>,
    pub double: bool,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

impl ComicInfoPage {
    pub fn is(&self, kind: &str) -> bool {
        self.kinds.iter().any(|k| k.eq_ignore_ascii_case(kind))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ComicInfo {
    pub title: Option<String>,
    pub series: Option<String>,
    pub number: Option<String>,
    pub volume: Option<u32>,
    pub count: Option<u32>,
    pub summary: Option<String>,
    pub year: Option<u32>,
    pub month: Option<u32>,
    pub day: Option<u32>,
    pub writers: Vec<String>,
    pub pencillers: Vec<String>,
    pub inkers: Vec<String>,
    pub colorists: Vec<String>,
    pub letterers: Vec<String>,
    pub cover_artists: Vec<String>,
    pub editors: Vec<String>,
    pub translators: Vec<String>,
    pub publisher: Option<String>,
    pub imprint: Option<String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub web: Option<String>,
    pub gtin: Option<String>,
    pub language: Option<String>,
    pub manga: Manga,
    pub page_count: Option<u32>,
    pub pages: Vec<ComicInfoPage>,
}

impl ComicInfo {
    pub fn page(&self, image: usize) -> Option<&ComicInfoPage> {
        self.pages
            .iter()
            .find(|p| usize::try_from(p.image).ok() == Some(image))
    }
}

pub fn parse_comic_info(xml: &[u8]) -> Option<ComicInfo> {
    let text = crate::meta::decode_text_file(xml);
    let mut reader = quick_xml::Reader::from_str(&text);
    let mut info = ComicInfo::default();
    let mut depth = 0usize;
    let mut seen_root = false;
    let mut field = String::new();
    let mut value = String::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) => {
                let name = local(&start);
                match depth {
                    0 => {
                        if seen_root || !name.eq_ignore_ascii_case("ComicInfo") {
                            return None;
                        }
                        seen_root = true;
                    }
                    1 => {
                        field = name.to_ascii_lowercase();
                        value.clear();
                    }
                    // Not UI text: a name of an element of ComicInfo.xml.
                    2 if field == "pages" && name.eq_ignore_ascii_case("Page") => {
                        info.pages.extend(page(&start));
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::Empty(start) => {
                let name = local(&start);
                match depth {
                    0 => {
                        if seen_root || !name.eq_ignore_ascii_case("ComicInfo") {
                            return None;
                        }
                        seen_root = true;
                    }
                    // Not UI text: a name of an element of ComicInfo.xml.
                    2 if field == "pages" && name.eq_ignore_ascii_case("Page") => {
                        info.pages.extend(page(&start));
                    }
                    _ => {}
                }
            }
            Event::End(_) => {
                depth = depth.checked_sub(1)?;
                if depth == 1 {
                    set(&mut info, &field, value.trim());
                    field.clear();
                    value.clear();
                }
            }
            Event::Text(t) if depth >= 2 => value.push_str(&t.decode().ok()?),
            Event::CData(t) if depth >= 2 => value.push_str(&t.decode().ok()?),
            Event::GeneralRef(r) if depth >= 2 => {
                value.push_str(&ryn_parse::entities::decode(&format!(
                    "&{};",
                    r.decode().ok()?
                )));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    (seen_root && depth == 0).then_some(info)
}

fn local(start: &BytesStart) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

fn page(start: &BytesStart) -> Option<ComicInfoPage> {
    let mut page = ComicInfoPage::default();
    let mut image = None;
    for attr in start.attributes().with_checks(false).flatten() {
        let key = String::from_utf8_lossy(attr.key.local_name().as_ref()).to_ascii_lowercase();
        // `Attribute::unescape_value` of quick-xml 0.40 and later also normalizes the white space.
        let unescaped = std::str::from_utf8(&attr.value)
            .ok()
            .and_then(|value| quick_xml::escape::unescape(value).ok());
        let value = match unescaped {
            Some(v) => v.into_owned(),
            None => ryn_parse::entities::decode(&String::from_utf8_lossy(&attr.value)),
        };
        let value = value.trim();
        match key.as_str() {
            "image" => image = value.parse::<i64>().ok(),
            "type" => {
                page.kinds = value
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|k| !k.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            "doublepage" => {
                page.double = value.eq_ignore_ascii_case("true") || value == "1";
            }
            "imagewidth" => page.width = value.parse().ok(),
            "imageheight" => page.height = value.parse().ok(),
            _ => {}
        }
    }
    page.image = image?;
    Some(page)
}

fn set(info: &mut ComicInfo, field: &str, value: &str) {
    let text = || (!value.is_empty()).then(|| value.to_owned());
    let list = || split_list(value);
    let number = || {
        value
            .parse::<i64>()
            .ok()
            .and_then(|n| u32::try_from(n).ok())
    };
    match field {
        "title" => info.title = text(),
        "series" => info.series = text(),
        "number" => info.number = text(),
        "volume" => info.volume = number(),
        "count" => info.count = number(),
        "summary" => info.summary = text(),
        "year" => info.year = number(),
        "month" => info.month = number(),
        "day" => info.day = number(),
        "writer" => info.writers = list(),
        "penciller" => info.pencillers = list(),
        "inker" => info.inkers = list(),
        "colorist" => info.colorists = list(),
        "letterer" => info.letterers = list(),
        "coverartist" => info.cover_artists = list(),
        "editor" => info.editors = list(),
        "translator" => info.translators = list(),
        "publisher" => info.publisher = text(),
        "imprint" => info.imprint = text(),
        "genre" => info.genres = list(),
        "tags" => info.tags = list(),
        "web" => info.web = text(),
        "gtin" => info.gtin = text(),
        "languageiso" => info.language = text(),
        "pagecount" => info.page_count = number(),
        "manga" => {
            info.manga = match value.to_ascii_lowercase().as_str() {
                "no" => Manga::No,
                "yes" => Manga::Yes,
                "yesandrighttoleft" => Manga::YesAndRightToLeft,
                _ => Manga::Unknown,
            }
        }
        _ => {}
    }
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .take(MAX_METADATA_LIST)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[path = "info_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "info_list_limit_tests.rs"]
mod list_limit_tests;
