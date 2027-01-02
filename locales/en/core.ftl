## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = The download stopped: { $reason }.
core-download-unreachable = { $system ->
    [mac] this Mac could not reach the server
   *[other] this computer could not reach the server
}
core-download-busy = the server is busy. Try again in a minute
core-download-server-answered = the server did not give the file. Try again later
core-download-not-written = the file cannot be written on this computer
core-download-not-read = a downloaded file cannot be read
core-download-not-kept = a downloaded file cannot be kept
core-download-lost = the connection was lost
core-download-too-large = { $what ->
    [icon] the server sent more than the size of the icon
    [materials] the server sent more than the size of the materials
    [font] the server sent more than the size of the font
    [voice] the server sent more than the size of the voice
   *[dictionary] the server sent more than the size of the dictionary
}
core-download-not-expected = A downloaded file is not the expected one. Try again to download it anew.
core-download-cannot-start = The download could not start. Quit other apps, then try again.
core-icon-gone = The server does not have this icon any more. Update { -brand-name }, then try again.
core-materials-gone = The server does not have these materials any more. Update { -brand-name }, then try again.
core-script-font-gone = The server does not have this font any more. Update { -brand-name }, then try again.
core-voice-gone = The server does not have this voice any more. Update { -brand-name }, then try again.
core-dictionary-gone = The server does not have this dictionary any more. Update { -brand-name }, then try again.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = The icon of this accent could not be set up. Try again.
core-icon-no-program = A part of { -brand-name } is missing, so the icon of this accent cannot be set up. Install { -brand-name } again.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = it was stopped
core-icon-of-the-app = { $accent } has no icon to download: it is the icon of the app.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] There is no dictionary “{ $name }” on this Mac. Choose another dictionary.
   *[other] There is no dictionary “{ $name }” on this computer. Choose another dictionary.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } is on this Mac and needs no download.
   *[other] { $name } is on this computer and needs no download.
}
core-dictionary-not-removed = { $name } was not removed. Try again.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = There is no tier “{ $id }”.
core-materials-not-removed = The materials were not removed. Try again.
core-script-font-not-removed = The font was not removed. Try again.

### The voices and Listen.

core-voice-not-found = There is no voice “{ $voice }”. Choose another voice.
core-voice-language-needed = A language is needed.
core-voice-other-language = { $voice } does not speak this language.
core-voices-not-removed = The voices were not removed. Try again.
core-voice-did-not-load = The voice did not load. Choose another voice.
core-voice-no-sample = { $voice } has no sample yet.
core-voice-none-for-book = No voice of the book's language is on this computer.
core-audiobook-cannot-start = Create audiobook could not start. Quit other apps, then try again.
core-audiobook-not-removed = The audiobook was not removed. Try again.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = not an EPUB, MOBI, PDF, OEB, or comic file
core-file-does-not-read = the file is damaged, or it is not a whole book
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = the file has copy protection, and { -brand-name } does not open it
core-file-needs-password = the file needs a password, and { -brand-name } does not open it
core-file-changed-while-added = the file changed while it was added; add the file again
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = the file does not read: the reader failed on this file
# The book has a file of this format: "The book has a PDF file already."
core-format-already = The book has a { $format } file already.
core-no-book-file = { $title } has no book file
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = The book has no text to count. Its word count and page count stay as they were.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = The book is no longer in the library. Choose another book.
# Another window or another device deleted the highlight. The message can fill `$reason` of
# reader-highlight-colour-not-saved and of reader-note-not-saved.
core-highlight-gone = The highlight is no longer in the book. Choose another highlight.
core-page-too-large = The page is too large to show: { $width } x { $height } pixels. Turn the page to read on.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = The page is damaged, or it isn’t a picture. Turn the page to read on.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = The page is too complex to show. Turn the page to read on.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = The page uses files from outside the comic, so it isn’t shown. Turn the page to read on.
core-book-needs-title = A book needs a title.
core-cover-not-image = The cover is not a JPEG, PNG, or GIF image. Choose another image.
core-cover-no-font = { -brand-name } found no font for the text of the cover. Choose another image.
core-file-has-no-cover = The book file has no cover.
core-bookmark-too-long = The text of the bookmark is too long. Use a shorter text.

### Find better covers and Fetch missing details.

core-covers-select-books = Select the books to find covers for.
core-covers-wait = Wait until the covers are found.
core-no-metadata-source = There is no metadata source.
core-details-wait = Wait until the details are found.

### The access of the app to a folder.

core-no-access = macOS did not give { -brand-name } access to { $folder }. Choose the folder again.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } has no access to { $folder }. Allow the folder in Settings › Libraries › Command line, then try again.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } can’t read the ID of this e-reader in the file .readwyn/device-id. A newer version of { -brand-name } may have written it, or the file is damaged. { -brand-name } keeps the file and doesn’t write to the e-reader. Update { -brand-name }, or remove the file to make the e-reader a new device.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Unread
core-sync-state-reading = Reading
core-sync-state-finished = Finished
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } s
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · read { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (product { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = Has no place in the copy on the device ({ $reason }).
core-sync-progress-stays = Progress stays in { -brand-name }. { $reason }
core-sync-no-epub = the book has no EPUB in the library
core-sync-highlight-in-another-copy = the highlight is in another copy on the device
core-sync-no-highlights-kindle = highlights do not go to a Kindle
core-sync-out-of-date = This preview is out of date. Open the sync again.
core-sync-other-device = Another device is connected now. Open the sync again.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files). $maker is Kobo, or Tolino for a Tolino that Kobo made.
core-sync-kobo-adding-files = { $count ->
    [one] The { $maker } is still adding the book { $files }. Eject it, let it finish, and connect it again.
   *[other] The { $maker } is still adding { $count } books ({ $files }). Eject it, let it finish, and connect it again.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = Not on the device. Send it from its book page first.
core-sync-not-in-library = Not in this library.
# A row "Left out" of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = The words of My Words on the device cannot be read, so this sync leaves them out. The rest of the sync goes on.
# A row "Left out" of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = The highlights on the device cannot be read, so this sync leaves them out. The rest of the sync goes on.
core-sync-ratings-left-out = The ratings on the device cannot be read, so this sync leaves them out. The rest of the sync goes on.
core-sync-collections-left-out = The collections on the device cannot be read, so this sync leaves them out. The rest of the sync goes on.
# A row "Left out" of the review for one book: the file of the highlights names a book only by
# its title and its author.
core-sync-highlights-of-another-book = Some highlights on the device can be of this book or of another one, so this sync leaves them out. The rest of the sync goes on.
# A row "Left out" of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = The highlights on the device cannot be changed safely, so this sync leaves out their changes. The rest of the sync goes on.
core-sync-ratings-not-written = The ratings on the device cannot be changed safely, so this sync leaves out their changes. The rest of the sync goes on.
core-sync-reading-not-written = The reading progress on the device cannot be changed safely, so this sync leaves out its changes. The rest of the sync goes on.
core-sync-collections-not-written = The collections on the device cannot be changed safely, so this sync leaves out their changes. The rest of the sync goes on.
core-sync-words-not-written = The words of My Words on the device cannot be changed safely, so this sync leaves out their changes. The rest of the sync goes on.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = A highlight or a note on the device is too long to sync, so this sync leaves it out. The rest of the sync goes on.
core-device-not-ejected = The device could not be ejected. Wait a moment, then try again.
core-device-in-use = The device could not be ejected: another program uses it. Close that program, then try again.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = The device could not be ejected in time. Try again.
core-device-unknown = No library knows this device.
# Rename or Forget of an e-reader changed nothing. $reason is one or more whole sentences, for
# example fault-folder-gone.
core-device-not-renamed = The e-reader was not renamed, because the library “{ $library }” can’t take the change. { $reason }
core-device-not-forgotten = The e-reader was not forgotten, because the library “{ $library }” can’t take the change. { $reason }
# The name of a device that has no name.
core-device-name = Device
core-device-book-not-there = This book is not on the device. Sync again to see the books of the device.
core-device-not-connected = The device is not connected. Connect it, then try again.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = There is no backup with this name. Choose another backup.
core-backup-other-kind = This backup is of another kind of e-reader. Choose a backup of this e-reader.
core-backup-other-device = This backup is of another e-reader. Choose a backup of this e-reader.
core-kindle-converter-failed = the converter failed on this book
core-kindle-no-comics = a Kindle does not read comics
core-book-no-epub = the book has no EPUB file
core-kindle-link-out = the folder of the book on the device is a link out of the device
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = a Tolino does not read comics
core-tolino-no-file = a Tolino reads EPUB, PDF, and TXT, and the book has no EPUB or PDF file
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] The marked text of 1 highlight is not in the book once, so the highlight comes in without a place in the book.
   *[other] The marked text of { $count } highlights is not in the book once, so the highlights come in without a place in the book.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 entry of notes.txt has a form that { -brand-name } does not know, so this sync leaves it out.
   *[other] { $count } entries of notes.txt have a form that { -brand-name } does not know, so this sync leaves them out.
}
core-sync-tolino-no-book = { $count ->
    [one] 1 highlight in notes.txt is of a book that { -brand-name } does not find on the Tolino, so this sync leaves it out.
   *[other] { $count } highlights in notes.txt are of books that { -brand-name } does not find on the Tolino, so this sync leaves them out.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = The storage of a Tolino does not name its model.
core-tolino-lacks-firmware = This Tolino does not write its firmware version to its storage.
core-tolino-lacks-progress = A Tolino keeps its progress in a database inside the device, where a computer cannot reach it.
core-tolino-lacks-status = A Tolino keeps its reading status inside the device, where a computer cannot reach it.
core-tolino-lacks-rating = A Tolino keeps no rating that a computer can reach.
core-tolino-lacks-time = A Tolino keeps no time read that a computer can reach.
core-tolino-lacks-colours = The file notes.txt of a Tolino has no colours. Highlights come in as yellow, and a colour set in { -brand-name } stays.
core-tolino-lacks-deletions = The file notes.txt only grows: a highlight that you delete on the Tolino stays in the file, so it stays in { -brand-name } too.
core-tolino-lacks-highlights-to-device = A Tolino keeps its highlights inside the device. A computer can only read their copy in notes.txt.
core-tolino-lacks-words = A Tolino keeps no list of saved words that a computer can reach.
core-tolino-lacks-collections = A Tolino keeps its collections inside the device. When you send a book of a shelf, it goes into a folder of the shelf, and the Tolino makes a collection of the folder.
core-tolino-lacks-collections-old = A Tolino keeps its collections inside the device, and this firmware makes no collection of a folder. A book that you send goes into the folder Books.
core-tolino-lacks-collections-unknown = A Tolino keeps its collections inside the device. This Tolino does not tell its firmware version, so a book that you send goes into the folder Books, where every firmware finds it.

### My Words on a device.

core-word-not-in-library = Its book, “{ $title }”, is not in this library.
core-word-book-not-on-device = Its book is not on the device.
core-word-book-no-readable-file = Its book, “{ $title }”, has no file on the device that { -brand-name } can read.
core-word-other-library = Its book is in another library.
core-word-title-not-on-device = Its book, “{ $title }”, is not on the device.
core-word-no-book = It has no book in { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = No { $fields }
core-health-small-cover = The cover is { $height } pixels high
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } has a wrong check digit
    [number] No book has the ISBN { $isbn }
   *[length] ISBN { $isbn } has the wrong length
}
core-health-series-in-title = “{ $part }” in the title
core-health-title-case = { $case ->
    [upper] Title in capitals
   *[lower] Title in lower case
}
core-health-author-case = { $case ->
    [upper] Author in capitals: { $author }
   *[lower] Author in lower case: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } And 1 more problem.
   *[other] { $first } And { $more } more problems.
}
core-health-drm = The EPUB has an encrypted file that is not a font
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = The selected books have every detail that Clean up counts.
core-health-series-gap-one = { $series }: no book { $number }
core-health-series-gap = { $series }: no books { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Book { $number } of { $series }, as “{ $title }”
core-health-series-order = Book { $number } came out in { $year }, before book { $before } ({ $before_year })
core-health-spelling = “{ $name }”, also spelled “{ $main }”
core-health-epub-not-open = The EPUB does not open: the file is damaged.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = The book file is a link, a pipe, or a device, not a file. { -brand-name } does not read it. Add the book again from its file.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Library edition { $id }
core-health-same-text = The text of the books matches
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Same series, number, and volume
core-health-same-work = Open Library work { $id }
core-health-same-title = Same title and author
core-health-same-file = Same file
# The reason after health-not-merged: the choice of the progress came while the sheet
# "Combine copies" showed.
core-health-merge-progress-changed = The progress of a copy changed since the preview. Open “Combine copies…” again.
# The refusal of a merge, in the sheet "Combine copies" and in the command line. A book with text
# is an EPUB, a MOBI, or a PDF: its pages are no pictures.
core-health-merge-comic-and-text = A comic and a book with text can’t be combined: each one stays a book of its own. Combine only comics, or only books with text.
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, book { $number }
core-health-changed-since-preview = “{ $title }” changed since the preview. Open the check again.
core-health-title-needed = a book needs a title

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = My library
core-library-exists = A library named “{ $name }” exists already.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = A newer version of { -brand-name } made this library. Update { -brand-name } to open it.
# A library whose records are damaged: it does not open, and the app changes nothing in it. The
# library window shows it after library-list-not-updated, and Settings › Libraries shows it in the
# row of the library. The folder is the one that settings-libraries-show-in-finder shows. The
# library can be on another device.
core-library-damaged = This library is damaged, and { -brand-name } can’t read it. Restore its folder from a backup, or open another library.
# An entry of the list of the libraries that does not read: a newer version of the app wrote
# it, or the list is damaged. The library does not open, the other libraries open, and the
# list keeps the entry. Settings › Libraries shows it under the list
# (`SettingsLibrariesUnread.dc.html`). $name is the name of the library in the entry.
core-library-unread = { -brand-name } can’t read the library “{ $name }” in its list of libraries. A newer version of { -brand-name } may have written it, or the list is damaged. { -brand-name } keeps it as it is, and opens the other libraries.
# core-library-unread for an entry that has no name.
core-library-unread-nameless = { -brand-name } can’t read a library in its list of libraries. A newer version of { -brand-name } may have written it, or the list is damaged. { -brand-name } keeps it as it is, and opens the other libraries.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } can’t read { $what ->
    [server] the settings of { -brand-name } server
    [access] the list of the folders that readwyn-cli can use
    [tasks] the list of the tasks that { -brand-name } continues
    [connection] the file of the connection to the other device
    [devices] the list of the paired devices
    [apps] the list of the reader apps
   *[other] a file of its settings
}. A newer version of { -brand-name } may have written it, or it is damaged. { -brand-name } keeps it as it is.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } can read { $what ->
    [server] the settings of { -brand-name } server
    [access] the list of the folders that readwyn-cli can use
    [tasks] the list of the tasks that { -brand-name } continues
    [connection] the file of the connection to the other device
    [devices] the list of the paired devices
    [apps] the list of the reader apps
   *[other] this file
} now, so it doesn’t reset it.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = The only library can’t be deleted. Create another library first.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = The library is deleted, but its folder stays: { $folder }. Delete the folder yourself.
core-jobs-busy = The library runs an import, frees its space, or searches for covers or details. Wait until it ends.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } met a problem that it did not expect. Start it again.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = book { $book }: the original stays without a converted EPUB 3: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] 1 more warning is not shown
   *[other] { $count } more warnings are not shown
}
core-calibre-choose-folder = Choose the calibre library folder.
core-calibre-not-a-library = { $folder } is not a calibre library: it has no file metadata.db. Choose the folder of your calibre library.
core-calibre-not-read = { $folder } cannot be read: its file metadata.db is damaged or is not a calibre database. Open the library in calibre to check it, or choose another folder.
core-calibre-too-large = { $folder } cannot be imported: its file metadata.db holds more data than { -brand-name } can read. Open the library in calibre to check it, or choose another folder.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = Calibre Library
core-import-stopped = The import stopped before its end. Start it again.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = The libraries were busy for a moment. Try again.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = The libraries are moving to or from { -brand-name } server. Try again in a moment.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] The spine is not a JPEG, PNG, or GIF image. Choose another image.
   *[cover] The cover is not a JPEG, PNG, or GIF image. Choose another image.
}
core-image-too-large = { $what ->
    [spine] The spine image is larger than { $size } MB. Choose a smaller image.
   *[cover] The cover image is larger than { $size } MB. Choose a smaller image.
}
core-no-device = No device is connected.
core-no-source-cover = No source has a cover for this book.
core-source-no-cover = { $source } has no cover for this book.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } is busy. Try again in a few minutes.
# The request did not reach the source.
core-source-unreachable = { -brand-name } could not reach { $source }. Check the internet connection.
# The source answered with an error of its own.
core-source-failed = { $source } could not answer now. Try again later.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } gave an answer that { -brand-name } could not read. Try again later.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = The cover of { $source } is not an image that { -brand-name } can use. Choose a cover of another source.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } does not know this book. Check the title and the author, or try another source.
core-connect-account-first = Connect your { $service } account first.
# The request did not reach the service.
core-service-unreachable = { -brand-name } could not reach { $service }. Check the internet connection.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } is busy. Try again in a few minutes.
# The service answered with an error of its own.
core-service-failed = { $service } could not answer now. Try again later.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } gave an answer that { -brand-name } could not read. Try again later.
# "Left out" of a sync with a reading service, beside the title of a book: two books of the
# library, for example two editions, are one book on the service, and only one of them syncs.
core-service-another-book = Another book in this library already syncs with this book on { $service }.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } refused the access. Connect your { $service } account again.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Add a developer key for { $service } in Settings › Reading services first.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Enter the key and the secret.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = This key or secret is too long for { $service }. Check both, then save again.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } did not accept this key and secret. Check both, then save again.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = This file is not a Goodreads library export: it has no column “{ $column }”. Choose the file that Export Library gives.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = This file is not a Goodreads library export: it is not a CSV file. Choose the file that Export Library gives.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = This file is too large for an import: { -brand-name } reads up to { $size } MB and 100,000 books. Nothing was imported. Split the file, then import each part.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = This book was not on currently-reading on { $service } at the last sync. Sync its status with { $service } first.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain or a click on Deny on macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } could not use the Keychain of this Mac. Unlock the Keychain or allow the access, then try again.
   *[other] { -brand-name } could not use the secret store of this computer. Unlock it, then try again.
}
# macOS only: macOS itself refused an item of the Keychain that another version of the app stored.
core-secret-refused = macOS did not let { -brand-name } read a key or a sign-in in the Keychain. Allow the access, then try again.
# Windows only: a stored key or sign-in of a reading service, of a paired device, or of the server
# that Windows can no longer decrypt, for example after a reset of the Windows password.
core-secret-not-decrypted = { -brand-name } could not decrypt a key or a sign-in that it stored on this computer. { -brand-name } keeps the stored data as it is.
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } can’t open “{ $name }”. The file is damaged, or it isn’t a book. Open another copy of the book.
core-open-protected = { -brand-name } can’t open “{ $name }”. The file has copy protection. Open it in an app that supports this protection, for example the app of the store that sold it.
core-open-needs-password = { -brand-name } can’t open “{ $name }”. The file needs a password. Open it in an app that asks for the password, for example a PDF viewer.
core-open-gone = “{ $name }” is no longer there. Find the file, then open it again.
core-open-no-access = { -brand-name } has no access to “{ $name }”. Choose the file again to give { -brand-name } access.
core-open-cannot-read = { -brand-name } can’t read “{ $name }”. Copy the file again, then open the copy.
core-open-folder = “{ $name }” is a folder, not a book file. Choose a book file.
core-open-not-a-book = “{ $name }” is not a book file. Choose a book file.
core-open-too-large = “{ $name }” is too large to open: the limit is { $size } GB.
core-reader-no-epub = { $title } has no EPUB file
core-narration-no-part = This part of the narration is not in the book. Listen from another place.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = The audio of this book is damaged, so it does not play.

### Merge and split of books.

core-omnibus-comic = “{ $title }” is a comic. Comics do not merge or split.
core-omnibus-no-epub = “{ $title }” has no EPUB.
core-omnibus-two-books = A merge needs two or more books.
core-omnibus-check-entry = Check an entry to start a new book.

### The fonts of the reader.

core-font-unreadable = { -brand-name } could not read this file. Choose the font file again.
core-font-damaged = This font file is damaged. Choose another font file.
core-font-exists = { -brand-name } already has a font named “{ $family }”.
core-font-too-many = { -brand-name } cannot keep more fonts. Remove a font first.
core-font-not-kept = { -brand-name } could not keep the font. Try again.
core-font-not-removed = { -brand-name } could not remove the font. Try again.

### Smart shelves.

core-smart-shelf-exists = A shelf has this name.
core-smart-needs-name = A smart shelf needs a name.
core-smart-name-too-long = The name of the shelf is too long. Use a shorter name.
core-smart-rules-too-long = These rules are too long. Remove some rules.
core-smart-needs-rule = A smart shelf needs at least one rule, and each rule must be complete.
core-smart-gone = This smart shelf is gone. Make a new smart shelf.
core-smart-too-many = This library has too many smart shelves. Remove a smart shelf first.
core-smart-name-taken = A smart shelf has this name.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = The book file has no spine image.
core-spine-not-image = The spine is not a JPEG, PNG, GIF, TIFF, WebP, or BMP image. Choose another image.
core-word-none = There is no word to save.
core-notebook-search-too-long = The search is too long: it can have at most { $max } characters.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = American
core-accent-brazilian = Brazilian
core-accent-british = British
core-accent-british-scottish = British · Scottish
core-accent-chinese = Chinese
core-accent-czech = Czech
core-accent-dutch = Dutch
core-accent-finnish = Finnish
core-accent-flemish = Flemish
core-accent-french = French
core-accent-german = German
core-accent-italian = Italian
core-accent-polish = Polish
core-accent-russian = Russian
core-accent-spanish = Spanish

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } could not install readwyn-cli. Try again, or copy the command and run it in Terminal.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli is part of { -brand-name }.app. Install it from the app.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } cannot install readwyn-cli itself. Copy the command and run it in Terminal.
