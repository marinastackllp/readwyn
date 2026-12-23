## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Para ler
book-status-next-up = A seguir
book-status-reading = Lendo
book-status-read = Lido
book-status-did-not-finish = Abandonado
# The first button of the book page.
book-action-read = Ler
book-action-continue = Continuar lendo
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Ler novamente
book-action-read-privately = Ler em modo privado
book-action-open = Abrir
# The kinds of book in the filter of the library.
book-kind-ebooks = E-⁠books
book-kind-comics = Quadrinhos

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Acessibilidade
# The line at the top of the tab.
book-accessibility-lead = O que a editora deste arquivo de livro declara sobre a acessibilidade dele.
# The tab while the metadata loads.
book-accessibility-loading = Carregando…
# A group or a statement without metadata.
book-accessibility-no-information = Nenhuma informação disponível

## The titles of the groups.

book-accessibility-ways-of-reading = Formas de leitura
book-accessibility-conformance = Conformidade
book-accessibility-navigation = Navegação
book-accessibility-rich-content = Conteúdo enriquecido
book-accessibility-hazards = Riscos
book-accessibility-summary = Resumo de acessibilidade
book-accessibility-legal = Considerações legais
book-accessibility-additional = Informações adicionais de acessibilidade
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Informações detalhadas de conformidade

## Ways of reading.

book-accessibility-visual-modifiable = A aparência pode ser modificada
book-accessibility-visual-unmodifiable = A aparência não pode ser modificada
book-accessibility-visual-unknown = Nenhuma informação disponível sobre a possibilidade de modificar a aparência
book-accessibility-nonvisual-readable = Legível com leitura em voz alta ou braille dinâmico
book-accessibility-nonvisual-not-fully = Não totalmente legível com leitura em voz alta ou braille dinâmico
book-accessibility-nonvisual-none = Não legível com leitura em voz alta ou braille dinâmico
book-accessibility-nonvisual-unknown = Nenhuma informação disponível sobre a leitura não visual
book-accessibility-alt-text = Tem texto alternativo
book-accessibility-audio-synchronized = Áudio pré-gravado sincronizado com o texto
book-accessibility-audio-only = Somente áudio pré-gravado
book-accessibility-audio-clips = Clipes de áudio pré-gravados

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Esta publicação atende aos padrões mínimos de acessibilidade
book-accessibility-conformance-aa = Esta publicação atende aos padrões de acessibilidade aceitos
book-accessibility-conformance-aaa = Esta publicação supera os padrões de acessibilidade aceitos
book-accessibility-conformance-unknown = Não é possível determinar a conformidade desta publicação com os padrões de acessibilidade aceitos
book-accessibility-certifier = A publicação foi certificada por { $certifier }
book-accessibility-credential = A credencial do certificador é { $credential }
book-accessibility-claim = Esta publicação declara atender a EPUB Accessibility { $epub } WCAG { $wcag } nível { $level }
book-accessibility-certified-on = A publicação foi certificada em { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Para mais informações, consulte o relatório do certificador

## Navigation.

book-accessibility-toc = Sumário
book-accessibility-index = Índice
book-accessibility-headings = Títulos
book-accessibility-page-navigation = Ir para a página

## Rich content.

book-accessibility-math-mathml = Matemática em MathML
book-accessibility-math-latex = Matemática em LaTeX
book-accessibility-math-described = Há descrições em texto da matemática
book-accessibility-chemistry-mathml = Fórmulas químicas em MathML
book-accessibility-chemistry-latex = Fórmulas químicas em LaTeX
book-accessibility-extended-descriptions = As imagens ricas em informação têm descrições estendidas
book-accessibility-closed-captions = Os vídeos têm legendas ocultas
book-accessibility-open-captions = Os vídeos têm legendas abertas
book-accessibility-transcript = Transcrição(ões) fornecida(s)

## Hazards.

book-accessibility-hazards-none = Nenhum risco
book-accessibility-hazards-unknown = A presença de riscos é desconhecida
book-accessibility-flashing = Conteúdo piscante
book-accessibility-motion = Simulação de movimento
book-accessibility-sound = Sons
book-accessibility-flashing-unknown = Riscos de conteúdo piscante desconhecidos
book-accessibility-motion-unknown = Riscos de simulação de movimento desconhecidos
book-accessibility-sound-unknown = Riscos sonoros desconhecidos
book-accessibility-flashing-none = Nenhum risco de conteúdo piscante
book-accessibility-motion-none = Nenhum risco de simulação de movimento
book-accessibility-sound-none = Nenhum risco sonoro

## Legal considerations.

book-accessibility-exemption = Declara uma isenção de acessibilidade em algumas jurisdições

## Additional accessibility information.

book-accessibility-page-breaks = Quebras de página incluídas
book-accessibility-aria = Funções ARIA incluídas
book-accessibility-audio-descriptions = Audiodescrições
book-accessibility-braille = Braille
book-accessibility-full-ruby = Anotações ruby completas
book-accessibility-high-contrast-audio = Alto contraste entre o áudio principal e o áudio de fundo
book-accessibility-high-contrast-display = Alto contraste entre o texto e o fundo
book-accessibility-large-print = Fonte ampliada
book-accessibility-some-ruby = Algumas anotações ruby
book-accessibility-sign-language = Língua de sinais
book-accessibility-tactile-graphics = Gráficos táteis incluídos
book-accessibility-tactile-objects = Objetos 3D táteis
book-accessibility-tts-hinting = Indicações para conversão de texto em fala fornecidas

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } e { $last }
# The status while the app loads.
book-loading = Carregando…
# The back button.
book-back-library = Biblioteca
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Voltar à biblioteca
book-back-stats-spoken = Voltar às Estatísticas
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Ficha do livro { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, status { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Ler { $title }
book-action-continue-spoken = Continuar lendo { $title }
book-action-read-privately-spoken = Ler { $title } em modo privado
book-action-open-spoken = Abrir { $title }
book-action-read-again-spoken = Ler { $title } novamente
# What an author of the page does, for a screen reader.
book-author-description = Mostra os livros deste autor na biblioteca
book-more-actions = Mais ações
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Mais ações para { $title }
book-edit-details = Editar detalhes
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Edita o título, os autores, a série, a capa e os outros detalhes, com a voz que lê o livro em voz alta.
book-cancel = Cancelar
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = sua biblioteca

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Autor desconhecido
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = lido
book-stat-of = de { $pages }
book-stat-time-read = tempo de leitura
book-stat-left = restante
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = cerca de { $hours } h
book-about-minutes = cerca de { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = p. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } de { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Páginas de um livro impresso, estimadas
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = lido como EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Status: { $status }
book-set-status = Definir status
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Definir status, Sem status
# What a screen reader hears once the book has no status any more.
book-said-no-status = Sem status
book-status-heading = Status
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Concluído hoje, { $date } · progresso para 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Marca o livro como lido, concluído hoje, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Inicia uma nova leitura · progresso para 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Para um livro que você pretende ler algum dia.
book-status-next-up-spoken = Para um livro que você vai ler em seguida.
book-status-reading-spoken = Para um livro que você está lendo agora.
book-status-read-spoken = Para um livro que você concluiu.
book-status-did-not-finish-spoken = Para um livro que você parou de ler e não pretende concluir.
book-no-status = Sem status
book-no-status-line = O livro sai de todas as abas de status. O progresso permanece.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Concluído em { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Inicia uma nova leitura. A conclusão de { $date } permanece.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Nova leitura de “{ $title }” iniciada. A conclusão de { $date } permanece no Histórico de leitura.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = A avaliação de { $title } não foi salva. { $reason }
book-status-not-saved = O status de { $title } não foi salvo. { $reason }
book-shelf-on-not-saved = { $title } não foi adicionado à estante { $shelf }. { $reason }
book-shelf-off-not-saved = { $title } não foi removido da estante { $shelf }. { $reason }
book-progress-not-saved = O progresso de { $title } não foi salvo. { $reason }
# The words under the stars.
book-your-rating-small = sua avaliação
book-your-rating = Sua avaliação
# The name of the stars for a screen reader.
book-your-rating-spoken = Sua avaliação
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Sua avaliação: { $rating }
book-well-rating-description = Abre a aba Resenha, onde as teclas de seta definem a avaliação
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Abre a aba Detalhes, onde você define o progresso
book-clear-rating = Limpar avaliação
book-not-rated = Sem avaliação
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ de 5
book-rating-quarter = { $stars }¼ de 5
book-rating-three-quarters = { $stars }¾ de 5
book-rating-whole = { $stars } de 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Também é a avaliação da sua leitura concluída em { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = Também é a avaliação da sua última leitura.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = A próxima leitura que você concluir também recebe esta avaliação.

### The "More actions" menu.

book-read-privately = Ler em modo privado
book-available-offline = Disponível offline
book-offline-kept = { $system ->
    [mac] Guardado neste Mac
   *[other] Guardado neste computador
}
book-offline-kept-size = { $system ->
    [mac] Guardado neste Mac · { $size }
   *[other] Guardado neste computador · { $size }
}
book-offline-keeps = { $system ->
    [mac] Guarda uma cópia neste Mac
   *[other] Guarda uma cópia neste computador
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Guardando o livro neste Mac
   *[other] Guardando o livro neste computador
}
book-edit-details-menu = Editar detalhes…
book-fetch-metadata = Obter detalhes
book-fetch-again = Obter novamente
book-fetch-metadata-line = Do Open Library e do Google Books
# The status while the app fetches.
book-fetching-metadata = Obtendo detalhes
book-metadata-up-to-date = Os detalhes estão atualizados ({ $sources }).
book-metadata-updated = Campos atualizados: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = título
book-field-authors = autores
book-field-series = série
book-field-publisher = editora
book-field-published = publicação
book-field-language = idioma
book-field-voice = voz
book-field-section = seção
book-field-pages = páginas
book-field-page-count = número de páginas
book-field-genres = gêneros
book-field-tags = etiquetas
book-field-description = descrição
book-field-cover = capa
# An identifier of the book: "isbn identifier".
book-field-identifier = identificador { $scheme }
book-count-words = Contar palavras
# The status while the app counts.
book-counting-words = Contando palavras
book-words-counted-toast = { $words } palavras, cerca de { $pages } páginas.
book-split = Dividir em livros…
book-split-line = Um novo livro para cada parte
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Mesclar com outros livros…
book-send = Enviar para o dispositivo
book-send-again = Enviar para o dispositivo novamente
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. O livro vai como KEPUB, o formato do Kobo. “Opções deste dispositivo” na tela Sincronização altera isso.
book-send-as-epub = { $device }. O livro vai como EPUB. “Opções deste dispositivo” na tela Sincronização altera isso.
book-send-as-either = { $device }. O livro vai como KEPUB ou EPUB, conforme definido em “Opções deste dispositivo” na tela Sincronização.
# The status while the app copies.
book-copying-to-device = Copiando para o dispositivo
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Não copiado: { $reason }. O dispositivo não foi alterado.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Não copiado: { $reason } O dispositivo não foi alterado.
book-send-already = O livro já está no dispositivo.
book-send-copied = Copiado para o dispositivo. Ejete o dispositivo para que ele adicione o livro.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Enviar progresso para { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · último envio: { $last }% em { $date }
book-send-progress-never = { $percent }% · nunca enviado
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Sincronize primeiro o status com { $service }
# The status while the app sends the progress.
book-sending-progress = Enviando o progresso
book-progress-sent = Progresso de { $percent }% enviado para { $service }.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Mostrar no Finder
    [windows] Mostrar no Explorador de Arquivos
   *[other] Mostrar na pasta
}
book-open-in = Abrir em { $app }
book-open-in-default = Abrir no app padrão
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = O app padrão para arquivos { $format }
book-default-app = O app padrão para arquivos de livro
book-remove-menu = Remover da biblioteca…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Ouvir
book-menu-set-progress = Definir progresso…
book-menu-highlights = Destaques
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Compartilhar resenha…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Sua avaliação: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } lido · na aba Detalhes
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Nenhum ainda · na aba Destaques
    [one] { $count } destaque · na aba Destaques
    [many] { $count } de destaques · na aba Destaques
   *[other] { $count } destaques · na aba Destaques
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · permanece na biblioteca
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Seta para a direita abre as opções. Seta para a esquerda ou Escape volta.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Status de { $title }
book-menu-shelves-spoken = Estantes de { $title }
book-menu-rating-spoken = Sua avaliação de { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Sua avaliação
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] { $count } estrela
    [many] { $count } de estrelas
   *[other] { $count } estrelas
}
book-menu-clear-rating = Limpar avaliação

### The alert of "Remove from library…".

book-remove-title = Remover “{ $title }” de { $library }?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Os arquivos do livro
book-remove-highlights = { $count ->
    [one] { $count } destaque
    [many] { $count } de destaques
   *[other] { $count } destaques
}
book-remove-review = sua resenha
book-remove-go-too = { $items } também serão removidos.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = A cópia no seu { $kind } permanece.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Após a remoção, o aviso oferece Desfazer por alguns segundos. Depois disso, não é possível recuperá-⁠lo. Os dados dele saem do disco quando você libera o espaço da biblioteca.
book-remove-button = Remover livro
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Livro “{ $title }” removido.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = Remover “{ $title }” de { $device }?
book-remove-device-text = { $device } perde os destaques, as notas e o progresso de leitura deste livro que o { -brand-name } ainda não tem. Para mantê-⁠los, sincronize Dispositivo → { -brand-name } primeiro. O livro continua na sua biblioteca.
book-remove-device-sync-first = Sincronizar primeiro e depois remover
book-remove-device-now = Remover sem sincronizar
book-send-again-title = Enviar “{ $title }” para { $device } novamente?
book-send-again-text = A nova cópia substitui o livro em { $device }. O dispositivo pode perder os destaques, as notas e o progresso de leitura deste livro que o { -brand-name } ainda não tem. Para mantê-⁠los, sincronize Dispositivo → { -brand-name } primeiro.
book-send-again-sync-first = Sincronizar primeiro e depois enviar
book-send-again-now = Enviar sem sincronizar
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Sincronizando a partir do dispositivo
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = A sincronização Dispositivo → { -brand-name } não foi concluída, então { $device } não foi alterado. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Alguns destaques ou notas do dispositivo não podem ser lidos ou são longos demais para sincronizar. Para continuar sem eles, tente novamente sem sincronizar.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Enviar progresso para { $service }?
book-send-progress-text = O { -brand-name } envia { $percent }% do livro “{ $title }”. O último progresso enviado foi { $last }% em { $date }. { $service } publica isso no seu feed.
book-send-progress-text-first = O { -brand-name } envia { $percent }% do livro “{ $title }”. { $service } publica isso no seu feed.
book-send-progress-button = Enviar { $percent }%

### The Overview tab.

book-shelves = Estantes
book-shelves-menu = Estantes
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = As estantes deste livro
book-add-to-shelf = Adicionar à estante
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Mostra os livros desta estante na biblioteca
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Mais
book-description-less = Menos
book-shelf-add = Adicionar
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Depois das estantes: Nova estante, um campo para o nome de uma nova estante e, em seguida, Adicionar. Seta para baixo depois da última estante vai para o campo.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Adicionado à estante { $shelf }
book-said-shelf-off = Removido da estante { $shelf }
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Progresso: { $percent }%
book-reading-history = Histórico de leitura
book-read-since = Desde { $date }
book-read-in-progress = Lendo agora
book-read-finished = Concluído
book-read-abandoned = Abandonado
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nova leitura
book-words = { $count ->
    [one] { $shown } palavra
    [many] { $shown } de palavras
   *[other] { $shown } palavras
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Seções do livro
book-tab-overview = Visão geral
book-tab-highlights = Destaques
book-tab-review = Resenha
book-tab-details = Detalhes

### The Highlights tab.

book-highlights-loading = Carregando…
book-no-highlights = Nenhum destaque ainda. Destaque no leitor ou sincronize um dispositivo.
book-copy-all = Copiar tudo
book-open-in-notebook = Abrir no Caderno
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Return vai para as ações dele.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Não encontrado nesta cópia
# The label of such a highlight: "From Kobo".
book-unplaced-from = Origem: { $source }
book-editing-note = Editando a nota
# The label above a highlight while the text around it shows.
book-in-context = No contexto
book-copy = Copiar
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Copiado.
book-hide-context = Ocultar contexto
book-show-context = Mostrar contexto
book-show-in-book = Mostrar no livro
book-edit-note = Editar nota
book-add-note = Adicionar nota
book-note-placeholder = Escrever uma nota.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } salva · { $new_line } para uma nova linha · uma nota vazia é removida
book-save-note = Salvar nota
# The status while the app saves the note.
book-saving-note = Salvando a nota
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Nota salva.
book-note-removed = Nota removida.
book-delete-highlight = Excluir destaque
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Excluir destaque e a nota dele
# The status while the app deletes the highlight.
book-deleting-highlight = Excluindo o destaque
book-highlight-deleted = Destaque excluído.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Destaque e nota excluídos.
book-undo = Desfazer
# The status while the app restores the highlight.
book-restoring-highlight = Restaurando o destaque

### The Review tab.

book-your-review = Sua resenha
book-spoilers = Contém spoilers
book-review-saving = Salvando…
book-review-saved = Salva enquanto você digita

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Compartilhar resenha…
# The head of the sheet.
book-share-title = Compartilhar sua resenha
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Formato da imagem
book-share-portrait = Vertical
book-share-wide = Horizontal
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Imagem da sua resenha de { $title }
book-share-copy = Copiar imagem
book-share-save = Salvar como imagem…
book-share-close = Fechar
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Imagem copiada.
book-share-saved = Imagem salva.
book-share-not-copied = A imagem não foi copiada. Tente novamente.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = A imagem não foi salva. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Resenha
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Contém spoilers
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Concluído em { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – resenha.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Resenha de livro.png
book-sync-now = Sincronizar agora
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Vai para { $name } na próxima sincronização { -brand-name } ⇄ { $name }.
book-review-sync-shows = A sincronização mostra as duas antes de alterar qualquer coisa.
book-review-updated = A resenha em { $name } foi atualizada pela última vez em { $date }. A sincronização mostra as duas antes de alterar qualquer coisa.

### The Details tab.

book-your-reading = Sua leitura
book-row-progress = Progresso
# The name of the progress field for a screen reader.
book-progress-spoken = Progresso, em porcentagem
# The button that sets the progress.
book-set-progress = Definir
book-progress-note = Move sua posição sem abrir o livro. O leitor abre no início dessa página.
book-progress-note-comic = Move sua posição sem abrir a HQ. O leitor abre nessa página.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Seu { $device } recebe a nova posição na próxima sincronização { -brand-name } → Dispositivo.
book-files = Arquivos
book-file-for-reading = Para leitura
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Original
book-file = Arquivo
book-file-converted = Convertido
book-file-converted-from = Convertido de { $format }
book-file-on-device = No dispositivo
book-file-sent = · enviado em { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Em { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Mostrar no Finder
    [windows] Mostrar no Explorador de Arquivos
   *[other] Mostrar na pasta
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = O { -brand-name } guarda uma cópia própria de cada arquivo. Seu arquivo permanece onde estava.
book-remove-from-device = Remover do dispositivo
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = Remover { $title } de { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Removendo o livro do dispositivo
book-removed-from-device = Livro removido de { $device }.
book-about-edition = Sobre esta edição
book-row-publisher = Editora
book-row-published = Publicação
book-row-series = Série
book-row-language = Idioma
book-row-pages = Páginas
# The row of the reading direction of a comic.
book-row-reading = Leitura
book-row-words = Palavras
book-row-genres = Gêneros
book-row-tags = Etiquetas
book-row-section = Na biblioteca 3D
book-row-details-from = Origem dos detalhes
book-row-in-library = Na biblioteca
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Não definido
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = das etiquetas: { $genre }
book-count-again = Contar novamente
book-section-change = Alterar…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Alterar a seção na biblioteca 3D…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Da esquerda para a direita
book-right-to-left = Da direita para a esquerda
book-from-comicinfo = de ComicInfo.xml
# The notes of the values.
book-voice = voz: { $voice }
book-voice-chosen = voz: { $voice }, escolhida por você
# "source" is a text of edit-voice-from-*.
book-voice-from = voz: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = do arquivo compactado
book-pages-from-word-count = pela contagem de palavras
book-words-counted = contadas em { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automática
book-identifiers = Identificadores e origens
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Abrir em { $site }
book-identifier-copy = Copiar
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Copiar { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = obtidos em { $date }
book-metadata-sources = Origens dos metadados
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Ainda não obtidos
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Desde { $date }
book-origin-added = adicionado
book-origin-calibre = importado do calibre, livro { $book }
