//! The `VolumeIndex` of a heading row counts the entries of the contents, and the `VolumeIndex` of
//! a chapter row counts the files of the spine: never compare the two.

use std::collections::BTreeMap;

use crate::kepub;

/// The `ContentID` of a heading row is `<chapter ID>-<depth>` or `<chapter ID>#<anchor>-<depth>`.
/// Gives the chapter ID, and whether there is an anchor.
pub(crate) fn target<'a>(volume_id: &str, heading_id: &'a str) -> Option<(&'a str, bool)> {
    let (target, depth) = heading_id.rsplit_once('-')?;
    if depth.is_empty() || !depth.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let file = kepub::without_anchor(volume_id, target);
    Some((file, file.len() < target.len()))
}

struct Last {
    contents_index: i64,
    title: String,
    at_anchor: bool,
}

#[derive(Default)]
pub(crate) struct Headings {
    by_spine_index: BTreeMap<i64, Last>,
}

impl Headings {
    pub(crate) fn add(
        &mut self,
        spine_index: i64,
        contents_index: i64,
        title: String,
        at_anchor: bool,
    ) {
        let last = self
            .by_spine_index
            .entry(spine_index)
            .or_insert_with(|| Last {
                contents_index,
                title: String::new(),
                at_anchor: false,
            });
        last.at_anchor |= at_anchor;
        if contents_index >= last.contents_index {
            last.contents_index = contents_index;
            last.title = title;
        }
    }

    /// `None` if a heading of the same file has an anchor: the database does not tell whether a
    /// highlight is before or after it.
    pub(crate) fn title(&self, spine_index: i64) -> Option<&str> {
        let (file, last) = self.by_spine_index.range(..=spine_index).next_back()?;
        (*file < spine_index || !last.at_anchor).then_some(last.title.as_str())
    }
}
