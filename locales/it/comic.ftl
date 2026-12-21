## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Biblioteca
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Torna alla biblioteca
comic-back-to-book = Torna al libro
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Torna a { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Torna alla vista adattata · { $shortcut }
comic-fit-page = Adatta alla pagina
comic-fit-width = Adatta alla larghezza
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Da destra a sinistra
comic-right-to-left-spoken = Questo fumetto si legge da destra a sinistra
# The pill of private reading, and its text for a screen reader.
comic-private = Lettura privata · non viene salvato nulla
comic-private-spoken = Lettura privata: non viene salvato nulla

### The pages.

comic-page-cant-be-shown = Impossibile mostrare questa pagina
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Pagina successiva
comic-previous-page = Pagina precedente
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = p. { $page } di { $total }
comic-pages = pp. { $first }–{ $last } di { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Pagina { $page }
comic-page-spread-spoken = Pagina { $page }, una doppia pagina
comic-place-spread-spoken = { $place }, una doppia pagina
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. La pagina è un’immagine.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Freccia destra, Pagina giù o Spazio passano alla pagina successiva e Freccia sinistra o Pagina su tornano indietro. Freccia su e freccia giù spostano una pagina ingrandita. { $bookmark } segna la pagina. { $toolbar } va alla barra degli strumenti ed Esc da lì torna alla pagina. F1 ripete questi tasti.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Questo fumetto si legge da destra a sinistra. Freccia sinistra, Pagina giù o Spazio passano alla pagina successiva e Freccia destra o Pagina su tornano indietro. Freccia su e freccia giù spostano una pagina ingrandita. { $bookmark } segna la pagina. { $toolbar } va alla barra degli strumenti ed Esc da lì torna alla pagina. F1 ripete questi tasti.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Fine del libro
comic-start-of-book = Inizio del libro
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = Tempo rimanente: { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } h
comic-time-hours-minutes = { $hours } h { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Segnalibri
# The head of the panel.
comic-bookmarks-title = Segnalibri
# The tooltip of the close button of the panel.
comic-bookmarks-close = Chiudi
# A row of the list: "Page 12".
comic-bookmark-page = Pagina { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = questa pagina
# The tooltip of the remove button of a row.
comic-bookmark-remove = Rimuovi segnalibro
# The line of the empty list.
comic-bookmarks-private = La lettura privata non salva segnalibri.
comic-bookmarks-press = Premi { $shortcut } per aggiungere un segnalibro a questa pagina.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Punto di lettura nel fumetto
