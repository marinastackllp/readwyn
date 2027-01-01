health-match-same-file = Mesmo arquivo
health-match-same-edition = Mesma edição
health-match-same-text = Mesmo texto
health-match-other-edition = Mesmo livro, outra edição
health-group-details = Detalhes
health-group-series = Séries
health-group-names = Nomes
health-group-files = Arquivos
health-check-missing-details = Detalhes ausentes
health-check-small-cover = Capa pequena
health-check-invalid-isbn = ISBN inválido
health-check-series-gap = Lacuna em uma série
health-check-series-same-number = Mesmo número duas vezes
health-check-series-order = Ordem da série
health-check-series-in-title = Série no título
health-check-case = Uso de maiúsculas
health-check-author-spellings = Um autor, duas grafias
health-check-did-not-convert = Não convertido
health-check-partly-converted = Convertido em parte
health-check-broken-epub = EPUB danificado
health-check-drm = DRM
health-about-missing-details = Estes livros não têm valor em um campo considerado.
health-about-small-cover = A capa tem menos de 870 pixels de altura.
health-about-invalid-isbn = O ISBN tem o comprimento errado, um dígito verificador errado ou um número que nenhum livro tem.
health-about-series-gap = A biblioteca tem livros da série antes e depois de um número ausente.
health-about-series-same-number = Dois livros de uma série têm o mesmo número.
health-about-series-order = A ordem dos números da série difere da ordem das datas de publicação.
health-about-series-in-title = O livro não tem série e seu título contém informações de série.
health-about-case = Um título ou um autor está todo em maiúsculas ou todo em minúsculas.
health-about-author-spellings = Dois nomes de autor são iguais após a normalização.
health-about-did-not-convert = Um arquivo não foi convertido. Uma versão posterior do conversor tenta novamente.
health-about-converted-in-part = Um arquivo convertido em parte: o conversor deixou de fora uma parte do livro. Uma versão posterior do conversor tenta novamente.
health-about-broken-epub = O manifesto e os arquivos do EPUB não correspondem, ou um link do sumário não aponta para nada.
health-about-drm = O EPUB tem um arquivo criptografado que não é uma fonte ofuscada.
health-field-cover = Capa
health-field-description = Descrição
health-field-isbn = ISBN
health-field-publisher = Editora
health-field-published = Publicação
health-field-language = Idioma
health-field-genre = Gênero
health-field-pages = Páginas
health-missing-cover = capa
health-missing-description = descrição
health-missing-isbn = ISBN
health-missing-publisher = editora
health-missing-published = data de publicação
health-missing-language = idioma
health-missing-genre = gênero
health-missing-pages = número de páginas
health-fix-title = Título
health-fix-authors = Autor
health-fix-series = Série

health-panel-fix-case = Corrigir maiúsculas…
health-panel-use-one-name = Usar um nome…
health-panel-move-to-series = Mover para a série…
health-panel-from-the-kept-book = Do livro mantido
health-panel-from-the-other-book = Do outro livro
health-panel-kept-book-has = · o livro mantido já o tem
health-panel-comes-from-another-book = · vem de outro livro
health-panel-comes-from-other-book = · vem do outro livro

health-rules-formats = Formatos
health-rules-size = Tamanho
health-rules-added = Adicionado
health-rules-status = Status
health-rules-highlights = Destaques
health-rules-shelves = Estantes
health-rules-no-books-look-like-same = Nenhum livro parece ser o mesmo livro.
health-rules-these-books-look-like-same = Estes livros parecem ser o mesmo livro. Combine-⁠os em um só ou marque-⁠os como não duplicatas.
health-rules-nothing-to-fix = Nada a corrigir.
health-rules-nothing-found-so-far = Nada encontrado nos arquivos lidos até agora.
health-rules-marked-not-duplicates = Marcados como não duplicatas.
health-rules-hide-ignored = Ocultar ignorados
health-rules-no-taller-cover-open-library = Nenhuma capa mais alta no Open Library ou no Google Books. Este livro sai da verificação Capa pequena até que sua capa seja alterada.
health-rules-fetch-metadata = Obter detalhes
health-rules-fetch-a-cover = Obter uma capa
health-rules-edit-details = Editar detalhes
health-rules-fix-case = Corrigir maiúsculas…
health-rules-move-to-series = Mover para a série…
health-rules-fix-case-2 = Corrigir maiúsculas
health-rules-each-title-author-capitals-lower = Cada título e autor todo em maiúsculas ou todo em minúsculas passa a ter as maiúsculas e minúsculas de um título. Marque o que alterar. Nada muda até você salvar.
health-rules-use-one-name = Usar um nome
health-rules-these-are-two-spellings-one = Estas são duas grafias de um autor. Escolha o nome que todos os livros recebem.
health-rules-move-to-series-2 = Mover para a série
health-rules-series-information-moves-from-title = As informações de série passam do título para a série. Marque o que alterar. Nada muda até você salvar.
health-rules-save = Salvar
health-rules-reads = Leituras
health-rules-identifiers = Identificadores
health-rules-reading-data = Dados de leitura
health-rules-data-status = Status
health-rules-data-progress = Progresso
health-rules-data-rating = Avaliação
health-rules-data-review = Resenha
health-rules-data-bookmarks = Marcadores
health-rules-data-time-read = Tempo de leitura
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Escolha o que fazer com este arquivo.
health-rules-choose-what-do-each-these = Escolha o que fazer com cada um destes arquivos.
health-rules-done = OK
health-rules-add-to-that-book = Adicionar a esse livro
health-rules-add-as-new-book = Adicionar como novo livro
health-rules-skip = Pular

health-fetch-fetch-missing-details = Obter detalhes ausentes…
health-fetch-selection-line = Do Open Library e do Google Books
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }” está buscando capas melhores. Só uma pesquisa é feita por vez: aguarde até que ela termine.
   *[details] “{ $library }” está obtendo detalhes ausentes. Só uma pesquisa é feita por vez: aguarde até que ela termine.
}
health-fetch-replace-title = { $kind ->
    [covers] Substituir as capas que você não revisou?
   *[details] Substituir os detalhes que você não revisou?
}
health-fetch-replace-text = { $kind ->
    [covers] { $count ->
        [one] A última pesquisa encontrou { $shown } capa melhor que ainda não está na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠la.
        [many] A última pesquisa encontrou { $shown } de capas melhores que ainda não estão na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠las.
       *[other] A última pesquisa encontrou { $shown } capas melhores que ainda não estão na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠las.
    }
   *[details] { $count ->
        [one] A última pesquisa encontrou { $shown } detalhe ausente que ainda não está na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠lo.
        [many] A última pesquisa encontrou { $shown } de detalhes ausentes que ainda não estão na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠los.
       *[other] A última pesquisa encontrou { $shown } detalhes ausentes que ainda não estão na biblioteca. Se você pesquisar novamente, não poderá mais revisá-⁠los.
    }
}
health-fetch-replace-search = Pesquisar novamente
health-fetch-replace-cancel = Cancelar
health-fetch-search-details-stopped-error = A pesquisa de detalhes parou antes do fim. Inicie-a novamente.
health-fetch-starting-search-covers = Iniciando a pesquisa de capas
health-fetch-starting-search-details = Iniciando a pesquisa de detalhes
health-fetch-open-library-asks-one-request = O Open Library aceita uma solicitação por segundo, por isso a pesquisa demora um pouco. Nada muda até você revisar os detalhes.
health-fetch-nothing-changes-until-you-review = Nada muda até você revisá-⁠los.
health-fetch-none-nothing-changed = Nada foi alterado na biblioteca.
health-fetch-page-count = Número de páginas
health-fetch-genres = Gêneros
health-fetch-published-date = Data de publicação
health-fetch-no-source-knows-book = Nenhuma origem conhece este livro.
health-fetch-no-source-has-missing-fields = Nenhuma origem tem os campos ausentes.
health-fetch-save-details = Salvar detalhes

health-screen-saving = Salvando
health-screen-merging = Combinando
health-screen-fetching-a-cover = Obtendo uma capa
health-screen-adding-books = Adicionando livros
health-screen-duplicates = Duplicatas
health-screen-checks = Verificações
health-screen-library-health = Limpeza
health-screen-loading = Carregando…
health-screen-fields-that-count = Campos considerados
health-screen-ignore-for-this-book = Ignorar para este livro
health-screen-show-again = Mostrar novamente
health-screen-undo = Desfazer
health-screen-both-books-have-one-choose = · os dois livros têm um. Escolha o arquivo que será mantido.
health-screen-files = Arquivos
health-screen-the-kept-book-gets = O livro mantido recebe
health-screen-no-reading-data-other-books = Nenhum dado de leitura dos outros livros: só os arquivos deles.
health-screen-status-progress-rating-review-kept = O status, o progresso, a avaliação e a resenha do livro mantido permanecem.
health-rules-status-rating-review-kept = O status, a avaliação e a resenha do livro mantido permanecem.
health-screen-progress = Progresso
health-rules-choose-progress = O livro mantido está em { $percent }, e outro livro está mais adiantado. Escolha o progresso que será mantido.
health-rules-progress-of-a-book = Progresso: { $percent }
health-screen-compaction-frees-files-removed-book = Os arquivos do livro removido saem do disco quando você clica em Liberar espaço em Ajustes › Bibliotecas.
health-screen-cancel = Cancelar
health-screen-merge = Combinar
health-screen-nothing-to-change = Nada a alterar.
health-screen-skip-all = Pular tudo
health-screen-not-duplicates = Não são duplicatas
health-screen-merge-2 = Combinar cópias…
health-screen-keep-this-book = Manter este livro

health-fetch-saving-the-details = Salvando os detalhes
health-fetch-review-details = Revisar detalhes
health-fetch-stop = Parar
health-fetch-review-the-missing-details = Revisar os detalhes ausentes

health-rules-merged = As cópias de “{ $title }” foram combinadas.
health-rules-saved-changes = { $count ->
    [one] { $count } alteração salva.
    [many] { $count } de alterações salvas.
   *[other] { $count } alterações salvas.
}
health-rules-added-books = { $books ->
    [one] { $books } livro adicionado.
    [many] { $books } de livros adicionados.
   *[other] { $books } livros adicionados.
}
health-rules-added-files = { $files ->
    [one] { $files } arquivo adicionado ao respectivo livro.
    [many] { $files } de arquivos adicionados aos respectivos livros.
   *[other] { $files } arquivos adicionados aos respectivos livros.
}
health-rules-added-files-to = { $files ->
    [one] { $files } arquivo adicionado ao respectivo livro em { $library }.
    [many] { $files } de arquivos adicionados aos respectivos livros em { $library }.
   *[other] { $files } arquivos adicionados aos respectivos livros em { $library }.
}
health-rules-added-books-and-files = { $books ->
    [one] { $books } livro adicionado
    [many] { $books } de livros adicionados
   *[other] { $books } livros adicionados
}, { $files ->
    [one] { $files } arquivo adicionado ao respectivo livro
    [many] { $files } de arquivos adicionados aos respectivos livros
   *[other] { $files } arquivos adicionados aos respectivos livros
}.
health-rules-reading-percent = Lendo · { $percent }%
health-rules-duplicates-first = Estes livros parecem ser o mesmo livro. Combine-⁠os em um só ou marque-⁠os como não duplicatas. Os primeiros { $shown } de { $total } grupos são mostrados.
health-rules-books-no-value = { $count ->
    [one] { $shown } livro não tem valor em um campo considerado.
    [many] { $shown } de livros não têm valor em um campo considerado.
   *[other] { $shown } livros não têm valor em um campo considerado.
}
health-rules-findings = { $count ->
    [one] { $shown } resultado.
    [many] { $shown } de resultados.
   *[other] { $shown } resultados.
}
health-rules-ignored = Ignorados: { $shown }.
health-rules-show-ignored = Mostrar ignorados: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] { $shown } livro não tem capa mais alta.
    [many] { $shown } de livros não têm capa mais alta.
   *[other] { $shown } livros não têm capa mais alta.
}
health-rules-first-show = Os primeiros { $shown } são mostrados.
health-rules-save-changes = { $count ->
    [one] Salvar { $count } alteração
    [many] Salvar { $count } de alterações
   *[other] Salvar { $count } alterações
}
health-rules-merge-title = Combinar { $count } cópias
health-rules-merge-line = { $title } · { $strength }. Escolha o livro que será mantido. Ele recebe os arquivos e os dados de leitura { $others ->
    [one] do outro livro, e o outro livro é removido
    [many] dos outros livros, e os outros livros são removidos
   *[other] dos outros livros, e os outros livros são removidos
}.
health-rules-reads-count = { $count ->
    [one] { $count } leitura
    [many] { $count } de leituras
   *[other] { $count } leituras
}
health-rules-highlights-count = { $count ->
    [one] { $count } destaque ou nota
    [many] { $count } de destaques e notas
   *[other] { $count } destaques e notas
}
health-rules-file-added = { $size } · adicionado em { $date }
health-rules-review-title = { $count ->
    [one] { $count } livro parece um livro que você tem
    [many] { $count } de livros parecem livros que você tem
   *[other] { $count } livros parecem livros que você tem
}
health-rules-others-in = { $count ->
    [one] { $count } outro livro já foi adicionado. { $each }
    [many] { $count } de outros livros já foram adicionados. { $each }
   *[other] { $count } outros livros já foram adicionados. { $each }
}
health-rules-review-library = { $count ->
    [one] Este arquivo é para { $library }.
    [many] Estes arquivos são para { $library }.
   *[other] Estes arquivos são para { $library }.
}
health-rules-review-summary = { $adds } para adicionar · { $skips } para pular
health-rules-add-files = { $count ->
    [one] Adicionar { $count } arquivo
    [many] Adicionar { $count } de arquivos
   *[other] Adicionar { $count } arquivos
}
health-rules-match-format = · { $format } · parece um livro que você tem:
health-rules-match-authors = de { $authors }
health-rules-match-line = { $formats } · adicionado em { $date }
health-rules-add-note = Esse livro já tem um arquivo { $format }, então este arquivo não pode ser adicionado a ele.

health-fetch-running = Obtendo detalhes ausentes · { $done } de { $count ->
    [one] { $total } livro
    [many] { $total } de livros
   *[other] { $total } livros
}
health-fetch-found = { $fields ->
    [one] { $fields_shown } detalhe ausente encontrado
    [many] { $fields_shown } de detalhes ausentes encontrados
   *[other] { $fields_shown } detalhes ausentes encontrados
} para { $books } de { $looked ->
    [one] { $looked_shown } livro
    [many] { $looked_shown } de livros
   *[other] { $looked_shown } livros
}
health-fetch-kept-not-found = Nenhuma origem conhece { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}.
health-fetch-kept-no-values = Nenhuma origem tem os campos ausentes de { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}.
health-fetch-kept-failed = As origens não responderam sobre { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}.
health-fetch-none = { $count ->
    [one] Nenhuma origem tem os detalhes ausentes deste livro.
    [many] Nenhuma origem tem os detalhes ausentes destes { $shown } de livros.
   *[other] Nenhuma origem tem os detalhes ausentes destes { $shown } livros.
}
health-fetch-none-failed = { $count ->
    [one] As origens não responderam sobre este livro.
    [many] As origens não responderam sobre estes { $shown } de livros.
   *[other] As origens não responderam sobre estes { $shown } livros.
}
health-fetch-review-subtitle = { $fields ->
    [one] { $fields_shown } detalhe ausente
    [many] { $fields_shown } de detalhes ausentes
   *[other] { $fields_shown } detalhes ausentes
} para { $books ->
    [one] { $books_shown } livro
    [many] { $books_shown } de livros
   *[other] { $books_shown } livros
} · apenas os campos em que os livros não têm valor. Nada muda até você salvar.
health-fetch-small-cover = Menos de { $height } pixels de altura: a Limpeza a inclui em Capa pequena.
health-fetch-ticked = { $ticked } de { $count ->
    [one] { $all } detalhe marcado
    [many] { $all } de detalhes marcados
   *[other] { $all } detalhes marcados
}
health-fetch-save-count = { $count ->
    [one] Salvar { $shown } detalhe
    [many] Salvar { $shown } de detalhes
   *[other] Salvar { $shown } detalhes
}
health-fetch-saved = { $count ->
    [one] { $shown } detalhe salvo.
    [many] { $shown } de detalhes salvos.
   *[other] { $shown } detalhes salvos.
}
health-fetch-saved-left-out = { $count ->
    [one] { $saved } { $shown } detalhe não foi salvo: o campo já tem um valor.
    [many] { $saved } { $shown } de detalhes não foram salvos: os campos já têm um valor.
   *[other] { $saved } { $shown } detalhes não foram salvos: os campos já têm um valor.
}
health-fetch-covers-gone = { $count ->
    [one] Não foi possível salvar { $shown } capa. Busque-a novamente.
    [many] Não foi possível salvar { $shown } de capas. Busque-as novamente.
   *[other] Não foi possível salvar { $shown } capas. Busque-as novamente.
}
health-panel-reading-files = Lendo os arquivos da biblioteca. Restantes: { $left }.
health-panel-files-not-read = { $count ->
    [one] { $shown } arquivo ainda não foi lido. As verificações o deixam de fora até que este painel seja aberto em { $name }.
    [many] { $shown } de arquivos ainda não foram lidos. As verificações os deixam de fora até que este painel seja aberto em { $name }.
   *[other] { $shown } arquivos ainda não foram lidos. As verificações os deixam de fora até que este painel seja aberto em { $name }.
}
health-panel-files-not-read-headless = { $count ->
    [one] { $shown } arquivo ainda não foi lido. As verificações o deixam de fora.
    [many] { $shown } de arquivos ainda não foram lidos. As verificações os deixam de fora.
   *[other] { $shown } arquivos ainda não foram lidos. As verificações os deixam de fora.
}
health-panel-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
health-panel-from-book = De “{ $title }”
health-not-merged = Os livros não foram combinados. { $reason }
health-cover-not-fetched = A capa não foi obtida. { $reason }
health-fetch-not-loaded = Não foi possível carregar os detalhes encontrados. { $reason }
health-files-not-checked = Os arquivos dos livros não foram verificados. { $reason }
health-finding-not-changed = A lista não foi alterada. { $reason }
health-mark-not-changed = O { -brand-name } não conseguiu salvar se estes livros são duplicatas. { $reason }
health-not-loaded = Não foi possível carregar Limpeza. { $reason }
health-preview-not-loaded = Não foi possível carregar a prévia da alteração. { $reason }
health-search-not-started = A pesquisa não foi iniciada. { $reason }
health-fetch-details-stopped = A pesquisa de detalhes parou. { $reason }
