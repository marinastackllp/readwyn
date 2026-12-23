## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Por leer
book-status-next-up = Próxima lectura
book-status-reading = Leyendo
book-status-read = Leído
book-status-did-not-finish = Abandonado
# The first button of the book page.
book-action-read = Leer
book-action-continue = Seguir leyendo
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Volver a leer
book-action-read-privately = Leer en privado
book-action-open = Abrir
# The kinds of book in the filter of the library.
book-kind-ebooks = Libros electrónicos
book-kind-comics = Cómics

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Accesibilidad
# The line at the top of the tab.
book-accessibility-lead = Lo que la editorial de este archivo de libro declara sobre su accesibilidad.
# The tab while the metadata loads.
book-accessibility-loading = Cargando…
# A group or a statement without metadata.
book-accessibility-no-information = No hay información disponible

## The titles of the groups.

book-accessibility-ways-of-reading = Formas de lectura
book-accessibility-conformance = Conformidad
book-accessibility-navigation = Navegación
book-accessibility-rich-content = Contenido enriquecido
book-accessibility-hazards = Riesgos
book-accessibility-summary = Resumen de accesibilidad
book-accessibility-legal = Consideraciones legales
book-accessibility-additional = Información adicional de accesibilidad
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Información detallada de conformidad

## Ways of reading.

book-accessibility-visual-modifiable = Se puede modificar la apariencia
book-accessibility-visual-unmodifiable = No se puede modificar la apariencia
book-accessibility-visual-unknown = No hay información disponible sobre si se puede modificar la apariencia
book-accessibility-nonvisual-readable = Se puede leer en voz alta o en braille dinámico
book-accessibility-nonvisual-not-fully = No se puede leer por completo en voz alta ni en braille dinámico
book-accessibility-nonvisual-none = No se puede leer en voz alta ni en braille dinámico
book-accessibility-nonvisual-unknown = No hay información disponible sobre la lectura no visual
book-accessibility-alt-text = Tiene texto alternativo
book-accessibility-audio-synchronized = Audio pregrabado sincronizado con el texto
book-accessibility-audio-only = Solo audio pregrabado
book-accessibility-audio-clips = Fragmentos de audio pregrabado

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Esta publicación cumple los estándares mínimos de accesibilidad
book-accessibility-conformance-aa = Esta publicación cumple los estándares de accesibilidad aceptados
book-accessibility-conformance-aaa = Esta publicación supera los estándares de accesibilidad aceptados
book-accessibility-conformance-unknown = No se puede determinar la conformidad de esta publicación con los estándares de accesibilidad aceptados
book-accessibility-certifier = La publicación fue certificada por { $certifier }
book-accessibility-credential = La credencial del certificador es { $credential }
book-accessibility-claim = Esta publicación declara cumplir EPUB Accessibility { $epub } WCAG { $wcag } nivel { $level }
book-accessibility-certified-on = La publicación fue certificada el { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Más información en el informe del certificador

## Navigation.

book-accessibility-toc = Tabla de contenido
book-accessibility-index = Índice
book-accessibility-headings = Encabezados
book-accessibility-page-navigation = Ir a la página

## Rich content.

book-accessibility-math-mathml = Matemáticas en MathML
book-accessibility-math-latex = Matemáticas en LaTeX
book-accessibility-math-described = Se incluyen descripciones en texto de las matemáticas
book-accessibility-chemistry-mathml = Fórmulas químicas en MathML
book-accessibility-chemistry-latex = Fórmulas químicas en LaTeX
book-accessibility-extended-descriptions = Las imágenes con mucha información tienen descripciones extensas
book-accessibility-closed-captions = Los videos tienen subtítulos opcionales
book-accessibility-open-captions = Los videos tienen subtítulos incrustados
book-accessibility-transcript = Se incluyen transcripciones

## Hazards.

book-accessibility-hazards-none = Sin riesgos
book-accessibility-hazards-unknown = Se desconoce si hay riesgos
book-accessibility-flashing = Contenido con destellos
book-accessibility-motion = Simulación de movimiento
book-accessibility-sound = Sonidos
book-accessibility-flashing-unknown = Se desconoce si hay riesgos de destellos
book-accessibility-motion-unknown = Se desconoce si hay riesgos de simulación de movimiento
book-accessibility-sound-unknown = Se desconoce si hay riesgos de sonido
book-accessibility-flashing-none = Sin riesgos de destellos
book-accessibility-motion-none = Sin riesgos de simulación de movimiento
book-accessibility-sound-none = Sin riesgos de sonido

## Legal considerations.

book-accessibility-exemption = Declara una exención de accesibilidad en algunas jurisdicciones

## Additional accessibility information.

book-accessibility-page-breaks = Incluye saltos de página
book-accessibility-aria = Incluye roles ARIA
book-accessibility-audio-descriptions = Audiodescripciones
book-accessibility-braille = Braille
book-accessibility-full-ruby = Anotaciones ruby completas
book-accessibility-high-contrast-audio = Alto contraste entre el audio en primer plano y el de fondo
book-accessibility-high-contrast-display = Alto contraste entre el texto en primer plano y el fondo
book-accessibility-large-print = Letra grande
book-accessibility-some-ruby = Algunas anotaciones ruby
book-accessibility-sign-language = Lengua de señas
book-accessibility-tactile-graphics = Incluye gráficos táctiles
book-accessibility-tactile-objects = Objetos táctiles 3D
book-accessibility-tts-hinting = Incluye indicaciones para la conversión de texto a voz

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } y { $last }
# The status while the app loads.
book-loading = Cargando…
# The back button.
book-back-library = Biblioteca
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Volver a la biblioteca
book-back-stats-spoken = Volver a Estadísticas
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Ficha de { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, estado { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Leer { $title }
book-action-continue-spoken = Seguir leyendo { $title }
book-action-read-privately-spoken = Leer { $title } en privado
book-action-open-spoken = Abrir { $title }
book-action-read-again-spoken = Volver a leer { $title }
# What an author of the page does, for a screen reader.
book-author-description = Muestra los libros de este autor en la biblioteca
book-more-actions = Más acciones
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Más acciones para { $title }
book-edit-details = Editar detalles
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Edita el título, los autores, la serie, la portada y los demás detalles, con la voz que lee el libro en voz alta.
book-cancel = Cancelar
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = la biblioteca

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Autor desconocido
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = leído
book-stat-of = de { $pages }
book-stat-time-read = tiempo de lectura
book-stat-left = restante
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = aprox. { $hours } h
book-about-minutes = aprox. { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = pág. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } de { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Páginas de un libro impreso, estimadas
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = se lee como EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Estado: { $status }
book-set-status = Establecer estado
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Establecer estado, Sin estado
# What a screen reader hears once the book has no status any more.
book-said-no-status = Sin estado
book-status-heading = Estado
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Terminado hoy, { $date } · progreso al 100 %
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Marca el libro como leído, terminado hoy, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Empieza una nueva lectura · progreso al 0 %
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Para un libro que piensas leer algún día.
book-status-next-up-spoken = Para el libro que vas a leer a continuación.
book-status-reading-spoken = Para un libro que estás leyendo ahora.
book-status-read-spoken = Para un libro que terminaste.
book-status-did-not-finish-spoken = Para un libro que dejaste y no piensas terminar.
book-no-status = Sin estado
book-no-status-line = El libro sale de todas las pestañas de estado. El progreso se conserva.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Terminado el { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Empieza una nueva lectura. Se conserva la lectura que terminaste el { $date }.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Se inició una nueva lectura de “{ $title }”. La lectura que terminaste el { $date } se queda en el Historial de lectura.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = No se guardó la valoración de { $title }. { $reason }
book-status-not-saved = No se guardó el estado de { $title }. { $reason }
book-shelf-on-not-saved = { $title } no se agregó a { $shelf }. { $reason }
book-shelf-off-not-saved = { $title } no se quitó de { $shelf }. { $reason }
book-progress-not-saved = No se guardó el progreso de { $title }. { $reason }
# The words under the stars.
book-your-rating-small = tu valoración
book-your-rating = Tu valoración
# The name of the stars for a screen reader.
book-your-rating-spoken = Tu valoración
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Tu valoración: { $rating }
book-well-rating-description = Abre la pestaña Reseña, donde las teclas de flecha establecen la valoración
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Abre la pestaña Detalles, donde estableces el progreso
book-clear-rating = Borrar valoración
book-not-rated = Sin valorar
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ de 5
book-rating-quarter = { $stars }¼ de 5
book-rating-three-quarters = { $stars }¾ de 5
book-rating-whole = { $stars } de 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = También es la valoración de tu lectura terminada el { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = También es la valoración de tu última lectura.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = La próxima lectura que termines también recibe esta valoración.

### The "More actions" menu.

book-read-privately = Leer en privado
book-available-offline = Disponible sin conexión
book-offline-kept = { $system ->
    [mac] Conservado en esta Mac
   *[other] Conservado en este equipo
}
book-offline-kept-size = { $system ->
    [mac] Conservado en esta Mac · { $size }
   *[other] Conservado en este equipo · { $size }
}
book-offline-keeps = { $system ->
    [mac] Conserva una copia en esta Mac
   *[other] Conserva una copia en este equipo
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Conservando el libro en esta Mac
   *[other] Conservando el libro en este equipo
}
book-edit-details-menu = Editar detalles…
book-fetch-metadata = Obtener detalles
book-fetch-again = Volver a obtener
book-fetch-metadata-line = De Open Library y Google Books
# The status while the app fetches.
book-fetching-metadata = Obteniendo detalles
book-metadata-up-to-date = Los detalles están actualizados ({ $sources }).
book-metadata-updated = Actualizado: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = título
book-field-authors = autores
book-field-series = serie
book-field-publisher = editorial
book-field-published = publicación
book-field-language = idioma
book-field-voice = voz
book-field-section = sección
book-field-pages = páginas
book-field-page-count = número de páginas
book-field-genres = géneros
book-field-tags = etiquetas
book-field-description = descripción
book-field-cover = portada
# An identifier of the book: "isbn identifier".
book-field-identifier = identificador { $scheme }
book-count-words = Contar palabras
# The status while the app counts.
book-counting-words = Contando palabras
book-words-counted-toast = { $words } palabras, aprox. { $pages } páginas.
book-split = Dividir en libros…
book-split-line = Un libro nuevo por cada parte
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Combinar con otros libros…
book-send = Enviar al dispositivo
book-send-again = Volver a enviar al dispositivo
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. El libro se envía como KEPUB, el formato de Kobo. “Opciones de este dispositivo”, en la página Sincronización, lo cambia.
book-send-as-epub = { $device }. El libro se envía como EPUB. “Opciones de este dispositivo”, en la página Sincronización, lo cambia.
book-send-as-either = { $device }. El libro se envía como KEPUB o EPUB, según lo que establezca “Opciones de este dispositivo” en la página Sincronización.
# The status while the app copies.
book-copying-to-device = Copiando al dispositivo
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = No se copió: { $reason }. El dispositivo no cambió.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = No se copió: { $reason } El dispositivo no cambió.
book-send-already = El libro ya está en el dispositivo.
book-send-copied = Copiado al dispositivo. Expulsa el dispositivo para que agregue el libro.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Enviar progreso a { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent } % · último envío: { $last } % el { $date }
book-send-progress-never = { $percent } % · nunca enviado
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Primero sincroniza el estado con { $service }
# The status while the app sends the progress.
book-sending-progress = Enviando el progreso
book-progress-sent = Progreso enviado a { $service }: { $percent } %.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Mostrar en Finder
    [windows] Mostrar en el Explorador de archivos
   *[other] Mostrar en la carpeta
}
book-open-in = Abrir en { $app }
book-open-in-default = Abrir en la app predeterminada
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = La app predeterminada para los archivos { $format }
book-default-app = La app predeterminada para los archivos de libros
book-remove-menu = Quitar de la biblioteca…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Escuchar
book-menu-set-progress = Establecer progreso…
book-menu-highlights = Resaltados
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Compartir reseña…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Tu valoración: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } leído · en la pestaña Detalles
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Ninguno aún · en la pestaña Resaltados
    [one] 1 resaltado · en la pestaña Resaltados
    [many] { $count } de resaltados · en la pestaña Resaltados
   *[other] { $count } resaltados · en la pestaña Resaltados
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · se queda en la biblioteca
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = La flecha derecha abre las opciones. La flecha izquierda o Escape vuelve atrás.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Estado de { $title }
book-menu-shelves-spoken = Estantes de { $title }
book-menu-rating-spoken = Tu valoración de { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Tu valoración
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 estrella
    [many] { $count } de estrellas
   *[other] { $count } estrellas
}
book-menu-clear-rating = Borrar valoración

### The alert of "Remove from library…".

book-remove-title = ¿Quitar “{ $title }” de { $library }?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Sus archivos
book-remove-highlights = { $count ->
    [one] 1 resaltado
    [many] { $count } de resaltados
   *[other] { $count } resaltados
}
book-remove-review = tu reseña
book-remove-go-too = { $items } también se quitan.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = La copia en tu { $kind } se conserva.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Después de quitarlo, el aviso ofrece Deshacer durante unos segundos. Luego ya no podrás recuperarlo. Sus datos se borran del disco cuando liberas el espacio de la biblioteca.
book-remove-button = Quitar libro
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Se quitó “{ $title }”.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = ¿Quitar “{ $title }” de { $device }?
book-remove-device-text = { $device } pierde los resaltados, las notas y el progreso de lectura de este libro que { -brand-name } aún no tiene. Para conservarlos, sincroniza primero Dispositivo → { -brand-name }. El libro se queda en tu biblioteca.
book-remove-device-sync-first = Sincronizar primero y luego quitar
book-remove-device-now = Quitar sin sincronizar
book-send-again-title = ¿Volver a enviar “{ $title }” a { $device }?
book-send-again-text = La nueva copia reemplaza el libro en { $device }. El dispositivo puede perder los resaltados, las notas y el progreso de lectura de este libro que { -brand-name } aún no tiene. Para conservarlos, sincroniza primero Dispositivo → { -brand-name }.
book-send-again-sync-first = Sincronizar primero y luego enviar
book-send-again-now = Enviar sin sincronizar
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Sincronizando desde el dispositivo
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = La sincronización Dispositivo → { -brand-name } no terminó, así que { $device } no cambió. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Algunos resaltados o notas del dispositivo no se pueden leer o son demasiado largos para sincronizarlos. Para continuar sin ellos, vuelve a intentarlo sin sincronizar.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = ¿Enviar progreso a { $service }?
book-send-progress-text = { -brand-name } envía un progreso del { $percent } % para “{ $title }”. El último progreso enviado fue del { $last } % el { $date }. { $service } publica el progreso en tu feed.
book-send-progress-text-first = { -brand-name } envía un progreso del { $percent } % para “{ $title }”. { $service } publica el progreso en tu feed.
book-send-progress-button = Enviar { $percent } %

### The Overview tab.

book-shelves = Estantes
book-shelves-menu = Estantes
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = Los estantes de este libro
book-add-to-shelf = Agregar a un estante
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Muestra los libros de este estante en la biblioteca
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Más
book-description-less = Menos
book-shelf-add = Agregar
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Después de los estantes: Nuevo estante, un campo para el nombre de un nuevo estante, y luego Agregar. La flecha abajo, después del último estante, va al campo.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Agregado al estante { $shelf }
book-said-shelf-off = Quitado del estante { $shelf }
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Progreso: { $percent } %
book-reading-history = Historial de lectura
book-read-since = Desde el { $date }
book-read-in-progress = Leyendo ahora
book-read-finished = Terminado
book-read-abandoned = Abandonado
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nueva lectura
book-words = { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Secciones del libro
book-tab-overview = Resumen
book-tab-highlights = Resaltados
book-tab-review = Reseña
book-tab-details = Detalles

### The Highlights tab.

book-highlights-loading = Cargando…
book-no-highlights = Aún no hay resaltados. Resalta en el lector o sincroniza un dispositivo.
book-copy-all = Copiar todo
book-open-in-notebook = Abrir en Cuaderno
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Retorno va a sus acciones.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = No están en esta copia
# The label of such a highlight: "From Kobo".
book-unplaced-from = De { $source }
book-editing-note = Editando la nota
# The label above a highlight while the text around it shows.
book-in-context = En contexto
book-copy = Copiar
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Copiado.
book-hide-context = Ocultar contexto
book-show-context = Mostrar contexto
book-show-in-book = Mostrar en el libro
book-edit-note = Editar nota
book-add-note = Agregar nota
book-note-placeholder = Escribir una nota.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } guarda · { $new_line } para una línea nueva · una nota vacía se quita
book-save-note = Guardar nota
# The status while the app saves the note.
book-saving-note = Guardando la nota
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Nota guardada.
book-note-removed = Nota quitada.
book-delete-highlight = Eliminar resaltado
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Eliminar resaltado y su nota
# The status while the app deletes the highlight.
book-deleting-highlight = Eliminando el resaltado
book-highlight-deleted = Resaltado eliminado.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Resaltado y su nota eliminados.
book-undo = Deshacer
# The status while the app restores the highlight.
book-restoring-highlight = Restaurando el resaltado

### The Review tab.

book-your-review = Tu reseña
book-spoilers = Contiene spoilers
book-review-saving = Guardando…
book-review-saved = Se guarda mientras escribes

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Compartir reseña…
# The head of the sheet.
book-share-title = Comparte tu reseña
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Forma de la imagen
book-share-portrait = Vertical
book-share-wide = Horizontal
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Imagen de tu reseña de { $title }
book-share-copy = Copiar imagen
book-share-save = Guardar como imagen…
book-share-close = Cerrar
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Imagen copiada.
book-share-saved = Imagen guardada.
book-share-not-copied = No se copió la imagen. Vuelve a intentarlo.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = No se guardó la imagen. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Reseña
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Contiene spoilers
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Terminado el { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – reseña.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Reseña de libro.png
book-sync-now = Sincronizar ahora
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Se envía a { $name } en la próxima sincronización { -brand-name } ⇄ { $name }.
book-review-sync-shows = La sincronización muestra ambas antes de cambiar nada.
book-review-updated = La reseña de { $name } se actualizó por última vez el { $date }. La sincronización muestra ambas antes de cambiar nada.

### The Details tab.

book-your-reading = Tu lectura
book-row-progress = Progreso
# The name of the progress field for a screen reader.
book-progress-spoken = Progreso, en porcentaje
# The button that sets the progress.
book-set-progress = Establecer
book-progress-note = Mueve tu punto de lectura sin abrir el libro. El lector se abre al principio de esa página.
book-progress-note-comic = Mueve tu punto de lectura sin abrir el cómic. El lector se abre en esa página.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Tu { $device } lo recibe en la próxima sincronización { -brand-name } → Dispositivo.
book-files = Archivos
book-file-for-reading = Para leer
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Original
book-file = Archivo
book-file-converted = Convertido
book-file-converted-from = Convertido desde el { $format }
book-file-on-device = En el dispositivo
book-file-sent = · enviado el { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = En { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Mostrar en Finder
    [windows] Mostrar en el Explorador de archivos
   *[other] Mostrar en la carpeta
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } conserva su propia copia de cada archivo. Tu archivo se queda donde estaba.
book-remove-from-device = Quitar del dispositivo
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = Quitar { $title } de { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Quitando el libro del dispositivo
book-removed-from-device = Se quitó el libro de { $device }.
book-about-edition = Acerca de esta edición
book-row-publisher = Editorial
book-row-published = Publicación
book-row-series = Serie
book-row-language = Idioma
book-row-pages = Páginas
# The row of the reading direction of a comic.
book-row-reading = Lectura
book-row-words = Palabras
book-row-genres = Géneros
book-row-tags = Etiquetas
book-row-section = En la biblioteca 3D
book-row-details-from = Detalles de
book-row-in-library = En la biblioteca
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Sin establecer
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = según las etiquetas: { $genre }
book-count-again = Volver a contar
book-section-change = Cambiar…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Cambiar la sección en la biblioteca 3D…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = De izquierda a derecha
book-right-to-left = De derecha a izquierda
book-from-comicinfo = de ComicInfo.xml
# The notes of the values.
book-voice = voz: { $voice }
book-voice-chosen = voz: { $voice }, elegida por ti
# "source" is a text of edit-voice-from-*.
book-voice-from = voz: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = según el archivo comprimido
book-pages-from-word-count = según el número de palabras
book-words-counted = contadas el { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automática
book-identifiers = Identificadores y fuentes
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Abrir en { $site }
book-identifier-copy = Copiar
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Copiar { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = obtenidos el { $date }
book-metadata-sources = Fuentes de metadatos
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Aún sin obtener
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Desde el { $date }
book-origin-added = agregado
book-origin-calibre = importado de calibre, libro { $book }
