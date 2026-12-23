# Reading time

## Terms

| Term | Meaning |
|---|---|
| Session | The time from the open of a book in the reader to its close. |
| Interval | The time between two pages of a session: from the open or the last page to the next page or the close. |
| Page | A call of `Backend::set_reading_position`. The reader calls it when it shows a new spread. In the view Scroll, the reader calls it when the column comes to rest on a new page (`docs/reading/reader.md`, "The view Scroll", "The place"). |
| Time read | The seconds of the counted intervals. They add to the time read of the book (`BookDetail::time_spent_seconds`). |
| Sample | An interval that measures the reading speed: its words read forward and its time. |
| Reading speed | Words per minute, from the samples of the library. |

## Rules

### Where the time comes from

- The module doc of `crates/ryn-reading/src/reading_time.rs` and the comment in `start_session` there give where the core measures the time, and the session that never closed.
- `open_reader` starts a session at the stored position, or at the start of the book.
- A session records time only after its first stored position. Private reading (`docs/features.md` row 21) stores no position, so it records no time. A Guest Mac reads privately. A reader that opens a book at its stored place stores no position before the first page turn, so the core cannot tell the two apart by the position: the reader opens a private reading with `open_reader_privately` or `open_comic_privately`.
- If the reader shows a book from its copy on this Mac while the other Mac cannot be reached (`docs/engine/server.md`), the core records no time. This rule also applies to a comic.
  - Reason: the queue of positions replays later in one burst, and its intervals are too short to count words.
  - The client queues the close of the reading before the first page that waits, and when the book closes.
  - So the server writes the time only up to the moment that it noticed the drop. It notices the drop within about 11 s on macOS or 15 s on Linux (`docs/engine/server.md`, "When the server cannot be reached"). A shorter drop counts as reading.
  - The pages that wait move the reading place and record no time.
- A reader that stays open through a short drop reads on, also if a chapter loaded from the copy during the drop. After the client sends the queue, its reading starts again on the server. The time after the reconnect counts, and the gap does not.
- A page turn holds its session from the read to the update. A close waits for the page turn. A page turn after the close records nothing.
- When the last connection of a paired Mac ends, the server ends every session of that Mac. It writes their time and releases the books that no other reader has open. This is also true if the network of the Mac goes away without a close. The server then notices within about 11 s on macOS or 15 s on Linux.
- When the process gives up the libraries (the switch "Readwyn server", either way), it ends every open session first and writes its time, while it still holds them. The time up to the release counts. The next page turn reads on in the process that takes the libraries (`sessions-to-continue.json`, `docs/storage.md`, "Readwyn server"), also if the reader had no page turn before the release. A private reading does not go into the file: it leaves no trace on the disk. A call that ended a session after the release would write the library next to that process.
- If the Mac connects again before the server ends the sessions, they stay open.
- If the Mac connects again later and turns a page of a book that its reader still shows, the session goes on.
  - The session goes on from the end of its counted time: the drop, or the last page if the Mac was idle longer than the idle limit before the drop.
  - A session without a page turn before the drop goes on from the open of the book: the server wrote no time of it.
  - The interval to the new page counts within the idle limit.
  - An open or a close of the book ends this continuation of the session. After a close, later pages record nothing until the book opens again.
  - After 24 hours, the session cannot go on.

### Counting

1. An interval of 5 minutes or less counts in full.
2. A longer interval counts nothing. The user was away from the book, for example with the window in the background.
3. The last interval, from the last page to the close, counts by the same rules.
4. The words of an interval are the words of the canonical text (`docs/storage.md`, "Highlight anchors") from the old position to the new one, in reading order, counted with `ryn_formats::count_words`. A move back has no words.
5. A counted interval is a sample if it has words and its speed is 50 to 1000 words per minute. A faster move is a skim, a jump through the contents, or a find. A slower move is a pause on one page.
6. `take_record` (`crates/ryn-reading/src/reading_time.rs`) gives the rounding of the time read.

### Writing

- `WRITE_EVERY_SECONDS` (`crates/ryn-reading/src/reading_time.rs`) gives when the core writes a `reading_time_recorded` record.
- Each record holds the time since the last record, so a crash loses 10 minutes at most.
- The comment of the idle limit in `turn_page` (`crates/ryn-reading/src/reading_time.rs`) gives the end of a record at a gap. Stats lays a record as one stretch from its start (`docs/reading/stats.md`, "Days"). Example: a book left open from 23:50 to 08:00 puts the time read before 23:52 on the evening, and the time read from 08:00 on the morning.
- The doc comments of `Event::ReadingTimeRecorded` and `Event::TimeSpentRecorded` (`crates/ryn-store/src/event.rs`) give the time read of a record and of a Kobo sync.

### Reading speed

- The speed of a library is `(W + 250 × 10) / (T + 10)`. `W` is the words and `T` is the minutes of every sample of the library, the open sessions included.
- 250 words per minute is the default speed. It counts as 10 minutes of reading.
- Examples: without samples, the speed is 250. Ten minutes at 350 words per minute give 300. Ten hours at 350 give 348.
- Reason: a short history moves the estimate a little, and a long history decides it. A new user sees a usual estimate, not a wild estimate from one page.

### Time left

- `Backend::reading_time_left` gives, for a position in the open book, the time to the end of the chapter, the time to the end of the book, and the speed. The reader footer shows the pages left in the chapter, not the time ("12 pages left in chapter", `docs/features.md`, "The top bar and the footer"). The chapter ends in the same way for the pages.
- The comment of the end of the chapter in `time_left` (`crates/ryn-reading/src/reading_time.rs`) gives the end of the chapter and the time. If the chapter ends with the book, the reader says "214 pages left in book", not "in chapter". A book whose table of contents has one entry shows the time of the book in this way from its start.
- The book screen shows `BookDetail::time_left_seconds`. The doc comment of `book_time_left` (`crates/ryn-api/src/reading_time.rs`) gives its time.
