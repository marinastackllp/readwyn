## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Bibliothek
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Zurück zur Bibliothek
comic-back-to-book = Zurück zum Buch
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Zurück zu { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Wieder einpassen · { $shortcut }
comic-fit-page = Seite einpassen
comic-fit-width = Breite einpassen
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Von rechts nach links
comic-right-to-left-spoken = Dieser Comic wird von rechts nach links gelesen
# The pill of private reading, and its text for a screen reader.
comic-private = Privates Lesen · nichts wird gespeichert
comic-private-spoken = Privates Lesen: Nichts wird gespeichert

### The pages.

comic-page-cant-be-shown = Diese Seite kann nicht angezeigt werden
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Nächste Seite
comic-previous-page = Vorherige Seite
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = S. { $page } von { $total }
comic-pages = S. { $first }–{ $last } von { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Seite { $page }
comic-page-spread-spoken = Seite { $page }, eine Doppelseite
comic-place-spread-spoken = { $place }, eine Doppelseite
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. Die Seite ist ein Bild.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Mit der Pfeiltaste nach rechts, der Taste „Bild ab“ oder der Leertaste blätterst du zur nächsten Seite um, mit der Pfeiltaste nach links oder der Taste „Bild auf“ blätterst du zurück. Die Pfeiltasten nach oben und unten verschieben eine vergrößerte Seite. { $bookmark } setzt ein Lesezeichen für die Seite. { $toolbar } führt zur Symbolleiste, und Esc führt von dort zurück zur Seite. F1 nennt diese Tasten erneut.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Dieser Comic wird von rechts nach links gelesen. Mit der Pfeiltaste nach links, der Taste „Bild ab“ oder der Leertaste blätterst du zur nächsten Seite um, mit der Pfeiltaste nach rechts oder der Taste „Bild auf“ blätterst du zurück. Die Pfeiltasten nach oben und unten verschieben eine vergrößerte Seite. { $bookmark } setzt ein Lesezeichen für die Seite. { $toolbar } führt zur Symbolleiste, und Esc führt von dort zurück zur Seite. F1 nennt diese Tasten erneut.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Ende des Buchs
comic-start-of-book = Anfang des Buchs
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = { $time } übrig
comic-time-minutes = { $minutes } Min.
comic-time-hours = { $hours } Std.
comic-time-hours-minutes = { $hours } Std. { $minutes } Min.

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Lesezeichen
# The head of the panel.
comic-bookmarks-title = Lesezeichen
# The tooltip of the close button of the panel.
comic-bookmarks-close = Schließen
# A row of the list: "Page 12".
comic-bookmark-page = Seite { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = diese Seite
# The tooltip of the remove button of a row.
comic-bookmark-remove = Lesezeichen entfernen
# The line of the empty list.
comic-bookmarks-private = Beim privaten Lesen werden keine Lesezeichen gespeichert.
comic-bookmarks-press = Drücke { $shortcut }, um ein Lesezeichen für diese Seite zu setzen.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Lesestelle im Comic
