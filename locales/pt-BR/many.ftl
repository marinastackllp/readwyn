many-books = { $count ->
    [one] { $count } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}

many-selected = { $books } na seleção
many-bar-spoken = Ações para { $books } na seleção
many-merge-hint = { $system ->
    [mac] ⌘-clique em mais livros e depois em … › Mesclar em um livro…
   *[other] Ctrl+clique em mais livros e depois em … › Mesclar em um livro…
}
many-bar-edit = Editar detalhes…
many-bar-shelf = Adicionar à estante
many-bar-status = Status
many-bar-remove = Remover…
many-bar-clear = Limpar
many-key-esc = Esc
many-selection-cleared = Seleção limpa
many-status-heading = Status de { $books }
many-status-set = Status de { $books } definido como { $status }
many-no-status = Sem status
many-no-status-line = Os livros saem de todas as abas de status. O progresso permanece.
many-reread-line = Livros em 100% começam uma nova leitura em 0%
many-shelves-heading = Adicionar { $books } a uma estante
many-shelf-share = { $on } dos { $count } livros
many-shelf-add = Adicionar
many-shelves-after = Depois das estantes: Nova estante, um campo para o nome de uma nova estante e, em seguida, Adicionar. Seta para baixo depois da última estante vai para o campo.
many-shelf-first-share = { $on } dos { $count } livros. Depois das estantes: Nova estante, um campo para o nome de uma nova estante e, em seguida, Adicionar. Seta para baixo depois da última estante vai para o campo.
many-shelf-added = Adicionado à estante { $shelf }: { $books }
many-cancel = Cancelar

many-remove-title = Remover { $books } de { $library }?
many-the-library = sua biblioteca
many-quoted-title = “{ $title }”
many-remove-others = { $named } e { $others ->
    [one] { $others } outro livro
    [many] { $others } de outros livros
   *[other] { $others } outros livros
}
many-remove-go = Isto remove { $subject }, com os respectivos arquivos.
many-remove-go-highlights = Isto remove { $subject }, com os respectivos arquivos e { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
}.
many-remove-go-reviews = Isto remove { $subject }, com os respectivos arquivos e { $reviews ->
    [one] sua resenha
    [many] suas resenhas
   *[other] suas resenhas
}.
many-remove-go-highlights-reviews = Isto remove { $subject }, com os respectivos arquivos, { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
} e { $reviews ->
    [one] sua resenha
    [many] suas resenhas
   *[other] suas resenhas
}.
many-remove-copies-stay = As cópias no seu { $kind } permanecem.
many-remove-cant-undo = Após a remoção, o aviso oferece Desfazer por alguns segundos. Depois disso, não é possível recuperá-⁠los. Os dados deles saem do disco quando você libera o espaço da biblioteca.
many-remove-button = Remover { $books }
many-removed = { $count ->
    [one] { $count } livro removido
    [many] { $shown } de livros removidos
   *[other] { $shown } livros removidos
}.

many-title = Editar detalhes de { $books }
many-more = e mais { $count }
many-authors-others = { $first }, { $second } e { $others ->
    [one] { $others } outro autor
    [many] { $others } de outros autores
   *[other] { $others } outros autores
}
many-reading = Lendo os detalhes
many-authors = Autores
many-genres = Gêneros
many-tags = Etiquetas
many-series = Série
many-number = Número na série
many-number-in-order = Numerar em ordem
many-number-from = a partir de
many-publisher = Editora
many-published = Publicação
many-language = Idioma
many-section = Seção na biblioteca 3D
many-mode-replace = Substituir por
many-mode-add = Adicionar
many-mode-remove = Remover
many-mixed = Valores mistos
many-add-author = Adicionar autor
many-add-genre = Adicionar gênero
many-add-tag = Adicionar etiqueta
many-not-set = Não definido
many-automatic = Automática
many-automatic-line = Pelos gêneros e etiquetas
many-was = Antes
many-undo = Desfazer
many-was-add = { $field ->
    [authors] Cada livro mantém seus outros autores.
    [genres] Cada livro mantém seus outros gêneros.
   *[tags] Cada livro mantém suas outras etiquetas.
}
many-was-remove = Este valor sai de cada livro que o tem.
many-was-number = { $from } a { $last }, na ordem da biblioteca: { $order }
many-changes = { $count ->
    [0] Nenhuma alteração.
    [one] { $count } alteração.
    [many] { $count } de alterações.
   *[other] { $count } alterações.
}
many-on-device = { $count ->
    [one] { $count } destes livros está no seu { $kind }. Ele mantém os detalhes antigos até você enviá-⁠lo novamente.
    [many] { $count } destes livros estão no seu { $kind }. Eles mantêm os detalhes antigos até você enviá-⁠los novamente.
   *[other] { $count } destes livros estão no seu { $kind }. Eles mantêm os detalhes antigos até você enviá-⁠los novamente.
}
many-save = Salvar { $books }
many-saving = Salvando os detalhes
many-nothing-changed = Nada foi alterado.
many-saved = { $count ->
    [one] { $count } livro salvo
    [many] { $shown } de livros salvos
   *[other] { $shown } livros salvos
}.

many-discard-title = { $count ->
    [one] Descartar { $count } alteração?
    [many] Descartar { $count } de alterações?
   *[other] Descartar { $count } alterações?
}
many-field-authors = os autores
many-field-series = a série
many-field-number = os números na série
many-field-publisher = a editora
many-field-published = a data de publicação
many-field-language = o idioma
many-field-genres = os gêneros
many-field-tags = as etiquetas
many-field-section = a seção na biblioteca 3D
many-fields-others = { $first }, { $second } e { $others ->
    [one] { $others } outro campo
    [many] { $others } de outros campos
   *[other] { $others } outros campos
}
many-discard-text = { $fields } { $number ->
    [one] volta ao que era.
    [many] voltam ao que eram.
   *[other] voltam ao que eram.
}
many-keep-editing = Continuar editando
many-discard = Descartar alterações

many-field-mixed-spoken = { $label }, valores mistos
many-from-spoken = Primeiro número (1 se você o deixar vazio)
many-undo-spoken = Desfazer a alteração do campo { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = O status dos livros não foi salvo. { $reason }
many-shelf-on-not-saved = Os livros não foram adicionados à estante { $shelf }. { $reason }
many-shelf-off-not-saved = Os livros não foram removidos da estante { $shelf }. { $reason }
many-details-not-loaded = Não foi possível carregar os detalhes dos livros. { $reason }
many-not-removed = Os livros não foram removidos. { $reason }
