library-title = Biblioteca
library-add-books = Agregar libros
library-add-books-more = Más formas de agregar libros
library-add-choose-files = Elegir archivos…
library-add-import-calibre = Importar de calibre…
library-add-import-goodreads = Importar de Goodreads…
library-browse-source = Explorar { $source }
library-menu-open = Abrir
library-loading = Cargando…
library-enter-3d = Entrar en la biblioteca 3D
library-try-again = Reintentar
library-empty = Ningún libro coincide.
library-empty-on-device = Ningún libro de esta lista está en el dispositivo.

library-filter = Filtrar
library-filter-spoken = { $count ->
    [0] Filtrar
    [one] Filtrar, 1 filtro activo
    [many] Filtrar, { $count } de filtros activos
   *[other] Filtrar, { $count } filtros activos
}
library-filter-description = Estantes y estantes inteligentes, géneros, etiquetas, autores, series, idiomas y formatos
library-sort-button = Ordenar: { $key }
library-sort-by = Ordenar por
library-sort-newest = Más recientes primero
library-sort-oldest = Más antiguos primero
library-sort-most-read = Más avanzados primero
library-sort-least-read = Menos avanzados primero
library-sort-highest = Mejor valorados primero
library-sort-lowest = Peor valorados primero
library-sort-z-a = De la Z a la A
library-sort-a-z = De la A a la Z
library-sorted-default = Orden: fecha de agregación, más recientes primero
library-group-series = Agrupar series
library-group-series-line = Un recuadro por cada serie
library-layout-grid = Cuadrícula
library-layout-list = Lista
library-status-tabs = Estado de lectura
library-tab-all = Todos
library-tab-reading = Leyendo
library-tab-next-up = Próximas lecturas
library-tab-to-read = Por leer
library-tab-read = Leídos
library-tab-did-not-finish = Abandonados
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } con los filtros
library-offline-all = Todos
library-offline-only = Disponibles sin conexión
library-column-title = Título
library-column-author = Autor
library-column-status = Estado
library-column-progress = Progreso
library-column-rating = Valoración
library-column-last-read = Última lectura
library-column-added = Agregado
library-column-sorted = orden: { $order }
library-layout-tabs = Vista
library-sort-description = Elige el orden de los libros y si los libros de una serie se muestran como un grupo

library-book-no-status = sin estado de lectura
library-book-language = en { $language }
library-book-comic = Cómic
library-book-series = número { $number } de la serie { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, estado { $status }
library-book-selected = seleccionado
library-book-place = posición { $index } de { $count }
library-book-series-group = { $books } de sus { $size ->
    [one] { $size } libro
    [many] { $size } de libros
   *[other] { $size } libros
} aquí
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, leídos: { $read }
library-book-kept = disponible sin conexión
library-book-only-on = solo en { $device }
library-book-audiobook-making = audiolibro en preparación
library-book-audiobook-ready = audiolibro listo
library-book-opens-page = Retorno abre su ficha
library-series-opens-page = Retorno abre la ficha de la serie
library-series-item = Serie { $series }
library-book-last-read = Última lectura: { $date }
library-book-not-read = Aún sin leer
library-book-no-last-read = Última lectura: sin fecha
library-book-added = Agregado: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Borrar búsqueda
library-search-books = Libros
library-search-authors = Autores
library-search-series = Series
library-search-hint = { $system ->
    [mac] ↑ ↓ para moverte · Retorno para abrir · Esc para cerrar
   *[other] ↑ ↓ para moverte · Intro para abrir · Esc para cerrar
}
library-key-return = { $system ->
    [mac] Retorno
   *[other] Intro
}
library-search-line = { $count ->
    [0] Ningún libro coincide
    [one] 1 libro coincide
    [many] { $shown } de libros coinciden
   *[other] { $shown } libros coinciden
} con “{ $query }” en títulos, autores y series
library-search-name-line = { $books } · mostrar solo estos
library-search-spoken = { $words }, resultado { $place } de { $count }
library-search-spoken-keys-book = { $result }. Las teclas de flecha abajo y arriba recorren los resultados; Retorno abre su ficha
library-search-spoken-keys-name = { $result }. Las teclas de flecha abajo y arriba recorren los resultados; Retorno muestra solo estos libros
library-search-spoken-book = { $title }, libro
library-search-spoken-book-sub = { $title }, { $sub }, libro
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] serie
}, { $books }

library-filter-title = Filtro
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
library-filter-find-author-cut = { $find }. Se muestran { $shown } de { $total } autores. Escribe para encontrar los demás.
library-filter-find-tag-cut = { $find }. Se muestran { $shown } de { $total } etiquetas. Escribe para encontrar las demás.
library-filter-chip-place = { $index } de { $count }
library-filter-chip-first = 1 de { $count }; las teclas de flecha izquierda y derecha van a los demás
library-filter-check-first = 1 de { $count }; las teclas de flecha arriba y abajo van a las demás
library-filter-checked-first = { $kind ->
    [shelf] Los estantes marcados van primero
    [tag] Las etiquetas marcadas van primero
   *[author] Los autores marcados van primero
}
library-filter-smart-shelf = estante inteligente
library-filter-one-chosen = 1 elegida
library-filter-none-chosen = Ninguna elegida
library-filter-any-series = Cualquier serie
library-show-all-shelves = Mostrar los { $count } estantes
library-edit-smart-shelf = Editar el estante inteligente { $name }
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
library-all-genres = Todos los { $count }
library-only-on-device = Solo libros en { $name }
library-on-device = En { $name }
library-on-the-device = En el dispositivo
library-send-to = Enviar al { $maker }
library-send-to-device = Enviar al dispositivo
library-send-short = Enviar
library-chip-shelf = Estante: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Idioma: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Género: { $value }
library-chip-tag = Etiqueta: { $value }
library-showing = Mostrando { $shown } de { $books }:
library-showing-spoken = { $line } { $filters }
library-showing-tab = pestaña { $tab }
library-filter-chip-description = Quita este filtro

library-series-of = { $books } de { $size }
library-with-read = { $count } · leídos: { $read }
library-series-page-of = { $books } de { $size } libros aquí
library-series-page-here = { $books } aquí
library-series-start = Empezar { $title }
library-series-continue = Seguir con { $title }
library-series-read-again = Volver a leer { $title }
library-series-gap-book = Libro { $number }
library-series-gap-books = Libros del { $from } al { $to }

library-welcome = Te damos la bienvenida a { -brand-name }
library-welcome-lead = Tus libros, tus resaltados y tu lector electrónico, en un solo lugar. Empieza con los libros que ya tienes.
library-welcome-add = Agregar libros
library-welcome-add-line = Archivos EPUB, MOBI, AZW3, PDF y OEB, y cómics CBZ, CB7 y CBT. Los formatos más antiguos reciben una copia EPUB 3 para la lectura.
library-welcome-choose = Elegir archivos…
library-welcome-import = Importar de calibre
library-welcome-import-line = Conserva portadas, series, etiquetas, valoraciones, reseñas, estantes de Goodreads y tus datos de Kobo. Una sola vez, y calibre queda como está.
library-welcome-remote = Usar las bibliotecas de otro equipo
library-welcome-remote-line = { $system ->
    [mac] Tus libros están en otro equipo; léelos también en esta Mac.
   *[other] Tus libros están en otro equipo; léelos también en este equipo.
}
library-welcome-drop = O suelta archivos de libros en cualquier parte de esta ventana.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = No se encontró ningún libro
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
library-import = Importar
library-import-books = Importar { $books }
library-done-of-total = { $done } de { $total }
library-import-headline = Importando { $done } de { $total } { $count ->
    [one] libro
    [many] de libros
   *[other] libros
}
library-import-now = ahora: { $title }
library-import-now-copying = ahora: { $title }, copiando
library-import-now-converting = ahora: { $title }, convirtiendo de { $format } a EPUB 3
library-import-note = Los libros aparecen abajo a medida que llegan. Puedes leer y sincronizar mientras se ejecuta la importación.
library-stop-import = Detener importación
library-left-short = Tiempo restante: menos de un minuto
library-left-about = Tiempo restante: aprox. { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
library-stack-left = { $progress } · tiempo restante: { $time }
library-stack-left-short = { $progress } · tiempo restante: menos de un minuto
library-importing = Importando · { $progress }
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
library-import-more-warnings = { $count ->
    [one] 1 problema más.
    [many] { $count } de problemas más.
   *[other] { $count } problemas más.
}
library-compact-stopped = Liberación de espacio detenida. No se cambió nada.
library-compacted = Se liberó el espacio de { $library }.
library-covers-stopped = La búsqueda de portadas se detuvo.
library-covers-ended = La búsqueda de portadas terminó.
library-details-stopped = La búsqueda de detalles se detuvo.
library-details-ended = La búsqueda de detalles terminó.

library-unreachable = No se puede contactar con { $name }.
library-unreachable-text = Los libros disponibles sin conexión se siguen abriendo. Tu progreso y tus resaltados se envían a { $name } cuando vuelva a estar disponible. { -brand-name } lo vuelve a intentar cada 30 segundos.
library-connection-unread = { -brand-name } no puede abrir tus bibliotecas
library-connection-unread-text = { $system ->
    [mac] { -brand-name } no cambia nada hasta entonces. También puedes usar las bibliotecas de esta Mac.
   *[other] { -brand-name } no cambia nada hasta entonces. También puedes usar las bibliotecas de este equipo.
}
library-connection-unread-here = { $system ->
    [mac] Usar las bibliotecas de esta Mac
   *[other] Usar las bibliotecas de este equipo
}
library-sync-needs = La sincronización necesita { $name }
library-sending-to = Enviando a { $name }
library-sending = { $sent } de { $count ->
    [one] 1 cambio hecho sin conexión
    [many] { $shown } de cambios hechos sin conexión
   *[other] { $shown } cambios hechos sin conexión
}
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
library-offline-count = { $count } sin conexión
