//! The `VolumeIndex` of a heading row counts the entries of the contents, and the `VolumeIndex` of
//! a chapter row counts the files of the spine: never compare the two.

use std::collections::BTreeMap;
use std::sync::Arc;

use ryn_device::{FileHeading, FileHeadings};

use crate::kepub;

/// The `ContentID` of a heading row is `<chapter ID>-<depth>` or `<chapter ID>#<anchor>-<depth>`.
/// Gives the chapter ID and the anchor.
pub(crate) fn target<'a>(
    volume_id: &str,
    heading_id: &'a str,
) -> Option<(&'a str, Option<&'a str>)> {
    let (target, depth) = heading_id.rsplit_once('-')?;
    if depth.is_empty() || !depth.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let file = kepub::without_anchor(volume_id, target);
    let anchor = target.get(file.len()..)?.strip_prefix('#');
    Some((file, anchor))
}

/// The rows of one book: the index of a chapter file in the spine, then the headings of the file
/// with their index in the contents.
#[derive(Default)]
pub(crate) struct Headings(BTreeMap<i64, Vec<(i64, FileHeading)>>);

impl Headings {
    pub(crate) fn add(&mut self, spine_index: i64, contents_index: i64, heading: FileHeading) {
        let of_file = self.0.entry(spine_index).or_default();
        of_file.push((contents_index, heading));
    }

    pub(crate) fn titles(self) -> Titles {
        let mut titles = BTreeMap::new();
        let mut before: Option<String> = None;
        for (spine_index, mut of_file) in self.0 {
            of_file.sort_by_key(|(contents_index, _)| *contents_index);
            let headings: Vec<FileHeading> = of_file.into_iter().map(|(_, h)| h).collect();
            let last = headings.last().map(|h| h.title.clone());
            let at_anchor = headings.iter().any(|h| h.anchor.is_some());
            let file = at_anchor.then(|| Arc::new(FileHeadings { before, headings }));
            before = last.clone();
            titles.insert(spine_index, (last, file));
        }
        Titles(titles)
    }
}

/// For each file with a heading: its last title, and its headings if one is at an anchor.
pub(crate) struct Titles(BTreeMap<i64, (Option<String>, Option<Arc<FileHeadings>>)>);

impl Titles {
    /// Gives the title, or the headings that need the place of the highlight in the file.
    pub(crate) fn of_file(&self, spine_index: i64) -> (Option<String>, Option<Arc<FileHeadings>>) {
        match self.0.range(..=spine_index).next_back() {
            Some((file, (_, Some(headings)))) if *file == spine_index => {
                (None, Some(Arc::clone(headings)))
            }
            Some((_, (last, _))) => (last.clone(), None),
            None => (None, None),
        }
    }
}
