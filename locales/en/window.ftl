## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Library
window-place-notebook = Notebook
window-place-stats = Stats
window-place-health = Clean up
window-place-sync = Sync
window-place-settings = Settings
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Library, 1 book
   *[other] Library, { $shown } books
}
window-place-notebook-spoken = { $count ->
    [one] Notebook, 1 highlight
   *[other] Notebook, { $shown } highlights
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 word
   *[other] { $shown } words
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = My Words, and your notes on the books
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = A short story of your year, card by card. Every year is in Stats.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 book finished. A short story of your year, card by card. Every year is in Stats.
   *[other] { $count } books finished. A short story of your year, card by card. Every year is in Stats.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 book · See your year
   *[other] { $count } books · See your year
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = See your year
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: Eject device, the options of this device, and the review of its changes.
window-place-health-spoken = { $count ->
    [one] Clean up, 1 finding
   *[other] Clean up, { $shown } findings
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Show sidebar
window-sidebar = Sidebar
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Search titles, authors, series
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Search titles, authors, series
window-shelf-name-placeholder = New shelf
window-find-author-placeholder = Find an author
window-find-tag-placeholder = Find a tag
window-review-placeholder = What did you think of the book?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 says the keys of the window.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = No library
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, a library of { $device }, access: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Switch to another one, or create a new one
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync an e-reader." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = Choose a library. Your access: { $access }
window-libraries-here = { $system ->
    [mac] Libraries on this Mac
   *[other] Libraries on this computer
}
window-create-library = Create library…
window-import-calibre = Import from calibre…
window-use-libraries-here = { $system ->
    [mac] Use the libraries on this Mac
   *[other] Use the libraries on this computer
}
window-use-libraries-other = Use the libraries on another computer…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Manage libraries…
# The title of the device card without a device.
window-no-device = No device
# The buttons of a request to pair.
window-pair-deny = Deny
window-pair-allow = Allow
window-device-access = Give access…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Open Sync
window-device-review = Review changes
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = More for this device
window-device-more-spoken = More for { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Sync
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Eject { $name }
window-importing-calibre = Importing from calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Stop the import from calibre and quit?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Stop the import from { $device } and quit?
window-quit-importing-text = { $count ->
    [one] The import stops after the current book. The book that arrived stays in “{ $library }”.
   *[other] The import stops after the current book. The { $count } books that arrived stay in “{ $library }”.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Stop the imports and quit?
window-quit-imports-text = Each import stops after its current book. The books that arrived stay in their libraries.
window-quit-importing-keep = Keep importing
window-quit-importing-quit = Stop and Quit
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Stopping the import…
# The alert of a quit, or of the close of the last window, while a long task of the user runs in the
# app (QuitWhileTaskRuns.dc.html). Each title names the one task that runs.
window-quit-merge-title = Stop the merge and quit?
window-quit-split-title = Stop the split and quit?
window-quit-add-title = Stop adding books and quit?
window-quit-fetch-title = Stop fetching book details and quit?
window-quit-covers-title = Stop searching for covers and quit?
window-quit-count-title = Stop counting words and quit?
window-quit-convert-title = Stop converting books and quit?
window-quit-check-title = Stop checking the book files and quit?
window-quit-sync-title = Stop the sync and quit?
window-quit-send-title = Stop sending to the device and quit?
window-quit-remove-title = Stop removing the book from the device and quit?
window-quit-eject-title = Stop ejecting the device and quit?
window-quit-restore-title = Stop restoring the backup and quit?
window-quit-goodreads-title = Stop the import from Goodreads and quit?
window-quit-offline-title = Stop downloading the book and quit?
# The same question while several tasks run, or a task beside an import
# (QuitWhileTasksRun.dc.html).
window-quit-tasks-title = Stop these tasks and quit?
# The text below the title of a merge or a split: it changes all of its books, or none.
window-quit-whole-text = If it is not complete, your books stay as they are.
# The text below the title of a task that keeps each finished part.
window-quit-parts-text = What is done so far stays.
# The text below the title of a search for the details or the covers of many books: the user did
# not review what it found.
window-quit-search-text = What a search found so far does not go into your books. You can search again later.
# The text below the title of a task that writes to a connected e-reader.
window-quit-device-text = { -brand-name } first finishes what it writes to the device, for one minute at most. Keep the device connected until { -brand-name } quits.
# The text below the title of several tasks if one of them writes to an e-reader.
window-quit-tasks-device-text = What is done so far stays. If a device is connected, keep it connected until { -brand-name } quits.
# The buttons of these questions. The first one goes back to the app, and the tasks go on.
window-quit-tasks-keep = Keep working
window-quit-tasks-quit = Stop and quit
# The busy line while the app waits for the tasks to stop before it quits.
window-quit-stopping-tasks = Stopping the tasks…
# The alert of a quit, or of the close of the last window, if neither the library nor the disk of
# this computer takes a text that the user typed (QuitNoteNotSaved.dc.html). `$count` counts the
# notes or the reviews.
window-quit-lost-notes-title = { $count ->
    [one] Your note is not saved.
   *[other] Your notes are not saved.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } can’t save it in the library or on this computer. If you quit now, the note is lost.
   *[other] { -brand-name } can’t save them in the library or on this computer. If you quit now, the notes are lost.
}
window-quit-lost-reviews-title = { $count ->
    [one] Your review is not saved.
   *[other] Your reviews are not saved.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } can’t save it in the library or on this computer. If you quit now, the review is lost.
   *[other] { -brand-name } can’t save them in the library or on this computer. If you quit now, the reviews are lost.
}
# The same alert for at least one note and at least one review together.
window-quit-lost-both-title = Your notes and reviews are not saved.
window-quit-lost-both-text = { -brand-name } can’t save them in the library or on this computer. If you quit now, the notes and reviews are lost.
window-quit-lost-quit = Quit Anyway
window-quit-lost-cancel = Cancel
# The alert of a quit that waits 30 seconds for a change whose save does not end
# (QuitStillSaving.dc.html).
window-quit-saving-title = Still saving your changes
window-quit-saving-text = If you quit now, changes that are not saved are lost.
window-quit-saving-keep = Keep waiting
window-quit-saving-quit = Quit anyway
window-waiting-to-send = Waiting to send

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Private reading
# The badge of the card. It shows in capitals.
window-guest-badge = GUEST
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Connected to { $name }
window-guest-unreachable-line = Can’t reach { $name }
window-guest-open = Open and read every book
window-guest-nothing-saved = Nothing is saved: no progress, highlights or ratings

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Error
window-toast-dismiss = Dismiss
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Undo
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Undo is in the toast.
# The end of a toast, or of the line of Settings, with more than three failures.
# $shown is the messages of the first three, each of one or more whole sentences.
window-toast-more-failures = { $more ->
    [one] { $shown } And 1 more problem.
   *[other] { $shown } And { $more } more problems.
}
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Opening the file chooser…
# An error toast, or the message of the Settings window. On Linux a program of the desktop
# shows the file chooser, and some desktops have none: the package xdg-desktop-portal-gtk
# brings it. Windows also shows this after a choice without a file path, such as a phone.
window-chooser-failed = { $system ->
    [mac] The file chooser did not open. Restart { -brand-name }, then try again.
    [windows] { -brand-name } got no file or folder from the file chooser. Choose one on a disk of this computer, then try again.
   *[other] The file chooser did not open. Install xdg-desktop-portal-gtk, then try again.
}
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, libraries on { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Choose a library. Read lets you set the reading status of a book, keep your place, highlight, keep books offline and sync an e-reader.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Opens Other devices in Settings: the connection, your access, and Disconnect.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } is in the sidebar: { $back } three times from the search.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } asks to connect, with the pairing number { $number }. Allow and Deny are in the sidebar: { $back } from the search goes to them. Other devices in Settings also chooses its access.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Showing the libraries on { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = The window now shows { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab goes from the sidebar to the search and the books, and { $back } goes back. The sidebar holds the Library, the Notebook with your highlights and My Words, Stats, and Sync, with the review of an e-reader and Eject device. The arrow keys move from book to book, and Return opens the page of a book. { $menu } opens the menu of a book. { $search } goes to the search. { $add } adds books. { $settings } opens Settings, with the voices, the e-readers and the other devices. Escape goes back to the library. F1 says these keys again.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Left and Right on the tabs show Highlights or My Words. Tab goes to the search, the books, and the list. In the list, Up and Down go from item to item. On a highlight, Return goes to its actions. On a word, Return shows its full entry, and Tab goes to Remove. Escape goes back to the library. F1 says these keys again.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab goes through the actions of the book and to its tabs, and { $back } goes back. Left and Right on the tabs show Overview, Highlights, Review and Details. Overview holds the shelves of the book. Escape goes back to the library. F1 says these keys again.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab goes to the next check box or section, and { $back } goes back. Space checks a check box or chooses a chip. In a section of chips, Left and Right move from chip to chip. Escape closes the filter. F1 says these keys again.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab goes through this page and then the sidebar, and { $back } goes back. Escape goes back to the library. { $search } goes to the search. { $settings } opens Settings. F1 says these keys again.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } could not start
window-start-failed-text = { $reason } Quit { -brand-name } and open it again.
window-start-failed-quit = Quit
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = The system did not open a window for { -brand-name }.
