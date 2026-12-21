## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Status
smart-field-pages = Páginas
smart-field-language = Idioma
smart-field-author = Autor
smart-field-genre = Gênero
smart-field-rating = Avaliação
smart-field-last-read = Última leitura
smart-field-date-added = Data de inclusão
smart-field-tag = Etiqueta
smart-field-shelf = Estante
smart-field-series = Série
smart-field-format = Formato
# The conditions follow the field: "Rating is over 3".
smart-condition-is = é
smart-condition-is-not = não é
smart-condition-contains = contém
smart-condition-is-under = é menor que
smart-condition-is-over = é maior que
smart-condition-in-last-days = nos últimos
smart-condition-not-in-last-days = fora dos últimos
smart-condition-not-rated = não definida
smart-condition-never = nunca

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nova estante inteligente
smart-title-edit = Editar estante inteligente
# The line under the title.
smart-sheet-line = Os livros entram e saem desta estante sozinhos.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Editar estante
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Você colocou os livros nesta estante manualmente.
smart-name = Nome
smart-name-placeholder = Nomear esta estante
smart-name-taken = Já existe uma estante com este nome. Escolha outro nome.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Livros que correspondem a
smart-matching-after = destas regras
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = { $matching ->
    [all] Livros que correspondem a todas estas regras
    [any] Livros que correspondem a qualquer uma destas regras
   *[other] Livros que correspondem a { $matching } destas regras
}
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Regra { $number }, campo: { $value }
smart-rule-condition-spoken = Regra { $number }, condição: { $value }
smart-rule-value-spoken = Regra { $number }, valor: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Abre um menu com as opções
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Regra { $number }, valor
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Remover a regra { $number }
smart-add-rule = Adicionar uma regra
# A rule that this version cannot read.
smart-rule-unknown = Uma versão mais recente do { -brand-name } criou esta regra. Ela não corresponde a nenhum livro aqui.
# The menu of the values of a rule without a value.
smart-value-none = Nenhum ainda
# The status "none" in the values of a Status rule.
smart-no-status = Sem status
# The placeholders of the value of a rule.
smart-placeholder-days = Número
smart-placeholder-pages = Número de páginas
smart-placeholder-status = Escolher um status
smart-placeholder-language = Escolher um idioma
smart-placeholder-genre = Escolher um gênero
smart-placeholder-rating = Escolher uma avaliação
smart-placeholder-shelf = Escolher uma estante
smart-placeholder-format = Escolher um formato
smart-placeholder-author = Nome
smart-placeholder-tag = Etiqueta
smart-placeholder-series = Série
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } estrela
    [many] { $stars } estrelas
   *[other] { $stars } estrelas
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [one] { $stars } estrela
    [many] { $stars } estrelas
   *[other] { $stars } estrelas
}
smart-save = Salvar
smart-create = Criar estante
smart-cancel = Cancelar
smart-delete = Excluir estante…

### The panel of the books that match.

smart-panel-no-rules = Nenhuma regra ainda
smart-panel-no-rules-line = Adicione uma regra para ver quais livros correspondem.
smart-panel-none-complete = Nenhuma regra está completa ainda
smart-panel-none-complete-line = Conclua uma regra para ver quais livros correspondem.
smart-panel-counting = Contando…
smart-panel-failed = Não é possível contar os livros agora.
smart-panel-failed-line = Tente novamente em instantes.
smart-panel-no-match = Nenhum livro corresponde
smart-panel-match = { $count ->
    [one] { $shown } livro corresponde
    [many] { $shown } de livros correspondem
   *[other] { $shown } livros correspondem
}
smart-panel-not-complete = { $count ->
    [one] { $count } regra não está completa. Ela ainda não conta.
    [many] { $count } de regras não estão completas. Elas ainda não contam.
   *[other] { $count } regras não estão completas. Elas ainda não contam.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Conclua a leitura de um deles e ele sai desta estante.
# Why no book matches.
smart-no-match = Um livro entra nesta estante assim que corresponder.
smart-no-match-unknown = { $system ->
    [mac] Esta estante requer todas as regras, e este Mac não consegue ler uma delas. Atualize o { -brand-name } ou altere a regra.
   *[other] Esta estante requer todas as regras, e este computador não consegue ler uma delas. Atualize o { -brand-name } ou altere a regra.
}

### The alert of "Delete shelf…".

smart-delete-title = Excluir “{ $name }”?
smart-delete-message = { $count ->
    [0] Seus livros continuam na sua biblioteca.
    [one] O livro continua na sua biblioteca.
    [many] Os { $shown } de livros continuam na sua biblioteca.
   *[other] Os { $shown } livros continuam na sua biblioteca.
} { $system ->
    [mac] Apenas esta estante é excluída, em todos os Macs.
   *[other] Apenas esta estante é excluída, em todos os computadores.
} Não é possível desfazer esta ação.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] Seus livros continuam na sua biblioteca e saem desta estante
    [one] O livro continua na sua biblioteca e sai desta estante
    [many] Os { $shown } de livros continuam na sua biblioteca e saem desta estante
   *[other] Os { $shown } livros continuam na sua biblioteca e saem desta estante
}, { $system ->
    [mac] em todos os Macs
   *[other] em todos os computadores
}. Não é possível desfazer esta ação.
smart-delete-confirm = Excluir estante
