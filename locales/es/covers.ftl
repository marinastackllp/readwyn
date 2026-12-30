covers-button = Buscar mejores portadas…
covers-search-error = La búsqueda de portadas se detuvo antes de terminar. Vuelve a iniciarla.
covers-starting = Iniciando la búsqueda de portadas
covers-replacing = Reemplazando las portadas

covers-now-none = sin{ "\u00A0" }portada
covers-now = , ahora{ "\u00A0" }{ $size }
covers-smaller = Más pequeña que la portada actual.

covers-running-headline = Buscando mejores portadas · { $done } de { $total ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
covers-running-now = · ahora: { $title }
covers-running-note = Open Library admite como máximo una solicitud por segundo, así que esto tarda un rato. Ninguna portada cambia hasta que las revises.
covers-stop = Detener
covers-found-headline = { $covers ->
    [one] 1 portada mejor encontrada
    [many] { $covers_shown } de portadas mejores encontradas
   *[other] { $covers_shown } portadas mejores encontradas
} para { $books ->
    [one] 1 libro
    [many] { $books_shown } de libros
   *[other] { $books_shown } libros
}
covers-review = Revisar portadas
covers-kept-chosen = { $count ->
    [one] 1 portada que elegiste se conserva.
    [many] { $shown } de portadas que elegiste se conservan.
   *[other] { $shown } portadas que elegiste se conservan.
}
covers-kept-no-taller = { $count ->
    [one] 1 libro no tiene una portada más alta.
    [many] { $shown } de libros no tienen una portada más alta.
   *[other] { $shown } libros no tienen una portada más alta.
}
covers-kept-not-found = Ninguna fuente conoce { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}.
covers-kept-failed = Las fuentes no respondieron para { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}.
covers-until-review = Ninguna portada cambia hasta que las revises.
covers-none = { $count ->
    [one] No hay mejores portadas para este libro.
    [many] No hay mejores portadas para estos { $shown } de libros.
   *[other] No hay mejores portadas para estos { $shown } libros.
}

covers-review-title = Revisar las nuevas portadas
covers-review-subtitle = { $covers ->
    [one] 1 portada mejor
    [many] { $covers_shown } de portadas mejores
   *[other] { $covers_shown } portadas mejores
} para { $books ->
    [one] 1 libro
    [many] { $books_shown } de libros
   *[other] { $books_shown } libros
} · marca qué reemplazar. Ninguna portada cambia hasta que las reemplaces.
covers-reason-chosen = Elegiste esta portada. Cámbiala en Editar detalles.
covers-reason-no-taller = Ninguna fuente tiene una portada más alta.
covers-reason-not-found = Ninguna fuente conoce este libro.
covers-ticked = { $ticked } de { $count ->
    [one] 1 portada marcada
    [many] { $shown } de portadas marcadas
   *[other] { $shown } portadas marcadas
}
covers-replace = Reemplazar portadas
covers-replace-count = Reemplazar { $count ->
    [one] 1 portada
    [many] { $shown } de portadas
   *[other] { $shown } portadas
}
covers-replaced = { $count ->
    [one] 1 portada reemplazada
    [many] { $shown } de portadas reemplazadas
   *[other] { $shown } portadas reemplazadas
}.
covers-changed-since = { $count ->
    [one] 1 portada cambió desde la búsqueda y se conserva.
    [many] { $shown } de portadas cambiaron desde la búsqueda y se conservan.
   *[other] { $shown } portadas cambiaron desde la búsqueda y se conservan.
}
covers-gone = { $count ->
    [one] No se pudo guardar 1 portada. Vuelve a obtenerla.
    [many] No se pudieron guardar { $shown } de portadas. Vuelve a obtenerlas.
   *[other] No se pudieron guardar { $shown } portadas. Vuelve a obtenerlas.
}
covers-not-replaced = No se reemplazaron las portadas. { $reason }
covers-not-loaded = No se pudieron cargar las portadas. { $reason }
covers-search-stopped = La búsqueda de portadas se detuvo. { $reason }
