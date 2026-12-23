## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}

### The selection bar.

many-selected = Selección: { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Acciones de la selección: { $books }
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] Haz ⌘-clic en más libros y luego … › Combinar en un libro…
   *[other] Haz Ctrl+clic en más libros y luego … › Combinar en un libro…
}
many-bar-edit = Editar detalles…
many-bar-shelf = Agregar a un estante
many-bar-status = Estado
many-bar-remove = Quitar…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Deseleccionar
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Libros deseleccionados
many-status-heading = Estado de { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Estado de { $books } cambiado a { $status }
many-no-status = Sin estado
many-no-status-line = Los libros salen de todas las pestañas de estado. El progreso se conserva.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Los libros al 100 % empiezan una nueva lectura al 0 %
many-shelves-heading = Agregar { $books } a un estante
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } de los { $count } libros
many-shelf-add = Agregar
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Después de los estantes: Nuevo estante, un campo para el nombre de un nuevo estante, y luego Agregar. La flecha abajo, después del último estante, va al campo.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } de los { $count } libros. Después de los estantes: Nuevo estante, un campo para el nombre de un nuevo estante, y luego Agregar. La flecha abajo, después del último estante, va al campo.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Agregado al estante { $shelf }: { $books }
many-cancel = Cancelar

### The alert of "Remove…".

many-remove-title = ¿Quitar { $books } de { $library }?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = la biblioteca
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = Las copias en tu { $kind } se conservan.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Después de quitarlos, el aviso ofrece Deshacer durante unos segundos. Luego ya no se pueden recuperar. Sus datos se borran del disco cuando liberas el espacio de la biblioteca.
many-remove-button = Quitar { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] 1 libro quitado
    [many] { $shown } de libros quitados
   *[other] { $shown } libros quitados
}.

### The sheet "Edit details of many books".

many-title = Editar detalles de { $books }
# The books after the first covers: "and 7 more".
many-more = y { $count } más
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } y { $others ->
    [one] 1 autor más
    [many] { $others } de autores más
   *[other] { $others } autores más
}
# The status while the app reads the details.
many-reading = Leyendo los detalles
many-authors = Autores
many-genres = Géneros
many-tags = Etiquetas
many-series = Serie
many-number = Número en la serie
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Numerar en orden
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = desde
many-publisher = Editorial
many-published = Publicación
many-language = Idioma
many-section = Sección en la biblioteca 3D
# The modes of a list field.
many-mode-replace = Reemplazar por
many-mode-add = Agregar
many-mode-remove = Quitar
# The placeholders of the fields.
many-mixed = Varios valores
many-add-author = Agregar autor
many-add-genre = Agregar género
many-add-tag = Agregar etiqueta
many-not-set = Sin establecer
many-automatic = Automática
# The second line of Automatic in the section menu.
many-automatic-line = Según los géneros y las etiquetas
# The line under a changed field: "Was Mixed values · Undo".
many-was = Antes
many-undo = Deshacer
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Cada libro conserva sus otros autores.
    [genres] Cada libro conserva sus otros géneros.
   *[tags] Cada libro conserva sus otras etiquetas.
}
many-was-remove = Se quita de cada libro que tenga este valor.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = Del { $from } al { $last }, en el orden de la biblioteca: { $order }
many-changes = { $count ->
    [0] Sin cambios.
    [one] 1 cambio.
    [many] { $count } de cambios.
   *[other] { $count } cambios.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 de estos libros está en tu { $kind }. Conserva los detalles anteriores hasta que lo vuelvas a enviar.
    [many] { $count } de estos libros están en tu { $kind }. Conservan los detalles anteriores hasta que los vuelvas a enviar.
   *[other] { $count } de estos libros están en tu { $kind }. Conservan los detalles anteriores hasta que los vuelvas a enviar.
}
many-save = Guardar { $books }
# The status while the app saves.
many-saving = Guardando los detalles
many-nothing-changed = No hay cambios.
many-saved = { $count ->
    [one] 1 libro guardado
    [many] { $shown } de libros guardados
   *[other] { $shown } libros guardados
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] ¿Descartar 1 cambio?
    [many] ¿Descartar { $count } de cambios?
   *[other] ¿Descartar { $count } cambios?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] vuelve a su valor anterior.
    [many] vuelven a sus valores anteriores.
   *[other] vuelven a sus valores anteriores.
}
many-keep-editing = Seguir editando
many-discard = Descartar cambios

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, varios valores
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Primer número (1 si lo dejas vacío)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Deshacer el cambio en { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
