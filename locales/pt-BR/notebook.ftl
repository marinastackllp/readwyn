notebook-format-markdown = Markdown
notebook-format-plain-text = Texto simples
notebook-export-file = { $title } - Destaques.{ $extension }
notebook-untitled = Sem título
notebook-word-in-book = , em { $title }

notebook-title = Caderno
notebook-tab-highlights = Destaques
notebook-tab-words = Minhas palavras
notebook-search-highlights = Pesquisar destaques e notas
notebook-search-words = Pesquisar minhas palavras
notebook-export = Exportar
notebook-exported = Exportado.
notebook-exported-file = “{ $file }” exportado.
notebook-show-in-folder = { $system ->
    [mac] Mostrar no Finder
    [windows] Mostrar no Explorador de Arquivos
   *[other] Mostrar na pasta
}
notebook-exported-spoken = Arquivo “{ $file }” salvo em { $folder }.
notebook-export-chooser-opens = Abrindo o seletor de arquivos em { $folder }…
notebook-could-not-save = O arquivo não foi salvo. Escolha outra pasta e tente novamente.
notebook-copy-all-highlights = Copiar tudo
notebook-open-book = Abrir livro
notebook-opening-book = Abrindo o livro
notebook-not-offline = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.

notebook-book-line = { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
}
notebook-book-line-with-notes = { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
} · { $notes ->
    [one] { $notes } nota
    [many] { $notes } de notas
   *[other] { $notes } notas
}
notebook-chip-all = Todos { $count }
notebook-source-this-mac = { $system ->
    [mac] este Mac
   *[other] este computador
}
notebook-from-a-kobo = um { $maker }
notebook-unplaced = { $system ->
    [mac] Origem destes destaques: { $from }. A cópia neste Mac é outra edição e não tem o texto deles, por isso eles não têm página nem contexto. Eles continuam no Caderno e no dispositivo.
   *[other] Origem destes destaques: { $from }. A cópia neste computador é outra edição e não tem o texto deles, por isso eles não têm página nem contexto. Eles continuam no Caderno e no dispositivo.
}
notebook-unplaced-tolino = Estes destaques vieram de um Tolino. O arquivo notes.txt não informa a posição no livro, e o texto marcado deles não aparece exatamente uma vez no livro, por isso eles não têm página nem contexto. Eles continuam no Caderno.
notebook-matches = { $count ->
    [one] { $count } resultado
    [many] { $count } de resultados
   *[other] { $count } resultados
}
notebook-no-hits = Nenhum destaque ou nota contém “{ $query }”.
notebook-no-highlights-yet = Nenhum destaque ainda. Destaque no leitor ou sincronize um dispositivo.
notebook-loading = Carregando…
notebook-highlights-not-loaded = Não foi possível carregar os destaques
notebook-try-again = Tentar novamente
notebook-highlight-spoken = Destaque { $colour }
notebook-highlight-spoken-page = Destaque { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
notebook-page-spoken = página { $page }
notebook-page-estimated-spoken = cerca da página { $page }
notebook-percent-spoken = em cerca de { $percent }%
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = As teclas de seta para cima e para baixo vão de um destaque a outro, e Return vai para as ações dele.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Exportar { $count } destaque
    [many] Exportar { $count } de destaques
   *[other] Exportar { $count } destaques
}
notebook-highlight-colour = Cor: { $colour }
notebook-colour-menu = Cor
notebook-book-first-row = { $highlight } Shift+Tab vai para Abrir no Caderno, Exportar e Copiar tudo.

notebook-words = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
}
notebook-all-words = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
} · todas as bibliotecas
notebook-all-books = Todos os livros
notebook-words-loading = Carregando…
notebook-words-not-loaded = Não foi possível carregar as palavras
notebook-no-words-yet = Nenhuma palavra ainda
notebook-no-words-help = Mantenha uma palavra pressionada no leitor para consultá-⁠la e, depois, salve-⁠a em Minhas palavras.
notebook-no-words-help-sync = Mantenha uma palavra pressionada no leitor para consultá-⁠la e, depois, salve-⁠a em Minhas palavras. As palavras salvas em um Kobo ou um Kindle chegam com uma sincronização: revise Dispositivo → { -brand-name } na tela Sincronização.
notebook-go-to-sync = Ir para Sincronização
notebook-no-words-hold = Nenhuma palavra contém “{ $query }”.
notebook-words-order = Mais recentes primeiro · clique em uma palavra para ver a entrada completa
notebook-copy-all-words = Copiar tudo
notebook-term-in-book = em { $title }
notebook-no-entry = { $system ->
    [mac] Nenhuma entrada nos dicionários deste Mac.
   *[other] Nenhuma entrada nos dicionários deste computador.
}
notebook-no-dictionary = Nenhum dicionário está pronto. Baixe um em Ajustes › Leitura › Consultar.
notebook-remove-words = { $count ->
    [0] Remover
    [one] Remover
    [many] Remover { $count } de palavras
   *[other] Remover { $count } palavras
}
notebook-remove-words-name = { $count ->
    [0] Remover { $word }
    [one] Remover { $word }
    [many] Remover { $count } de palavras de { $word }
   *[other] Remover { $count } palavras de { $word }
}
notebook-word-remove-keys = Tab vai para { $remove }.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Removida de Minhas palavras: { $word }.
    [many] Removidas de Minhas palavras: { $count } de palavras de { $word }.
   *[other] Removidas de Minhas palavras: { $count } palavras de { $word }.
}
notebook-not-exported = Os destaques não foram exportados. { $reason }
notebook-word-not-spoken = A palavra não foi pronunciada. { $reason }
notebook-words-not-loaded-reason = Não foi possível carregar as palavras. { $reason }
