## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Bibliothèque
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Retour à la bibliothèque
comic-back-to-book = Retour au livre
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Retour à « { $title } »
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Retour à l’ajustement · { $shortcut }
comic-fit-page = Page entière
comic-fit-width = Pleine largeur
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = De droite à gauche
comic-right-to-left-spoken = Cette bande dessinée se lit de droite à gauche
# The pill of private reading, and its text for a screen reader.
comic-private = Lecture privée · rien n’est enregistré
comic-private-spoken = Lecture privée : rien n’est enregistré

### The pages.

comic-page-cant-be-shown = Impossible d’afficher cette page
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Page suivante
comic-previous-page = Page précédente
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = p. { $page } sur { $total }
comic-pages = p. { $first }–{ $last } sur { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Page { $page }
comic-page-spread-spoken = Page { $page }, une double page
comic-place-spread-spoken = { $place }, une double page
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. La page est une image.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Flèche droite, Page suivante ou Espace tourne la page, et Flèche gauche ou Page précédente revient en arrière. Flèche haut et Flèche bas déplacent une page agrandie. { $bookmark } marque la page. { $toolbar } va à la barre d’outils, et Échap revient de là à la page. F1 répète ces touches.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Cette bande dessinée se lit de droite à gauche. Flèche gauche, Page suivante ou Espace tourne la page, et Flèche droite ou Page précédente revient en arrière. Flèche haut et Flèche bas déplacent une page agrandie. { $bookmark } marque la page. { $toolbar } va à la barre d’outils, et Échap revient de là à la page. F1 répète ces touches.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Fin du livre
comic-start-of-book = Début du livre
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = Temps restant : { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } h
comic-time-hours-minutes = { $hours } h { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Signets
# The head of the panel.
comic-bookmarks-title = Signets
# The tooltip of the close button of the panel.
comic-bookmarks-close = Fermer
# A row of the list: "Page 12".
comic-bookmark-page = Page { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = cette page
# The tooltip of the remove button of a row.
comic-bookmark-remove = Retirer le signet
# The line of the empty list.
comic-bookmarks-private = La lecture privée n’enregistre aucun signet.
comic-bookmarks-press = Appuyez sur { $shortcut } pour marquer cette page.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Position dans la bande dessinée
