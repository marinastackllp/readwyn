## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Editar detalhes
edit-fetch-metadata = Obter detalhes
# The status while the app fetches.
edit-fetching-metadata = Obtendo detalhes
edit-cancel = Cancelar
# The status while the app saves.
edit-saving = Salvando os detalhes

### The labels and the placeholders of the fields.

edit-label-title = Título
edit-authors = Autores
edit-genres = Gêneros
edit-tags = Etiquetas
edit-label-series = Série
edit-label-number = Número na série
edit-label-publisher = Editora
edit-label-published = Publicação
edit-label-language = Idioma
edit-label-pages = Páginas
edit-label-voice = Voz
edit-label-section = Seção na biblioteca 3D
edit-label-description = Descrição
edit-identifiers = Identificadores
edit-identifiers-none = Nenhum identificador
edit-add-identifier = Adicionar identificador
edit-placeholder-title = Título
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Não definido
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Contar as palavras primeiro
edit-placeholder-description = Sem descrição
edit-placeholder-author = Adicionar autor
edit-placeholder-genre = Adicionar gênero
edit-placeholder-tag = Adicionar etiqueta
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Return adiciona o nome. Tab também o adiciona e avança.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Remover { $name }
edit-not-set = Não definido
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automática
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automática ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Pelos gêneros e etiquetas
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } pela contagem de palavras
# The note under the page count.
edit-note-word-count = Pela contagem de palavras

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Mais detalhes
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Mais detalhes · { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Mais detalhes, { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Antes
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Agora inclui { $names }
edit-undo = Desfazer

### The voice.

edit-voice-note = Lê o livro em voz alta e fala as palavras consultadas.
edit-system-voice = Voz do sistema
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = Austrália
edit-region-gb = Reino Unido
edit-region-us = EUA
edit-region-ca = Canadá
edit-region-in = Índia
edit-region-ie = Irlanda
edit-region-nz = Nova Zelândia
edit-region-za = África do Sul
edit-region-fr = França
edit-region-be = Bélgica
edit-region-ch = Suíça
edit-region-es = Espanha
edit-region-mx = México
edit-region-br = Brasil
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automática · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = pelo cenário da história
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = pela grafia
edit-voice-from-isbn = pelo ISBN
edit-voice-from-publisher = pela editora
edit-voice-from-language-tag = pelo código de idioma
edit-voice-from-settings = Automática · pelos Ajustes
edit-voice-automatic-none = { $system ->
    [mac] Automática · ainda não há voz em { $language } neste Mac
   *[other] Automática · ainda não há voz em { $language } neste computador
}
edit-voice-chosen = Escolhida por você
edit-voice-chosen-lookup = Escolhida por você · só para palavras consultadas
# The items of the Voice menu.
edit-voice-automatic = Automática · { $voice }
edit-voice-line-settings = A voz em { $language } dos Ajustes
edit-voice-line-accent = O sotaque mais próximo do livro
edit-voice-line-none = { $system ->
    [mac] Ainda não há voz em { $language } neste Mac
   *[other] Ainda não há voz em { $language } neste computador
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Só para palavras consultadas · { $accent }

### The cover and the spine.

edit-change-cover = Alterar capa
edit-choose-image = Escolher uma imagem…
# The button of the file dialog.
edit-choose-prompt = Escolher
edit-paste-image = Colar imagem
edit-clipboard-no-image = A área de transferência não contém uma imagem.
edit-cover-from-file = Usar a capa do arquivo do livro
edit-fetch-cover = Obter uma capa
edit-cover-from-open-library = Do Open Library
edit-cover-from-google = Do Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Obtendo uma capa
edit-remove-cover = Remover capa
edit-no-cover = Sem capa
edit-new-cover = Nova capa
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = Nova capa · { $source }
edit-spine = Lombada
edit-change-spine = Alterar lombada
edit-spine-from-file = Usar a lombada do arquivo do livro
edit-remove-spine = Remover lombada
edit-no-spine = Sem imagem de lombada
edit-new-spine = Nova lombada
edit-spine-chosen = Imagem escolhida
edit-spine-book-file = Do arquivo do livro
edit-spine-from-cover = Gerada a partir da capa

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Nada de novo em { $sources }.
edit-fetch-nothing-new-line = Os campos mantêm seus valores.
edit-fetched = Detalhes obtidos do { $sources }. { $count ->
    [one] { $count } campo alterado
    [many] { $count } de campos alterados
   *[other] { $count } campos alterados
}.
edit-fetched-line = Verifique-⁠os, desfaça o que não quiser e depois salve. Obter detalhes nunca altera as etiquetas.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Nenhuma alteração
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
} · seu { $kind } mantém os detalhes antigos até você enviar o livro novamente
edit-save = { $count ->
    [0] Salvar
    [one] Salvar { $count } alteração
    [many] Salvar { $count } de alterações
   *[other] Salvar { $count } alterações
}
edit-changes = { $count ->
    [0] Nenhuma alteração.
    [one] { $count } alteração.
    [many] { $count } de alterações.
   *[other] { $count } alterações.
}
edit-device-keeps = Seu { $kind } mantém os detalhes antigos até você enviar o livro novamente.
edit-saved = { $count ->
    [0] Nada foi alterado.
    [one] { $count } alteração salva.
    [many] { $count } de alterações salvas.
   *[other] { $count } alterações salvas.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] Descartar { $count } alteração?
    [many] Descartar { $count } de alterações?
   *[other] Descartar { $count } alterações?
}
# The fields in the text of the alert.
edit-field-title = o título
edit-field-authors = os autores
edit-field-series = a série
edit-field-number = o número na série
edit-field-publisher = a editora
edit-field-published = a data de publicação
edit-field-language = o idioma
edit-field-pages = o número de páginas
edit-field-voice = a voz
edit-field-genres = os gêneros
edit-field-tags = as etiquetas
edit-field-section = a seção na biblioteca 3D
edit-field-description = a descrição
edit-field-cover = a capa
edit-field-spine = a lombada
edit-field-isbn = o ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = o ID de { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identificador, { $scheme }
edit-fields-others = { $first }, { $second } e { $others ->
    [one] { $others } outro campo
    [many] { $others } de outros campos
   *[other] { $others } outros campos
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] volta ao que era.
    [many] voltam ao que eram.
   *[other] voltam ao que eram.
}
edit-keep-editing = Continuar editando
edit-discard = Descartar alterações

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
edit-undo-spoken = Desfazer a alteração ({ $field })
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Antes: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Agora inclui { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Adicionado: { $name } ({ $field })
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = Removido: { $name } ({ $field })
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Gênero
   *[tags] Etiqueta
} { $index } de { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 se você o deixar vazio
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } O número na série é { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Editar detalhes de { $title }, de { $authors }
edit-dialog-spoken-no-author = Editar detalhes de { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = O leitor foi fechado. Editar detalhes abre sobre a ficha do livro.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Return em um campo salva. Mais detalhes, depois da descrição, mostra os outros campos. Depois de Salvar, Tab avança para Obter detalhes e a capa.
