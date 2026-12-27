library-title = Biblioteca
library-add-books = Adicionar livros
library-add-books-more = Mais formas de adicionar livros
library-add-choose-files = Escolher arquivos…
library-add-import-calibre = Importar do calibre…
library-add-import-goodreads = Importar do Goodreads…
library-browse-source = Explorar { $source }
library-menu-open = Abrir
library-loading = Carregando…
library-enter-3d = Entrar na biblioteca 3D
library-try-again = Tentar novamente
library-empty = Nenhum livro corresponde.
library-empty-on-device = Nenhum livro desta lista está no dispositivo.

library-filter = Filtrar
library-filter-spoken = { $count ->
    [0] Filtrar
    [one] Filtrar, { $count } filtro ativo
    [many] Filtrar, { $count } de filtros ativos
   *[other] Filtrar, { $count } filtros ativos
}
library-filter-description = Estantes e estantes inteligentes, gêneros, etiquetas, autores, séries, idiomas e formatos
library-sort-button = Ordenar: { $key }
library-sort-by = Ordenar por
library-sort-newest = Mais recentes primeiro
library-sort-oldest = Mais antigos primeiro
library-sort-most-read = Maior progresso primeiro
library-sort-least-read = Menor progresso primeiro
library-sort-highest = Maior avaliação primeiro
library-sort-lowest = Menor avaliação primeiro
library-sort-z-a = Z a A
library-sort-a-z = A a Z
library-sorted-default = Ordenados por data de inclusão, mais recentes primeiro
library-group-series = Agrupar séries
library-group-series-line = Um bloco para cada série
library-layout-grid = Grade
library-layout-list = Lista
library-status-tabs = Status de leitura
library-tab-all = Todos
library-tab-reading = Lendo
library-tab-next-up = A seguir
library-tab-to-read = Para ler
library-tab-read = Lido
library-tab-did-not-finish = Abandonado
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } com os filtros
library-offline-all = Todos
library-offline-only = Disponíveis offline
library-column-title = Título
library-column-author = Autor
library-column-status = Status
library-column-progress = Progresso
library-column-rating = Avaliação
library-column-last-read = Última leitura
library-column-added = Adicionado
library-column-sorted = ordenada, { $order }
library-layout-tabs = Visualização
library-sort-description = Escolhe a ordem dos livros e se os livros de uma série aparecem como um grupo

library-book-no-status = sem status de leitura
library-book-language = em { $language }
library-book-comic = HQ
library-book-series = número { $number } na série { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, status { $status }
library-book-selected = selecionado
library-book-place = posição { $index } de { $count }
library-book-series-group = { $books } de { $size ->
    [one] { $size } livro
    [many] { $size } de livros
   *[other] { $size } livros
} da série aqui
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, lidos: { $read }
library-book-kept = disponível offline
library-book-only-on = somente em { $device }
library-book-audiobook-making = audiolivro em criação
library-book-audiobook-ready = audiolivro pronto
library-book-opens-page = Return abre a ficha do livro
library-series-opens-page = Return abre a ficha da série
library-series-item = Série { $series }
library-book-last-read = Última leitura: { $date }
library-book-not-read = Ainda não lido
library-book-no-last-read = Última leitura: sem data
library-book-added = Adicionado: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Limpar pesquisa
library-search-books = Livros
library-search-authors = Autores
library-search-series = Séries
library-search-hint = { $system ->
    [mac] ↑ ↓ para mover · Return para abrir · Esc para fechar
   *[other] ↑ ↓ para mover · Enter para abrir · Esc para fechar
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = { $count ->
    [0] Nenhum livro corresponde
    [one] { $count } livro corresponde
    [many] { $shown } de livros correspondem
   *[other] { $shown } livros correspondem
} a “{ $query }” em títulos, autores e séries
library-search-name-line = { $books } · mostrar somente estes
library-search-spoken = { $words }, resultado { $place } de { $count }
library-search-spoken-keys-book = { $result }. As teclas de seta para baixo e para cima percorrem os resultados, Return abre a ficha do livro
library-search-spoken-keys-name = { $result }. As teclas de seta para baixo e para cima percorrem os resultados, Return mostra somente estes livros
library-search-spoken-book = { $title }, livro
library-search-spoken-book-sub = { $title }, { $sub }, livro
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] série
}, { $books }

library-filter-title = Filtros
library-filters-on = Ativos: { $count }
library-clear-all = Limpar tudo
library-new-smart-shelf = Nova estante inteligente
library-filter-shelf = Estante
library-filter-genre = Gênero
library-filter-tag = Etiqueta
library-filter-author = Autor
library-filter-series = Série
library-filter-language = Idioma
library-filter-format = Formato
library-filter-no-tag = Nenhuma etiqueta tem este nome.
library-filter-no-author = Nenhum autor tem este nome.
library-filter-find-author-cut = { $find }. Mostrando { $shown } de { $total } autores. Digite para encontrar os outros.
library-filter-find-tag-cut = { $find }. Mostrando { $shown } de { $total } etiquetas. Digite para encontrar as outras.
library-filter-chip-place = { $index } de { $count }
library-filter-chip-first = 1 de { $count }, as teclas de seta para a esquerda e para a direita levam aos demais
library-filter-check-first = 1 de { $count }, as teclas de seta para cima e para baixo levam aos demais
library-filter-checked-first = { $kind ->
    [shelf] As estantes marcadas
    [tag] As etiquetas marcadas
   *[author] Os autores marcados
} vêm primeiro
library-filter-smart-shelf = estante inteligente
library-filter-one-chosen = 1 escolhida
library-filter-none-chosen = Nenhuma escolhida
library-filter-any-series = Qualquer série
library-show-all-shelves = Mostrar todas as { $count } estantes
library-edit-smart-shelf = Editar a estante inteligente { $name }
library-filter-more-tags = { $count ->
    [one] { $shown } de { $total } etiqueta · digite para encontrar mais
    [many] { $shown } de { $total } de etiquetas · digite para encontrar mais
   *[other] { $shown } de { $total } etiquetas · digite para encontrar mais
}
library-filter-more-authors = { $count ->
    [one] { $shown } de { $total } autor · digite para encontrar mais
    [many] { $shown } de { $total } de autores · digite para encontrar mais
   *[other] { $shown } de { $total } autores · digite para encontrar mais
}
library-all-genres = Todos os { $count }
library-only-on-device = Somente livros em { $name }
library-on-device = Em { $name }
library-on-the-device = No dispositivo
library-send-to = Enviar para o { $maker }
library-send-to-device = Enviar para o dispositivo
library-send-short = Enviar
library-chip-shelf = Estante: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Série: { $value }
library-chip-language = Idioma: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Gênero: { $value }
library-chip-tag = Etiqueta: { $value }
library-showing = Mostrando { $shown } de { $books }:
library-showing-spoken = { $line } { $filters }
library-showing-tab = aba { $tab }
library-filter-chip-description = Remove este filtro

library-series-of = { $books } de { $size }
library-with-read = { $count } · lidos: { $read }
library-series-page-of = { $books } de { $size } livros aqui
library-series-page-here = { $books } aqui
library-series-start = Começar { $title }
library-series-continue = Continuar { $title }
library-series-read-again = Ler { $title } novamente
library-series-gap-book = Livro { $number }
library-series-gap-books = Livros { $from } a { $to }

library-welcome = Boas-vindas ao { -brand-name }
library-welcome-lead = Seus livros, seus destaques e seu e-⁠reader em um só lugar. Comece com os livros que você já tem.
library-welcome-add = Adicionar livros
library-welcome-add-line = Arquivos EPUB, MOBI, AZW3, PDF e OEB, e HQs CBZ, CB7 e CBT. Os formatos mais antigos ganham uma cópia EPUB 3 para leitura.
library-welcome-choose = Escolher arquivos…
library-welcome-import = Importar do calibre
library-welcome-import-line = Mantém capas, séries, etiquetas, avaliações, resenhas, estantes do Goodreads e seus dados do Kobo. Uma única vez, e o calibre continua como está.
library-welcome-remote = Usar as bibliotecas de outro computador
library-welcome-remote-line = { $system ->
    [mac] Seus livros ficam em outro computador; leia-⁠os também neste Mac.
   *[other] Seus livros ficam em outro computador; leia-⁠os também neste computador.
}
library-welcome-drop = Ou solte arquivos de livros em qualquer lugar desta janela.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Nenhum livro encontrado
library-scan = Resultado: { $books }, { $size }
library-estimate-short = Menos de um minuto para esta biblioteca.
library-estimate-minutes = { $minutes ->
    [one] Cerca de { $minutes } minuto para esta biblioteca.
    [many] Cerca de { $minutes } de minutos para esta biblioteca.
   *[other] Cerca de { $minutes } minutos para esta biblioteca.
}
library-estimate-hours = { $hours ->
    [one] Cerca de { $hours } hora para esta biblioteca.
    [many] Cerca de { $hours } de horas para esta biblioteca.
   *[other] Cerca de { $hours } horas para esta biblioteca.
}
library-estimate-hours-minutes = Cerca de { $hours ->
    [one] { $hours } hora
    [many] { $hours } de horas
   *[other] { $hours } horas
} e { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
} para esta biblioteca.
library-import = Importar
library-import-books = Importar { $books }
library-done-of-total = { $done } de { $total }
library-import-headline = Importando { $done } de { $total } { $count ->
    [one] livro
    [many] de livros
   *[other] livros
}
library-import-now = agora: { $title }
library-import-now-copying = agora: { $title }, copiando
library-import-now-converting = agora: { $title }, convertendo o { $format } para EPUB 3
library-import-note = Os livros aparecem abaixo à medida que chegam. Você pode ler e sincronizar enquanto a importação continua.
library-stop-import = Parar importação
library-left-short = Tempo restante: menos de um minuto
library-left-about = Tempo restante: cerca de { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
library-stack-left = { $progress } · tempo restante: { $time }
library-stack-left-short = { $progress } · tempo restante: menos de um minuto
library-importing = Importando · { $progress }
library-job-failed = { $kind ->
    [import] A importação do calibre foi interrompida.
    [compact] A liberação de espaço foi interrompida.
    [covers] A pesquisa de capas foi interrompida.
   *[details] A pesquisa de detalhes foi interrompida.
} { $reason }
library-import-stopped = Importação interrompida. Em { $library }: { $done } de { $books }.
library-imported = Importado para { $library }: { $books }.
library-import-problems = { $count ->
    [one] { $count } livro teve problemas.
    [many] { $count } de livros tiveram problemas.
   *[other] { $count } livros tiveram problemas.
}
library-import-more-warnings = { $count ->
    [one] Mais { $count } problema.
    [many] Mais { $count } de problemas.
   *[other] Mais { $count } problemas.
}
library-compact-stopped = A liberação de espaço foi interrompida. Nada foi alterado.
library-compacted = Espaço de { $library } liberado.
library-covers-stopped = A pesquisa de capas foi interrompida.
library-covers-ended = A pesquisa de capas terminou.
library-details-stopped = A pesquisa de detalhes foi interrompida.
library-details-ended = A pesquisa de detalhes terminou.

library-unreachable = Não é possível contatar { $name }.
library-unreachable-text = Os livros disponíveis offline ainda podem ser abertos. Seu progresso e seus destaques serão enviados para { $name } quando a conexão voltar. O { -brand-name } tenta novamente a cada 30 segundos.
library-connection-unread = O { -brand-name } não consegue abrir suas bibliotecas
library-connection-unread-text = { $system ->
    [mac] O { -brand-name } não muda nada até lá. Você também pode usar as bibliotecas deste Mac.
   *[other] O { -brand-name } não muda nada até lá. Você também pode usar as bibliotecas deste computador.
}
library-connection-unread-here = { $system ->
    [mac] Usar as bibliotecas deste Mac
   *[other] Usar as bibliotecas deste computador
}
library-sync-needs = A sincronização requer { $name }
library-sending-to = Enviando para { $name }
library-sending = { $sent } de { $count ->
    [one] { $count } alteração
    [many] { $shown } de alterações
   *[other] { $shown } alterações
} offline
library-access-request = Pede o nível { $level }. O nível atual é { $current }.
library-pair-request = Pede para abrir suas bibliotecas. Recebe o nível { $level }; você pode alterá-⁠lo em Ajustes.
library-libraries-on = Bibliotecas em { $name }
library-connection-to = Conexão com { $name }…
library-libraries = { $count ->
    [0] Nenhuma biblioteca ainda
    [one] { $count } biblioteca
    [many] { $shown } de bibliotecas
   *[other] { $shown } bibliotecas
}
library-offline-count = { $count } offline
