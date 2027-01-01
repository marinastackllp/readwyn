health-match-same-file = Mismo archivo
health-match-same-edition = Misma edición
health-match-same-text = Mismo texto
health-match-other-edition = Mismo libro, otra edición
health-group-details = Detalles
health-group-series = Series
health-group-names = Nombres
health-group-files = Archivos
health-check-missing-details = Detalles ausentes
health-check-small-cover = Portada pequeña
health-check-invalid-isbn = ISBN no válido
health-check-series-gap = Hueco en una serie
health-check-series-same-number = Número repetido
health-check-series-order = Orden de la serie
health-check-series-in-title = Serie en el título
health-check-case = Mayúsculas y minúsculas
health-check-author-spellings = Un autor, dos grafías
health-check-did-not-convert = No se convirtió
health-check-partly-converted = Convertido en parte
health-check-broken-epub = EPUB dañado
health-check-drm = DRM
health-about-missing-details = Estos libros no tienen valor en un campo que se tiene en cuenta.
health-about-small-cover = La portada mide menos de 870 píxeles de alto.
health-about-invalid-isbn = El ISBN tiene una longitud incorrecta, un dígito de control incorrecto o un número que no tiene ningún libro.
health-about-series-gap = La biblioteca tiene libros de la serie antes y después de un número que falta.
health-about-series-same-number = Dos libros de una serie tienen el mismo número.
health-about-series-order = El orden de los números de la serie difiere del orden de las fechas de publicación.
health-about-series-in-title = El libro no tiene serie y su título contiene información de la serie.
health-about-case = Un título o un autor está todo en mayúsculas o todo en minúsculas.
health-about-author-spellings = Dos nombres de autor son iguales tras la normalización.
health-about-did-not-convert = Un archivo no se convirtió. Una versión posterior del conversor lo vuelve a intentar.
health-about-converted-in-part = Un archivo se convirtió solo en parte: el conversor omitió una parte del libro. Una versión posterior del conversor lo vuelve a intentar.
health-about-broken-epub = El manifiesto y los archivos del EPUB no coinciden, o un enlace del contenido no apunta a nada.
health-about-drm = El EPUB tiene un archivo cifrado que no es un tipo de letra ofuscado.
health-field-cover = Portada
health-field-description = Descripción
health-field-isbn = ISBN
health-field-publisher = Editorial
health-field-published = Publicación
health-field-language = Idioma
health-field-genre = Género
health-field-pages = Páginas
health-missing-cover = portada
health-missing-description = descripción
health-missing-isbn = ISBN
health-missing-publisher = editorial
health-missing-published = fecha de publicación
health-missing-language = idioma
health-missing-genre = género
health-missing-pages = número de páginas
health-fix-title = Título
health-fix-authors = Autor
health-fix-series = Serie

health-panel-fix-case = Corregir mayúsculas…
health-panel-use-one-name = Usar un solo nombre…
health-panel-move-to-series = Mover a la serie…
health-panel-from-the-kept-book = Del libro conservado
health-panel-from-the-other-book = Del otro libro
health-panel-kept-book-has = · lo tiene el libro conservado
health-panel-comes-from-another-book = · viene de otro libro
health-panel-comes-from-other-book = · viene del otro libro

health-rules-formats = Formatos
health-rules-size = Tamaño
health-rules-added = Agregado
health-rules-status = Estado
health-rules-highlights = Resaltados
health-rules-shelves = Estantes
health-rules-no-books-look-like-same = No hay libros que parezcan el mismo libro.
health-rules-these-books-look-like-same = Estos libros parecen el mismo libro. Combínalos en uno o márcalos como no duplicados.
health-rules-nothing-to-fix = Nada que corregir.
health-rules-nothing-found-so-far = No se encontró nada en los archivos leídos hasta ahora.
health-rules-marked-not-duplicates = Marcados como no duplicados.
health-rules-hide-ignored = Ocultar ignorados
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

health-fetch-fetch-missing-details = Obtener detalles ausentes…
health-fetch-selection-line = De Open Library y Google Books
health-fetch-blocked-elsewhere = { $kind ->
    [covers] La biblioteca “{ $library }” está buscando mejores portadas. Solo se ejecuta una búsqueda a la vez: espera a que termine.
   *[details] La biblioteca “{ $library }” está obteniendo detalles ausentes. Solo se ejecuta una búsqueda a la vez: espera a que termine.
}
health-fetch-replace-title = { $kind ->
    [covers] ¿Reemplazar las portadas que no revisaste?
   *[details] ¿Reemplazar los detalles que no revisaste?
}
health-fetch-replace-text = { $kind ->
    [covers] { $count ->
        [one] La última búsqueda encontró 1 portada mejor que aún no está en la biblioteca. Si vuelves a buscar, ya no podrás revisarla.
        [many] La última búsqueda encontró { $shown } de portadas mejores que aún no están en la biblioteca. Si vuelves a buscar, ya no podrás revisarlas.
       *[other] La última búsqueda encontró { $shown } portadas mejores que aún no están en la biblioteca. Si vuelves a buscar, ya no podrás revisarlas.
    }
   *[details] { $count ->
        [one] La última búsqueda encontró 1 detalle ausente que aún no está en la biblioteca. Si vuelves a buscar, ya no podrás revisarlo.
        [many] La última búsqueda encontró { $shown } de detalles ausentes que aún no están en la biblioteca. Si vuelves a buscar, ya no podrás revisarlos.
       *[other] La última búsqueda encontró { $shown } detalles ausentes que aún no están en la biblioteca. Si vuelves a buscar, ya no podrás revisarlos.
    }
}
health-fetch-replace-search = Volver a buscar
health-fetch-replace-cancel = Cancelar
health-fetch-search-details-stopped-error = La búsqueda de detalles se detuvo antes de terminar. Vuelve a iniciarla.
health-fetch-starting-search-covers = Iniciando la búsqueda de portadas
health-fetch-starting-search-details = Iniciando la búsqueda de detalles
health-fetch-open-library-asks-one-request = Open Library admite como máximo una solicitud por segundo, así que esto tarda un rato. Nada cambia hasta que revises los detalles.
health-fetch-nothing-changes-until-you-review = Nada cambia hasta que los revises.
health-fetch-none-nothing-changed = No cambió nada en la biblioteca.
health-fetch-page-count = Número de páginas
health-fetch-genres = Géneros
health-fetch-published-date = Fecha de publicación
health-fetch-no-source-knows-book = Ninguna fuente conoce este libro.
health-fetch-no-source-has-missing-fields = Ninguna fuente tiene los campos ausentes.
health-fetch-save-details = Guardar detalles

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
health-screen-show-again = Volver a mostrar
health-screen-undo = Deshacer
health-screen-both-books-have-one-choose = · ambos libros tienen uno. Elige el archivo que quieres conservar.
health-screen-files = Archivos
health-screen-the-kept-book-gets = El libro conservado recibe
health-screen-no-reading-data-other-books = Sin datos de lectura de los otros libros: solo sus archivos.
health-screen-status-progress-rating-review-kept = El estado, el progreso, la valoración y la reseña del libro conservado se mantienen.
health-rules-status-rating-review-kept = El estado, la valoración y la reseña del libro conservado se mantienen.
health-screen-progress = Progreso
health-rules-choose-progress = El libro conservado está al { $percent } y otro libro está más avanzado. Elige el progreso que quieres conservar.
health-rules-progress-of-a-book = Progreso: { $percent }
health-screen-compaction-frees-files-removed-book = Los archivos del libro quitado se borran del disco cuando haces clic en Liberar espacio en Ajustes › Bibliotecas.
health-screen-cancel = Cancelar
health-screen-merge = Combinar
health-screen-nothing-to-change = Nada que cambiar.
health-screen-skip-all = Omitir todo
health-screen-not-duplicates = No son duplicados
health-screen-merge-2 = Combinar copias…
health-screen-keep-this-book = Conservar este libro

health-fetch-saving-the-details = Guardando los detalles
health-fetch-review-details = Revisar detalles
health-fetch-stop = Detener
health-fetch-review-the-missing-details = Revisar los detalles ausentes

health-rules-merged = Se combinaron las copias de “{ $title }”.
health-rules-saved-changes = { $count ->
    [one] 1 cambio guardado.
    [many] { $count } de cambios guardados.
   *[other] { $count } cambios guardados.
}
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
health-rules-added-files-to = { $files ->
    [one] 1 archivo agregado a su libro en { $library }.
    [many] { $files } de archivos agregados a sus libros en { $library }.
   *[other] { $files } archivos agregados a sus libros en { $library }.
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
health-rules-reading-percent = Leyendo · { $percent } %
health-rules-duplicates-first = Estos libros parecen el mismo libro. Combínalos en uno o márcalos como no duplicados. Se muestran los primeros { $shown } de { $total } grupos.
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
health-rules-ignored = Ignorados: { $shown }.
health-rules-show-ignored = Mostrar ignorados: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] 1 libro no tiene una portada más alta.
    [many] { $shown } de libros no tienen una portada más alta.
   *[other] { $shown } libros no tienen una portada más alta.
}
health-rules-first-show = Se muestran los primeros { $shown }.
health-rules-save-changes = { $count ->
    [one] Guardar 1 cambio
    [many] Guardar { $count } de cambios
   *[other] Guardar { $count } cambios
}
health-rules-merge-title = Combinar { $count } copias
health-rules-merge-line = { $title } · { $strength }. Elige el libro que quieres conservar. Recibe los archivos y los datos de lectura { $others ->
    [one] del otro libro y el otro libro se quita
    [many] de los otros libros y los otros libros se quitan
   *[other] de los otros libros y los otros libros se quitan
}.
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
health-rules-file-added = { $size } · agregado el { $date }
health-rules-review-title = { $count ->
    [one] 1 libro parece un libro que tienes
    [many] { $count } de libros parecen libros que tienes
   *[other] { $count } libros parecen libros que tienes
}
health-rules-others-in = { $count ->
    [one] 1 libro más ya está en la biblioteca. { $each }
    [many] { $count } de libros más ya están en la biblioteca. { $each }
   *[other] { $count } libros más ya están en la biblioteca. { $each }
}
health-rules-review-library = { $count ->
    [one] Este archivo es para { $library }.
    [many] Estos archivos son para { $library }.
   *[other] Estos archivos son para { $library }.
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

health-fetch-running = Obteniendo detalles ausentes · { $done } de { $count ->
    [one] 1 libro
    [many] { $total } de libros
   *[other] { $total } libros
}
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
health-fetch-saved = { $count ->
    [one] 1 detalle guardado.
    [many] { $shown } de detalles guardados.
   *[other] { $shown } detalles guardados.
}
health-fetch-saved-left-out = { $count ->
    [one] { $saved } 1 detalle no se guardó: el campo ya tiene un valor.
    [many] { $saved } { $shown } de detalles no se guardaron: los campos ya tienen un valor.
   *[other] { $saved } { $shown } detalles no se guardaron: los campos ya tienen un valor.
}
health-fetch-covers-gone = { $count ->
    [one] No se pudo guardar 1 portada. Vuelve a obtenerla.
    [many] No se pudieron guardar { $shown } de portadas. Vuelve a obtenerlas.
   *[other] No se pudieron guardar { $shown } portadas. Vuelve a obtenerlas.
}
health-panel-reading-files = Leyendo los archivos de la biblioteca. Restantes: { $left }.
health-panel-files-not-read = { $count ->
    [one] 1 archivo aún no se ha leído. Las comprobaciones lo omiten hasta que este panel se abra en { $name }.
    [many] { $shown } de archivos aún no se han leído. Las comprobaciones los omiten hasta que este panel se abra en { $name }.
   *[other] { $shown } archivos aún no se han leído. Las comprobaciones los omiten hasta que este panel se abra en { $name }.
}
health-panel-files-not-read-headless = { $count ->
    [one] 1 archivo aún no se ha leído. Las comprobaciones lo omiten.
    [many] { $shown } de archivos aún no se han leído. Las comprobaciones los omiten.
   *[other] { $shown } archivos aún no se han leído. Las comprobaciones los omiten.
}
health-panel-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
health-panel-from-book = De “{ $title }”
health-not-merged = No se combinaron los libros. { $reason }
health-cover-not-fetched = No se obtuvo la portada. { $reason }
health-fetch-not-loaded = No se pudieron cargar los detalles encontrados. { $reason }
health-files-not-checked = No se comprobaron los archivos de los libros. { $reason }
health-finding-not-changed = No se cambió la lista. { $reason }
health-mark-not-changed = { -brand-name } no pudo guardar si estos libros son duplicados. { $reason }
health-not-loaded = No se pudo cargar Limpieza. { $reason }
health-preview-not-loaded = No se pudo cargar la vista previa del cambio. { $reason }
health-search-not-started = No se inició la búsqueda. { $reason }
health-fetch-details-stopped = La búsqueda de detalles se detuvo. { $reason }
