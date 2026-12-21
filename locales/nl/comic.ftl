## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Bibliotheek
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Terug naar de bibliotheek
comic-back-to-book = Terug naar het boekoverzicht
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Terug naar { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Terug naar passend formaat · { $shortcut }
comic-fit-page = Pagina passend
comic-fit-width = Breedte passend
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Van rechts naar links
comic-right-to-left-spoken = Deze strip lees je van rechts naar links
# The pill of private reading, and its text for a screen reader.
comic-private = Privé lezen · er wordt niets bewaard
comic-private-spoken = Privé lezen: er wordt niets bewaard

### The pages.

comic-page-cant-be-shown = Deze pagina kan niet worden getoond
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Volgende pagina
comic-previous-page = Vorige pagina
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = p. { $page } van { $total }
comic-pages = pp. { $first }–{ $last } van { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Pagina { $page }
comic-page-spread-spoken = Pagina { $page }, een dubbele pagina
comic-place-spread-spoken = { $place }, een dubbele pagina
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. De pagina is een afbeelding.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Met de pijltoets rechts, de Page Down-toets of de spatiebalk ga je naar de volgende pagina, en met de pijltoets links of de Page Up-toets ga je terug. Met de pijltoetsen omhoog en omlaag verschuif je een ingezoomde pagina. Met { $bookmark } zet je een bladwijzer bij de pagina. Met { $toolbar } ga je naar de knoppenbalk, en met de Esc-toets kom je daar terug bij de pagina. F1 zegt deze toetsen opnieuw.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Deze strip lees je van rechts naar links. Met de pijltoets links, de Page Down-toets of de spatiebalk ga je naar de volgende pagina, en met de pijltoets rechts of de Page Up-toets ga je terug. Met de pijltoetsen omhoog en omlaag verschuif je een ingezoomde pagina. Met { $bookmark } zet je een bladwijzer bij de pagina. Met { $toolbar } ga je naar de knoppenbalk, en met de Esc-toets kom je daar terug bij de pagina. F1 zegt deze toetsen opnieuw.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Einde van het boek
comic-start-of-book = Begin van het boek
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = nog { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } u
comic-time-hours-minutes = { $hours } u { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Bladwijzers
# The head of the panel.
comic-bookmarks-title = Bladwijzers
# The tooltip of the close button of the panel.
comic-bookmarks-close = Sluit
# A row of the list: "Page 12".
comic-bookmark-page = Pagina { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = deze pagina
# The tooltip of the remove button of a row.
comic-bookmark-remove = Haal bladwijzer weg
# The line of the empty list.
comic-bookmarks-private = Bij privé lezen wordt geen bladwijzer bewaard.
comic-bookmarks-press = Druk op { $shortcut } om een bladwijzer bij deze pagina te zetten.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Leespositie in de strip
