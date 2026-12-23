## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Mismo archivo
health-match-same-edition = Misma edición
health-match-same-text = Mismo texto
health-match-other-edition = Mismo libro, otra edición
# The groups of the checks.
health-group-details = Detalles
health-group-series = Series
health-group-names = Nombres
health-group-files = Archivos
# The names of the checks.
health-check-missing-details = Detalles ausentes
health-check-small-cover = Portada pequeña
health-check-invalid-isbn = ISBN no válido
health-check-series-gap = Hueco en una serie
health-check-series-same-number = Número repetido
health-check-series-order = Orden de la serie
health-check-series-in-title = Serie en el título
# The letter case: a text in capitals or in lower case.
health-check-case = Mayúsculas y minúsculas
health-check-author-spellings = Un autor, dos grafías
health-check-did-not-convert = No se convirtió
health-check-partly-converted = Convertido en parte
health-check-broken-epub = EPUB dañado
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Estos libros no tienen valor en un campo que se tiene en cuenta.
health-about-small-cover = La portada mide menos de 870 píxeles de alto.
health-about-invalid-isbn = El ISBN tiene una longitud incorrecta o un dígito de control incorrecto.
health-about-series-gap = La biblioteca tiene libros de la serie antes y después de un número que falta.
health-about-series-same-number = Dos libros de una serie tienen el mismo número.
health-about-series-order = El orden de los números de la serie difiere del orden de las fechas de publicación.
health-about-series-in-title = El libro no tiene serie y su título contiene información de la serie.
health-about-case = Un título o un autor está todo en mayúsculas o todo en minúsculas.
health-about-author-spellings = Dos nombres de autor son iguales tras la normalización.
health-about-did-not-convert = Un archivo no se convirtió. Una versión posterior del conversor lo vuelve a intentar.
health-about-partly-converted = Un archivo se convirtió solo en parte: el conversor omitió el texto después de un límite. Una versión posterior del conversor lo vuelve a intentar.
health-about-broken-epub = El manifiesto y los archivos del EPUB no coinciden, o un enlace del contenido no apunta a nada.
health-about-drm = El EPUB tiene un archivo cifrado que no es un tipo de letra ofuscado.
# The fields that "Missing details" counts.
health-field-cover = Portada
health-field-description = Descripción
health-field-isbn = ISBN
health-field-publisher = Editorial
health-field-published = Publicación
health-field-language = Idioma
health-field-genre = Género
health-field-pages = Páginas
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = portada
health-missing-description = descripción
health-missing-isbn = ISBN
health-missing-publisher = editorial
health-missing-published = fecha de publicación
health-missing-language = idioma
health-missing-genre = género
health-missing-pages = número de páginas
# The fields that a fix changes.
health-fix-title = Título
health-fix-authors = Autor
health-fix-series = Serie

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Corregir mayúsculas…
health-panel-use-one-name = Usar un solo nombre…
health-panel-move-to-series = Mover a la serie…
health-panel-from-the-kept-book = Del libro conservado
health-panel-from-the-other-book = Del otro libro
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · lo tiene el libro conservado
health-panel-comes-from-another-book = · viene de otro libro
health-panel-comes-from-other-book = · viene del otro libro

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formatos
health-rules-size = Tamaño
health-rules-added = Agregado
health-rules-status = Estado
health-rules-highlights = Resaltados
health-rules-shelves = Estantes
health-rules-no-books-look-like-same = No hay libros que parezcan el mismo libro.
health-rules-these-books-look-like-same = Estos libros parecen el mismo libro. Combínalos en uno o márcalos como no duplicados.
health-rules-nothing-to-fix = Nada que corregir.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = No se encontró nada en los archivos leídos hasta ahora.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Marcados como no duplicados.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Ocultar ignorados
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = No hay una portada más alta en Open Library ni en Google Books. Este libro sale de Portada pequeña hasta que cambie su portada.
health-rules-fetch-metadata = Obtener detalles
health-rules-fetch-a-cover = Obtener una portada
health-rules-edit-details = Editar detalles
health-rules-fix-case = Corregir mayúsculas…
health-rules-move-to-series = Mover a la serie…
health-rules-fix-case-2 = Corregir mayúsculas
health-rules-each-title-author-capitals-lower = Cada título y autor que está todo en mayúsculas o en minúsculas recibe las mayúsculas propias de un título. Marca qué cambiar. Nada cambia hasta que guardes.
health-rules-use-one-name = Usar un solo nombre
health-rules-these-are-two-spellings-one = Son dos grafías de un mismo autor. Elige el nombre que recibe cada libro.
health-rules-move-to-series-2 = Mover a la serie
health-rules-series-information-moves-from-title = La información de la serie pasa del título a la serie. Marca qué cambiar. Nada cambia hasta que guardes.
health-rules-save = Guardar
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Lecturas
health-rules-identifiers = Identificadores
health-rules-reading-data = Datos de lectura
health-rules-data-status = Estado
health-rules-data-progress = Progreso
health-rules-data-rating = Valoración
health-rules-data-review = Reseña
health-rules-data-bookmarks = Marcadores
health-rules-data-time-read = Tiempo de lectura
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Elige qué hacer con este archivo.
health-rules-choose-what-do-each-these = Elige qué hacer con cada uno de estos archivos.
health-rules-done = Listo
health-rules-add-to-that-book = Agregar a ese libro
health-rules-add-as-new-book = Agregar como libro nuevo
health-rules-skip = Omitir

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Obtener detalles ausentes…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = De Open Library y Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] La biblioteca “{ $library }” está buscando mejores portadas. Solo se ejecuta una búsqueda a la vez: espera a que termine.
   *[details] La biblioteca “{ $library }” está obteniendo detalles ausentes. Solo se ejecuta una búsqueda a la vez: espera a que termine.
}
health-fetch-search-details-stopped-error = La búsqueda de detalles se detuvo antes de terminar. Vuelve a iniciarla.
health-fetch-starting-search-covers = Iniciando la búsqueda de portadas
health-fetch-starting-search-details = Iniciando la búsqueda de detalles
health-fetch-open-library-asks-one-request = Open Library admite como máximo una solicitud por segundo, así que esto tarda un rato. Nada cambia hasta que revises los detalles.
health-fetch-nothing-changes-until-you-review = Nada cambia hasta que los revises.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = No cambió nada en la biblioteca.
health-fetch-page-count = Número de páginas
health-fetch-genres = Géneros
health-fetch-published-date = Fecha de publicación
health-fetch-no-source-knows-book = Ninguna fuente conoce este libro.
health-fetch-no-source-has-missing-fields = Ninguna fuente tiene los campos ausentes.
health-fetch-save-details = Guardar detalles

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Guardando
health-screen-merging = Combinando
health-screen-fetching-a-cover = Obteniendo una portada
health-screen-adding-books = Agregando libros
health-screen-duplicates = Duplicados
health-screen-checks = Comprobaciones
health-screen-library-health = Limpieza
health-screen-loading = Cargando…
health-screen-fields-that-count = Campos que se tienen en cuenta
health-screen-ignore-for-this-book = Ignorar para este libro
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Volver a mostrar
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Deshacer
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · ambos libros tienen uno. Elige el archivo que quieres conservar.
health-screen-files = Archivos
health-screen-the-kept-book-gets = El libro conservado recibe
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Sin datos de lectura de los otros libros: solo sus archivos.
health-screen-status-progress-rating-review-kept = El estado, el progreso, la valoración y la reseña del libro conservado se mantienen.
health-screen-compaction-frees-files-removed-book = Los archivos del libro quitado se borran del disco cuando haces clic en Liberar espacio en Ajustes › Bibliotecas.
health-screen-cancel = Cancelar
health-screen-merge = Combinar
health-screen-nothing-to-change = Nada que cambiar.
health-screen-skip-all = Omitir todo
health-screen-not-duplicates = No son duplicados
health-screen-merge-2 = Combinar copias…
health-screen-keep-this-book = Conservar este libro

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Guardando los detalles
health-fetch-review-details = Revisar detalles
health-fetch-stop = Detener
health-fetch-review-the-missing-details = Revisar los detalles ausentes

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Se combinaron las copias de “{ $title }”.
health-rules-saved-changes = { $count ->
    [one] 1 cambio guardado.
    [many] { $count } de cambios guardados.
   *[other] { $count } cambios guardados.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] 1 libro agregado.
    [many] { $books } de libros agregados.
   *[other] { $books } libros agregados.
}
health-rules-added-files = { $files ->
    [one] 1 archivo agregado a su libro.
    [many] { $files } de archivos agregados a sus libros.
   *[other] { $files } archivos agregados a sus libros.
}
health-rules-added-books-and-files = { $books ->
    [one] 1 libro agregado
    [many] { $books } de libros agregados
   *[other] { $books } libros agregados
}, { $files ->
    [one] 1 archivo agregado a su libro
    [many] { $files } de archivos agregados a sus libros
   *[other] { $files } archivos agregados a sus libros
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = Leyendo · { $percent } %
health-rules-duplicates-first = Estos libros parecen el mismo libro. Combínalos en uno o márcalos como no duplicados. Se muestran los primeros { $shown } de { $total } grupos.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] 1 libro no tiene valor en un campo que se tiene en cuenta.
    [many] { $shown } de libros no tienen valor en un campo que se tiene en cuenta.
   *[other] { $shown } libros no tienen valor en un campo que se tiene en cuenta.
}
health-rules-findings = { $count ->
    [one] 1 resultado.
    [many] { $shown } de resultados.
   *[other] { $shown } resultados.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = Ignorados: { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Mostrar ignorados: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] 1 libro no tiene una portada más alta.
    [many] { $shown } de libros no tienen una portada más alta.
   *[other] { $shown } libros no tienen una portada más alta.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Se muestran los primeros { $shown }.
health-rules-save-changes = { $count ->
    [one] Guardar 1 cambio
    [many] Guardar { $count } de cambios
   *[other] Guardar { $count } cambios
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Combinar { $count } copias
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Elige el libro que quieres conservar. Recibe los archivos y los datos de lectura { $others ->
    [one] del otro libro y el otro libro se quita
    [many] de los otros libros y los otros libros se quitan
   *[other] de los otros libros y los otros libros se quitan
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 lectura
    [many] { $count } de lecturas
   *[other] { $count } lecturas
}
health-rules-highlights-count = { $count ->
    [one] 1 resaltado o nota
    [many] { $count } de resaltados y notas
   *[other] { $count } resaltados y notas
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · agregado el { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 libro parece un libro que tienes
    [many] { $count } de libros parecen libros que tienes
   *[other] { $count } libros parecen libros que tienes
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] 1 libro más ya está en la biblioteca. { $each }
    [many] { $count } de libros más ya están en la biblioteca. { $each }
   *[other] { $count } libros más ya están en la biblioteca. { $each }
}
health-rules-review-summary = { $adds } por agregar · { $skips } por omitir
health-rules-add-files = { $count ->
    [one] Agregar 1 archivo
    [many] Agregar { $count } de archivos
   *[other] Agregar { $count } archivos
}
health-rules-match-format = · { $format } · parece un libro que tienes:
health-rules-match-authors = de { $authors }
health-rules-match-line = { $formats } · agregado el { $date }
health-rules-add-note = Ese libro ya tiene un archivo { $format }, así que no se le puede agregar este archivo.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Obteniendo detalles ausentes · { $done } de { $count ->
    [one] 1 libro
    [many] { $total } de libros
   *[other] { $total } libros
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $fields ->
    [one] 1 detalle ausente encontrado
    [many] { $fields_shown } de detalles ausentes encontrados
   *[other] { $fields_shown } detalles ausentes encontrados
} para { $books } de { $looked ->
    [one] 1 libro
    [many] { $looked_shown } de libros
   *[other] { $looked_shown } libros
}
health-fetch-kept-not-found = Ninguna fuente conoce { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}.
health-fetch-kept-no-values = Ninguna fuente tiene los campos ausentes de { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}.
health-fetch-kept-failed = Las fuentes no respondieron para { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}.
health-fetch-none = { $count ->
    [one] Ninguna fuente tiene los detalles ausentes de este libro.
    [many] Ninguna fuente tiene los detalles ausentes de estos { $shown } de libros.
   *[other] Ninguna fuente tiene los detalles ausentes de estos { $shown } libros.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] Las fuentes no respondieron para este libro.
    [many] Las fuentes no respondieron para estos { $shown } de libros.
   *[other] Las fuentes no respondieron para estos { $shown } libros.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 detalle ausente
    [many] { $fields_shown } de detalles ausentes
   *[other] { $fields_shown } detalles ausentes
} para { $books ->
    [one] 1 libro
    [many] { $books_shown } de libros
   *[other] { $books_shown } libros
} · solo los campos en los que los libros no tienen valor. Nada cambia hasta que guardes.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Mide menos de { $height } píxeles de alto: Limpieza la incluye en Portada pequeña.
health-fetch-ticked = { $ticked } de { $count ->
    [one] 1 detalle marcado
    [many] { $all } de detalles marcados
   *[other] { $all } detalles marcados
}
health-fetch-save-count = { $count ->
    [one] Guardar 1 detalle
    [many] Guardar { $shown } de detalles
   *[other] Guardar { $shown } detalles
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] 1 detalle guardado.
    [many] { $shown } de detalles guardados.
   *[other] { $shown } detalles guardados.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } 1 campo recibió un valor después de la obtención y lo conserva.
    [many] { $saved } { $shown } de campos recibieron un valor después de la obtención y lo conservan.
   *[other] { $saved } { $shown } campos recibieron un valor después de la obtención y lo conservan.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Leyendo los archivos de la biblioteca. Restantes: { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 archivo aún no se ha leído. Las comprobaciones lo omiten hasta que este panel se abra en { $name }.
    [many] { $shown } de archivos aún no se han leído. Las comprobaciones los omiten hasta que este panel se abra en { $name }.
   *[other] { $shown } archivos aún no se han leído. Las comprobaciones los omiten hasta que este panel se abra en { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 archivo aún no se ha leído. Las comprobaciones lo omiten.
    [many] { $shown } de archivos aún no se han leído. Las comprobaciones los omiten.
   *[other] { $shown } archivos aún no se han leído. Las comprobaciones los omiten.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = De “{ $title }”
