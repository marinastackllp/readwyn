window-place-library = Library
window-place-notebook = Notebook
window-place-stats = Stats
window-place-health = Clean up
window-place-sync = Sync
window-place-settings = Settings
window-place-library-spoken = { $count ->
    [one] Library, 1 book
   *[other] Library, { $shown } books
}
window-place-notebook-spoken = { $count ->
    [one] Notebook, 1 highlight
   *[other] Notebook, { $shown } highlights
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 word
   *[other] { $shown } words
}
window-place-notebook-description = My Words, and your notes on the books
window-place-year-review-description = A short story of your year, card by card. Every year is in Stats.
window-place-year-review-description-books = { $count ->
    [one] 1 book finished. A short story of your year, card by card. Every year is in Stats.
   *[other] { $count } books finished. A short story of your year, card by card. Every year is in Stats.
}
window-year-review-line = { $count ->
    [one] 1 book · See your year
   *[other] { $count } books · See your year
}
window-year-review-line-see = See your year
window-sync-description = { $device }: Eject device, the options of this device, and the review of its changes.
window-place-health-spoken = { $count ->
    [one] Clean up, 1 finding
   *[other] Clean up, { $shown } findings
}
window-show-sidebar = Show sidebar
window-sidebar = Sidebar
window-title = { -brand-name }
window-search-placeholder = Search titles, authors, series
window-search-spoken = Search titles, authors, series
window-shelf-name-placeholder = New shelf
window-find-author-placeholder = Find an author
window-find-tag-placeholder = Find a tag
window-review-placeholder = What did you think of the book?
window-search-description = F1 says the keys of the window.

window-no-library = No library
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, a library of { $device }, access: { $level }
window-switcher-switch-or-create = Switch to another one, or create a new one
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
window-manage-libraries = Manage libraries…
window-no-device = No device
window-pair-deny = Deny
window-pair-allow = Allow
window-device-access = Give access…
window-device-open-sync = Open Sync
window-device-review = Review changes
window-device-more = More for this device
window-device-more-spoken = More for { $device }
window-device-menu-sync = Sync
window-eject-device = Eject { $name }
window-importing-calibre = Importing from calibre
window-quit-importing-title = Stop the import from calibre and quit?
window-quit-importing-device-title = Stop the import from { $device } and quit?
window-quit-importing-text = { $count ->
    [one] The import stops after the current book. The book that arrived stays in “{ $library }”.
   *[other] The import stops after the current book. The { $count } books that arrived stay in “{ $library }”.
}
window-quit-imports-title = Stop the imports and quit?
window-quit-imports-text = Each import stops after its current book. The books that arrived stay in their libraries.
window-quit-importing-keep = Keep importing
window-quit-importing-quit = Stop and Quit
window-quit-stopping-import = Stopping the import…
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
window-quit-tasks-title = Stop these tasks and quit?
window-quit-whole-text = If it is not complete, your books stay as they are.
window-quit-parts-text = What is done so far stays.
window-quit-search-text = What a search found so far does not go into your books. You can search again later.
window-quit-device-text = { -brand-name } first finishes what it writes to the device, for one minute at most. Keep the device connected until { -brand-name } quits.
window-quit-tasks-device-text = What is done so far stays. If a device is connected, keep it connected until { -brand-name } quits.
window-quit-tasks-keep = Keep working
window-quit-tasks-quit = Stop and quit
window-quit-stopping-tasks = Stopping the tasks…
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
window-quit-lost-both-title = Your notes and reviews are not saved.
window-quit-lost-both-text = { -brand-name } can’t save them in the library or on this computer. If you quit now, the notes and reviews are lost.
window-quit-lost-quit = Quit Anyway
window-quit-lost-cancel = Cancel
window-quit-saving-title = Still saving your changes
window-quit-saving-text = If you quit now, changes that are not saved are lost.
window-quit-saving-keep = Keep waiting
window-quit-saving-quit = Quit anyway
window-waiting-to-send = Waiting to send

window-guest-private = Private reading
window-guest-badge = GUEST
window-guest-connected-line = Connected to { $name }
window-guest-unreachable-line = Can’t reach { $name }
window-guest-open = Open and read every book
window-guest-nothing-saved = Nothing is saved: no progress, highlights or ratings

window-toast-error = Error
window-toast-dismiss = Dismiss
window-toast-undo = Undo
window-toast-held-spoken = { $text } Undo is in the toast.
window-toast-more-failures = { $more ->
    [one] { $shown } And 1 more problem.
   *[other] { $shown } And { $more } more problems.
}
window-chooser-opens = Opening the file chooser…
window-chooser-failed = { $system ->
    [mac] The file chooser did not open. Restart { -brand-name }, then try again.
    [windows] { -brand-name } got no file or folder from the file chooser. Choose one on a disk of this computer, then try again.
   *[other] The file chooser did not open. Install xdg-desktop-portal-gtk, then try again.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, libraries on { $name }
window-switcher-description-remote-read = Choose a library. Read lets you set the reading status of a book, keep your place, highlight, keep books offline and sync an e-reader.
window-connection-description = Opens Other devices in Settings: the connection, your access, and Disconnect.
window-device-status-spoken = { $device }, { $line }. { $action } is in the sidebar: { $back } three times from the search.
window-pair-request-spoken = { $name } asks to connect, with the pairing number { $number }. Allow and Deny are in the sidebar: { $back } from the search goes to them. Other devices in Settings also chooses its access.
window-remote-status-spoken = Showing the libraries on { $name }.
window-library-opened-spoken = The window now shows { $place }.
window-keys-spoken = Tab goes from the sidebar to the search and the books, and { $back } goes back. The sidebar holds the Library, the Notebook with your highlights and My Words, Stats, and Sync, with the review of an e-reader and Eject device. The arrow keys move from book to book, and Return opens the page of a book. { $menu } opens the menu of a book. { $search } goes to the search. { $add } adds books. { $settings } opens Settings, with the voices, the e-readers and the other devices. Escape goes back to the library. F1 says these keys again.
window-keys-notebook-spoken = Left and Right on the tabs show Highlights or My Words. Tab goes to the search, the books, and the list. In the list, Up and Down go from item to item. On a highlight, Return goes to its actions. On a word, Return shows its full entry, and Tab goes to Remove. Escape goes back to the library. F1 says these keys again.
window-keys-book-spoken = Tab goes through the actions of the book and to its tabs, and { $back } goes back. Left and Right on the tabs show Overview, Highlights, Review and Details. Overview holds the shelves of the book. Escape goes back to the library. F1 says these keys again.
window-keys-filter-spoken = Tab goes to the next check box or section, and { $back } goes back. Space checks a check box or chooses a chip. In a section of chips, Left and Right move from chip to chip. Escape closes the filter. F1 says these keys again.
window-keys-place-spoken = Tab goes through this page and then the sidebar, and { $back } goes back. Escape goes back to the library. { $search } goes to the search. { $settings } opens Settings. F1 says these keys again.
window-start-failed-title = { -brand-name } could not start
window-start-failed-text = { $reason } Quit { -brand-name } and open it again.
window-start-failed-quit = Quit
window-start-failed-no-window = The system did not open a window for { -brand-name }.
