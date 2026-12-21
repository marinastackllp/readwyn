# The library view

## Sort by recent

The doc comment of `ryn_api::SortKey::Recent` gives the sort: the later of the date added and the last read, the reason, and the SQL.

After "Add books", the library still sorts by date added for the toast of the new books ("Sorted by date added, newest first", `docs/features.md`). The Notebook still sorts by the last read.

## Sort by author

The doc comments of `ryn_store::author_sort_key` (the key and the rules that find the last name, with the tests of `crates/ryn-store/src/author_sort_tests.rs`), `refresh_author_sort` of `crates/ryn-store/src/cache.rs` (the column and its index), and `AUTHOR_COLUMNS` of `crates/ryn-ui/src/library/grid.rs` (the columns of the list) give the rules.

The log holds no author sort value. The calibre importer takes the names of the authors, not the sort value of calibre. The key always comes from the name.

## The name of an author

The module doc of `ryn_parse::names` gives the rule of the sort form "Last, First" and when the app turns it into "First Last". The doc comment of `ryn_api::author_name::first_name_first` gives the name that "Add books", a drop, and the calibre importer store (`docs/features.md`, rows 1 and 4).

Edit details and the names of a device keep a name as it is. A library keeps the stored names of its books until the books are added again.

## The columns of the list

The module doc of `ryn_view::library::table` gives the layout of the table, and the doc comment of `ryn_view::library::table::widths` gives the widths of a table that is too narrow. The doc comments of `TableColumns`, `TableNaturals`, `TableKey`, `measure_table`, `shown_columns`, `device_column_width`, and the constants of `crates/ryn-ui/src/library/grid.rs` give the natural widths, when they are measured again, the column of the device, and the columns that go first with Larger text (`docs/ui/accessibility.md`). `ui::widest_text` measures only the `MEASURED_TEXTS` longest texts of a column.

## The Filter menu

The doc comment of `filter_menu` (`crates/ryn-ui/src/library/filter.rs`) gives the sections and when each shows. The doc comments of `LibraryState::filter_shelf_rows`, `filter_genre_rows`, `filter_tag_rows`, `filter_author_rows`, `status_tab_shows` (`crates/ryn-view/src/library/state.rs`), and of `filter_shelves` of `crates/ryn-ui/src/library/filter.rs` give the rows of each section.

`facets_for` (`crates/ryn-core/src/calls/book.rs`) also gives the genres and the tags under the other filters, as it gives the other values. The doc comments of `KnownGenres` (`crates/ryn-stats/src/lib.rs`) and of `Store::labels_version` (`crates/ryn-store/src/store.rs`) give the genres that the core keeps and the records that change the version of the labels.

## The search

The search of the library (`docs/features.md`, row 3) matches the title, the authors, and the series of a book. The module doc of `ryn_search::loose` gives the fold, the words, and the searches that share them. The doc comments of `ryn_store::cache::search_fold` (the cache keeps the folded text, so a change of the fold changes `SCHEMA_VERSION`), the condition of each word in `filter_sql` of `crates/ryn-store/src/cache.rs`, `ryn_api::search_marks` with `first_mark`, `ryn_api::matching_values`, and `ryn_view::library::search_results` give the rest. The offline search is in `docs/engine/server.md`, "When the server cannot be reached", and the search of the 3D library in `docs/library/3d.md`, "Search".

## The shelves by hand

A shelf by hand is a name on its books. It shows while a book that is not removed has it (`Cache::names`, "shelves"). Taking the last book off a shelf deletes the shelf. The boards are `LibraryFilter`, `LibraryShelfEdit`, `LibraryShelfNameTaken`, and `LibraryShelfDelete`.

The doc comments of `SmartForm::of_hand_shelf` and `SmartForm::name_taken` (`crates/ryn-view/src/smart/mod.rs`), of the calls `rename_shelf` and `remove_shelf` (`crates/ryn-api/src/calls.rs`), and of `LibraryState::apply_rename_shelf` and `apply_delete_shelf` give the sheet, the rename, and the delete. `rename_shelf_now` and `books_on_shelf` (`crates/ryn-core/src/many.rs`) give the check of the name in the core and the books that a rename and a delete change. The alert of "Delete shelf…" says that the books stay in the library and leave the shelf, on every Mac, and that this cannot be undone (`LibraryShelfDelete`).

- **Devices and reading services:** a rename and a delete are changes of the shelves of the books, as the shelf menu of each book makes them. A sync follows its direction, as for any such change (`device_sync::plan_shelves`): Readwyn → Kobo puts the books in the collection of the new name and takes them out of the old collection; Kobo → Readwyn puts the old collection back on the books as a shelf.

## Smart shelves

The module doc of `ryn_api::smart` gives what a smart shelf is. The doc comments of `ryn_store::smart_sql` and `rule_sql` (`crates/ryn-store/src/cache/smart.rs`) give the evaluator and the table of the fields, the conditions, and the values. The doc comments of `RuleState`, `SmartRules::finishing_leaves`, `ryn_api::smart::name_taken`, `Filter::smart_shelves`, and `Facets::smart_shelves` give the rest of the rules. The doc comments of `SmartForm` (`crates/ryn-view/src/smart/mod.rs`) give the sheet; its boards are `LibrarySmartShelf*`.

### The rules

`rule_time` (`crates/ryn-library-list/src/smart.rs`) and `ReadingCalls::save_smart_shelf` (`crates/ryn-api/src/calls.rs`) give the time that a date rule counts from and the limits of a save.

### Names

`check_not_smart` and `check_name` (`crates/ryn-library-list/src/smart.rs`) and `ReadingCalls::save_smart_shelf` (`crates/ryn-api/src/calls.rs`) give why a shelf by hand cannot take the name of a smart shelf, the names from a sync, and the status names.

### Where a smart shelf is

- **The counts:** `facets_for` (`crates/ryn-core/src/calls/book.rs`) and `counted_smart_shelves` (`crates/ryn-library-list/src/smart.rs`) give the counts with a filter and how long the core keeps them.
- **Not on a device or a service:** Kobo and Kindle collections and Goodreads shelves come from the shelves of a book (`device_sync::plan_shelves`), so no device gets a smart shelf. The OPDS catalogue lists only shelves by hand.

### Levels and other Macs

Reading a smart shelf works at the level of the library view: a Guest gets the list, the counts, and the filter, as it gets the status of the rows. "New smart shelf" and the pencils need the level Read, as a change of a shelf by hand does (`SaveSmartShelf`, `RemoveSmartShelf`, `PreviewSmartShelf`, `RenameShelf`, `RemoveShelf`). They also need a connection to the Mac that holds the libraries. A Guest sees neither.

A smart shelf is a record of the library, so every Mac of the library shows it. An offline Mac has no smart shelves: the rules need the cache of the server, the Filter menu has no facets without the server, and a chosen smart shelf leaves the filter. A save fails with the network error, as a shelf does (`docs/engine/server.md`, "When the server cannot be reached"), and the sheet is not reachable there.

## Group series

"Group series" is a switch of the Sort menu (`Appearance::group_series`). With the switch on, `BookQuery::group_series` makes the core turn each series with two or more matching books into one row. The row is a `BookRow` with `series_group`, and the group holds the rows of its books. The doc comment of `SeriesGroup` (`crates/ryn-api/src/series.rs`) gives what applies first, the place of a series in each sort, and the values of its row. The doc comments of `ryn_view::library::series_tile_line` and of `series_stack` (`crates/ryn-ui/src/series/page.rs`) give the tile.

- **The status tabs:** their counts, "Showing 7 of 412 books", and the search line count books, not tiles. They read the same with the switch on and off.
- **The search:** the search applies first and the grouping stays on: a search for one title shows a normal tile, and a search for an author or a series shows the stack. The results under the search field list the books, also the books of a stack. A click on a series there is the filter of that series.
- **A filter of one series:** it shows the books of the series, one by one.
- **Only books on a device, Available offline:** these two filters apply to the rows in the UI, so the list then shows each book.
- **The selection:** Cmd+click on a series selects its matching books, and again takes them out. Shift+click and Cmd+A select them too.

## The size of a series

`SeriesGroup::size` (`crates/ryn-api/src/series.rs`) gives the size.

## The page of a series

`series_page` gives the page. The doc comments of `SeriesPage`, `SeriesPlace`, and `SeriesNext` (`crates/ryn-api/src/series.rs`) give the books of the page, its authors, its places in the order of the numbers, and the book of its button. The doc comment of `SeriesRequest` (`crates/ryn-view/src/series/state.rs`) gives the loads. A click on a book opens its book screen, and its back button goes back to the page. The back button of the page goes to the library, at the same scroll position.

The line under the title is `ryn_view::library::series_page_line`. The button names the step and the title of its book, for example "Continue Doctor Thorne" or "Read The Warden again". A book that the reader cannot open shows its book screen.

## Other Macs

- A paired Mac gets the same rows and the same page from the other Mac. The covers come as for each list.
- `SeriesGroup` (`crates/ryn-api/src/series.rs`) gives the rows and the size of an offline Mac.
- A Guest Mac gets the rows and the page without reading values: no count of books read, no mark, no bar, and the button starts the first book (`SeriesPage::without_reading`).

## Speed

`crates/ryn-core/tests/checks/library_filter.rs`, `the_queries_of_a_library_of_60000_books` (ignored; a release build), measures the core on 60,000 books, 12,000 series, and 2,000 tags, without covers, and prints the time of each query: the lists, the facets, the counts of the sheet, and the smart shelves.

Each count of the sheet and each query of a smart shelf evaluates the rules over 60,000 books in one pass. A count of the sheet is a count and the six books of the panel. The first facets with smart shelves after a change of the library count the six shelves in one pass.
