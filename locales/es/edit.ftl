edit-title = Editar detalles
edit-fetch-metadata = Obtener detalles
edit-fetching-metadata = Obteniendo detalles
edit-cancel = Cancelar
edit-saving = Guardando los detalles

edit-label-title = Título
edit-authors = Autores
edit-genres = Géneros
edit-tags = Etiquetas
edit-label-series = Serie
edit-label-number = Número en la serie
edit-label-publisher = Editorial
edit-label-published = Publicación
edit-label-language = Idioma
edit-label-pages = Páginas
edit-label-voice = Voz
edit-label-section = Sección en la biblioteca 3D
edit-label-description = Descripción
edit-identifiers = Identificadores
edit-identifiers-none = Sin identificadores
edit-add-identifier = Agregar identificador
edit-placeholder-title = Título
edit-placeholder-none = Sin establecer
edit-placeholder-count-words = Contar las palabras primero
edit-placeholder-description = Sin descripción
edit-placeholder-author = Agregar autor
edit-placeholder-genre = Agregar género
edit-placeholder-tag = Agregar etiqueta
edit-add-name-hint = Retorno agrega el nombre. Tab también lo agrega y sigue adelante.
edit-remove-name = Quitar { $name }
edit-not-set = Sin establecer
edit-automatic = Automática
edit-section-automatic = Automática ({ $section })
edit-automatic-line = Según los géneros y las etiquetas
edit-pages-from-word-count = { $pages } según el número de palabras
edit-note-word-count = Según el número de palabras

edit-more-details = Más detalles
edit-more-details-changes = Más detalles · { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}
edit-more-details-changes-spoken = Más detalles, { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}

edit-was = Antes
edit-added = Ahora incluye { $names }
edit-undo = Deshacer

edit-voice-note = Lee el libro en voz alta y pronuncia las palabras consultadas.
edit-system-voice = Voz del sistema
edit-voice-name = { $language } ({ $region })
edit-region-au = Australia
edit-region-gb = Reino Unido
edit-region-us = EE. UU.
edit-region-ca = Canadá
edit-region-in = India
edit-region-ie = Irlanda
edit-region-nz = Nueva Zelanda
edit-region-za = Sudáfrica
edit-region-fr = Francia
edit-region-be = Bélgica
edit-region-ch = Suiza
edit-region-es = España
edit-region-mx = México
edit-region-br = Brasil
edit-voice-automatic-from = Automática · { $source }
edit-voice-from-setting = según el lugar de la historia
edit-voice-from-spelling = según la ortografía
edit-voice-from-isbn = según el ISBN
edit-voice-from-publisher = según la editorial
edit-voice-from-language-tag = según la etiqueta de idioma
edit-voice-from-settings = Automática · según Ajustes
edit-voice-automatic-none = { $system ->
    [mac] Automática · aún no hay ninguna voz en { $language } en esta Mac
   *[other] Automática · aún no hay ninguna voz en { $language } en este equipo
}
edit-voice-chosen = Elegida por ti
edit-voice-chosen-lookup = Elegida por ti · solo para palabras consultadas
edit-voice-automatic = Automática · { $voice }
edit-voice-line-settings = La voz en { $language } de Ajustes
edit-voice-line-accent = El acento más cercano al del libro
edit-voice-line-none = { $system ->
    [mac] Aún no hay ninguna voz en { $language } en esta Mac
   *[other] Aún no hay ninguna voz en { $language } en este equipo
}
edit-voice-system-line = Solo para palabras consultadas · { $accent }

edit-change-cover = Cambiar portada
edit-choose-image = Elegir una imagen…
edit-choose-prompt = Elegir
edit-paste-image = Pegar imagen
edit-clipboard-no-image = El portapapeles no contiene ninguna imagen.
edit-cover-from-file = Usar la portada del archivo del libro
edit-fetch-cover = Obtener una portada
edit-cover-from-open-library = De Open Library
edit-cover-from-google = De Google Books
edit-fetching-cover = Obteniendo una portada
edit-remove-cover = Quitar portada
edit-no-cover = Sin portada
edit-new-cover = Nueva portada
edit-new-cover-from = Nueva portada · { $source }
edit-spine = Lomo
edit-change-spine = Cambiar lomo
edit-spine-from-file = Usar el lomo del archivo del libro
edit-remove-spine = Quitar lomo
edit-no-spine = Sin imagen de lomo
edit-new-spine = Nuevo lomo
edit-spine-chosen = Imagen elegida
edit-spine-book-file = Del archivo del libro
edit-spine-from-cover = Creado a partir de la portada

edit-fetch-nothing-new = Nada nuevo de { $sources }.
edit-fetch-nothing-new-line = Los campos conservan sus valores.
edit-fetched = Detalles obtenidos de { $sources }. { $count ->
    [one] 1 campo cambiado
    [many] { $count } de campos cambiados
   *[other] { $count } campos cambiados
}.
edit-fetched-line = Revísalos, deshaz lo que no quieras y luego guarda. Obtener detalles nunca cambia las etiquetas.

edit-summary = { $count ->
    [0] Sin cambios
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}
edit-summary-device = { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
} · tu { $kind } conserva los detalles anteriores hasta que vuelvas a enviar el libro
edit-save = { $count ->
    [0] Guardar
    [one] Guardar 1 cambio
    [many] Guardar { $count } de cambios
   *[other] Guardar { $count } cambios
}
edit-changes = { $count ->
    [0] Sin cambios.
    [one] 1 cambio.
    [many] { $count } de cambios.
   *[other] { $count } cambios.
}
edit-device-keeps = Tu { $kind } conserva los detalles anteriores hasta que vuelvas a enviar el libro.
edit-saved = { $count ->
    [0] No se cambió nada.
    [one] 1 cambio guardado.
    [many] { $count } de cambios guardados.
   *[other] { $count } cambios guardados.
}

edit-discard-title = { $count ->
    [one] ¿Descartar 1 cambio?
    [many] ¿Descartar { $count } de cambios?
   *[other] ¿Descartar { $count } cambios?
}
edit-field-title = el título
edit-field-authors = los autores
edit-field-series = la serie
edit-field-number = el número en la serie
edit-field-publisher = la editorial
edit-field-published = la fecha de publicación
edit-field-language = el idioma
edit-field-pages = el número de páginas
edit-field-voice = la voz
edit-field-genres = los géneros
edit-field-tags = las etiquetas
edit-field-section = la sección en la biblioteca 3D
edit-field-description = la descripción
edit-field-cover = la portada
edit-field-spine = el lomo
edit-field-isbn = el ISBN
edit-field-identifier = el identificador de { $scheme }
edit-identifier-spoken = Identificador, { $scheme }
edit-fields-others = { $first }, { $second } y { $others ->
    [one] 1 campo más
    [many] { $others } de campos más
   *[other] { $others } campos más
}
edit-discard-text = { $fields } { $number ->
    [one] vuelve a su valor anterior.
    [many] vuelven a sus valores anteriores.
   *[other] vuelven a sus valores anteriores.
}
edit-keep-editing = Seguir editando
edit-discard = Descartar cambios

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Deshacer el cambio en { $field }
edit-was-spoken = Antes: { $old }
edit-added-spoken = Ahora incluye { $names }
edit-name-added-spoken = Agregado a { $field }: { $name }
edit-name-removed-spoken = Quitado de { $field }: { $name }
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Género
   *[tags] Etiqueta
} { $index } de { $count }
edit-note-number-default = 1 si lo dejas vacío
edit-saved-with-number = { $saved } El número en la serie es { $number }.
edit-dialog-spoken = Editar detalles de “{ $title }”, de { $authors }
edit-dialog-spoken-no-author = Editar detalles de “{ $title }”
edit-reader-closed-spoken = El lector se cerró. Editar detalles se abre sobre la ficha del libro.
edit-dialog-keys = Retorno en un campo guarda. Más detalles, después de la descripción, muestra los otros campos. Después de Guardar, Tab pasa a Obtener detalles y a la portada.
edit-not-saved = No se guardaron los detalles. { $reason }
edit-cover-not-loaded = No se pudo cargar la portada. { $reason }
edit-spine-not-loaded = No se pudo cargar el lomo. { $reason }
