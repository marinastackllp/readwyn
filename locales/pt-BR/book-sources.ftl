book-sources-back = Voltar à biblioteca
book-sources-about = Livros clássicos em edições feitas pelo Readwyn. { $free }
book-sources-free = Os livros são gratuitos.
book-sources-count = { $count ->
    [one] { $shown } livro · { $size }
    [many] { $shown } de livros · { $size }
   *[other] { $shown } livros · { $size }
}
book-sources-count-owned = { $line } · { $owned } em { $library }
book-sources-count-genre = { $count ->
    [one] { $shown } de { $all } livro · { $size }
    [many] { $shown } de { $all } de livros · { $size }
   *[other] { $shown } de { $all } livros · { $size }
}
book-sources-genre = Gênero: { $genre }
book-sources-genre-all = Todos
book-sources-genre-menu-spoken = Gênero
book-sources-download-all = Baixar tudo…
book-sources-download-genre = { $count ->
    [one] Baixar { $shown } livro…
    [many] Baixar { $shown } de livros…
   *[other] Baixar { $shown } livros…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } de { $all } livro
    [many] { $shown } de { $all } de livros
   *[other] { $shown } de { $all } livros
}
book-sources-books-spoken = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
book-sources-loading = Carregando…
book-sources-cancelled = Download cancelado

book-sources-download = Baixar
book-sources-read = Ler
book-sources-try-again = Tentar novamente
book-sources-skip = Não baixar
book-sources-stop = Parar
book-sources-continue = Continuar
book-sources-open = Abrir
book-sources-select = Selecionar
book-sources-deselect = Desmarcar
book-sources-not-downloaded = Não baixado
book-sources-in-library = Em { $library }
book-sources-download-spoken = Baixar { $title }
book-sources-download-size-spoken = Baixar { $title }, { $size }
book-sources-read-spoken = Ler { $title }
book-sources-try-again-spoken = Tentar baixar { $title } novamente
book-sources-skip-spoken = Não baixar { $title }
book-sources-stop-spoken = Parar o download
book-sources-continue-spoken = Continuar o download
book-sources-menu-spoken = Mais ações para { $title }
book-sources-owned-state = em { $library }
book-sources-waits-state = na fila
book-sources-downloading-state = baixando
book-sources-failed-state = não baixado

book-sources-selected = { $count ->
    [one] { $shown } livro selecionado
    [many] { $shown } de livros selecionados
   *[other] { $shown } livros selecionados
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, em { $library }
    [many] { $selected }, todos em { $library }
   *[other] { $selected }, todos em { $library }
}
book-sources-selected-nothing = { $selected }, nada mais a baixar
book-sources-download-size = Baixar · { $size }
book-sources-download-some = { $count ->
    [one] Baixar { $shown } livro · { $size }
    [many] Baixar { $shown } de livros · { $size }
   *[other] Baixar { $shown } livros · { $size }
}

book-sources-ask-title = { $count ->
    [one] Baixar { $shown } livro?
    [many] Baixar { $shown } de livros?
   *[other] Baixar { $shown } livros?
}
book-sources-ask-size = { $count ->
    [one] O download é de { $size }. O livro é adicionado a { $library } assim que chegar.
    [many] O download é de { $size }. Cada livro é adicionado a { $library } assim que chegar.
   *[other] O download é de { $size }. Cada livro é adicionado a { $library } assim que chegar.
}
book-sources-ask-owned = { $count ->
    [one] O livro que você já tem continua como está.
    [many] Os { $shown } de livros que você já tem continuam como estão.
   *[other] Os { $shown } livros que você já tem continuam como estão.
}
book-sources-ask-download = { $count ->
    [one] Baixar { $shown } livro
    [many] Baixar { $shown } de livros
   *[other] Baixar { $shown } livros
}
book-sources-ask-cancel = Cancelar

book-sources-empty = Nenhum livro ainda
book-sources-empty-line = Os primeiros livros chegarão em breve.
book-sources-offline = Sem conexão
book-sources-offline-line = Esta é a lista de { $date }. Para baixar um livro, conecte-se à internet.
book-sources-offline-line-no-date = Esta é a última lista recebida. Para baixar um livro, conecte-se à internet.
book-sources-old-list = Não é possível carregar a nova lista
book-sources-old-list-line = Esta é a lista de { $date }. Tente novamente mais tarde.
book-sources-old-list-line-no-date = Esta é a última lista recebida. Tente novamente mais tarde.
book-sources-no-list = Não é possível carregar os livros
book-sources-no-list-offline = Verifique a conexão com a internet.
book-sources-no-list-line = O servidor não forneceu a lista. Tente novamente mais tarde.
book-sources-list-try-again = Tentar novamente

book-sources-translators = Tradução de { $names }
book-sources-words = { $count ->
    [one] { $shown } palavra
    [many] { $shown } de palavras
   *[other] { $shown } palavras
}
book-sources-year-bc = { $year } a.C.
book-sources-genres = Gêneros
book-sources-more = Mais
book-sources-less = Menos

book-sources-running = { $count ->
    [one] Baixando o livro { $place } de { $shown }
    [many] Baixando o livro { $place } de { $shown }
   *[other] Baixando o livro { $place } de { $shown }
}
book-sources-running-to = { $count ->
    [one] Baixando o livro { $place } de { $shown } para { $library }
    [many] Baixando o livro { $place } de { $shown } para { $library }
   *[other] Baixando o livro { $place } de { $shown } para { $library }
}
book-sources-running-one = Baixando { $title }
book-sources-running-now = · agora: { $title }
book-sources-bytes = { $done } de { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = tempo restante: cerca de { $minutes } min
book-sources-left-hours = tempo restante: cerca de { $hours } h
book-sources-left-alone-minutes = Tempo restante: cerca de { $minutes } min
book-sources-left-alone-hours = Tempo restante: cerca de { $hours } h
book-sources-bytes-failed = { $count ->
    [one] { $shown } não baixado · { $line }
    [many] { $shown } não baixados · { $line }
   *[other] { $shown } não baixados · { $line }
}

book-sources-stopped = O download parou
book-sources-stopped-disk-full = O download parou: o disco está cheio.
book-sources-stopped-disk-error = O download parou: o Readwyn não consegue gravar no disco.
book-sources-stopped-library = O download parou: não é possível contatar { $computer }.
book-sources-stopped-library-here = O download parou: não é possível abrir { $library }.
book-sources-stopped-network = O download parou: a conexão foi perdida.
book-sources-stopped-library-full = O download parou: { $computer } está quase sem espaço.
book-sources-stopped-access = O download parou: você precisa de acesso de Administrador a { $computer } para adicionar livros.
book-sources-stopped-gone = O download parou: { $library } não existe mais.
book-sources-reason-disk-full = O disco está cheio.
book-sources-reason-disk-error = O Readwyn não consegue gravar no disco.
book-sources-reason-library = Não é possível contatar { $computer }.
book-sources-reason-library-here = Não é possível abrir { $library }.
book-sources-reason-network = A conexão foi perdida.
book-sources-reason-library-full = { $computer } está quase sem espaço.
book-sources-reason-access = Você precisa de acesso de Administrador a { $computer } para adicionar livros.
book-sources-reason-gone = { $library } não existe mais.
book-sources-step-space = Libere espaço no disco.
book-sources-step-space-there = Libere espaço lá.
book-sources-arrived = { $count ->
    [one] { $library } tem { $added } de { $shown } livro.
    [many] { $library } tem { $added } dos { $shown } de livros.
   *[other] { $library } tem { $added } dos { $shown } livros.
}
book-sources-arrived-somewhere = { $count ->
    [one] Livro baixado: { $added } de { $shown }.
    [many] Livros baixados: { $added } de { $shown }.
   *[other] Livros baixados: { $added } de { $shown }.
}
book-sources-arrived-one = { $title } ainda não está em { $library }.
book-sources-wait = { $count ->
    [one] { $shown } livro na fila.
    [many] { $shown } de livros na fila.
   *[other] { $shown } livros na fila.
}
book-sources-wait-for = { $count ->
    [one] { $shown } livro na fila para { $library }.
    [many] { $shown } de livros na fila para { $library }.
   *[other] { $shown } livros na fila para { $library }.
}
book-sources-lost = { $count ->
    [one] { $shown } livro não foi baixado.
    [many] { $shown } de livros não foram baixados.
   *[other] { $shown } livros não foram baixados.
}
book-sources-cancel = Cancelar download

book-sources-failed = { $count ->
    [one] Livro não baixado: { $failed } de { $shown }
    [many] Livros não baixados: { $failed } de { $shown }
   *[other] Livros não baixados: { $failed } de { $shown }
}
book-sources-failed-all = { $count ->
    [one] O livro não foi baixado
    [many] Nenhum dos { $shown } de livros foi baixado
   *[other] Nenhum dos { $shown } livros foi baixado
}
book-sources-failed-one = { $title } não foi baixado
book-sources-fault-damaged = { $title }: o arquivo chegou danificado.
book-sources-fault-missing = { $title }: o servidor não tem o arquivo.
book-sources-fault-refused = { $title }: { $library } não aceitou o arquivo.
book-sources-fault-gone = { $title }: { $library } não existe mais.
book-sources-fault-access = { $title }: você precisa de acesso de Administrador a { $computer } para adicionar livros.
book-sources-fault-alone-damaged = O arquivo chegou danificado.
book-sources-fault-alone-missing = O servidor não tem o arquivo.
book-sources-fault-alone-refused = { $library } não aceitou o arquivo.
book-sources-fault-alone-gone = { $library } não existe mais.
book-sources-fault-alone-access = Você precisa de acesso de Administrador a { $computer } para adicionar livros.
book-sources-others = { $count ->
    [one] O outro livro está em { $library }.
    [many] Os outros { $shown } de livros estão em { $library }.
   *[other] Os outros { $shown } livros estão em { $library }.
}
book-sources-others-somewhere = { $count ->
    [one] O outro livro foi baixado.
    [many] Os outros { $shown } de livros foram baixados.
   *[other] Os outros { $shown } livros foram baixados.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Tentar baixar { $shown } livro novamente
    [many] Tentar baixar { $shown } de livros novamente
   *[other] Tentar baixar { $shown } livros novamente
}

book-sources-card = Baixando livros
book-sources-card-one = Baixando um livro
book-sources-card-place = { $place } de { $count }
book-sources-card-place-to = { $place } de { $count } para { $library }
book-sources-card-opens = Abre { $source }.
book-sources-show = Mostrar
book-sources-show-spoken = Mostrar o download em { $source }
book-sources-rail-spoken = O download parou

book-sources-added = { $count ->
    [one] { $shown } livro adicionado a { $library }.
    [many] { $shown } de livros adicionados a { $library }.
   *[other] { $shown } livros adicionados a { $library }.
}
book-sources-added-failed = { $count ->
    [one] { $shown } livro não foi baixado.
    [many] { $shown } de livros não foram baixados.
   *[other] { $shown } livros não foram baixados.
}
book-sources-added-none = { $count ->
    [one] O livro não foi baixado.
    [many] Nenhum dos { $shown } de livros foi baixado.
   *[other] Nenhum dos { $shown } livros foi baixado.
}
book-sources-added-one-failed = { $title } não foi baixado.

book-sources-waits-for = { $count ->
    [one] Na fila atrás de { $shown } outro livro
    [many] Na fila atrás de outros { $shown } de livros
   *[other] Na fila atrás de outros { $shown } livros
}
book-sources-not-loaded = Não foi possível carregar a página. { $reason }
book-sources-queue-not-changed = Os downloads não foram alterados. { $reason }
book-sources-queue-not-loaded = O { -brand-name } não conseguiu verificar os downloads. { $reason }
