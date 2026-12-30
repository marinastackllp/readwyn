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
smart-condition-is = es
smart-condition-is-not = no es
smart-condition-contains = contiene
smart-condition-is-under = menos de
smart-condition-is-over = más de
smart-condition-in-last-days = en los últimos
smart-condition-not-in-last-days = fuera de los últimos
smart-condition-not-rated = sin valoración
smart-condition-never = nunca

smart-title-new = Nuevo estante inteligente
smart-title-edit = Editar estante inteligente
smart-sheet-line = Los libros entran en este estante y salen de él por sí solos.
smart-title-shelf = Editar estante
smart-sheet-line-hand = Tú eliges a mano los libros de este estante.
smart-name = Nombre
smart-name-placeholder = Poner nombre a este estante
smart-name-taken = Ya hay un estante con este nombre. Elige otro nombre.
smart-matching-before = Libros que coinciden con
smart-matching-after = reglas
smart-match-all = todas estas
smart-match-any = alguna de estas
smart-matching-spoken =
    Libros que coinciden con { $matching ->
        [all] todas estas reglas
        [any] alguna de estas reglas
       *[other] { $matching } de estas reglas
    }
smart-rule-field-spoken = Regla { $number }, campo: { $value }
smart-rule-condition-spoken = Regla { $number }, condición: { $value }
smart-rule-value-spoken = Regla { $number }, valor: { $value }
smart-choice-description = Abre un menú de opciones
smart-rule-value-field-spoken = Regla { $number }, valor
smart-remove-rule-spoken = Quitar la regla { $number }
smart-add-rule = Agregar una regla
smart-rule-unknown = Una versión más reciente de { -brand-name } creó esta regla. Aquí no coincide con ningún libro.
smart-rule-days-unit = { $count ->
    [one] día
    [many] días
   *[other] días
}
smart-value-none = Ninguno aún
smart-no-status = Sin estado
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
smart-rating-stars = { $count ->
    [one] { $stars } estrella
    [many] { $stars } estrellas
   *[other] { $stars } estrellas
}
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
smart-panel-finishing-leaves = Cuando termines de leer uno, saldrá de este estante.
smart-no-match = Un libro entra en este estante en cuanto coincide.
smart-no-match-unknown = { $system ->
    [mac] Este estante necesita todas las reglas, y esta Mac no puede leer una de ellas. Actualiza { -brand-name } o cambia la regla.
   *[other] Este estante necesita todas las reglas, y este equipo no puede leer una de ellas. Actualiza { -brand-name } o cambia la regla.
}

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
smart-not-saved = No se guardó el estante. { $reason }
smart-not-deleted = No se eliminó el estante. { $reason }
