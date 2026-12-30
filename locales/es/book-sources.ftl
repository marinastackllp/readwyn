book-sources-back = Volver a la biblioteca
book-sources-about = Libros clásicos en ediciones hechas por Readwyn. { $free }
book-sources-free = Los libros son gratis.
book-sources-count = { $count ->
    [one] 1 libro · { $size }
    [many] { $shown } de libros · { $size }
   *[other] { $shown } libros · { $size }
}
book-sources-count-owned = { $line } · { $owned } en { $library }
book-sources-count-genre = { $count ->
    [one] { $shown } de 1 libro · { $size }
    [many] { $shown } de { $all } de libros · { $size }
   *[other] { $shown } de { $all } libros · { $size }
}
book-sources-genre = Género: { $genre }
book-sources-genre-all = Todos
book-sources-genre-menu-spoken = Género
book-sources-download-all = Descargar todo…
book-sources-download-genre = { $count ->
    [one] Descargar 1 libro…
    [many] Descargar { $shown } de libros…
   *[other] Descargar { $shown } libros…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } de 1 libro
    [many] { $shown } de { $all } de libros
   *[other] { $shown } de { $all } libros
}
book-sources-books-spoken = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
book-sources-loading = Cargando…
book-sources-cancelled = Descarga cancelada

book-sources-download = Descargar
book-sources-read = Leer
book-sources-try-again = Reintentar
book-sources-skip = No descargar
book-sources-stop = Detener
book-sources-continue = Continuar
book-sources-open = Abrir
book-sources-select = Seleccionar
book-sources-deselect = Deseleccionar
book-sources-not-downloaded = No descargado
book-sources-in-library = En { $library }
book-sources-download-spoken = Descargar { $title }
book-sources-download-size-spoken = Descargar { $title }, { $size }
book-sources-read-spoken = Leer { $title }
book-sources-try-again-spoken = Reintentar la descarga de { $title }
book-sources-skip-spoken = No descargar { $title }
book-sources-stop-spoken = Detener la descarga
book-sources-continue-spoken = Continuar la descarga
book-sources-menu-spoken = Más acciones para { $title }
book-sources-owned-state = en { $library }
book-sources-waits-state = en espera
book-sources-downloading-state = descargando
book-sources-failed-state = no descargado

book-sources-selected = { $count ->
    [one] 1 libro seleccionado
    [many] { $shown } de libros seleccionados
   *[other] { $shown } libros seleccionados
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, en { $library }
    [many] { $selected }, todos en { $library }
   *[other] { $selected }, todos en { $library }
}
book-sources-selected-nothing = { $selected }, no queda nada por descargar
book-sources-download-size = Descargar · { $size }
book-sources-download-some = { $count ->
    [one] Descargar 1 libro · { $size }
    [many] Descargar { $shown } de libros · { $size }
   *[other] Descargar { $shown } libros · { $size }
}

book-sources-ask-title = { $count ->
    [one] ¿Descargar 1 libro?
    [many] ¿Descargar { $shown } de libros?
   *[other] ¿Descargar { $shown } libros?
}
book-sources-ask-size = { $count ->
    [one] La descarga es de { $size }. El libro se agrega a { $library } en cuanto llegue.
    [many] La descarga es de { $size }. Cada libro se agrega a { $library } en cuanto llegue.
   *[other] La descarga es de { $size }. Cada libro se agrega a { $library } en cuanto llegue.
}
book-sources-ask-owned = { $count ->
    [one] El libro que ya tienes se queda como está.
    [many] Los { $shown } de libros que ya tienes se quedan como están.
   *[other] Los { $shown } libros que ya tienes se quedan como están.
}
book-sources-ask-download = { $count ->
    [one] Descargar 1 libro
    [many] Descargar { $shown } de libros
   *[other] Descargar { $shown } libros
}
book-sources-ask-cancel = Cancelar

book-sources-empty = Aún no hay libros
book-sources-empty-line = Los primeros libros llegarán pronto.
book-sources-offline = Sin conexión
book-sources-offline-line = Esta es la lista del { $date }. Para descargar un libro, conéctate a internet.
book-sources-offline-line-no-date = Esta es la última lista recibida. Para descargar un libro, conéctate a internet.
book-sources-old-list = No se puede cargar la lista nueva
book-sources-old-list-line = Esta es la lista del { $date }. Vuelve a intentarlo más tarde.
book-sources-old-list-line-no-date = Esta es la última lista recibida. Vuelve a intentarlo más tarde.
book-sources-no-list = No se pueden cargar los libros
book-sources-no-list-offline = Comprueba la conexión a internet.
book-sources-no-list-line = El servidor no entregó la lista. Vuelve a intentarlo más tarde.
book-sources-list-try-again = Reintentar

book-sources-translators = Traducción de { $names }
book-sources-words = { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}
book-sources-year-bc = { $year } a. C.
book-sources-genres = Géneros
book-sources-more = Más
book-sources-less = Menos

book-sources-running = { $count ->
    [one] Descargando el libro { $place } de 1
    [many] Descargando el libro { $place } de { $shown }
   *[other] Descargando el libro { $place } de { $shown }
}
book-sources-running-to = { $count ->
    [one] Descargando el libro { $place } de 1 para { $library }
    [many] Descargando el libro { $place } de { $shown } para { $library }
   *[other] Descargando el libro { $place } de { $shown } para { $library }
}
book-sources-running-one = Descargando { $title }
book-sources-running-now = · ahora: { $title }
book-sources-bytes = { $done } de { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = tiempo restante: aprox. { $minutes } min
book-sources-left-hours = tiempo restante: aprox. { $hours } h
book-sources-left-alone-minutes = Tiempo restante: aprox. { $minutes } min
book-sources-left-alone-hours = Tiempo restante: aprox. { $hours } h
book-sources-bytes-failed = { $count ->
    [one] { $shown } no descargado · { $line }
    [many] { $shown } no descargados · { $line }
   *[other] { $shown } no descargados · { $line }
}

book-sources-stopped = La descarga se detuvo
book-sources-stopped-disk-full = La descarga se detuvo: el disco está lleno.
book-sources-stopped-disk-error = La descarga se detuvo: Readwyn no puede escribir en el disco.
book-sources-stopped-library = La descarga se detuvo: no se puede contactar con { $computer }.
book-sources-stopped-library-here = La descarga se detuvo: no se puede abrir { $library }.
book-sources-stopped-network = La descarga se detuvo: se perdió la conexión.
book-sources-stopped-library-full = La descarga se detuvo: { $computer } casi no tiene espacio.
book-sources-stopped-access = La descarga se detuvo: para agregar libros necesitas acceso de Administrador a { $computer }.
book-sources-stopped-gone = La descarga se detuvo: { $library } ya no existe.
book-sources-reason-disk-full = El disco está lleno.
book-sources-reason-disk-error = Readwyn no puede escribir en el disco.
book-sources-reason-library = No se puede contactar con { $computer }.
book-sources-reason-library-here = No se puede abrir { $library }.
book-sources-reason-network = Se perdió la conexión.
book-sources-reason-library-full = { $computer } casi no tiene espacio.
book-sources-reason-access = Para agregar libros necesitas acceso de Administrador a { $computer }.
book-sources-reason-gone = { $library } ya no existe.
book-sources-step-space = Libera espacio en el disco.
book-sources-step-space-there = Libera espacio allí.
book-sources-arrived = { $count ->
    [one] { $library } tiene { $added } de 1 libro.
    [many] { $library } tiene { $added } de los { $shown } de libros.
   *[other] { $library } tiene { $added } de los { $shown } libros.
}
book-sources-arrived-somewhere = { $count ->
    [one] Libro descargado: { $added } de 1.
    [many] Libros descargados: { $added } de { $shown }.
   *[other] Libros descargados: { $added } de { $shown }.
}
book-sources-arrived-one = { $title } aún no está en { $library }.
book-sources-wait = { $count ->
    [one] 1 libro en espera.
    [many] { $shown } de libros en espera.
   *[other] { $shown } libros en espera.
}
book-sources-wait-for = { $count ->
    [one] 1 libro en espera para { $library }.
    [many] { $shown } de libros en espera para { $library }.
   *[other] { $shown } libros en espera para { $library }.
}
book-sources-lost = { $count ->
    [one] 1 libro no se descargó.
    [many] { $shown } de libros no se descargaron.
   *[other] { $shown } libros no se descargaron.
}
book-sources-cancel = Cancelar descarga

book-sources-failed = { $count ->
    [one] Libro no descargado: { $failed } de 1
    [many] Libros no descargados: { $failed } de { $shown }
   *[other] Libros no descargados: { $failed } de { $shown }
}
book-sources-failed-all = { $count ->
    [one] El libro no se descargó
    [many] No se descargó ninguno de los { $shown } de libros
   *[other] No se descargó ninguno de los { $shown } libros
}
book-sources-failed-one = { $title } no se descargó
book-sources-fault-damaged = { $title }: el archivo llegó dañado.
book-sources-fault-missing = { $title }: el servidor no tiene el archivo.
book-sources-fault-refused = { $title }: { $library } no aceptó el archivo.
book-sources-fault-gone = { $title }: { $library } ya no existe.
book-sources-fault-access = { $title }: para agregar libros necesitas acceso de Administrador a { $computer }.
book-sources-fault-alone-damaged = El archivo llegó dañado.
book-sources-fault-alone-missing = El servidor no tiene el archivo.
book-sources-fault-alone-refused = { $library } no aceptó el archivo.
book-sources-fault-alone-gone = { $library } ya no existe.
book-sources-fault-alone-access = Para agregar libros necesitas acceso de Administrador a { $computer }.
book-sources-others = { $count ->
    [one] El otro libro está en { $library }.
    [many] Los otros { $shown } de libros están en { $library }.
   *[other] Los otros { $shown } libros están en { $library }.
}
book-sources-others-somewhere = { $count ->
    [one] El otro libro se descargó.
    [many] Los otros { $shown } de libros se descargaron.
   *[other] Los otros { $shown } libros se descargaron.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Reintentar la descarga de 1 libro
    [many] Reintentar la descarga de { $shown } de libros
   *[other] Reintentar la descarga de { $shown } libros
}

book-sources-card = Descargando libros
book-sources-card-one = Descargando un libro
book-sources-card-place = { $place } de { $count }
book-sources-card-place-to = { $place } de { $count } para { $library }
book-sources-card-opens = Abre { $source }.
book-sources-show = Mostrar
book-sources-show-spoken = Mostrar la descarga en { $source }
book-sources-rail-spoken = La descarga se detuvo

book-sources-added = { $count ->
    [one] 1 libro agregado a { $library }.
    [many] { $shown } de libros agregados a { $library }.
   *[other] { $shown } libros agregados a { $library }.
}
book-sources-added-failed = { $count ->
    [one] 1 libro no se descargó.
    [many] { $shown } de libros no se descargaron.
   *[other] { $shown } libros no se descargaron.
}
book-sources-added-none = { $count ->
    [one] El libro no se descargó.
    [many] No se descargó ninguno de los { $shown } de libros.
   *[other] No se descargó ninguno de los { $shown } libros.
}
book-sources-added-one-failed = { $title } no se descargó.

book-sources-waits-for = { $count ->
    [one] En espera detrás de otro libro
    [many] En espera detrás de otros { $shown } de libros
   *[other] En espera detrás de otros { $shown } libros
}
book-sources-not-loaded = No se pudo cargar la página. { $reason }
book-sources-queue-not-changed = No se cambiaron las descargas. { $reason }
book-sources-queue-not-loaded = { -brand-name } no pudo comprobar las descargas. { $reason }
