## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Biblioteca
library-add-books = Adicionar livros
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Mais formas de adicionar livros
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Escolher arquivos…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importar do calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importar do Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Abrir
library-loading = Carregando…
# The button of the 3D library, for a screen reader.
library-enter-3d = Entrar na biblioteca 3D
library-try-again = Tentar novamente
library-empty = Nenhum livro corresponde.
library-empty-on-device = Nenhum livro desta lista está no dispositivo.

### The toolbar, the sort, and the layout.

library-filter = Filtrar
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filtrar
    [one] Filtrar, { $count } filtro ativo
    [many] Filtrar, { $count } de filtros ativos
   *[other] Filtrar, { $count } filtros ativos
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Estantes e estantes inteligentes, gêneros, etiquetas, autores, séries, idiomas e formatos
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Ordenar: { $key }
library-sort-by = Ordenar por
library-sort-newest = Mais recentes primeiro
library-sort-oldest = Mais antigos primeiro
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Maior progresso primeiro
library-sort-least-read = Menor progresso primeiro
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Maior avaliação primeiro
library-sort-lowest = Menor avaliação primeiro
library-sort-z-a = Z a A
library-sort-a-z = A a Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Ordenados por data de inclusão, mais recentes primeiro
library-group-series = Agrupar séries
library-group-series-line = Um bloco para cada série
library-layout-grid = Grade
library-layout-list = Lista
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Status de leitura
library-tab-all = Todos
library-tab-reading = Lendo
library-tab-next-up = A seguir
library-tab-to-read = Para ler
library-tab-read = Lido
library-tab-did-not-finish = Abandonado
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } com os filtros
# The tabs of the library of another device.
library-offline-all = Todos
library-offline-only = Disponíveis offline
# The columns of the list.
library-column-title = Título
library-column-author = Autor
library-column-status = Status
library-column-progress = Progresso
library-column-rating = Avaliação
library-column-last-read = Última leitura
library-column-added = Adicionado
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = ordenada, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Visualização
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Escolhe a ordem dos livros e se os livros de uma série aparecem como um grupo

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = sem status de leitura
# The language of a book: "in Tamil".
library-book-language = em { $language }
library-book-comic = HQ
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = número { $number } na série { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, status { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = selecionado
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = posição { $index } de { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } de { $size ->
    [one] { $size } livro
    [many] { $size } de livros
   *[other] { $size } livros
} da série aqui
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, lidos: { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = disponível offline
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = somente em { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = audiolivro em criação
library-book-audiobook-ready = audiolivro pronto
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Return abre a ficha do livro
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Return abre a ficha da série
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Série { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Última leitura: { $date }
library-book-not-read = Ainda não lido
library-book-added = Adicionado: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Limpar pesquisa
library-search-books = Livros
library-search-authors = Autores
library-search-series = Séries
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ para mover · Return para abrir · Esc para fechar
   *[other] ↑ ↓ para mover · Enter para abrir · Esc para fechar
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Nenhum livro corresponde
    [one] { $count } livro corresponde
    [many] { $shown } de livros correspondem
   *[other] { $shown } livros correspondem
} a “{ $query }” em títulos, autores e séries
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · mostrar somente estes
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, na aba { $tab }. { $all ->
    [0] Na aba Todos, também nenhum livro corresponde.
    [one] { $shown } livro corresponde na aba Todos.
    [many] { $shown } de livros correspondem na aba Todos.
   *[other] { $shown } livros correspondem na aba Todos.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, resultado { $place } de { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. As teclas de seta para baixo e para cima percorrem os resultados, Return abre a ficha do livro
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. As teclas de seta para baixo e para cima percorrem os resultados, Return mostra somente estes livros
library-search-spoken-book = { $title }, livro
library-search-spoken-book-sub = { $title }, { $sub }, livro
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] série
}, { $books }

### The Filter panel.

library-filter-title = Filtros
# The count of the filters that are on: "2 on".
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
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. Mostrando { $shown } de { $total } autores. Digite para encontrar os outros.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. Mostrando { $shown } de { $total } etiquetas. Digite para encontrar as outras.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } de { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 de { $count }, as teclas de seta para a esquerda e para a direita levam aos demais
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 de { $count }, as teclas de seta para cima e para baixo levam aos demais
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = { $kind ->
    [shelf] As estantes marcadas
    [tag] As etiquetas marcadas
   *[author] Os autores marcados
} vêm primeiro
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = estante inteligente
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 escolhida
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Nenhuma escolhida
library-filter-any-series = Qualquer série
library-show-all-shelves = Mostrar todas as { $count } estantes
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Editar a estante inteligente { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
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
# The button that shows every genre: "All 14".
library-all-genres = Todos os { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Somente livros em { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Em { $name }
library-on-the-device = No dispositivo
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Enviar para o { $maker }
library-send-to-device = Enviar para o dispositivo
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Enviar
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Estante: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Série: { $value }
library-chip-language = Idioma: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Gênero: { $value }
library-chip-tag = Etiqueta: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Mostrando { $shown } de { $books }:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = aba { $tab }
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Remove este filtro

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } de { $size }
library-with-read = { $count } · lidos: { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } de { $size } livros aqui
library-series-page-here = { $books } aqui
library-series-start = Começar { $title }
library-series-continue = Continuar { $title }
library-series-read-again = Ler { $title } novamente
# The books of a series that the library does not have.
library-series-gap-book = Livro { $number }
library-series-gap-books = Livros { $from } a { $to }

### The welcome screen.

library-welcome = Boas-vindas ao { -brand-name }
library-welcome-lead = Seus livros, seus destaques e seu e-⁠reader em um só lugar. Comece com os livros que você já tem.
library-welcome-add = Adicionar livros
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = Arquivos EPUB, MOBI, AZW3, PDF e OEB, e HQs CBZ, CB7 e CBT. Os formatos mais antigos ganham uma cópia EPUB 3 para leitura.
library-welcome-choose = Escolher arquivos…
library-welcome-import = Importar do calibre
library-welcome-import-line = Mantém capas, séries, etiquetas, avaliações, resenhas, estantes do Goodreads e seus dados do Kobo. Uma única vez, e o calibre continua como está.
library-welcome-remote = Usar as bibliotecas de outro dispositivo
library-welcome-remote-line = { $system ->
    [mac] Seus livros ficam em outro dispositivo; leia-⁠os também neste Mac.
   *[other] Seus livros ficam em outro dispositivo; leia-⁠os também neste computador.
}
library-welcome-drop = Ou solte arquivos de livros em qualquer lugar desta janela.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Nenhum livro encontrado
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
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
# The button that starts the import from calibre, without a count. A verb.
library-import = Importar
# The same button with the count: "Import 1,204 books".
library-import-books = Importar { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } de { $total }
library-import-headline = Importando { $done } de { $total } { $count ->
    [one] livro
    [many] de livros
   *[other] livros
}
# The book that the import copies now.
library-import-now = agora: { $title }
library-import-now-copying = agora: { $title }, copiando
library-import-now-converting = agora: { $title }, convertendo o { $format } para EPUB 3
library-import-note = Os livros aparecem abaixo à medida que chegam. Você pode ler e sincronizar enquanto a importação continua.
library-stop-import = Parar importação
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Tempo restante: menos de um minuto
library-left-about = Tempo restante: cerca de { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · tempo restante: { $time }
library-stack-left-short = { $progress } · tempo restante: menos de um minuto
# The line of the switcher of the libraries during an import.
library-importing = Importando · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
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
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] Mais { $count } livro teve problemas.
    [many] Mais { $count } de livros tiveram problemas.
   *[other] Mais { $count } livros tiveram problemas.
}
library-compact-stopped = A liberação de espaço foi interrompida. Nada foi alterado.
library-compacted = Espaço de { $library } liberado.
library-covers-stopped = A pesquisa de capas foi interrompida.
library-covers-ended = A pesquisa de capas terminou.
library-details-stopped = A pesquisa de detalhes foi interrompida.
library-details-ended = A pesquisa de detalhes terminou.

### The library of another device and the status card.

library-unreachable = Não é possível contatar { $name }.
library-unreachable-text = Os livros disponíveis offline ainda podem ser abertos. Seu progresso e seus destaques serão enviados para { $name } quando a conexão voltar. O { -brand-name } tenta novamente a cada 30 segundos.
# The Sync button while the other device cannot be reached.
library-sync-needs = A sincronização requer { $name }
library-sending-to = Enviando para { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } de { $count ->
    [one] { $count } alteração
    [many] { $shown } de alterações
   *[other] { $shown } alterações
} offline
# The levels are names of server-level-*.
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
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } offline
