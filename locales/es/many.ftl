many-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}

many-selected = Selección: { $books }
many-bar-spoken = Acciones de la selección: { $books }
many-merge-hint = { $system ->
    [mac] Haz ⌘-clic en más libros y luego … › Combinar en un libro…
   *[other] Haz Ctrl+clic en más libros y luego … › Combinar en un libro…
}
many-bar-edit = Editar detalles…
many-bar-shelf = Agregar a un estante
many-bar-status = Estado
many-bar-remove = Quitar…
many-bar-clear = Deseleccionar
many-key-esc = Esc
many-selection-cleared = Libros deseleccionados
many-status-heading = Estado de { $books }
many-status-set = Estado de { $books } cambiado a { $status }
many-no-status = Sin estado
many-no-status-line = Los libros salen de todas las pestañas de estado. El progreso se conserva.
many-reread-line = Los libros al 100 % empiezan una nueva lectura al 0 %
many-shelves-heading = Agregar { $books } a un estante
many-shelf-share = { $on } de los { $count } libros
many-shelf-add = Agregar
many-shelves-after = Después de los estantes: Nuevo estante, un campo para el nombre de un nuevo estante, y luego Agregar. La flecha abajo, después del último estante, va al campo.
many-shelf-first-share = { $on } de los { $count } libros. Después de los estantes: Nuevo estante, un campo para el nombre de un nuevo estante, y luego Agregar. La flecha abajo, después del último estante, va al campo.
many-shelf-added = Agregado al estante { $shelf }: { $books }
many-cancel = Cancelar

many-remove-title = ¿Quitar { $books } de { $library }?
many-the-library = la biblioteca
many-quoted-title = “{ $title }”
many-remove-others = { $named } y { $others ->
    [one] 1 libro más
    [many] { $others } de libros más
   *[other] { $others } libros más
}
many-remove-go = Esto quitará { $subject }, con sus archivos.
many-remove-go-highlights = Esto quitará { $subject }, con sus archivos y { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
}.
many-remove-go-reviews = Esto quitará { $subject }, con sus archivos y { $reviews ->
    [one] tu reseña
    [many] tus reseñas
   *[other] tus reseñas
}.
many-remove-go-highlights-reviews = Esto quitará { $subject }, con sus archivos, { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
} y { $reviews ->
    [one] tu reseña
    [many] tus reseñas
   *[other] tus reseñas
}.
many-remove-copies-stay = Las copias en tu { $kind } se conservan.
many-remove-cant-undo = Después de quitarlos, el aviso ofrece Deshacer durante unos segundos. Luego ya no se pueden recuperar. Sus datos se borran del disco cuando liberas el espacio de la biblioteca.
many-remove-button = Quitar { $books }
many-removed = { $count ->
    [one] 1 libro quitado
    [many] { $shown } de libros quitados
   *[other] { $shown } libros quitados
}.

many-title = Editar detalles de { $books }
many-more = y { $count } más
many-authors-others = { $first }, { $second } y { $others ->
    [one] 1 autor más
    [many] { $others } de autores más
   *[other] { $others } autores más
}
many-reading = Leyendo los detalles
many-authors = Autores
many-genres = Géneros
many-tags = Etiquetas
many-series = Serie
many-number = Número en la serie
many-number-in-order = Numerar en orden
many-number-from = desde
many-publisher = Editorial
many-published = Publicación
many-language = Idioma
many-section = Sección en la biblioteca 3D
many-mode-replace = Reemplazar por
many-mode-add = Agregar
many-mode-remove = Quitar
many-mixed = Varios valores
many-add-author = Agregar autor
many-add-genre = Agregar género
many-add-tag = Agregar etiqueta
many-not-set = Sin establecer
many-automatic = Automática
many-automatic-line = Según los géneros y las etiquetas
many-was = Antes
many-undo = Deshacer
many-was-add = { $field ->
    [authors] Cada libro conserva sus otros autores.
    [genres] Cada libro conserva sus otros géneros.
   *[tags] Cada libro conserva sus otras etiquetas.
}
many-was-remove = Se quita de cada libro que tenga este valor.
many-was-number = Del { $from } al { $last }, en el orden de la biblioteca: { $order }
many-changes = { $count ->
    [0] Sin cambios.
    [one] 1 cambio.
    [many] { $count } de cambios.
   *[other] { $count } cambios.
}
many-on-device = { $count ->
    [one] 1 de estos libros está en tu { $kind }. Conserva los detalles anteriores hasta que lo vuelvas a enviar.
    [many] { $count } de estos libros están en tu { $kind }. Conservan los detalles anteriores hasta que los vuelvas a enviar.
   *[other] { $count } de estos libros están en tu { $kind }. Conservan los detalles anteriores hasta que los vuelvas a enviar.
}
many-save = Guardar { $books }
many-saving = Guardando los detalles
many-nothing-changed = No hay cambios.
many-saved = { $count ->
    [one] 1 libro guardado
    [many] { $shown } de libros guardados
   *[other] { $shown } libros guardados
}.

many-discard-title = { $count ->
    [one] ¿Descartar 1 cambio?
    [many] ¿Descartar { $count } de cambios?
   *[other] ¿Descartar { $count } cambios?
}
many-field-authors = los autores
many-field-series = la serie
many-field-number = los números en la serie
many-field-publisher = la editorial
many-field-published = la fecha de publicación
many-field-language = el idioma
many-field-genres = los géneros
many-field-tags = las etiquetas
many-field-section = la sección en la biblioteca 3D
many-fields-others = { $first }, { $second } y { $others ->
    [one] 1 campo más
    [many] { $others } de campos más
   *[other] { $others } campos más
}
many-discard-text = { $fields } { $number ->
    [one] vuelve a su valor anterior.
    [many] vuelven a sus valores anteriores.
   *[other] vuelven a sus valores anteriores.
}
many-keep-editing = Seguir editando
many-discard = Descartar cambios

many-field-mixed-spoken = { $label }, varios valores
many-from-spoken = Primer número (1 si lo dejas vacío)
many-undo-spoken = Deshacer el cambio en { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = No se guardó el estado de los libros. { $reason }
many-shelf-on-not-saved = Los libros no se agregaron a { $shelf }. { $reason }
many-shelf-off-not-saved = Los libros no se quitaron de { $shelf }. { $reason }
many-details-not-loaded = No se pudieron cargar los detalles de los libros. { $reason }
many-not-removed = No se quitaron los libros. { $reason }
