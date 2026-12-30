edit-title = Editar detalhes
edit-fetch-metadata = Obter detalhes
edit-fetching-metadata = Obtendo detalhes
edit-cancel = Cancelar
edit-saving = Salvando os detalhes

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
edit-placeholder-none = Não definido
edit-placeholder-count-words = Contar as palavras primeiro
edit-placeholder-description = Sem descrição
edit-placeholder-author = Adicionar autor
edit-placeholder-genre = Adicionar gênero
edit-placeholder-tag = Adicionar etiqueta
edit-add-name-hint = Return adiciona o nome. Tab também o adiciona e avança.
edit-remove-name = Remover { $name }
edit-not-set = Não definido
edit-automatic = Automática
edit-section-automatic = Automática ({ $section })
edit-automatic-line = Pelos gêneros e etiquetas
edit-pages-from-word-count = { $pages } pela contagem de palavras
edit-note-word-count = Pela contagem de palavras

edit-more-details = Mais detalhes
edit-more-details-changes = Mais detalhes · { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}
edit-more-details-changes-spoken = Mais detalhes, { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}

edit-was = Antes
edit-added = Agora inclui { $names }
edit-undo = Desfazer

edit-voice-note = Lê o livro em voz alta e fala as palavras consultadas.
edit-system-voice = Voz do sistema
edit-voice-name = { $language } ({ $region })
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
edit-voice-automatic-from = Automática · { $source }
edit-voice-from-setting = pelo cenário da história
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
edit-voice-automatic = Automática · { $voice }
edit-voice-line-settings = A voz em { $language } dos Ajustes
edit-voice-line-accent = O sotaque mais próximo do livro
edit-voice-line-none = { $system ->
    [mac] Ainda não há voz em { $language } neste Mac
   *[other] Ainda não há voz em { $language } neste computador
}
edit-voice-system-line = Só para palavras consultadas · { $accent }

edit-change-cover = Alterar capa
edit-choose-image = Escolher uma imagem…
edit-choose-prompt = Escolher
edit-paste-image = Colar imagem
edit-clipboard-no-image = A área de transferência não contém uma imagem.
edit-cover-from-file = Usar a capa do arquivo do livro
edit-fetch-cover = Obter uma capa
edit-cover-from-open-library = Do Open Library
edit-cover-from-google = Do Google Books
edit-fetching-cover = Obtendo uma capa
edit-remove-cover = Remover capa
edit-no-cover = Sem capa
edit-new-cover = Nova capa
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

edit-fetch-nothing-new = Nada de novo em { $sources }.
edit-fetch-nothing-new-line = Os campos mantêm seus valores.
edit-fetched = Detalhes obtidos do { $sources }. { $count ->
    [one] { $count } campo alterado
    [many] { $count } de campos alterados
   *[other] { $count } campos alterados
}.
edit-fetched-line = Verifique-⁠os, desfaça o que não quiser e depois salve. Obter detalhes nunca altera as etiquetas.

edit-summary = { $count ->
    [0] Nenhuma alteração
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}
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

edit-discard-title = { $count ->
    [one] Descartar { $count } alteração?
    [many] Descartar { $count } de alterações?
   *[other] Descartar { $count } alterações?
}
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
edit-field-identifier = o ID de { $scheme }
edit-identifier-spoken = Identificador, { $scheme }
edit-fields-others = { $first }, { $second } e { $others ->
    [one] { $others } outro campo
    [many] { $others } de outros campos
   *[other] { $others } outros campos
}
edit-discard-text = { $fields } { $number ->
    [one] volta ao que era.
    [many] voltam ao que eram.
   *[other] voltam ao que eram.
}
edit-keep-editing = Continuar editando
edit-discard = Descartar alterações

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Desfazer a alteração ({ $field })
edit-was-spoken = Antes: { $old }
edit-added-spoken = Agora inclui { $names }
edit-name-added-spoken = Adicionado: { $name } ({ $field })
edit-name-removed-spoken = Removido: { $name } ({ $field })
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Gênero
   *[tags] Etiqueta
} { $index } de { $count }
edit-note-number-default = 1 se você o deixar vazio
edit-saved-with-number = { $saved } O número na série é { $number }.
edit-dialog-spoken = Editar detalhes de { $title }, de { $authors }
edit-dialog-spoken-no-author = Editar detalhes de { $title }
edit-reader-closed-spoken = O leitor foi fechado. Editar detalhes abre sobre a ficha do livro.
edit-dialog-keys = Return em um campo salva. Mais detalhes, depois da descrição, mostra os outros campos. Depois de Salvar, Tab avança para Obter detalhes e a capa.
edit-not-saved = Os detalhes não foram salvos. { $reason }
edit-cover-not-loaded = Não foi possível carregar a capa. { $reason }
edit-spine-not-loaded = Não foi possível carregar a lombada. { $reason }
