//! The Atom documents of the catalogue: OPDS 1.2 navigation and acquisition feeds
//! (https://specs.opds.io/opds-1.2), and the OpenSearch description of the search.

use ryn_api::Timestamp;
use ryn_parse::escape;

pub const NAVIGATION: &str = "application/atom+xml;profile=opds-catalog;kind=navigation";
pub const ACQUISITION: &str = "application/atom+xml;profile=opds-catalog;kind=acquisition";
pub const OPENSEARCH: &str = "application/opensearchdescription+xml";

pub const REL_ACQUISITION: &str = "http://opds-spec.org/acquisition";
pub const REL_IMAGE: &str = "http://opds-spec.org/image";
pub const REL_THUMBNAIL: &str = "http://opds-spec.org/image/thumbnail";
pub const REL_NEW: &str = "http://opds-spec.org/sort/new";

/// The time as RFC 3339, as Atom asks: `2026-10-22T08:15:00Z`.
pub fn date(time: Timestamp) -> String {
    let t = time.to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

#[derive(Debug, Clone)]
pub struct Link {
    pub rel: String,
    pub href: String,
    pub kind: String,
    pub title: Option<String>,
    pub length: Option<u64>,
}

impl Link {
    pub fn new(rel: &str, href: &str, kind: &str) -> Link {
        Link {
            rel: rel.to_owned(),
            href: href.to_owned(),
            kind: kind.to_owned(),
            title: None,
            length: None,
        }
    }

    pub fn titled(mut self, title: &str) -> Link {
        self.title = Some(title.to_owned());
        self
    }

    pub fn xml(&self) -> String {
        let mut out = format!(
            "<link rel=\"{}\" href=\"{}\" type=\"{}\"",
            escape::xml(&self.rel),
            escape::xml(&self.href),
            escape::xml(&self.kind)
        );
        if let Some(title) = &self.title {
            out.push_str(&format!(" title=\"{}\"", escape::xml(title)));
        }
        if let Some(length) = self.length {
            out.push_str(&format!(" length=\"{length}\""));
        }
        out.push_str("/>");
        out
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Paging {
    pub total: u32,
    pub per_page: u32,
    /// The page, from 1.
    pub page: u32,
}

impl Paging {
    pub fn last(self) -> u32 {
        self.total.div_ceil(self.per_page).max(1)
    }

    /// The place of the first item of the page, from 0. A page far after the end gives
    /// the largest number, not an overflow.
    pub fn offset(self) -> u32 {
        self.page.saturating_sub(1).saturating_mul(self.per_page)
    }

    /// The place of the first item of the page, from 1, as `opensearch:startIndex` has it.
    pub fn xml_index(self) -> u32 {
        self.offset().saturating_add(1)
    }
}

pub struct Feed {
    pub id: String,
    pub title: String,
    pub updated: Timestamp,
    /// [`NAVIGATION`] or [`ACQUISITION`].
    pub kind: &'static str,
    /// The path of the feed, without the page.
    pub path: String,
    /// The start of the catalogue: the root.
    pub start: String,
    /// The name of the server's Mac: the author of the feed.
    pub author: String,
    pub links: Vec<Link>,
    pub paging: Option<Paging>,
    /// The entries, each as XML.
    pub entries: Vec<String>,
}

impl Feed {
    fn page_href(&self, page: u32) -> String {
        let join = if self.path.contains('?') { '&' } else { '?' };
        if page <= 1 {
            self.path.clone()
        } else {
            format!("{}{join}page={page}", self.path)
        }
    }

    pub fn xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        out.push_str(
            "<feed xmlns=\"http://www.w3.org/2005/Atom\" xmlns:dc=\"http://purl.org/dc/terms/\" \
             xmlns:opds=\"http://opds-spec.org/2010/catalog\" \
             xmlns:opensearch=\"http://a9.com/-/spec/opensearch/1.1/\">\n",
        );
        out.push_str(&format!("<id>{}</id>\n", escape::xml(&self.id)));
        out.push_str(&format!("<title>{}</title>\n", escape::xml(&self.title)));
        out.push_str(&format!("<updated>{}</updated>\n", date(self.updated)));
        out.push_str(&format!(
            "<author><name>{}</name></author>\n",
            escape::xml(&self.author)
        ));
        let page = self.paging.map_or(1, |p| p.page);
        out.push_str(&Link::new("self", &self.page_href(page), self.kind).xml());
        out.push('\n');
        out.push_str(&Link::new("start", &self.start, NAVIGATION).xml());
        out.push('\n');
        for link in &self.links {
            out.push_str(&link.xml());
            out.push('\n');
        }
        if let Some(paging) = self.paging {
            let last = paging.last();
            let mut pages = vec![("first", 1), ("last", last)];
            if paging.page > 1 {
                pages.push(("previous", paging.page - 1));
            }
            if paging.page < last {
                pages.push(("next", paging.page + 1));
            }
            for (rel, page) in pages {
                out.push_str(&Link::new(rel, &self.page_href(page), self.kind).xml());
                out.push('\n');
            }
            out.push_str(&format!(
                "<opensearch:totalResults>{}</opensearch:totalResults>\n\
                 <opensearch:itemsPerPage>{}</opensearch:itemsPerPage>\n\
                 <opensearch:startIndex>{}</opensearch:startIndex>\n",
                paging.total,
                paging.per_page,
                paging.xml_index()
            ));
        }
        for entry in &self.entries {
            out.push_str(entry);
            out.push('\n');
        }
        out.push_str("</feed>\n");
        out
    }
}

pub fn navigation_entry(
    id: &str,
    title: &str,
    updated: Timestamp,
    link: Link,
    content: &str,
) -> String {
    format!(
        "<entry><title>{}</title><id>{}</id><updated>{}</updated>{}<content type=\"text\">{}</content></entry>",
        escape::xml(title),
        escape::xml(id),
        date(updated),
        link.xml(),
        escape::xml(content)
    )
}

/// The OpenSearch description of the search of one library. `template` has
/// `{searchTerms}` where the words go.
pub fn opensearch(name: &str, description: &str, template: &str) -> String {
    // OpenSearch allows at most 16 characters in ShortName.
    let short: String = name.chars().take(16).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <OpenSearchDescription xmlns=\"http://a9.com/-/spec/opensearch/1.1/\">\n\
         <ShortName>{}</ShortName>\n<Description>{}</Description>\n\
         <InputEncoding>UTF-8</InputEncoding>\n<OutputEncoding>UTF-8</OutputEncoding>\n\
         <Url type=\"{ACQUISITION}\" template=\"{}\"/>\n</OpenSearchDescription>\n",
        escape::xml(&short),
        escape::xml(description),
        escape::xml(template)
    )
}

#[cfg(test)]
#[path = "feed_tests.rs"]
mod tests;
