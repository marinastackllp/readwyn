## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Status
sync-field-progress = Progress
sync-field-rating = Rating
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Time read
# What a row of the preview does.
sync-action-add = Add
sync-action-update = Update
sync-action-delete = Delete
sync-action-keep = Keep
sync-action-set = Set
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Add
sync-change-update = Update
sync-change-delete = Delete
sync-change-keep = Keep
# The thing that a change changes: "Add · Note".
sync-item-note = Note
sync-item-highlight = Highlight
sync-item-colour = Colour
sync-item-date = Date
sync-item-word = Word
sync-item-shelf = Shelf

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Model
sync-feature-firmware = Firmware version
sync-feature-progress = Progress
sync-feature-status = Reading status
sync-feature-rating = Rating
sync-feature-time-read = Time read
sync-feature-progress-to-device = Progress to the device
sync-feature-reading-to-device = Reading status and rating to the device
sync-feature-highlight-colours = Highlight colours
sync-feature-highlight-deletions = Highlight deletions
sync-feature-highlights-to-device = Highlights and notes to the device
sync-feature-my-words = My Words
sync-feature-my-words-to-device = My Words to the device
sync-feature-collections = Shelves as collections
sync-feature-collections-to-device = Shelves to the device
# The title of a sync in the history.
sync-record-from-device = Device → { -brand-name }
sync-record-to-device = { -brand-name } → Device
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = File
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = progress
sync-carries-highlights = highlights
sync-carries-notes = notes
sync-carries-status = status
sync-carries-rating = rating
# How long the reader read the book.
sync-carries-time-read = time read
sync-carries-shelves = shelves
sync-carries-my-words = My Words

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Device → { -brand-name }
sync-rules-app-device = { -brand-name } → Device
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Review again
sync-rules-review = Review
sync-rules-counted-again-after-last-sync = Counted again after the last sync.
sync-rules-connected = Connected
sync-rules-app-can-see-model-books = { -brand-name } can see the model and your books after you give access.
sync-rules-not-yet-added-by-device = not yet added by the device
sync-rules-not-opened = not opened
sync-rules-on-the-sd-card = on the SD card
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Shelves, ratings, reviews and dates read
sync-rules-convert-epub-kepub-when-sending = Convert EPUB to KEPUB when sending
sync-rules-kobos-own-format-better-page = Kobo’s own format: better page numbers and reading statistics. The text stays the same.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Send books as personal documents
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = The Kindle lists them under Documents, not Books.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Keep finished books
sync-rules-device-app-leaves-out-status = Device → { -brand-name } does not change the status, progress or time read of a book that is 100% read in { -brand-name }.
sync-rules-merge-highlights-notes-words = Merge highlights, notes and words
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Off replaces them, so each book on the target ends up exactly like the source.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Allow access in the browser, then finish connecting.
sync-rules-not-connected = Not connected
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Needs a developer key · Settings › Reading services
sync-rules-connected-needs-access = Connected · needs access
sync-rules-connected-up-to-date = Connected · up to date
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html, SyncMtpNoStorage.dc.html).
sync-rules-connected-busy = Connected · busy
sync-rules-connected-in-use = Connected · in use
sync-rules-connected-no-permission = Connected · no permission
sync-rules-connect-kobo-kindle-usb-cable = Connect a Kobo or a Kindle with a USB cable
sync-rules-in-app = in { -brand-name }
sync-rules-on-the-device = on the device
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = None
sync-rules-no-note = No note
sync-rules-a-shelf-in-app = a shelf in { -brand-name }
sync-rules-not-device-replacing-deletes-here = Not on the device. Replacing deletes it here.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = not ticked

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Connected.
sync-state-allow-access-browser-then-click = Allow access in the browser, then click Finish connecting.
sync-state-disconnected = Disconnected.
sync-state-apply = Apply

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Sync
sync-screen-eject-device = Eject device
sync-screen-no-device-connected = No device connected
sync-screen-connect-kobo-kindle-sync-reads = Connect your Kobo or Kindle with a USB cable. On a Kobo, tap Connect on its screen. A sync only reads the device until you review it.
sync-screen-options = Options
sync-screen-your-devices = Your e-readers
sync-screen-finder-window-opens-at-device = A Finder window opens at the device. Click Allow.
sync-screen-choose-what-to-sync = Choose what to sync
sync-screen-run-either-direction-first-only = Run either direction first, or only one. You see every change before anything is written.
sync-screen-where-two-differ-target-takes = Where the two differ, the target takes the source’s value.
sync-screen-so-order-matters-after-you = So the order matters: after you apply one direction, the other counts its changes again.
sync-screen-up-to-date = Up to date
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = No book is on both sides yet
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Send a book to the { $maker } first
sync-screen-how-to-send = A sync does not copy books. In the library, point at a cover and click “{ $button }”.
# The button of the notice: it shows the library.
sync-screen-open-library = Open library
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = No changes
sync-screen-counting-changes = Counting changes…
# A direction card if the count of the changes failed (SyncCountFailed.dc.html). The card shows
# the reason under it, in whole sentences (fault.ftl).
sync-screen-count-failed = Could not count the changes
sync-screen-hide = Hide
sync-screen-show = Show
# Under the line of the books that only the device has, beside sync-device-only-import.
sync-device-only-note = { $count ->
    [one] A sync skips it. Import it to read it here and to sync it.
   *[other] A sync skips them. Import them to read them here and to sync them.
}
# Opens the sheet that brings these books into the library.
sync-device-only-import = Import…
sync-screen-app-leaves-these-out-every = { -brand-name } leaves these out of every sync with this device.
sync-screen-options-for-this-device = Options for this device
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Until the first sync or send of this device, these switches change the defaults of Settings › E-readers, for every e-reader without options of its own.
sync-screen-reading-services = Reading services
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Disconnect…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Cancel
sync-screen-recent-syncs = Recent syncs
sync-screen-wait = Wait
sync-screen-stop-and-eject = Stop and eject
sync-screen-wait-sync-finish-before-you = Wait for the sync to finish before you unplug it, or the device may lose its highlights.
sync-screen-ejecting-the-device = Ejecting the device
# The toast of an eject while { -brand-name } still writes to the device. The toast adds "…".
sync-screen-ejecting-after-the-write = Waiting for { -brand-name } to finish writing, then ejecting the device
sync-screen-allow = Allow
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Rename…
sync-screen-rename-spoken = Rename { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Name of the device
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Save

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Merge highlights, notes and words
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Keep finished books
sync-review-review-the-sync = Review the sync
sync-review-nothing-change-device-app-agree = Nothing to change: the device and { -brand-name } agree.
# A line of the review and of the direction card: the sync finds where earlier highlights
# are in the text of the book.
sync-review-places = { $count ->
    [one] Finds the place of 1 highlight
   *[other] Finds the place of { $count } highlights
}
sync-review-left-out = Left out

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Experimental

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Reading the device
sync-ui-actions-syncing = Syncing
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Connecting

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = device
sync-not-available = Not available on this { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Not available on this device
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = The { $maker } is busy
sync-blocked-held = Another program uses the { $maker }
sync-blocked-no-permission = { -brand-name } cannot open the { $maker }
sync-try-again = Try again
sync-changes = { $count ->
    [one] 1 change
   *[other] { $count } changes
}
sync-in-books = { $count ->
    [one] in 1 book
   *[other] in { $count } books
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Review { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Counted again after the last sync: { $books } no longer moves back.
sync-counted-again-many = Counted again after the last sync: { $books } no longer move back.
sync-nothing-goes = Nothing goes from the library to this { $maker }. The list below tells why.
# The same text for a device without a model name.
sync-nothing-goes-device = Nothing goes from the library to this device. The list below tells why.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Send and remove books on their book pages: EPUB, PDF, and TXT go into the folder Books, and a book of a shelf into a folder of the shelf. Nothing else goes to this Tolino. The list below tells why.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } and { $last }
# $library is the name of the open library.
sync-bring = Bring { $list } from the { $maker } into { $library }.
sync-send = Send { $list } from { $library } to the { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = The { $maker } adds the books you sent when you eject it. Eject it, let it finish, and connect it again to send these changes.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Applied { $changes } { $when }.
sync-applied-unticked = { $applied } { $count } left unticked.
# The text of a direction card and the toast after a sync that only found places.
sync-places-found = { $count ->
    [one] Found the place of 1 highlight.
   *[other] Found the place of { $count } highlights.
}
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 book on the device
   *[other] { $count } books on the device
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 sent, added after you eject
   *[other] { $count } sent, added after you eject
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Eject to add 1 book
   *[other] Eject to add { $count } books
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] 1 more e-reader is connected
   *[other] { $count } more e-readers are connected
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } free
sync-firmware = firmware { $version }
sync-since = syncing since { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 book synced
   *[other] { $count } books synced
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Choose what to sync · { $changes }
sync-menu-sync-up-to-date = Choose what to sync · up to date
sync-connected-over = Connected over { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = this library
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } on { $device } is not in { $library }
   *[other] { $books } on { $device } are not in { $library }
}
sync-read-on-device = { $percent } read on the device
# A time of a sync: "Today, 14:02".
sync-today-at = Today, { $time }
sync-yesterday-at = Yesterday, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = today, { $time }
sync-yesterday-at-in-line = yesterday, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = today
sync-yesterday = yesterday
sync-last-synced = last synced { $when }
sync-service-line = { $what } · last synced { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Finish connecting { $name }
sync-connect = Connect { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Add key…
# The result of a sync in the list of recent syncs.
sync-applied = { $changes } applied
sync-applied-left-out = { $changes } applied · { $left_out } left out
sync-books-changed = { $count ->
    [one] 1 book changed
   *[other] { $count } books changed
}
sync-connected-changes = Connected · { $changes } to review
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Connected · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 change from the { $maker }
   *[other] { $count } changes from the { $maker }
}
sync-changes-to-maker = { $count ->
    [one] 1 change to the { $maker }
   *[other] { $count } changes to the { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Connected · 1 book not in this library
   *[other] Connected · { $count } books not in this library
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Last: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }” stays { $place }; merging deletes nothing.
sync-on-maker = on the { $maker }
sync-shelf-stays = The book stays in “{ $shelf }” { $place }; merging deletes nothing.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = the book leaves { $place }
sync-collection-on = a collection on the { $maker }
sync-moves-back = The { $maker } is ahead. This moves it back to { $to }. Run Device → { -brand-name } first to keep { $keep }.
sync-here = here
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · changed { $side } later
sync-changed-later-on = · changed { $side } later, on { $date }
sync-not-in-app = Not in { -brand-name }. Replacing deletes it from the { $maker }.
sync-highlight-stays = Stays { $place }; merging deletes nothing.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = { $on } ticked
sync-kept = { $kept } kept by merging
sync-ticked-of = { $on } of { $all ->
    [one] 1 change
   *[other] { $all } changes
} ticked
sync-left-out-word = Word · “{ $word }”
sync-left-out-highlight = Highlight · { $title }
sync-left-out-shelf = Shelf · “{ $shelf }”
# The same group: the sync leaves out this whole part of the device
# (SyncReviewNoneLeftOut.dc.html). The reason beside it is core-sync-highlights-left-out,
# core-sync-highlights-not-written, or the one of another part.
sync-left-out-all-highlights = Highlights
sync-left-out-all-ratings = Ratings
sync-left-out-all-reading = Reading progress
sync-left-out-all-collections = Collections
sync-left-out-all-words = My Words
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Applied { $changes } from { $device }.
sync-applied-to = Applied { $changes } to { $device }.
sync-backed-up-kobo = The device database is backed up.
sync-backed-up-kindle = The Kindle’s files are backed up.
sync-review-subtitle = { $device } · tick what to change. Nothing is written until you apply.
sync-quote-note = Note: “{ $note }”
sync-still-writing = { -brand-name } is still writing to the { $maker }
sync-state-sent-received = Sent { $sent ->
    [one] 1 book
   *[other] { $sent } books
}, received { $received ->
    [one] 1 book
   *[other] { $received } books
}.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 book was not synced. { $first }
   *[other] { $count } books were not synced. The first: { $first }
}
sync-state-ejected = Ejected { $name }. You can unplug it.
sync-state-apply-changes = { $count ->
    [one] Apply 1 change
   *[other] Apply { $count } changes
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Select { $name } itself.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· these don’t sync
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Give { -brand-name } access to { $name }
sync-screen-pick-once = macOS asks you to pick the device once. { -brand-name } remembers it, so you won’t see this again for this { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS asks you to pick the device once. { -brand-name } remembers it, so you won’t see this again for this device.
sync-screen-select = Select { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Up to date. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = No book is on both sides yet. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-places = { $places }. { $text }
sync-direction-spoken-counting = Counting changes. { $text }
# The same card for a screen reader. $reason is the reason in whole sentences.
sync-direction-spoken-count-failed = Could not count the changes. { $reason } { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = No changes. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 book on { $device } is not in this library
   *[other] { $count } books on { $device } are not in this library
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Changes
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = { $old } to { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, new
sync-review-change-changed-spoken = { $field }, changed
sync-review-change-deleted-spoken = { $field }, to delete
sync-review-change-kept-spoken = { $field }, kept
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = about page { $page }
sync-review-page-spoken = page { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 star
   *[other] { $count } stars
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = synced with { -brand-name } since { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = On keeps the highlights, notes and words that only the receiving side has. Off replaces them, so each book ends up the same in the library and on the { $maker }.
sync-merge-spoken-from-device = On keeps the highlights, notes and words that only the library has. Off replaces them, so each book in the library ends up exactly like on the { $maker }.
sync-merge-spoken-to-device = On keeps the highlights, notes and words that only the { $maker } has. Off replaces them, so each book on the { $maker } ends up exactly like in the library.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = On keeps the books that are 100% read in the library finished: a sync from the { $maker } leaves out their status, progress and time read. Off takes them from the { $maker }, also for a finished book.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Books that are not in this library
sync-device-book-spoken = { $title }, by { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] status
   *[other] { $count } changes of the status
}
sync-review-kind-progress = { $count ->
    [one] progress
   *[other] { $count } changes of the progress
}
sync-review-kind-rating = { $count ->
    [one] rating
   *[other] { $count } changes of the rating
}
sync-review-kind-time-read = { $count ->
    [one] time read
   *[other] { $count } changes of the time read
}
sync-review-kind-highlight = { $count ->
    [one] 1 highlight
   *[other] { $count } highlights
}
sync-review-kind-note = { $count ->
    [one] 1 note
   *[other] { $count } notes
}
sync-review-kind-colour = { $count ->
    [one] 1 colour
   *[other] { $count } colours
}
sync-review-kind-date = { $count ->
    [one] 1 date
   *[other] { $count } dates
}
sync-review-kind-word = { $count ->
    [one] 1 word
   *[other] { $count } words
}
sync-review-kind-shelf = { $count ->
    [one] 1 shelf
   *[other] { $count } shelves
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, SyncServiceReviewNoneLeftOut.dc.html, and
# SyncServiceReviewNoneNoMatch.dc.html). $service is the name of the service, for example
# "Goodreads".
sync-service-review-subtitle-changes = { $service } · tick the changes to sync. Nothing is sent until you sync.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Not on { $service } yet
sync-service-review-removed-on-service = Removed from { $service }
# The line of a book whose Goodreads ID names one edition while the account has another edition of
# the same work (SyncServiceReviewEdition.dc.html). The change below it is "Update · Edition".
sync-service-review-other-edition = Another edition is on { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = changed on { $service } on { $date }
sync-service-review-ticked-changes = { $on } of { $all ->
    [one] 1 change
   *[other] { $all } changes
} ticked
sync-service-review-sync-changes = { $count ->
    [one] Sync 1 change
   *[other] Sync { $count } changes
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } changes these together.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Progress
sync-service-review-progress-tail = { "\u00A0" }· not part of the sync
sync-service-review-progress-note = The sync does not send progress. To send the progress of a book, use “Send progress to { $service }” in the menu of the book.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · last sent { $last }% on { $date }
sync-service-review-progress-never = { $percent }% · never sent
sync-service-review-review-date = { $service } dates a new or changed review with the day that it gets the review.
# The warning under a changed review of which the library has only the start: the service gives
# only the first 300 characters. “Import from Goodreads” is import-goodreads-title.
sync-service-review-long-review = { $service } has more of this review than { -brand-name }. If you send this change, the rest of the review on { $service } will be lost. “Import from Goodreads” brings the full text.
# The warning under "Update · Edition" of a book that the user reads or read: the old edition on the
# service keeps what the switch cannot move.
sync-service-review-leaves-reads = { $service } keeps earlier reads and progress updates with the old edition. Only the last read moves to the new one.
sync-service-review-fetching = Reading your { $service } shelves…
sync-service-review-fetching-note = { $service } takes one request a second, so a large library takes some time.
sync-service-review-nothing = Nothing to sync
sync-service-review-nothing-note = Your shelves, ratings, reviews and dates read are the same in { -brand-name } and on { $service }.
sync-service-review-nothing-left-out-note = The other books are the same in { -brand-name } and on { $service }.
# The books with reading data that have no match on the service, so the sync cannot compare them.
sync-service-review-no-match = { $count ->
    [one] 1 book
   *[other] { $count } books
} could not be matched on { $service }.
sync-service-review-done = Done
# The fields of a change in the review: "Update · Rating".
sync-service-field-edition = Edition
sync-service-field-status = Status
sync-service-field-shelf = Shelf
sync-service-field-rating = Rating
sync-service-field-review = Review
sync-service-field-spoilers = Spoilers
sync-service-field-date-read = Date read
# The old and the new edition of "Update · Edition" if both have the same title. $id is the number
# of the edition on the service, for an edition without an ISBN.
sync-service-edition-isbn = { $title } · ISBN { $isbn }
sync-service-edition-id = { $title } · ID { $id }
sync-service-spoilers-yes = Contains spoilers
sync-service-spoilers-no = No spoilers
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 book changed after the review and stayed out: sync again to see it.
   *[other] { $count } books changed after the review and stayed out: sync again to see them.
}
sync-service-review-sync-plain = Sync
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Syncing with { $service }…
sync-service-syncing-changes = { $count ->
    [one] 1 change ticked
   *[other] { $count } changes ticked
} · nothing else changes.
sync-service-syncing-send-take = Sending { $sent ->
    [one] 1 book
   *[other] { $sent } books
} and taking { $taken ->
    [one] 1 book
   *[other] { $taken } books
}
sync-service-syncing-send = Sending { $sent ->
    [one] 1 book
   *[other] { $sent } books
}
sync-service-syncing-take = Taking { $taken ->
    [one] 1 book
   *[other] { $taken } books
}
sync-service-syncing-note = { $service } takes one request a second, so each book takes a few seconds. Keep the app open until the sync ends.
sync-service-syncing-button = Syncing…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Synced with { $service }
sync-service-done-counts = Sent { $sent ->
    [one] 1 book
   *[other] { $sent } books
}, received { $received ->
    [one] 1 book
   *[other] { $received } books
}
sync-service-done-sent-books = Sent { $sent ->
    [one] 1 book
   *[other] { $sent } books
}
sync-service-done-received-books = Received { $received ->
    [one] 1 book
   *[other] { $received } books
}
sync-service-done-nothing = Nothing was sent or received.
sync-service-done-sent = Sent to { $service }
sync-service-done-received = Received from { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 book
   *[other] { $count } books
}
sync-service-done-didnt-sync = { " " }· these didn’t sync
sync-service-done-added = Added to { $service }
sync-service-left-unticked = Not ticked. The next review shows it again.
sync-service-left-changed = Changed after the review. Sync again to see the change.
sync-service-left-while-syncing = Changed while the sync ran. The next sync sends the change.
# The error of Rename… of a device. core-device-not-renamed shows alone.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the device.
sync-device-name-not-saved = The name of the device was not saved. { $reason }
# The error of the review of a sync, before the sync starts.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-changes-not-loaded = The changes of the sync did not load. { $reason }
# The error if the user lets the app read a folder that macOS protects.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-folder-access-not-saved = The access to the folder was not saved. { $reason }
# The error of a sync with an e-reader or a reading service.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-not-complete = The sync did not complete. { $reason }
# The error of Eject.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-not-ejected = The device was not ejected. { $reason }
# The error of the page of an e-reader.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-not-loaded = The state of the device did not load. { $reason }
# The error of Connect for a reading service.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-service-not-connected = The service was not connected. { $reason }
# The error of Disconnect for a reading service.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-service-not-disconnected = The service was not disconnected. { $reason }
# The error of the list of the reading services.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
sync-services-not-loaded = The services did not load. { $reason }
