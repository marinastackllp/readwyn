# Ideas

- [ ] ~/.readwyn/conf.yml for storing all configuration
- [ ] [AI] chat after highlighting phrases, or simply chat about the book
- [ ] A crate for each area of `ryn-core` (`stats`, `health`, `device_sync`, `listening`): faster builds and a smaller context for a feature. `ryn-core` depends on 19 crates of `crates/`. Measure first whether an agent finds the code of a feature in `ryn-core` with `docs/map.md`; if it does not, write a plan for the split.
- [ ] Measure the unused `pub` items and the unused dependencies before a plan to remove code.

## Expected but missing

The strangers are test agents that use Readwyn for the first time (`docs/information/journeys.md`, "The strangers"). From 2026-11 to 2026-12-03, they expected these features, and Readwyn does not have them. The owner decides about each one.

| Feature | Strangers | Personas | Area |
|---|---|---|---|
| Add a whole folder of books in one step | 2 | Calibre user of many years, comics reader | Adding books |
| Find and correct wrong titles and authors, for example a file name or a Project Gutenberg header as a title | 2 | Calibre user of many years, owner of ebooks with wrong details | Metadata, Library health |
| Set the dates of a read, and correct or delete a read in the reading history | 2 | Careful reader who wants correct details, reader who keeps a diary of each read | Book page |
| Take the books that are already on the e-reader into the library | 2 | New Kobo owner, long-time Kindle owner | Kobo and Kindle |
| Send several books to the e-reader in one step | 2 | New Kobo owner, calibre user who sends books to a Kobo | Kobo and Kindle |
| Undo a fix of Library health | 2 | Calibre user with duplicates, reader who joins and splits ebooks | Library health |
| Let a device or a reader app see only some of the libraries | 2 | Parent with a library for the children, KOReader user on a tablet | Libraries and server |
| Delete a library | 2 | Parent with a library for the children, KOReader user on a tablet | Libraries and server |
| Save an audiobook as an audio file for a phone or another player | 2 | Commuter who listens on walks, reader with dyslexia | Listening |
| Bookmarks in the Notebook, next to the highlights, the notes, and the words | 2 | Learner of English, book club member | Notes |
| A way back after a jump with the progress bar, Contents, or a link | 2 | Night reader who likes dark pages, student with textbooks and footnotes | Reader |
| Escape closes the Settings window | 2 | Reader of 80 with low vision, keyboard-only user | Settings |
| A reading goal, for example 50 books this year | 2 | Reader with a yearly goal, reader curious about weekly reading time | Stats |
| A review of the year that is going on | 2 | Reader with a yearly goal, reader curious about weekly reading time | Stats |
| Move or copy books from one library to another | 1 | Reader of free classics | Libraries |
| Watch a folder, such as Downloads, and add new book files | 1 | Reader of free classics | Adding books |
| A reread starts again at 0 % | 1 | Reader who keeps a diary of each read | Book page |
| The chooser of a cover image shows only pictures | 1 | Careful reader who wants correct details | Edit details |
| Undo a sync, or put the backup of the e-reader back | 1 | Calibre user who sends books to a Kobo | Kobo and Kindle |
| Search finds a book by its tag | 1 | Calibre user organized by series and tags | Finding a book |
| Sort the books of a series in their order | 1 | Lover of lists and shelves | Finding a book |
| The shelves in the sidebar | 1 | Lover of lists and shelves | Finding a book |
| A Help entry and the key F1 | 1 | Retired teacher who needs large text | First run |
| Read a PDF as it is, page by page | 1 | Student who reads PDFs | Reader |
| A filter by file type, for example only the PDFs | 1 | Student who reads PDFs | Finding a book |
| "One author, two spellings" matches "Last, First" with "First Last" | 1 | Calibre user with duplicates | Library health |
| A list of the files of a book, to remove or replace one | 1 | Calibre user with duplicates | Book page |
| The player stays on the screen after the reader closes | 1 | Commuter who listens on walks | Listening |
| A sleep timer, or a stop at the end of the chapter | 1 | Commuter who listens on walks | Listening |
| The library shows that an audiobook is being made | 1 | Reader with dyslexia | Listening |
| The first run and the tour tell about reading aloud | 1 | Reader with dyslexia | First run |
| A saved word keeps its sentence and a way back to it | 1 | Learner of English | Notes |
| Practise the saved words | 1 | Learner of English | Notes |
| Write an own meaning for a saved word | 1 | Learner of English | Notes |
| A dictionary into the reader's own language | 1 | Learner of English | Notes |
| The meaning of a word without a download of 900 MB first | 1 | Book club member | Notes |
| Contents made from the headings when the book's own contents has one entry | 1 | Night reader who likes dark pages | Reader |
| Find with whole words or with upper and lower case | 1 | Student with textbooks and footnotes | Reader |
| Search for a word in all the books at once | 1 | Student with textbooks and footnotes | Reader |
| Set the reading direction of a comic by hand | 1 | Comics reader | Reader |
| Home and End go to the first and the last page of a comic | 1 | Comics reader | Reader |
| A default fit for comics that stays from one comic to the next | 1 | Comics reader | Reader |
| Full screen for comics, with F11 | 1 | Comics reader | Reader |
| Before Goodreads connects, a note of what Readwyn sends and takes | 1 | Owner of ebooks with wrong details | Sync services |
| The text size slider shows the chosen size | 1 | Reader of 80 with low vision | Settings |
| The arrow keys and Ctrl+Page Up or Ctrl+Page Down change the tab of Settings | 1 | Keyboard-only user | Settings |
| The reading time on the Kobo, for each week, month, and year | 1 | Reader curious about weekly reading time | Stats |
