## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Library
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Back to the library
comic-back-to-book = Back to the book
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Back to { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Back to fit · { $shortcut }
comic-fit-page = Fit page
comic-fit-width = Fit width
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Right to left
comic-right-to-left-spoken = This comic reads from right to left
# The pill of private reading, and its text for a screen reader.
comic-private = Private reading · nothing is saved
comic-private-spoken = Private reading: nothing is saved

### The pages.

comic-page-cant-be-shown = This page can’t be shown
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Next page
comic-previous-page = Previous page
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = p. { $page } of { $total }
comic-pages = pp. { $first }–{ $last } of { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Page { $page }
comic-page-spread-spoken = Page { $page }, a double-page spread
comic-place-spread-spoken = { $place }, a double-page spread
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. The page is a picture.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Right arrow, Page Down, or Space turns to the next page, and Left arrow or Page Up turns back. Up and Down move a zoomed page. { $bookmark } marks the page. { $toolbar } goes to the toolbar, and Escape there comes back to the page. F1 says these keys again.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = This comic reads from right to left. Left arrow, Page Down, or Space turns to the next page, and Right arrow or Page Up turns back. Up and Down move a zoomed page. { $bookmark } marks the page. { $toolbar } goes to the toolbar, and Escape there comes back to the page. F1 says these keys again.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = End of the book
comic-start-of-book = Start of the book
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = { $time } left
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } h
comic-time-hours-minutes = { $hours } h { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Bookmarks
# The head of the panel.
comic-bookmarks-title = Bookmarks
# The tooltip of the close button of the panel.
comic-bookmarks-close = Close
# A row of the list: "Page 12".
comic-bookmark-page = Page { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = this page
# The tooltip of the remove button of a row.
comic-bookmark-remove = Remove bookmark
# The line of the empty list.
comic-bookmarks-private = Private reading saves no bookmark.
comic-bookmarks-press = Press { $shortcut } to mark this page.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Place in the comic
