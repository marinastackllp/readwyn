## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = To read
book-status-next-up = Next up
book-status-reading = Reading
book-status-read = Read
book-status-did-not-finish = Did not finish
# The first button of the book page.
book-action-read = Read
book-action-continue = Continue reading
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Read again
book-action-read-privately = Read privately
book-action-open = Open
# The kinds of book in the filter of the library.
book-kind-ebooks = Ebooks
book-kind-comics = Comics

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Accessibility
# The line at the top of the tab.
book-accessibility-lead = What the publisher of this book file states about its accessibility.
# The tab while the metadata loads.
book-accessibility-loading = Loading…
# A group or a statement without metadata.
book-accessibility-no-information = No information is available

## The titles of the groups.

book-accessibility-ways-of-reading = Ways of reading
book-accessibility-conformance = Conformance
book-accessibility-navigation = Navigation
book-accessibility-rich-content = Rich content
book-accessibility-hazards = Hazards
book-accessibility-summary = Accessibility summary
book-accessibility-legal = Legal considerations
book-accessibility-additional = Additional accessibility information
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Detailed conformance information

## Ways of reading.

book-accessibility-visual-modifiable = Appearance can be modified
book-accessibility-visual-unmodifiable = Appearance cannot be modified
book-accessibility-visual-unknown = No information about appearance modifiability is available
book-accessibility-nonvisual-readable = Readable in read aloud or dynamic braille
book-accessibility-nonvisual-not-fully = Not fully readable in read aloud or dynamic braille
book-accessibility-nonvisual-none = Not readable in read aloud or dynamic braille
book-accessibility-nonvisual-unknown = No information about nonvisual reading is available
book-accessibility-alt-text = Has alternative text
book-accessibility-audio-synchronized = Prerecorded audio synchronized with text
book-accessibility-audio-only = Prerecorded audio only
book-accessibility-audio-clips = Prerecorded audio clips

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = This publication meets minimum accessibility standards
book-accessibility-conformance-aa = This publication meets accepted accessibility standards
book-accessibility-conformance-aaa = This publication exceeds accepted accessibility standards
book-accessibility-conformance-unknown = Conformance to accepted standards for accessibility of this publication cannot be determined
book-accessibility-certifier = The publication was certified by { $certifier }
book-accessibility-credential = The certifier's credential is { $credential }
book-accessibility-claim = This publication claims to meet EPUB Accessibility { $epub } WCAG { $wcag } Level { $level }
book-accessibility-certified-on = The publication was certified on { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = For more information refer to the certifier's report

## Navigation.

book-accessibility-toc = Table of contents
book-accessibility-index = Index
book-accessibility-headings = Headings
book-accessibility-page-navigation = Go to page

## Rich content.

book-accessibility-math-mathml = Math as MathML
book-accessibility-math-latex = Math as LaTeX
book-accessibility-math-described = Text descriptions of math are provided
book-accessibility-chemistry-mathml = Chemical formulas in MathML
book-accessibility-chemistry-latex = Chemical formulas in LaTeX
book-accessibility-extended-descriptions = Information-rich images are described by extended descriptions
book-accessibility-closed-captions = Videos have closed captions
book-accessibility-open-captions = Videos have open captions
book-accessibility-transcript = Transcript(s) provided

## Hazards.

book-accessibility-hazards-none = No hazards
book-accessibility-hazards-unknown = The presence of hazards is unknown
book-accessibility-flashing = Flashing content
book-accessibility-motion = Motion simulation
book-accessibility-sound = Sounds
book-accessibility-flashing-unknown = Flashing hazards not known
book-accessibility-motion-unknown = Motion simulation hazards not known
book-accessibility-sound-unknown = Sound hazards not known
book-accessibility-flashing-none = No flashing hazards
book-accessibility-motion-none = No motion simulation hazards
book-accessibility-sound-none = No sound hazards

## Legal considerations.

book-accessibility-exemption = Claims an accessibility exemption in some jurisdictions

## Additional accessibility information.

book-accessibility-page-breaks = Page breaks included
book-accessibility-aria = ARIA roles included
book-accessibility-audio-descriptions = Audio descriptions
book-accessibility-braille = Braille
book-accessibility-full-ruby = Full ruby annotations
book-accessibility-high-contrast-audio = High contrast between foreground and background audio
book-accessibility-high-contrast-display = High contrast between foreground text and background
book-accessibility-large-print = Large print
book-accessibility-some-ruby = Some ruby annotations
book-accessibility-sign-language = Sign language
book-accessibility-tactile-graphics = Tactile graphics included
book-accessibility-tactile-objects = Tactile 3D objects
book-accessibility-tts-hinting = Text-to-speech hinting provided

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } and { $last }
# The status while the app loads.
book-loading = Loading…
# The back button.
book-back-library = Library
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Back to the library
book-back-stats-spoken = Back to Stats
book-back-series-spoken = Back to the series
book-back-library3d-spoken = Back to the 3D library
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = The page of { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, status { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Read { $title }
book-action-continue-spoken = Continue reading { $title }
book-action-read-privately-spoken = Read { $title } privately
book-action-open-spoken = Open { $title }
book-action-read-again-spoken = Read { $title } again
# What an author of the page does, for a screen reader.
book-author-description = Shows the books of this author in the library
book-more-actions = More actions
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = More actions for { $title }
book-edit-details = Edit details
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Edits the title, the authors, the series, the cover, and the other details, with the voice that reads the book aloud.
book-cancel = Cancel
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = the library

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Unknown author
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = read
book-stat-of = of { $pages }
book-stat-time-read = time read
book-stat-left = left
# Two more figures on the page of a Guest (BookGuestReading.dc.html): "Reading status", and the
# words under the stars. The rating is the one of the owner of the library.
book-stat-status = status
book-stat-rating = rating
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = about { $hours } h
book-about-minutes = about { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = p. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } of { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Pages of a printed book, estimated
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = read as EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Status: { $status }
book-set-status = Set status
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Set status, No status
# What a screen reader hears once the book has no status any more.
book-said-no-status = No status
book-status-heading = Status
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Finished today, { $date } · progress to 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Marks the book read, finished today, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Starts a new read · progress to 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = For a book that you mean to read some day.
book-status-next-up-spoken = For a book that you read next.
book-status-reading-spoken = For a book that you are reading now.
book-status-read-spoken = For a book that you finished.
book-status-did-not-finish-spoken = For a book that you stopped and do not mean to finish.
book-no-status = No status
book-no-status-line = The book leaves every status tab. Progress stays.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Finished { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Starts a new read. Your finish on { $date } stays.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Started a new read of { $title }. Your finish on { $date } stays in Reading history.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = The rating of { $title } was not saved. { $reason }
book-status-not-saved = The status of { $title } was not saved. { $reason }
book-shelf-on-not-saved = { $title } was not added to { $shelf }. { $reason }
book-shelf-off-not-saved = { $title } was not removed from { $shelf }. { $reason }
book-progress-not-saved = The progress of { $title } was not saved. { $reason }
book-spoilers-not-saved = The spoiler flag of { $title } was not saved. { $reason }
# The words under the stars.
book-your-rating-small = your rating
book-your-rating = Your rating
# The name of the stars for a screen reader.
book-your-rating-spoken = Your rating
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Your rating: { $rating }
book-well-rating-description = Opens the Review tab, where the arrow keys set the rating
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Opens the Details tab, where you set the progress
book-clear-rating = Clear rating
book-not-rated = Not rated
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ of 5
book-rating-quarter = { $stars }¼ of 5
book-rating-three-quarters = { $stars }¾ of 5
book-rating-whole = { $stars } of 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Also the rating of your read finished { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = Also the rating of your last read.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = The read that you finish next gets this rating too.

### The "More actions" menu.

book-read-privately = Read privately
book-available-offline = Available offline
book-offline-kept = { $system ->
    [mac] Kept on this Mac
   *[other] Kept on this computer
}
book-offline-kept-size = { $system ->
    [mac] Kept on this Mac · { $size }
   *[other] Kept on this computer · { $size }
}
book-offline-keeps = { $system ->
    [mac] Keeps a copy on this Mac
   *[other] Keeps a copy on this computer
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Keeping the book on this Mac
   *[other] Keeping the book on this computer
}
book-edit-details-menu = Edit details…
book-fetch-metadata = Fetch details
book-fetch-again = Fetch again
book-fetch-metadata-line = From Open Library and Google Books
# The status while the app fetches.
book-fetching-metadata = Fetching details
book-metadata-up-to-date = The details are up to date ({ $sources }).
book-metadata-updated = Updated { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = title
book-field-authors = authors
book-field-series = series
book-field-publisher = publisher
book-field-published = published
book-field-language = language
book-field-voice = voice
book-field-section = section
book-field-pages = pages
book-field-page-count = page count
book-field-genres = genres
book-field-tags = tags
book-field-description = description
book-field-cover = cover
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme } identifier
book-count-words = Count words
# The status while the app counts.
book-counting-words = Counting words
book-words-counted-toast = { $words } words, about { $pages } pages.
book-split = Split into books…
book-split-line = A new book for each part
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Merge with other books…
book-send = Send to device
book-send-again = Send to device again
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. The book goes as KEPUB, the format of Kobo. “Options for this device” on the Sync page changes it.
book-send-as-epub = { $device }. The book goes as EPUB. “Options for this device” on the Sync page changes it.
book-send-as-either = { $device }. The book goes as KEPUB or EPUB, as “Options for this device” on the Sync page sets.
# The status while the app copies.
book-copying-to-device = Copying to the device
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Not copied: { $reason }. The device did not change.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Not copied: { $reason } The device did not change.
book-send-already = The book is already on the device.
book-send-copied = Copied to the device. Eject the device so it adds the book.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Send progress to { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · last sent { $last }% on { $date }
book-send-progress-never = { $percent }% · never sent
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Sync the status with { $service } first
# The status while the app sends the progress.
book-sending-progress = Sending the progress
book-progress-sent = Sent { $percent }% to { $service }.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Show in Finder
    [windows] Show in File Explorer
   *[other] Show in folder
}
book-open-in = Open in { $app }
book-open-in-default = Open in the default app
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = The default app for { $format } files
book-default-app = The default app for book files
book-remove-menu = Remove from library…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Listen
book-menu-set-progress = Set progress…
book-menu-highlights = Highlights
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Share review…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Your rating: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } read · on the Details tab
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] None yet · on the Highlights tab
    [one] 1 highlight · on the Highlights tab
   *[other] { $count } highlights · on the Highlights tab
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · stays in the library
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Right Arrow opens the choices. Left Arrow or Escape goes back.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Status of { $title }
book-menu-shelves-spoken = Shelves of { $title }
book-menu-rating-spoken = Your rating of { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Your rating
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 star
   *[other] { $count } stars
}
book-menu-clear-rating = Clear rating

### The alert of "Remove from library…".

book-remove-title = Remove “{ $title }” from { $library }?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Its files
book-remove-highlights = { $count ->
    [one] 1 highlight
   *[other] { $count } highlights
}
book-remove-review = your review
book-remove-go-too = { $items } go too.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = The copy on your { $kind } stays.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = The toast after the removal offers Undo for a few seconds. Then you can’t bring it back. Its data leaves the disk when you free the space of the library.
book-remove-button = Remove book
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Removed “{ $title }”.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = Remove “{ $title }” from { $device }?
book-remove-device-text = { $device } loses the highlights, notes, and reading progress of this book that { -brand-name } does not have yet. To keep them, sync Device → { -brand-name } first. The book stays in your library.
book-remove-device-sync-first = Sync first, then remove
book-remove-device-now = Remove without syncing
book-send-again-title = Send “{ $title }” to { $device } again?
book-send-again-text = The new copy replaces the book on { $device }. The device can lose the highlights, notes, and reading progress of this book that { -brand-name } does not have yet. To keep them, sync Device → { -brand-name } first.
# In the place of book-send-again-text, for a book that another program put on a Kindle and
# that has highlights or reading progress there (BookSendAgainOther.dc.html).
book-send-again-other-text = This book on { $device } came from another program. The new copy replaces it, and the old highlights, notes, and reading progress of this book on the device are deleted. What { -brand-name } already has stays in your library. To keep the rest, sync Device → { -brand-name } first.
# In the place of book-send-again-text, if the send keeps the file on the device and
# adds its own, for example beside a KFX book (BookSendAgainBeside.dc.html).
book-send-again-beside-text = The book on { $device } stays there with its highlights, notes, and reading progress. The send puts a second copy beside it, and later syncs read only that copy. To bring what { -brand-name } does not have yet into your library, sync Device → { -brand-name } first.
book-send-again-sync-first = Sync first, then send
book-send-again-now = Send without syncing
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Syncing from the device
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = The sync Device → { -brand-name } did not complete, so { $device } did not change. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-left-out = Some highlights or notes on the device cannot be read, are too long to sync, or can be of another book. To go on without them, try again without syncing.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Send progress to { $service }?
book-send-progress-text = { -brand-name } sends { $percent }% for “{ $title }”. The last progress sent was { $last }% on { $date }. { $service } posts it in your feed.
book-send-progress-text-first = { -brand-name } sends { $percent }% for “{ $title }”. { $service } posts it in your feed.
book-send-progress-button = Send { $percent }%

### The Overview tab.

book-shelves = Shelves
book-shelves-menu = Shelves
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = The shelves of this book
book-add-to-shelf = Add to shelf
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Shows the books of this shelf in the library
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = More
book-description-less = Less
book-shelf-add = Add
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = After the shelves: New shelf, a field for the name of a new shelf, and then Add. Down after the last shelf goes to the field.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Added to { $shelf }
book-said-shelf-off = Removed from { $shelf }
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Progress: { $percent } %
book-reading-history = Reading history
book-read-since = Since { $date }
book-read-in-progress = Reading now
book-read-finished = Finished
book-read-abandoned = Did not finish
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = New read
book-words = { $count ->
    [one] 1 word
   *[other] { $shown } words
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Sections of the book
book-tab-overview = Overview
book-tab-highlights = Highlights
book-tab-review = Review
book-tab-details = Details

### The Highlights tab.

book-highlights-loading = Loading…
book-no-highlights = No highlights yet. Highlight in the reader, or sync a device.
book-copy-all = Copy all
book-open-in-notebook = Open in Notebook
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Return goes to its actions.
# The heading over the highlights of this copy whose chapter is not known, after the chapters.
book-no-chapter = Chapter not known
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Not found in this copy
# The label of such a highlight: "From Kobo".
book-unplaced-from = From { $source }
book-editing-note = Editing the note
# The label above a highlight while the text around it shows.
book-in-context = In context
book-copy = Copy
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Copied.
book-hide-context = Hide context
book-show-context = Show context
book-show-in-book = Show in book
book-edit-note = Edit note
book-add-note = Add note
book-note-placeholder = Write a note.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } saves · { $new_line } for a new line · an empty note is removed
book-save-note = Save note
# The status while the app saves the note.
book-saving-note = Saving the note
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Note saved.
book-note-removed = Note removed.
book-delete-highlight = Delete highlight
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Delete highlight and its note
# The status while the app deletes the highlight.
book-deleting-highlight = Deleting the highlight
book-highlight-deleted = Highlight deleted.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Highlight and its note deleted.
book-undo = Undo
# The status while the app restores the highlight.
book-restoring-highlight = Restoring the highlight

### The Review tab.

book-your-review = Your review
book-spoilers = Contains spoilers
book-review-saving = Saving…
# The line under the review after a save that failed (BookReviewNotSaved.dc.html). The app tries
# again until a save succeeds.
book-review-not-saved = Your review is not saved yet. { -brand-name } tries again.
book-review-saved = Saved as you type

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Share review…
# The head of the sheet.
book-share-title = Share your review
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Shape of the image
book-share-portrait = Portrait
book-share-wide = Wide
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Image of your review of { $title }
book-share-copy = Copy image
book-share-save = Save as image…
book-share-close = Close
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Copied the image.
book-share-saved = Saved the image.
book-share-not-copied = The image was not copied. Try again.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = The image was not saved. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Review
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Contains spoilers
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Finished { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – review.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Book review.png
book-sync-now = Sync now
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Goes to { $name } with the next { -brand-name } ⇄ { $name } sync.
book-review-sync-shows = The sync shows both before it changes anything.
book-review-updated = The { $name } review was last updated { $date }. The sync shows both before it changes anything.

### The Details tab.

book-your-reading = Your reading
book-row-progress = Progress
# The name of the progress field for a screen reader.
book-progress-spoken = Progress, in percent
# The button that sets the progress.
book-set-progress = Set
book-progress-note = Moves your place without opening the book. The reader opens at the start of that page.
book-progress-note-comic = Moves your place without opening the comic. The reader opens at that page.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Your { $device } gets it at the next { -brand-name } → Device sync.
book-files = Files
book-file-for-reading = For reading
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Original
book-file = File
book-file-converted = Converted
book-file-converted-from = Converted from the { $format }
book-file-on-device = On the device
book-file-sent = · sent { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = On { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Show in Finder
    [windows] Show in File Explorer
   *[other] Show in folder
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } keeps its own copy of each file. Your file stays where it was.
book-remove-from-device = Remove from device
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = Remove { $title } from { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Removing the book from the device
book-removed-from-device = Removed the book from { $device }.
book-about-edition = About this edition
book-row-publisher = Publisher
book-row-published = Published
book-row-series = Series
book-row-language = Language
book-row-pages = Pages
# The row of the reading direction of a comic.
book-row-reading = Reading
book-row-words = Words
book-row-genres = Genres
book-row-tags = Tags
book-row-section = In the 3D library
book-row-details-from = Details from
book-row-in-library = In the library
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Not set
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = from the tags: { $genre }
book-count-again = Count again
book-section-change = Change…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Change the section in the 3D library…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Left to right
book-right-to-left = Right to left
book-from-comicinfo = from ComicInfo.xml
# The notes of the values.
book-voice = voice: { $voice }
book-voice-chosen = voice: { $voice }, chosen by you
# "source" is a text of edit-voice-from-*.
book-voice-from = voice: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = from the archive
book-pages-from-word-count = from the word count
book-words-counted = counted { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatic
book-identifiers = Identifiers and sources
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Open in { $site }
book-identifier-copy = Copy
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Copy { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = fetched { $date }
book-metadata-sources = Metadata sources
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Not fetched yet
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Since { $date }
book-origin-added = added
book-origin-calibre = imported from calibre, book { $book }
# The error of the page of a book, and of the sheets that need its details.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-details-not-loaded = The details of the book did not load. { $reason }
# The error of the menu item that shows the file in the file manager.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-file-not-shown = The file of the book was not shown. { $reason }
# The error of Fetch details.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-metadata-not-fetched = The details were not fetched. { $reason }
# The error of a book that goes to an e-reader.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-not-copied-to-device = The book was not copied to the device. { $reason }
# The error of a book that the library or the Notebook opens.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-not-opened = The book did not open. { $reason }
# The error of Remove from library, for one book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-not-removed = The book was not removed. { $reason }
# The error of Remove from device.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-not-removed-from-device = The book was not removed from the device. { $reason }
# The error of a book that stays on this computer for offline use.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-offline-not-kept = The book was not made available offline. { $reason }
# The error if the user takes the offline copy of a book away.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-offline-not-removed = The offline copy of the book was not removed. { $reason }
# The error if the app sends the progress of a book to a reading service.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-progress-not-sent = The progress was not sent. { $reason }
# The error of the review on the page of a book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-review-not-stored = Your review was not saved. { $reason }
# The error of Count words.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-words-not-counted = The words of the book were not counted. { $reason }
