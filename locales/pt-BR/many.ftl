## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] { $count } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}

### The selection bar.

many-selected = { $books } na seleção
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Ações para { $books } na seleção
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-clique em mais livros e depois em … › Mesclar em um livro…
   *[other] Ctrl+clique em mais livros e depois em … › Mesclar em um livro…
}
many-bar-edit = Editar detalhes…
many-bar-shelf = Adicionar à estante
many-bar-status = Status
many-bar-remove = Remover…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Limpar
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Seleção limpa
many-status-heading = Status de { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Status de { $books } definido como { $status }
many-no-status = Sem status
many-no-status-line = Os livros saem de todas as abas de status. O progresso permanece.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Livros em 100% começam uma nova leitura em 0%
many-shelves-heading = Adicionar { $books } a uma estante
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } dos { $count } livros
many-shelf-add = Adicionar
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Depois das estantes: Nova estante, um campo para o nome de uma nova estante e, em seguida, Adicionar. Seta para baixo depois da última estante vai para o campo.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } dos { $count } livros. Depois das estantes: Nova estante, um campo para o nome de uma nova estante e, em seguida, Adicionar. Seta para baixo depois da última estante vai para o campo.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Adicionado à estante { $shelf }: { $books }
many-cancel = Cancelar

### The alert of "Remove…".

many-remove-title = Remover { $books } de { $library }?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = sua biblioteca
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = As cópias no seu { $kind } permanecem.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Após a remoção, o aviso oferece Desfazer por alguns segundos. Depois disso, não é possível recuperá-⁠los. Os dados deles saem do disco quando você libera o espaço da biblioteca.
many-remove-button = Remover { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] { $count } livro removido
    [many] { $shown } de livros removidos
   *[other] { $shown } livros removidos
}.

### The sheet "Edit details of many books".

many-title = Editar detalhes de { $books }
# The books after the first covers: "and 7 more".
many-more = e mais { $count }
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } e { $others ->
    [one] { $others } outro autor
    [many] { $others } de outros autores
   *[other] { $others } outros autores
}
# The status while the app reads the details.
many-reading = Lendo os detalhes
many-authors = Autores
many-genres = Gêneros
many-tags = Etiquetas
many-series = Série
many-number = Número na série
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Numerar em ordem
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = a partir de
many-publisher = Editora
many-published = Publicação
many-language = Idioma
many-section = Seção na biblioteca 3D
# The modes of a list field.
many-mode-replace = Substituir por
many-mode-add = Adicionar
many-mode-remove = Remover
# The placeholders of the fields.
many-mixed = Valores mistos
many-add-author = Adicionar autor
many-add-genre = Adicionar gênero
many-add-tag = Adicionar etiqueta
many-not-set = Não definido
many-automatic = Automática
# The second line of Automatic in the section menu.
many-automatic-line = Pelos gêneros e etiquetas
# The line under a changed field: "Was Mixed values · Undo".
many-was = Antes
many-undo = Desfazer
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Cada livro mantém seus outros autores.
    [genres] Cada livro mantém seus outros gêneros.
   *[tags] Cada livro mantém suas outras etiquetas.
}
many-was-remove = Este valor sai de cada livro que o tem.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } a { $last }, na ordem da biblioteca: { $order }
many-changes = { $count ->
    [0] Nenhuma alteração.
    [one] { $count } alteração.
    [many] { $count } de alterações.
   *[other] { $count } alterações.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] { $count } destes livros está no seu { $kind }. Ele mantém os detalhes antigos até você enviá-⁠lo novamente.
    [many] { $count } destes livros estão no seu { $kind }. Eles mantêm os detalhes antigos até você enviá-⁠los novamente.
   *[other] { $count } destes livros estão no seu { $kind }. Eles mantêm os detalhes antigos até você enviá-⁠los novamente.
}
many-save = Salvar { $books }
# The status while the app saves.
many-saving = Salvando os detalhes
many-nothing-changed = Nada foi alterado.
many-saved = { $count ->
    [one] { $count } livro salvo
    [many] { $shown } de livros salvos
   *[other] { $shown } livros salvos
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] Descartar { $count } alteração?
    [many] Descartar { $count } de alterações?
   *[other] Descartar { $count } alterações?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] volta ao que era.
    [many] voltam ao que eram.
   *[other] voltam ao que eram.
}
many-keep-editing = Continuar editando
many-discard = Descartar alterações

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, valores mistos
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Primeiro número (1 se você o deixar vazio)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Desfazer a alteração do campo { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
