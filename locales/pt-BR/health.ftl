## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Mesmo arquivo
health-match-same-edition = Mesma edição
health-match-same-text = Mesmo texto
health-match-other-edition = Mesmo livro, outra edição
# The groups of the checks.
health-group-details = Detalhes
health-group-series = Séries
health-group-names = Nomes
health-group-files = Arquivos
# The names of the checks.
health-check-missing-details = Detalhes ausentes
health-check-small-cover = Capa pequena
health-check-invalid-isbn = ISBN inválido
health-check-series-gap = Lacuna em uma série
health-check-series-same-number = Mesmo número duas vezes
health-check-series-order = Ordem da série
health-check-series-in-title = Série no título
# The letter case: a text in capitals or in lower case.
health-check-case = Uso de maiúsculas
health-check-author-spellings = Um autor, duas grafias
health-check-did-not-convert = Não convertido
health-check-partly-converted = Convertido em parte
health-check-broken-epub = EPUB danificado
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Estes livros não têm valor em um campo considerado.
health-about-small-cover = A capa tem menos de 870 pixels de altura.
health-about-invalid-isbn = O ISBN tem o comprimento errado ou um dígito verificador errado.
health-about-series-gap = A biblioteca tem livros da série antes e depois de um número ausente.
health-about-series-same-number = Dois livros de uma série têm o mesmo número.
health-about-series-order = A ordem dos números da série difere da ordem das datas de publicação.
health-about-series-in-title = O livro não tem série e seu título contém informações de série.
health-about-case = Um título ou um autor está todo em maiúsculas ou todo em minúsculas.
health-about-author-spellings = Dois nomes de autor são iguais após a normalização.
health-about-did-not-convert = Um arquivo não foi convertido. Uma versão posterior do conversor tenta novamente.
health-about-partly-converted = Um arquivo convertido em parte: o conversor deixou de fora o texto depois de um limite. Uma versão posterior do conversor tenta novamente.
health-about-broken-epub = O manifesto e os arquivos do EPUB não correspondem, ou um link do sumário não aponta para nada.
health-about-drm = O EPUB tem um arquivo criptografado que não é uma fonte ofuscada.
# The fields that "Missing details" counts.
health-field-cover = Capa
health-field-description = Descrição
health-field-isbn = ISBN
health-field-publisher = Editora
health-field-published = Publicação
health-field-language = Idioma
health-field-genre = Gênero
health-field-pages = Páginas
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = capa
health-missing-description = descrição
health-missing-isbn = ISBN
health-missing-publisher = editora
health-missing-published = data de publicação
health-missing-language = idioma
health-missing-genre = gênero
health-missing-pages = número de páginas
# The fields that a fix changes.
health-fix-title = Título
health-fix-authors = Autor
health-fix-series = Série

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Corrigir maiúsculas…
health-panel-use-one-name = Usar um nome…
health-panel-move-to-series = Mover para a série…
health-panel-from-the-kept-book = Do livro mantido
health-panel-from-the-other-book = Do outro livro
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · o livro mantido já o tem
health-panel-comes-from-another-book = · vem de outro livro
health-panel-comes-from-other-book = · vem do outro livro

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formatos
health-rules-size = Tamanho
health-rules-added = Adicionado
health-rules-status = Status
health-rules-highlights = Destaques
health-rules-shelves = Estantes
health-rules-no-books-look-like-same = Nenhum livro parece ser o mesmo livro.
health-rules-these-books-look-like-same = Estes livros parecem ser o mesmo livro. Combine-⁠os em um só ou marque-⁠os como não duplicatas.
health-rules-nothing-to-fix = Nada a corrigir.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Nada encontrado nos arquivos lidos até agora.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Marcados como não duplicatas.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Ocultar ignorados
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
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
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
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

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Obter detalhes ausentes…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Do Open Library e do Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }” está buscando capas melhores. Só uma pesquisa é feita por vez: aguarde até que ela termine.
   *[details] “{ $library }” está obtendo detalhes ausentes. Só uma pesquisa é feita por vez: aguarde até que ela termine.
}
health-fetch-search-details-stopped-error = A pesquisa de detalhes parou antes do fim. Inicie-a novamente.
health-fetch-starting-search-covers = Iniciando a pesquisa de capas
health-fetch-starting-search-details = Iniciando a pesquisa de detalhes
health-fetch-open-library-asks-one-request = O Open Library aceita uma solicitação por segundo, por isso a pesquisa demora um pouco. Nada muda até você revisar os detalhes.
health-fetch-nothing-changes-until-you-review = Nada muda até você revisá-⁠los.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Nada foi alterado na biblioteca.
health-fetch-page-count = Número de páginas
health-fetch-genres = Gêneros
health-fetch-published-date = Data de publicação
health-fetch-no-source-knows-book = Nenhuma origem conhece este livro.
health-fetch-no-source-has-missing-fields = Nenhuma origem tem os campos ausentes.
health-fetch-save-details = Salvar detalhes

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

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
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Mostrar novamente
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Desfazer
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · os dois livros têm um. Escolha o arquivo que será mantido.
health-screen-files = Arquivos
health-screen-the-kept-book-gets = O livro mantido recebe
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Nenhum dado de leitura dos outros livros: só os arquivos deles.
health-screen-status-progress-rating-review-kept = O status, o progresso, a avaliação e a resenha do livro mantido permanecem.
health-screen-compaction-frees-files-removed-book = Os arquivos do livro removido saem do disco quando você clica em Liberar espaço em Ajustes › Bibliotecas.
health-screen-cancel = Cancelar
health-screen-merge = Combinar
health-screen-nothing-to-change = Nada a alterar.
health-screen-skip-all = Pular tudo
health-screen-not-duplicates = Não são duplicatas
health-screen-merge-2 = Combinar cópias…
health-screen-keep-this-book = Manter este livro

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Salvando os detalhes
health-fetch-review-details = Revisar detalhes
health-fetch-stop = Parar
health-fetch-review-the-missing-details = Revisar os detalhes ausentes

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = As cópias de “{ $title }” foram combinadas.
health-rules-saved-changes = { $count ->
    [one] { $count } alteração salva.
    [many] { $count } de alterações salvas.
   *[other] { $count } alterações salvas.
}
# The toast after the review of "Add books".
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
health-rules-added-books-and-files = { $books ->
    [one] { $books } livro adicionado
    [many] { $books } de livros adicionados
   *[other] { $books } livros adicionados
}, { $files ->
    [one] { $files } arquivo adicionado ao respectivo livro
    [many] { $files } de arquivos adicionados aos respectivos livros
   *[other] { $files } arquivos adicionados aos respectivos livros
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = Lendo · { $percent }%
health-rules-duplicates-first = Estes livros parecem ser o mesmo livro. Combine-⁠os em um só ou marque-⁠os como não duplicatas. Os primeiros { $shown } de { $total } grupos são mostrados.
# The line of the findings of a check. The sentences after the first follow a space.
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
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = Ignorados: { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Mostrar ignorados: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] { $shown } livro não tem capa mais alta.
    [many] { $shown } de livros não têm capa mais alta.
   *[other] { $shown } livros não têm capa mais alta.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Os primeiros { $shown } são mostrados.
health-rules-save-changes = { $count ->
    [one] Salvar { $count } alteração
    [many] Salvar { $count } de alterações
   *[other] Salvar { $count } alterações
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Combinar { $count } cópias
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Escolha o livro que será mantido. Ele recebe os arquivos e os dados de leitura { $others ->
    [one] do outro livro, e o outro livro é removido
    [many] dos outros livros, e os outros livros são removidos
   *[other] dos outros livros, e os outros livros são removidos
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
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
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · adicionado em { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] { $count } livro parece um livro que você tem
    [many] { $count } de livros parecem livros que você tem
   *[other] { $count } livros parecem livros que você tem
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] { $count } outro livro já foi adicionado. { $each }
    [many] { $count } de outros livros já foram adicionados. { $each }
   *[other] { $count } outros livros já foram adicionados. { $each }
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

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Obtendo detalhes ausentes · { $done } de { $count ->
    [one] { $total } livro
    [many] { $total } de livros
   *[other] { $total } livros
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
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
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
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
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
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
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] { $shown } detalhe salvo.
    [many] { $shown } de detalhes salvos.
   *[other] { $shown } detalhes salvos.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } { $shown } campo recebeu um valor desde a pesquisa e o mantém.
    [many] { $saved } { $shown } de campos receberam um valor desde a pesquisa e o mantêm.
   *[other] { $saved } { $shown } campos receberam um valor desde a pesquisa e o mantêm.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Lendo os arquivos da biblioteca. Restantes: { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] { $shown } arquivo ainda não foi lido. As verificações o deixam de fora até que este painel seja aberto em { $name }.
    [many] { $shown } de arquivos ainda não foram lidos. As verificações os deixam de fora até que este painel seja aberto em { $name }.
   *[other] { $shown } arquivos ainda não foram lidos. As verificações os deixam de fora até que este painel seja aberto em { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] { $shown } arquivo ainda não foi lido. As verificações o deixam de fora.
    [many] { $shown } de arquivos ainda não foram lidos. As verificações os deixam de fora.
   *[other] { $shown } arquivos ainda não foram lidos. As verificações os deixam de fora.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = De “{ $title }”
