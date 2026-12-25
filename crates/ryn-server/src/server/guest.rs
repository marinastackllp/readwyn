use super::*;
use ryn_api::{Facets, Filter, GuestSees, LibraryId, NotebookCounts, SmartShelf};

impl Server {
    pub fn set_guest_sees(self: &Arc<Self>, sees: GuestSees) -> ApiResult<()> {
        self.set_config(&["guest_sees"], |config| config.guest_sees = sees)?;
        self.changed();
        Ok(())
    }

    pub(super) fn sees_of(&self, level: Level) -> GuestSees {
        if level.can_save() {
            GuestSees::ALL
        } else {
            self.config().guest_sees
        }
    }

    /// `None`: the answer holds no reading data of the owner. A call of the level Guest whose
    /// answer holds some needs its arm here.
    pub(super) fn answer_guest(&self, call: &Call) -> Option<Answer> {
        let sees = self.config().guest_sees;
        let core = &self.core;
        Some(match call {
            Call::ListBooks { library, query } => reply(
                self.smart_shelves_of(library, &query.filter)
                    .and_then(|shelves| match sees.query(query, &shelves) {
                        Some(query) => core.list_books(library, &query),
                        None => Ok(Vec::new()),
                    })
                    .map(|mut rows| {
                        rows.iter_mut().for_each(|row| sees.row(row));
                        rows
                    }),
            ),
            Call::Facets { library } => reply(core.facets(library).map(|f| sees.facets(f))),
            Call::FacetsFor { library, filter } => reply(
                self.smart_shelves_of(library, filter)
                    .and_then(|shelves| match sees.filter(filter, &shelves) {
                        Some(filter) => core.facets_for(library, &filter),
                        None => Ok(Facets::default()),
                    })
                    .map(|facets| sees.facets(facets)),
            ),
            Call::Book { library, book } => {
                reply(core.book(library, *book).map(|detail| sees.detail(detail)))
            }
            Call::SeriesPage { library, series } => reply(
                core.series_page(library, series)
                    .map(|page| sees.series_page(page)),
            ),
            Call::Library3dBooks { library } => {
                reply(core.library_3d_books(library).map(|books| {
                    let books = books.into_iter().map(|book| sees.library_3d_book(book));
                    books.collect::<Vec<_>>()
                }))
            }
            Call::ReaderBook { library, book } => reply(
                core.reader_book(library, *book)
                    .map(|book| sees.reader_book(book)),
            ),
            Call::ComicBook { library, book } => reply(
                core.comic_book(library, *book)
                    .map(|book| sees.comic_book(book)),
            ),
            Call::ReaderChapter {
                library,
                book,
                index,
            } => reply(
                core.reader_chapter(library, *book, *index)
                    .map(|mut chapter| {
                        chapter.highlights.clear();
                        chapter
                    }),
            ),
            Call::SearchHighlights { .. } => ok(Vec::<ryn_api::HighlightHits>::new()),
            Call::NotebookCounts { library } => {
                reply(core.notebook_counts(library).map(|counts| NotebookCounts {
                    words: counts.words,
                    ..NotebookCounts::default()
                }))
            }
            _ => return None,
        })
    }

    fn smart_shelves_of(&self, library: &LibraryId, filter: &Filter) -> ApiResult<Vec<SmartShelf>> {
        if filter.smart_shelves.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.core.facets(library)?.smart_shelves)
    }
}
