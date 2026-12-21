## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Buscar mejores portadas…
covers-search-error = La búsqueda de portadas se detuvo antes de terminar. Vuelve a iniciarla.
# The status while the app starts the search.
covers-starting = Iniciando la búsqueda de portadas
# The status while the app replaces the covers.
covers-replacing = Reemplazando las portadas

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = sin{ "\u00A0" }portada
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , ahora{ "\u00A0" }{ $size }
covers-smaller = Más pequeña que la portada actual.

### The notice of a run.

covers-running-headline = Buscando mejores portadas · { $done } de { $total ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
# The book that the run looks up now.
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
# The sentences of the books whose cover stays, one after the other.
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
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] No hay mejores portadas para este libro.
    [many] No hay mejores portadas para estos { $shown } de libros.
   *[other] No hay mejores portadas para estos { $shown } libros.
}

### The review sheet.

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
# Why the cover of a book stays.
covers-reason-chosen = Elegiste esta portada. Cámbiala en Editar detalles.
covers-reason-no-taller = Ninguna fuente tiene una portada más alta.
covers-reason-not-found = Ninguna fuente conoce este libro.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = Las fuentes no respondieron. { $reason }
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
# The toast after "Replace". covers-changed-since can follow it.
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
