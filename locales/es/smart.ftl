## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Estado
smart-field-pages = Páginas
smart-field-language = Idioma
smart-field-author = Autor
smart-field-genre = Género
smart-field-rating = Valoración
smart-field-last-read = Última lectura
smart-field-date-added = Fecha de agregación
smart-field-tag = Etiqueta
smart-field-shelf = Estante
smart-field-series = Serie
smart-field-format = Formato
# The conditions follow the field: "Rating is over 3".
smart-condition-is = es
smart-condition-is-not = no es
smart-condition-contains = contiene
smart-condition-is-under = menos de
smart-condition-is-over = más de
smart-condition-in-last-days = en los últimos
smart-condition-not-in-last-days = fuera de los últimos
smart-condition-not-rated = sin valoración
smart-condition-never = nunca

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nuevo estante inteligente
smart-title-edit = Editar estante inteligente
# The line under the title.
smart-sheet-line = Los libros entran en este estante y salen de él por sí solos.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Editar estante
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Tú eliges a mano los libros de este estante.
smart-name = Nombre
smart-name-placeholder = Poner nombre a este estante
smart-name-taken = Ya hay un estante con este nombre. Elige otro nombre.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Libros que coinciden con
smart-matching-after = estas reglas
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken =
    Libros que coinciden con { $matching ->
        [all] todas estas reglas
        [any] alguna de estas reglas
       *[other] { $matching } de estas reglas
    }
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Regla { $number }, campo: { $value }
smart-rule-condition-spoken = Regla { $number }, condición: { $value }
smart-rule-value-spoken = Regla { $number }, valor: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Abre un menú de opciones
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Regla { $number }, valor
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Quitar la regla { $number }
smart-add-rule = Agregar una regla
# A rule that this version cannot read.
smart-rule-unknown = Una versión más reciente de { -brand-name } creó esta regla. Aquí no coincide con ningún libro.
# The menu of the values of a rule without a value.
smart-value-none = Ninguno aún
# The status "none" in the values of a Status rule.
smart-no-status = Sin estado
# The placeholders of the value of a rule.
smart-placeholder-days = Número
smart-placeholder-pages = Número de páginas
smart-placeholder-status = Elegir un estado
smart-placeholder-language = Elegir un idioma
smart-placeholder-genre = Elegir un género
smart-placeholder-rating = Elegir una valoración
smart-placeholder-shelf = Elegir un estante
smart-placeholder-format = Elegir un formato
smart-placeholder-author = Nombre
smart-placeholder-tag = Etiqueta
smart-placeholder-series = Serie
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } estrella
    [many] { $stars } estrellas
   *[other] { $stars } estrellas
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } estrella
    [one] { $stars } estrellas
    [many] { $stars } estrellas
   *[other] { $stars } estrellas
}
smart-save = Guardar
smart-create = Crear estante
smart-cancel = Cancelar
smart-delete = Eliminar estante…

### The panel of the books that match.

smart-panel-no-rules = Aún no hay reglas
smart-panel-no-rules-line = Agrega una regla para ver qué libros coinciden.
smart-panel-none-complete = Aún no hay ninguna regla completa
smart-panel-none-complete-line = Termina una regla para ver qué libros coinciden.
smart-panel-counting = Contando…
smart-panel-failed = No se pueden contar los libros ahora.
smart-panel-failed-line = Vuelve a intentarlo en un momento.
smart-panel-no-match = Ningún libro coincide
smart-panel-match = { $count ->
    [one] 1 libro coincide
    [many] { $shown } de libros coinciden
   *[other] { $shown } libros coinciden
}
smart-panel-not-complete = { $count ->
    [one] Una regla no está completa. Aún no cuenta.
    [many] { $count } de reglas no están completas. Aún no cuentan.
   *[other] { $count } reglas no están completas. Aún no cuentan.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Cuando termines de leer uno, saldrá de este estante.
# Why no book matches.
smart-no-match = Un libro entra en este estante en cuanto coincide.
smart-no-match-unknown = { $system ->
    [mac] Este estante necesita todas las reglas, y esta Mac no puede leer una de ellas. Actualiza { -brand-name } o cambia la regla.
   *[other] Este estante necesita todas las reglas, y este equipo no puede leer una de ellas. Actualiza { -brand-name } o cambia la regla.
}

### The alert of "Delete shelf…".

smart-delete-title = ¿Eliminar “{ $name }”?
smart-delete-message = { $count ->
    [0] Tus libros se quedan en tu biblioteca.
    [one] El libro se queda en tu biblioteca.
    [many] Los { $shown } de libros se quedan en tu biblioteca.
   *[other] Los { $shown } libros se quedan en tu biblioteca.
} { $system ->
    [mac] Solo se elimina este estante, en cada Mac.
   *[other] Solo se elimina este estante, en cada equipo.
} Esta acción no se puede deshacer.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] Tus libros se quedan en tu biblioteca y salen de este estante
    [one] El libro se queda en tu biblioteca y sale de este estante
    [many] Los { $shown } de libros se quedan en tu biblioteca y salen de este estante
   *[other] Los { $shown } libros se quedan en tu biblioteca y salen de este estante
}, { $system ->
    [mac] en cada Mac
   *[other] en cada equipo
}. Esta acción no se puede deshacer.
smart-delete-confirm = Eliminar estante
