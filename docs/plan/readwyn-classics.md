# Plan: the page "Readwyn Classics" in the app

The user can get books inside Readwyn. The page "Readwyn Classics" shows the books of a source. The user selects one book, several books, or all books. Readwyn downloads them and adds them to the library.

The first source is "Readwyn Classics", the free editions of Readwyn. Its list starts with no book. A book appears in the app when Readwyn publishes it on the server, without a new version of the app.

The owner allowed this feature on 2026-12-27 as an exception to the lock of the features before the beta.

## Questions for the owner

Open questions: none

## Terms

- A **source** is an organization that offers books, for example Readwyn Classics. The app holds the table of its sources.
- The **book list** of a source is the file on the server that names each published book.
- An **entry** is one book of a book list.
- The **queue** holds the books that the user asked for and that are not in the library yet.

## Decisions

- The page has the name "Readwyn Classics" (the owner, 2026-12-27). "Free books" sounds cheap. The UI never uses "free" as a name or a headline: one quiet line on the page says that the books are free.
- The name of the page comes from the row of its source. The code uses the general name `book_sources`. If a second source joins, the owner chooses a new name for the page.
- The feature is general. Only the table of sources and the reader of a book list know a source. A later source, for example a partner with many books, adds one row and, if its list has another format, one reader. This plan adds no second source.
- "Readwyn Classics" gets no special rule in the library. A downloaded book is an ordinary book.
- The app does not search the library for the same work from another place. If the user downloads a book, Readwyn adds it as a new book.
- An entry shows "Read" instead of "Download" only if the library has that exact file (the same SHA-256). Without this, the user cannot see what a large download already brought.
- There is no limit on the number of books of one download.
- A corrected book replaces the old entry in the book list. A copy in a library does not change.
- If an entry leaves the book list, each copy in a library stays.
- The app contacts a source only after the user opens the page, or while the queue has a book.

## Not part of this plan

- The publication of any book. A book needs the word of the owner first.
- A page for downloads on readwyn.com.
- Another source, a search over sources, an account, and a payment.
- An automatic update of a downloaded book.

## The files on the server

The host is `downloads.readwyn.com` (the R2 bucket `readwyn-downloads`).

| Address | Content | Cache |
|---|---|---|
| `/book-lists/readwyn-classics.json` | The book list | 5 minutes |
| `/books/<sha256>` | The EPUB file of an entry | 1 year |
| `/books/<sha256>` | The cover of an entry, a JPEG with a width of 480 px | 1 year |

- The book list has a version number and the entries. An entry has these fields: `id`, `title`, `subtitle`, `authors`, `translators`, `year`, `language`, `description`, `genres`, `words`, `added`, and the `sha256` and the `size` of the EPUB file and of the cover.
- An entry holds no address. The app makes the address from the row of the source and the SHA-256, so a book list cannot send the app to another host.
- If the app does not know a field, it ignores the field. If one entry is not valid, the app leaves out that entry and shows the others.

## The steps

### 1. The boards

Draw the boards in `design/quire/` before the code of the UI, for the light theme and the dark theme. Show them to the owner.

- The page: the name of the source, one sentence about it, the covers with title and author, and a filter by genre.
- One book: its cover, description, year, length, and download size, with "Download".
- The selection of several books, and "Download all" with the number of books and their total size.
- A running queue: the present book, the progress, the remaining books, and "Stop".
- The states: no book yet, loading, no connection, a failed book with "Try again", and a book that the library has.
- The entries to the page: a row on the welcome page, and an item in the menu of "Add books".

The page is a full page of the library window, not a sheet. If the app has one source, the page shows no choice of sources. If the list has no book, the page says that the first books will come soon.

### 2. The types and the book list

- Add the types to `crates/ryn-api/src/book_sources.rs`, and an area `BookSourceCalls` to `crates/ryn-api/src/calls.rs`.
- Add the crate `ryn-book-sources`. Its job: the sources of books, their book lists, and the queue. Add its row to the table of `docs/information/architecture.md`, and run `write-map`.
- Read the book list as data from outside (`docs/information/security.md`): limits for the bytes, the entries, and each text, and `ryn_parse::clean` for each text. Check each cover before the app draws it.
- Keep the last good book list and its covers in the cache. If there is no connection, the page shows them with a notice and "Try again".
- Load only the covers that the page shows. The rate limit of the server is 100 requests in 10 seconds for one address.

### 3. The queue

- The queue runs on the computer of the user, also if the library is on another computer. The calls are `special`, as `download_dictionary` is.
- Download one file at a time with `ryn_host::downloads`, which checks the size and the SHA-256 and continues a partial file.
- Add each finished file with `add_reviewed` and `AddAction::NewBook`. This call already sends a file to a library on another computer. After the add, delete the downloaded file.
- The queue keeps the library that the window showed when the user pressed "Download".
- Save the queue in a file under `Paths::app_support`. If the app ends, the queue continues at the next start.
- If one book fails, continue with the next book. If the disk is full, the network is gone, or the library is out of reach, stop the queue, keep the partial file, and show the reason.
- Add a call that tells which SHA-256 values of a list are files of a library.
- Only a user who can add books sees the two entries and the page.

### 4. The page

- Put the state and the actions into `crates/ryn-view/src/book_sources/`, the screens into `crates/ryn-ui/src/book_sources/`, and the text into `locales/en/book-sources.ftl`. Translate the text into each language of `locales/`.
- Give each control its role, name, and keys (`docs/information/accessibility.md`).
- Add the knob `READWYN_BOOK_LIST` to `crates/ryn-knobs`. It gives a debug build or a check build another address for the book list, so that a test can use its own books.

### 5. The server and the tool

- In `infrastructure/landing-page/index.ts`, add `/books/` to the paths with a cache of one year and with the rate limit. Run `infrastructure/pulumi preview`, then `up`.
- Add the tool `ryn-publish-books` in `tools/publish-books/`. It has two commands:
  - `build LIST OUT` reads the EPUB files that the file LIST names. It takes each field of an entry from the EPUB file, and writes the book list, the EPUB files, and the covers to OUT. An empty LIST gives a valid book list with no entry. It refuses a book without a description, a genre, a language, or a cover.
  - `upload OUT` uploads each new file, downloads it again, and compares the SHA-256. It uploads the book list last, so that the app never sees an entry without its files. Before that, it prints the added, the changed, and the removed entries.
- The tool uses the types and the EPUB reader of the app. The app and the tool thus cannot disagree about the format.
- Upload a book list with no entry.

### 6. The documents

- Add a page to the manual in `site/content/help/`. Say what the app sends (only the request for a file), and that a downloaded book stays if the list changes.
- In `site/content/privacy.md`, add books to the content that Readwyn downloads.
- Write down how to add a source and how to publish a book list. Use the document of the topic, and do not make a new one.

## Completion checks

The checks use sample books of `ryn-fixtures`. No check needs a published book.

1. The shipping build opens "Readwyn Classics" from the welcome page and from the menu of "Add books". It reads the book list of `downloads.readwyn.com`, which has no entry, and shows the message for an empty list.
2. A new entry in a test list appears after the page opens again. The build of the app is the same.
3. In a desktop VM, a check build with a test list of at least 100 sample books does each of these: it downloads one book, a selection, and all books. Each book opens in the reader.
4. A test proves each of these cases: a lost connection, a full disk, a wrong SHA-256, an end of the app during a download, a "Stop", and a library on another computer. After each case, no book is damaged or doubled, and the queue can continue.
5. A test proves that a hostile book list causes no panic, no request to another host, and no write outside the folders of the app.
6. The captures of each state agree with their boards in the light theme and the dark theme, and at 960 × 640 and with Larger text at 200 %.
7. `tools/land` passes. The decisions that stay valid are in the documents of their topics, and this plan is deleted.
