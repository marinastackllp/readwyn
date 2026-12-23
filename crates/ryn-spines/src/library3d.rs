use std::collections::{HashMap, HashSet};

use ryn_api::{ApiResult, Library3dBook, LibraryId, Rgb};
use ryn_library3d::{Classifier, surname};

use crate::{SpinesHost, colors, covers, store_error, with_store};

pub fn books(host: &dyn SpinesHost, library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
    let (rows, blobs) = with_store(host, library, |store| {
        let rows = store.cache().library_3d_rows().map_err(store_error)?;
        Ok((rows, store.blobs().clone()))
    })?;
    let mut seen = HashSet::new();
    let missing: Vec<(String, std::path::PathBuf)> = rows
        .iter()
        .filter(|row| row.cover_color.is_none())
        .filter_map(|row| row.cover.as_ref())
        .filter(|cover| seen.insert(cover.file_name()))
        .map(|cover| (cover.file_name(), blobs.path(cover)))
        .collect();
    let sampled = colors::spine_colors(&host.paths().cover_thumbs(library, covers::GRID), &missing);
    if !sampled.is_empty() {
        with_store(host, library, |store| {
            store
                .cache()
                .set_cover_colors(&sampled)
                .map_err(store_error)
        })?;
    }
    let sampled: HashMap<String, Option<Rgb>> = sampled.into_iter().collect();
    let mut classifier = Classifier::new();
    Ok(rows
        .into_iter()
        .map(|row| {
            let cover_color = match (&row.cover, row.cover_color) {
                (None, _) => None,
                (Some(_), Some(known)) => known,
                (Some(cover), None) => sampled.get(&cover.file_name()).copied().flatten(),
            };
            let spine_ratio = row
                .spine
                .as_ref()
                .and(row.spine_size)
                .map(|(width, height)| width as f32 / height as f32);
            Library3dBook {
                language: row.language,
                spine_ratio,
                id: row.id,
                surname: row
                    .authors
                    .first()
                    .filter(|a| !ryn_store::is_unknown_author(a))
                    .map(|a| surname(a))
                    .unwrap_or_default(),
                year: row.pubdate.as_deref().and_then(year),
                pages: row
                    .page_count
                    .or_else(|| row.word_count.map(ryn_formats::estimate_pages)),
                genre: classifier.primary(row.section_chosen, &row.genres, &row.tags),
                genre_chosen: row.section_chosen.is_some(),
                has_cover: row.cover.is_some(),
                cover_color,
                readable: row.readable,
                status: row.status,
                percent_read: row.percent_read,
                title: row.title,
                authors: row.authors,
                series: row.series,
            }
        })
        .collect())
}

fn year(pubdate: &str) -> Option<i32> {
    pubdate.get(..4)?.parse().ok()
}

#[cfg(test)]
#[path = "library3d_tests.rs"]
mod tests;
