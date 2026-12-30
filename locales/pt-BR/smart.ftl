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
smart-condition-is = é
smart-condition-is-not = não é
smart-condition-contains = contém
smart-condition-is-under = é menor que
smart-condition-is-over = é maior que
smart-condition-in-last-days = nos últimos
smart-condition-not-in-last-days = fora dos últimos
smart-condition-not-rated = não definida
smart-condition-never = nunca

smart-title-new = Nova estante inteligente
smart-title-edit = Editar estante inteligente
smart-sheet-line = Os livros entram e saem desta estante sozinhos.
smart-title-shelf = Editar estante
smart-sheet-line-hand = Você colocou os livros nesta estante manualmente.
smart-name = Nome
smart-name-placeholder = Nomear esta estante
smart-name-taken = Já existe uma estante com este nome. Escolha outro nome.
smart-matching-before = Livros que correspondem a
smart-matching-after = regras
smart-match-all = todas estas
smart-match-any = qualquer uma destas
smart-matching-spoken = { $matching ->
    [all] Livros que correspondem a todas estas regras
    [any] Livros que correspondem a qualquer uma destas regras
   *[other] Livros que correspondem a { $matching } destas regras
}
smart-rule-field-spoken = Regra { $number }, campo: { $value }
smart-rule-condition-spoken = Regra { $number }, condição: { $value }
smart-rule-value-spoken = Regra { $number }, valor: { $value }
smart-choice-description = Abre um menu com as opções
smart-rule-value-field-spoken = Regra { $number }, valor
smart-remove-rule-spoken = Remover a regra { $number }
smart-add-rule = Adicionar uma regra
smart-rule-unknown = Uma versão mais recente do { -brand-name } criou esta regra. Ela não corresponde a nenhum livro aqui.
smart-rule-days-unit = { $count ->
    [one] dia
    [many] dias
   *[other] dias
}
smart-value-none = Nenhum ainda
smart-no-status = Sem status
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
smart-rating-stars = { $count ->
    [one] { $stars } estrela
    [many] { $stars } estrelas
   *[other] { $stars } estrelas
}
smart-rating-stars-half = { $whole ->
    [one] { $stars } estrela
    [many] { $stars } estrelas
   *[other] { $stars } estrelas
}
smart-save = Salvar
smart-create = Criar estante
smart-cancel = Cancelar
smart-delete = Excluir estante…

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
smart-panel-finishing-leaves = Conclua a leitura de um deles e ele sai desta estante.
smart-no-match = Um livro entra nesta estante assim que corresponder.
smart-no-match-unknown = { $system ->
    [mac] Esta estante requer todas as regras, e este Mac não consegue ler uma delas. Atualize o { -brand-name } ou altere a regra.
   *[other] Esta estante requer todas as regras, e este computador não consegue ler uma delas. Atualize o { -brand-name } ou altere a regra.
}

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
smart-not-saved = A estante não foi salva. { $reason }
smart-not-deleted = A estante não foi excluída. { $reason }
