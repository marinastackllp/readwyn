## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Biblioteca
library-add-books = Agregar libros
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Más formas de agregar libros
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Elegir archivos…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importar de calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importar de Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Abrir
library-loading = Cargando…
# The button of the 3D library, for a screen reader.
library-enter-3d = Entrar en la biblioteca 3D
library-try-again = Reintentar
library-empty = Ningún libro coincide.
library-empty-on-device = Ningún libro de esta lista está en el dispositivo.

### The toolbar, the sort, and the layout.

library-filter = Filtrar
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filtrar
    [one] Filtrar, 1 filtro activo
    [many] Filtrar, { $count } de filtros activos
   *[other] Filtrar, { $count } filtros activos
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Estantes y estantes inteligentes, géneros, etiquetas, autores, series, idiomas y formatos
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Ordenar: { $key }
library-sort-by = Ordenar por
library-sort-newest = Más recientes primero
library-sort-oldest = Más antiguos primero
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Más avanzados primero
library-sort-least-read = Menos avanzados primero
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Mejor valorados primero
library-sort-lowest = Peor valorados primero
library-sort-z-a = De la Z a la A
library-sort-a-z = De la A a la Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Orden: fecha de agregación, más recientes primero
library-group-series = Agrupar series
library-group-series-line = Un recuadro por cada serie
library-layout-grid = Cuadrícula
library-layout-list = Lista
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Estado de lectura
library-tab-all = Todos
library-tab-reading = Leyendo
library-tab-next-up = Próximas lecturas
library-tab-to-read = Por leer
library-tab-read = Leídos
library-tab-did-not-finish = Abandonados
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } con los filtros
# The tabs of the library of another device.
library-offline-all = Todos
library-offline-only = Disponibles sin conexión
# The columns of the list.
library-column-title = Título
library-column-author = Autor
library-column-status = Estado
library-column-progress = Progreso
library-column-rating = Valoración
library-column-last-read = Última lectura
library-column-added = Agregado
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = orden: { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Vista
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Elige el orden de los libros y si los libros de una serie se muestran como un grupo

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = sin estado de lectura
# The language of a book: "in Tamil".
library-book-language = en { $language }
library-book-comic = Cómic
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = número { $number } de la serie { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, estado { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = seleccionado
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = posición { $index } de { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } de sus { $size ->
    [one] { $size } libro
    [many] { $size } de libros
   *[other] { $size } libros
} aquí
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, leídos: { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = disponible sin conexión
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = solo en { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = audiolibro en preparación
library-book-audiobook-ready = audiolibro listo
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Retorno abre su ficha
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Retorno abre la ficha de la serie
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Serie { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Última lectura: { $date }
library-book-not-read = Aún sin leer
library-book-added = Agregado: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Borrar búsqueda
library-search-books = Libros
library-search-authors = Autores
library-search-series = Series
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ para moverte · Retorno para abrir · Esc para cerrar
   *[other] ↑ ↓ para moverte · Intro para abrir · Esc para cerrar
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Retorno
   *[other] Intro
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Ningún libro coincide
    [one] 1 libro coincide
    [many] { $shown } de libros coinciden
   *[other] { $shown } libros coinciden
} con “{ $query }” en títulos, autores y series
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · mostrar solo estos
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, en la pestaña { $tab }. { $all ->
    [0] Tampoco coincide ningún libro en Todos.
    [one] 1 libro coincide en Todos.
    [many] { $shown } de libros coinciden en Todos.
   *[other] { $shown } libros coinciden en Todos.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, resultado { $place } de { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Las teclas de flecha abajo y arriba recorren los resultados; Retorno abre su ficha
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Las teclas de flecha abajo y arriba recorren los resultados; Retorno muestra solo estos libros
library-search-spoken-book = { $title }, libro
library-search-spoken-book-sub = { $title }, { $sub }, libro
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] serie
}, { $books }

### The Filter panel.

library-filter-title = Filtro
# The count of the filters that are on: "2 on".
library-filters-on = Activos: { $count }
library-clear-all = Borrar todo
library-new-smart-shelf = Nuevo estante inteligente
library-filter-shelf = Estante
library-filter-genre = Género
library-filter-tag = Etiqueta
library-filter-author = Autor
library-filter-series = Serie
library-filter-language = Idioma
library-filter-format = Formato
library-filter-no-tag = Ninguna etiqueta tiene este nombre.
library-filter-no-author = Ningún autor tiene este nombre.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. Se muestran { $shown } de { $total } autores. Escribe para encontrar los demás.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. Se muestran { $shown } de { $total } etiquetas. Escribe para encontrar las demás.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } de { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 de { $count }; las teclas de flecha izquierda y derecha van a los demás
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 de { $count }; las teclas de flecha arriba y abajo van a las demás
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = { $kind ->
    [shelf] Los estantes marcados van primero
    [tag] Las etiquetas marcadas van primero
   *[author] Los autores marcados van primero
}
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = estante inteligente
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 elegida
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Ninguna elegida
library-filter-any-series = Cualquier serie
library-show-all-shelves = Mostrar los { $count } estantes
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Editar el estante inteligente { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } de 1 etiqueta · escribe para encontrar más
    [many] { $shown } de { $total } de etiquetas · escribe para encontrar más
   *[other] { $shown } de { $total } etiquetas · escribe para encontrar más
}
library-filter-more-authors = { $count ->
    [one] { $shown } de 1 autor · escribe para encontrar más
    [many] { $shown } de { $total } de autores · escribe para encontrar más
   *[other] { $shown } de { $total } autores · escribe para encontrar más
}
# The button that shows every genre: "All 14".
library-all-genres = Todos los { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Solo libros en { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = En { $name }
library-on-the-device = En el dispositivo
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Enviar al { $maker }
library-send-to-device = Enviar al dispositivo
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Enviar
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Estante: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Idioma: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Género: { $value }
library-chip-tag = Etiqueta: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Mostrando { $shown } de { $books }:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = pestaña { $tab }
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Quita este filtro

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } de { $size }
library-with-read = { $count } · leídos: { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } de { $size } libros aquí
library-series-page-here = { $books } aquí
library-series-start = Empezar { $title }
library-series-continue = Seguir con { $title }
library-series-read-again = Volver a leer { $title }
# The books of a series that the library does not have.
library-series-gap-book = Libro { $number }
library-series-gap-books = Libros del { $from } al { $to }

### The welcome screen.

library-welcome = Te damos la bienvenida a { -brand-name }
library-welcome-lead = Tus libros, tus resaltados y tu lector electrónico, en un solo lugar. Empieza con los libros que ya tienes.
library-welcome-add = Agregar libros
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = Archivos EPUB, MOBI, AZW3, PDF y OEB, y cómics CBZ, CB7 y CBT. Los formatos más antiguos reciben una copia EPUB 3 para la lectura.
library-welcome-choose = Elegir archivos…
library-welcome-import = Importar de calibre
library-welcome-import-line = Conserva portadas, series, etiquetas, valoraciones, reseñas, estantes de Goodreads y tus datos de Kobo. Una sola vez, y calibre queda como está.
library-welcome-remote = Usar las bibliotecas de otro dispositivo
library-welcome-remote-line = { $system ->
    [mac] Tus libros están en otro dispositivo; léelos también en esta Mac.
   *[other] Tus libros están en otro dispositivo; léelos también en este equipo.
}
library-welcome-drop = O suelta archivos de libros en cualquier parte de esta ventana.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = No se encontró ningún libro
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = Encontrado: { $books }, { $size }
library-estimate-short = Menos de un minuto para esta biblioteca.
library-estimate-minutes = { $minutes ->
    [one] Aproximadamente 1 minuto para esta biblioteca.
    [many] Aproximadamente { $minutes } de minutos para esta biblioteca.
   *[other] Aproximadamente { $minutes } minutos para esta biblioteca.
}
library-estimate-hours = { $hours ->
    [one] Aproximadamente 1 hora para esta biblioteca.
    [many] Aproximadamente { $hours } de horas para esta biblioteca.
   *[other] Aproximadamente { $hours } horas para esta biblioteca.
}
library-estimate-hours-minutes = Aproximadamente { $hours ->
    [one] 1 hora
    [many] { $hours } de horas
   *[other] { $hours } horas
} y { $minutes ->
    [one] 1 minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
} para esta biblioteca.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importar
# The same button with the count: "Import 1,204 books".
library-import-books = Importar { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } de { $total }
library-import-headline = Importando { $done } de { $total } { $count ->
    [one] libro
    [many] de libros
   *[other] libros
}
# The book that the import copies now.
library-import-now = ahora: { $title }
library-import-now-copying = ahora: { $title }, copiando
library-import-now-converting = ahora: { $title }, convirtiendo de { $format } a EPUB 3
library-import-note = Los libros aparecen abajo a medida que llegan. Puedes leer y sincronizar mientras se ejecuta la importación.
library-stop-import = Detener importación
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Tiempo restante: menos de un minuto
library-left-about = Tiempo restante: aprox. { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · tiempo restante: { $time }
library-stack-left-short = { $progress } · tiempo restante: menos de un minuto
# The line of the switcher of the libraries during an import.
library-importing = Importando · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] La importación de calibre se detuvo.
    [compact] La liberación de espacio se detuvo.
    [covers] La búsqueda de portadas se detuvo.
   *[details] La búsqueda de detalles se detuvo.
} { $reason }
library-import-stopped = Importación detenida. En { $library }: { $done } de { $books }.
library-imported = Importado en { $library }: { $books }.
library-import-problems = { $count ->
    [one] 1 libro tuvo problemas.
    [many] { $count } de libros tuvieron problemas.
   *[other] { $count } libros tuvieron problemas.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] 1 libro más tuvo problemas.
    [many] { $count } de libros más tuvieron problemas.
   *[other] { $count } libros más tuvieron problemas.
}
library-compact-stopped = Liberación de espacio detenida. No se cambió nada.
library-compacted = Se liberó el espacio de { $library }.
library-covers-stopped = La búsqueda de portadas se detuvo.
library-covers-ended = La búsqueda de portadas terminó.
library-details-stopped = La búsqueda de detalles se detuvo.
library-details-ended = La búsqueda de detalles terminó.

### The library of another device and the status card.

library-unreachable = No se puede contactar con { $name }.
library-unreachable-text = Los libros disponibles sin conexión se siguen abriendo. Tu progreso y tus resaltados se envían a { $name } cuando vuelva a estar disponible. { -brand-name } lo vuelve a intentar cada 30 segundos.
# The Sync button while the other device cannot be reached.
library-sync-needs = La sincronización necesita { $name }
library-sending-to = Enviando a { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } de { $count ->
    [one] 1 cambio hecho sin conexión
    [many] { $shown } de cambios hechos sin conexión
   *[other] { $shown } cambios hechos sin conexión
}
# The levels are names of server-level-*.
library-access-request = Solicita acceso de { $level }. Ahora tiene el nivel { $current }.
library-pair-request = Solicita abrir tus bibliotecas. Recibe el nivel { $level }; puedes cambiarlo en Ajustes.
library-libraries-on = Bibliotecas en { $name }
library-connection-to = Conexión con { $name }…
library-libraries = { $count ->
    [0] Aún no hay bibliotecas
    [one] 1 biblioteca
    [many] { $shown } de bibliotecas
   *[other] { $shown } bibliotecas
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } sin conexión
