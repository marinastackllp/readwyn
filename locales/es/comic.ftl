## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Biblioteca
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Volver a la biblioteca
comic-back-to-book = Volver al libro
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Volver a { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Volver a ajustar · { $shortcut }
comic-fit-page = Ajustar página
comic-fit-width = Ajustar ancho
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = De derecha a izquierda
comic-right-to-left-spoken = Este cómic se lee de derecha a izquierda
# The pill of private reading, and its text for a screen reader.
comic-private = Lectura privada · no se guarda nada
comic-private-spoken = Lectura privada: no se guarda nada

### The pages.

comic-page-cant-be-shown = No se puede mostrar esta página
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Página siguiente
comic-previous-page = Página anterior
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = pág. { $page } de { $total }
comic-pages = págs. { $first }–{ $last } de { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Página { $page }
comic-page-spread-spoken = Página { $page }, una doble página
comic-place-spread-spoken = { $place }, una doble página
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. La página es una imagen.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = La flecha derecha, Avanzar página o Espacio pasan a la página siguiente, y la flecha izquierda o Retroceder página vuelven a la anterior. Las teclas de flecha arriba y abajo mueven una página ampliada. { $bookmark } marca la página. { $toolbar } va a la barra de herramientas, y Escape vuelve desde allí a la página. F1 vuelve a decir estas teclas.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Este cómic se lee de derecha a izquierda. La flecha izquierda, Avanzar página o Espacio pasan a la página siguiente, y la flecha derecha o Retroceder página vuelven a la anterior. Las teclas de flecha arriba y abajo mueven una página ampliada. { $bookmark } marca la página. { $toolbar } va a la barra de herramientas, y Escape vuelve desde allí a la página. F1 vuelve a decir estas teclas.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Fin del libro
comic-start-of-book = Principio del libro
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = Tiempo restante: { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } h
comic-time-hours-minutes = { $hours } h { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Marcadores
# The head of the panel.
comic-bookmarks-title = Marcadores
# The tooltip of the close button of the panel.
comic-bookmarks-close = Cerrar
# A row of the list: "Page 12".
comic-bookmark-page = Página { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = esta página
# The tooltip of the remove button of a row.
comic-bookmark-remove = Quitar marcador
# The line of the empty list.
comic-bookmarks-private = La lectura privada no guarda marcadores.
comic-bookmarks-press = Presiona { $shortcut } para marcar esta página.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Punto de lectura del cómic
