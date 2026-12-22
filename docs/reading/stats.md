# Reading stats and year in review

## Data

The doc comments of `Facts`, `FactBook`, `FactSession`, `FactRead`, `FactHighlight`, and `FactWord` (`crates/ryn-stats/src/figures.rs`), and of `count_facts` (`crates/ryn-stats/src/lib.rs`), give the records that the figures count, the time without a date, and the books that count nothing.

The settings file of this Mac holds, for each library, the years whose card of the library the user closed (`year_review_closed_by_library`).

## Days

- The module doc of `crates/ryn-host/src/zone.rs`, and the doc comments of `zone` and `read_day` there, give the start of a day, the time zone of the days, and the day of a read. `StatsQuery::zone` (`crates/ryn-api/src/stats.rs`) gives the time zone that a client sends.
- The doc comment of `pieces` (`crates/ryn-stats/src/figures.rs`) gives the split of a record of time read at midnight, at each hour, and at each change of the clock.
- The other screens give the same day as Stats. The rule is `Timestamp::local_day` (`crates/ryn-api/src/time_fmt.rs`).
- `StatsRange::Week` (`crates/ryn-api/src/stats.rs`) runs from Monday to Sunday.

## Ranges

- The doc comments of `span` (`crates/ryn-stats/src/figures.rs`), of `ReadingStats::first`, `ReadingStats::previous`, and `ReadingStats::bars` (`crates/ryn-api/src/stats.rs`), and of `ALL_TIME_PLACES` (`crates/ryn-view/src/stats/mod.rs`) give the days and the bars of each range, and the ranges of Previous and Next.
- The doc comments of `StatsState::today_shows` and `StatsState::choose_range` (`crates/ryn-view/src/stats/mod.rs`) give "Today" and the day that a new range holds. `ViewState::stats_scope_shows` (`crates/ryn-view/src/stats/nav.rs`) gives the scope.

## Figures

The texts of the figures are the messages `stats-*` of `locales/en/stats.ftl`.

The doc comments of the fields of `ReadingStats` (`crates/ryn-api/src/stats.rs`), of `Tallies::add` and the comments of `figures` (`crates/ryn-stats/src/figures.rs`), of `figures`, `average`, `undated_note`, `empty_chart_text`, and `reader_label_shows` (`crates/ryn-view/src/stats/mod.rs`), and of `chart` (`crates/ryn-ui/src/stats/screen.rs`) give what each figure counts and the lines under the figures.

The pane of the books finished shows two rows of covers at most, and at most 14, the latest first. A narrow window or Larger text gives fewer columns, so fewer covers. If the range has more finished books than the pane shows, "All finished books" opens the library on the Read tab, with the finished books of every range.

A click on a book opens its book screen in its library. A click on an author, a genre, or a series opens the library with that filter only. A genre is the filter of the Genre section of the Filter menu (`docs/library/view.md`, "The Filter menu").

## Levels

`StatsCalls` (`crates/ryn-api/src/calls.rs`) gives the level of the figures and of the cards, and the comment in `year_review_of` (`crates/ryn-stats/src/lib.rs`) gives the review of a year without reading. A Guest Mac has no Stats in the sidebar and no card in the library.

## Speed

- The target is 100 ms for each count, also in a library of 60,000 books. The doc comments of the tests `a_library_of_60000_books_counts_each_range_in_less_than_100_ms` (`crates/ryn-core/src/hosts/stats_speed_tests.rs`) and `a_large_library_counts_each_range_fast` (`crates/ryn-stats/src/figures_speed_tests.rs`), and of `ryn_test_rules::cpu::spent` (`tools/test-rules/src/cpu.rs`), give the libraries of the tests and the time that they measure.
- The doc comments of `KnownFacts`, `scope_facts`, and `recount_kept_facts` (`crates/ryn-stats/src/lib.rs`), and of `Cache::stats_books` and `WITH_DATA` (`crates/ryn-store/src/cache/reading_stats.rs`), give the facts that the core keeps, the reads of the store, and the count after the reader closes.
- `StatsState::kept`, `KEPT_COUNTS`, and `StatsState::load_request` (`crates/ryn-view/src/stats/mod.rs`) give the figures that Stats keeps in this session. The figures of another Mac are not kept across a change of Mac.
- The doc comments of `Named`, `KEPT_FROM`, and `KNOWN_CHANGES` (`crates/ryn-host/src/zone.rs`) give the offsets of a named time zone on each system.

The perf run (`docs/engine/performance.md`) measures "Rail: Stats" to the first frame with figures, and "Rail: Stats (new count)" to the first frame with the new count, from the same input. Each visit of Stats in the run comes after a visit of the reader, which records time read.

## Year in review

### The years

- The doc comments of `has_review` and `StatsQuery::years_of` (`crates/ryn-api/src/stats.rs`), `review_years` (`crates/ryn-stats/src/figures.rs`), and `StoryRequest::new` (`crates/ryn-view/src/stats/mod.rs`) give the years with a review, the list of the years, and the library of a story.
- The doc comments of `StoryRequest::seq` (`crates/ryn-view/src/stats/mod.rs`), `REVIEW_CARD_CHECK` (`crates/ryn-ui/src/window/mod.rs`), `year_review_row` (`crates/ryn-ui/src/window/sidebar.rs`), `ReviewTeaser::covers` (`crates/ryn-api/src/stats.rs`), and the module doc of `crates/ryn-ui/src/window/cover_stack.rs` give the cards of a story, the asks of the card, and the row of the sidebar.
- The doc comments of `season` (`crates/ryn-stats/src/review.rs`), `Backend::year_review_card`, `Backend::close_year_review_card` (`crates/ryn-api/src/calls.rs`), `ReviewTeaser` (`crates/ryn-api/src/stats.rs`), and `StatsState::shown_card` and `StatsState::season_card` (`crates/ryn-view/src/stats/mod.rs`), and the comment in `ViewState::select_library` (`crates/ryn-view/src/state.rs`), give the season of the card "Your 2026 in books", its library, its close, and the row of the sidebar.
- The rail of Larger text (`LibraryLarger175.dc.html`) has no row. The card of the library and Stats give the year there.
- The season of the card and its closed years belong to this Mac, also while the app shows the libraries of another Mac. In that case, the figures of the card come from the server of the other Mac.

### The time of the story

- The doc comments of `Estimate` and `estimate` (`crates/ryn-stats/src/figures.rs`) and of `ryn_api::reading_time::average_reader_seconds` give the time of the story, the reason for it, the time of each book, and the cards that use it.
- The copy says that the time is for an average reader (`stats-*-average` of `locales/en/stats.ftl`).
- `ryn_view::stats::story_time` gives the one rule of the time that every card of the story and the card of the library show.
- The comment in `card_text` (`crates/ryn-view/src/stats/mod.rs`) and the doc comment of `GenreBar::value` (`crates/ryn-view/src/stats/card.rs`) give the lines of the top genre without a finished book or without time.
- The doc comment of `WHEN_MIN_SECONDS` and the module doc of `crates/ryn-stats/src/review.rs` give the card "When you read", and why the time of the story differs from the time read of Stats.
- `ryn_api::stats::teaser_of` gives the card of the library from the summary card of the story. The comment in `Client::year_review_card` (`crates/ryn-client/src/client.rs`) gives the card of another Mac.

### The cards

The module doc of `crates/ryn-stats/src/review.rs` gives the figures of the cards and the cards without data.

The module doc of `crates/ryn-view/src/stats/story_cards.rs` gives the 20 cards of a full year, their order, when each shows, and the cards of a thin year. The doc comments of `YearReview` and `ReviewCard` (`crates/ryn-api/src/stats.rs`) give the rule of a new card and of a new field.

The lines of each framing card are in `ryn_view::stats::framing_lines`, with the messages `stats-framing-*` of `locales/en/stats.ftl`. `LineLook` (`crates/ryn-view/src/stats/story_cards.rs`) gives the look of each line. `ryn_text::writes_italics` gives the rule of italics: in Tamil, Japanese, Chinese, and Korean an emphasis line stays upright.

- `line_alpha` (`crates/ryn-view/src/stats/story_cards.rs`) gives the fades of the lines of a framing card.

The cards of figures and of memory: the doc comments of the variants of `ReviewCard` and of `ReviewAuthors` (`crates/ryn-api/src/stats.rs`), of `review` and its comments (`crates/ryn-stats/src/review.rs`), of `card_text`, `on_accent`, and `summary_figures` (`crates/ryn-view/src/stats/mod.rs`), of `STREAK_ROW` (`crates/ryn-view/src/stats/card.rs`), and of `quote_size` (`crates/ryn-ui/src/stats/story.rs`) give when each card shows and what it shows.

- No card cuts a name or a figure: a text that does not fit its line wraps at a word. The headline of the top genre card (44 px) and the names of its bars wrap the same way: the longest genre names ("Comics & graphic novels") fit in two lines of the headline.
- The cards alternate: the first on the accent, the second on the panel, and so on. The summary is always on the panel, as the image that it saves, and "Words that stayed with you" is always on the accent. The cards use the covers of the books and the accent of the user.
- Right, Down, a click on the card, and the turn buttons go to the next card. Left and Up go back. Space and P pause and play the story. Escape and the close button close the story.
- The story plays by itself ("The story plays"). P pauses and plays it, and M mutes the music.
- The last card has "Copy image" and "Save as image…" side by side under the card, on macOS, Linux, and Windows (`YearReviewSummary.dc.html`).
- "Copy image" puts the PNG of the summary card on the clipboard of the system, and a toast confirms it.
- "Save as image…" opens the save panel of the system with the name of `stats-image-name`. The panel opens in the pictures folder: on Linux the folder `XDG_PICTURES_DIR` of `user-dirs.dirs` first, then the folder Pictures of the home folder, then the home folder. A toast confirms the save.
- The card is 640 px high in a window of 800 px or more. A lower window makes the card 160 px lower than the window, and 480 px at least, so that the two buttons and the line of keys stay inside the window (`YearReviewSummaryLow.dc.html`). A card whose words need more room grows, and the part under the toolbar scrolls.

### The shelf

The card "Breather and shelf" goes back through the covers of the year.

- The doc comments of `SHELF_STEP`, `BREATH_TIME`, `ShelfBook`, and `shelf_month_shown` (`crates/ryn-view/src/stats/story_cards.rs`) give the breather, the glide, the names of the months, and the shelf with less motion.
- The doc comments of `shelf_months` (`crates/ryn-stats/src/review.rs`) and `ShelfMonth` (`crates/ryn-api/src/stats.rs`) give the books of a month of the shelf and the count of the others. A year of 120 books makes a shelf of about 3 minutes, and the owner accepts this.

### The grid of the summary

- The doc comments of `ryn_api::stats::SUMMARY_COVERS`, of `summary_grid`, `cover_grid`, `shaped_grid`, and `CoverGrid` (`crates/ryn-view/src/stats/card.rs`), and of `GridPlace` (`crates/ryn-ui/src/stats/story.rs`) give the covers, the shape, the size, and the place of the grid. The doc comment of `summary_covers` (`crates/ryn-ui/src/stats/story.rs`) gives the room. The tests of `crates/ryn-view/src/stats/card_summary_grid_tests.rs` give the rows and the cover width of each count.
- The room of the covers, which gives the size of the covers, is the space between the figures and the mark, less the gap of 14 px over the covers and the gap of 14 px under them. The place of the grid in the room does not change the size of the covers. The room is known only after the layout (`grid_covers` of `crates/ryn-ui/src/stats/story.rs`).
- The boards of the summary (`YearReviewSummary.dc.html`, `YearReviewSummaryLow.dc.html`, `LinuxYearReviewSummary.dc.html`) show an earlier grid of rows of 9 at the bottom of the room, and the owner decided that the boards do not change. Compare a capture (`crates/ryn-ui/tests/capture/stats.rs`) with this section, not with its board.

### The grid of a card

- The doc comments of `ryn_api::stats::CARD_GRID_COVERS`, of `card_grid` and `card_visual` (`crates/ryn-view/src/stats/card.rs`), and of `GridPlace` (`crates/ryn-ui/src/stats/story.rs`) give the covers and the grid of the card of the top author and of the card of the highest rated books. The tests of `crates/ryn-view/src/stats/card_grid_tests.rs` give the room, the rows, and the cover width of each count.
- The boards show an earlier grid of rows of 6, and the owner decided that the boards do not change.

### The pictures of the covers

- `ui::scaled_cover` (`crates/ryn-ui/src/ui/cover.rs`, `crates/ryn-ui/src/picture.rs`) gives the pictures of the covers of the story.

### The image

- The module doc of `crates/ryn-ui/src/stats/review_image.rs` gives the image, its painter on each system, its reference test, its covers, and its figures.
- The clipboard: GPUI puts an image on the clipboard on macOS and Windows. On Linux, the patch "An image on the clipboard of Linux" of `vendor/gpui/READWYN.md` offers the PNG on X11 and Wayland. On Windows, the patch also puts a bitmap (`CF_DIB`) on the clipboard, on white, for the apps that paste only a bitmap.

### The story plays

The story plays by itself, as the stories of Instagram, with music.

- The doc comments of `StoryState` and `StoryPlay` (`crates/ryn-view/src/stats/mod.rs`), and of `card_time` and `CARD_TIME` (`crates/ryn-view/src/stats/story_cards.rs`), give the time of each card, the bar, the stop on the last card, and the music on it. The module doc of `crates/ryn-view/src/stats/story_cards.rs` gives the fades and the glide that follow the clock of the card.
- Each card has the controls at its top right (`.ctl` of `YearReview.dc.html`; paused and muted: `YearReviewPaused.dc.html`): the button Pause and Play (P), and right of it the music pill. Pause and Play stop and start the clock and the music.
- The music pill is 28 px high and round at the ends, with a fill of the ink of the card at 16 %. Closed (36 px), it shows four small bars that move while the music plays, and lie flat when the music is paused, or with less motion. With the music muted, the closed pill shows the icon of the sound off in place of the bars, and the icon fades into the flat bars as the pill opens. If the pointer is on the pill, it opens to the left in 0.25 s, eased in and out, on each frame of the display (at once with less motion), to the width of its open content: the bars, the title and the artist of the song in the ink of the card with the title in bold, and the button of mute (M). A screen reader hears the pill as `stats-story-song-spoken`.
- The last card has only the music pill: the story has stopped, but the music plays on. The buttons of the image are under the card.
- The buttons are Tab stops between "Previous card" and "Next card", with their names and their keys for a screen reader. Space and Return press the focused button. Space with the focus on the story pauses and plays it, as P does. The description of the story says that it plays by itself and names Space, P, and M. So a screen-reader user can stop the autoplay (WCAG 2.2.2).
- `HOLD_TIME` (`crates/ryn-view/src/stats/mod.rs`) gives the hold. A press that ends outside the card only lets go. `Appearance::story_muted` (`crates/ryn-api/src/appearance.rs`) keeps the mute.

The parts of the work:

- `StoryPlay` (`crates/ryn-view/src/stats/mod.rs`), `TICK` and `LibraryWindow::stop_story_clock` (`crates/ryn-ui/src/stats/story.rs`), and the module doc of `crates/ryn-ui/src/stats/music.rs` give the clock, the captures, the track, and its decoder. The captures draw each card at a set moment (`StoryMoment` of `crates/ryn-ui/tests/capture/stats.rs`).
- The pill opens with the clock of `ryn-ui` (`StoryDesk::pill_open`), not with `StoryPlay::shown`: it opens also when the story is paused and on the last card. The bars move with the time that the music played (`StoryDesk::music_time`), so a capture with the clock stopped draws them the same each time.
