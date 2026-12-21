## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Editar detalles
edit-fetch-metadata = Obtener detalles
# The status while the app fetches.
edit-fetching-metadata = Obteniendo detalles
edit-cancel = Cancelar
# The status while the app saves.
edit-saving = Guardando los detalles

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Sin establecer
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Contar las palabras primero
edit-placeholder-description = Sin descripción
edit-placeholder-author = Agregar autor
edit-placeholder-genre = Agregar género
edit-placeholder-tag = Agregar etiqueta
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Retorno agrega el nombre. Tab también lo agrega y sigue adelante.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Quitar { $name }
edit-not-set = Sin establecer
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automática
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automática ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Según los géneros y las etiquetas
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } según el número de palabras
# The note under the page count.
edit-note-word-count = Según el número de palabras

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Más detalles
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Más detalles · { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Más detalles, { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Antes
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Ahora incluye { $names }
edit-undo = Deshacer

### The voice.

edit-voice-note = Lee el libro en voz alta y pronuncia las palabras consultadas.
edit-system-voice = Voz del sistema
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automática · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = según el lugar de la historia
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = Automática · { $voice }
edit-voice-line-settings = La voz en { $language } de Ajustes
edit-voice-line-accent = El acento más cercano al del libro
edit-voice-line-none = { $system ->
    [mac] Aún no hay ninguna voz en { $language } en esta Mac
   *[other] Aún no hay ninguna voz en { $language } en este equipo
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Solo para palabras consultadas · { $accent }

### The cover and the spine.

edit-change-cover = Cambiar portada
edit-choose-image = Elegir una imagen…
# The button of the file dialog.
edit-choose-prompt = Elegir
edit-paste-image = Pegar imagen
edit-clipboard-no-image = El portapapeles no contiene ninguna imagen.
edit-cover-from-file = Usar la portada del archivo del libro
edit-fetch-cover = Obtener una portada
edit-cover-from-open-library = De Open Library
edit-cover-from-google = De Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Obteniendo una portada
edit-remove-cover = Quitar portada
edit-no-cover = Sin portada
edit-new-cover = Nueva portada
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Nada nuevo de { $sources }.
edit-fetch-nothing-new-line = Los campos conservan sus valores.
edit-fetched = Detalles obtenidos de { $sources }. { $count ->
    [one] 1 campo cambiado
    [many] { $count } de campos cambiados
   *[other] { $count } campos cambiados
}.
edit-fetched-line = Revísalos, deshaz lo que no quieras y luego guarda. Obtener detalles nunca cambia las etiquetas.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Sin cambios
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] ¿Descartar 1 cambio?
    [many] ¿Descartar { $count } de cambios?
   *[other] ¿Descartar { $count } cambios?
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = el identificador de { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identificador, { $scheme }
edit-fields-others = { $first }, { $second } y { $others ->
    [one] 1 campo más
    [many] { $others } de campos más
   *[other] { $others } campos más
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] vuelve a su valor anterior.
    [many] vuelven a sus valores anteriores.
   *[other] vuelven a sus valores anteriores.
}
edit-keep-editing = Seguir editando
edit-discard = Descartar cambios

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Deshacer el cambio en { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Antes: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Ahora incluye { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Agregado a { $field }: { $name }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = Quitado de { $field }: { $name }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Género
   *[tags] Etiqueta
} { $index } de { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 si lo dejas vacío
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } El número en la serie es { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Editar detalles de “{ $title }”, de { $authors }
edit-dialog-spoken-no-author = Editar detalles de “{ $title }”
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = El lector se cerró. Editar detalles se abre sobre la ficha del libro.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Retorno en un campo guarda. Más detalles, después de la descripción, muestra los otros campos. Después de Guardar, Tab pasa a Obtener detalles y a la portada.
