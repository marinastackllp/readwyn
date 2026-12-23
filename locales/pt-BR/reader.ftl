## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Imagem sem descrição

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Página
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Visualização em rolagem

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Posição no livro

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = p. { $page } de { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = p. { $page } de …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Página { $page } de { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Página { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Páginas { $first } a { $last } de { $total }
reader-spoken-pages-counting = Páginas { $first } a { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. As páginas desta visualização são contadas novamente.
reader-pages-view = Visualização em páginas
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Esta linha está na página { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Nenhum texto nesta página
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] { $count } imagem e nenhum texto nesta página
    [many] { $count } de imagens e nenhum texto nesta página
   *[other] { $count } imagens e nenhum texto nesta página
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
# The button of the bar of the file.
reader-add-to-library = Adicionar a { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Sua posição não é salva
reader-file-place-not-saved-until-add = Sua posição não é salva até você adicionar este livro
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Adicione o livro para guardar destaques
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Adicione o livro a uma biblioteca para guardar um marcador
# The empty list of bookmarks.
reader-file-no-bookmarks = Adicione o livro a uma biblioteca para guardar um marcador.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Aberto de { $library }.
reader-opened-from-named = Aberto da sua { $library }.
reader-opened-from = Aberto da sua biblioteca { $library }.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Aberto na sua posição do { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] O { -brand-name } abre um livro por vez. O outro arquivo não foi aberto. Abra-o separadamente.
    [many] O { -brand-name } abre um livro por vez. Os outros { $count } de arquivos não foram abertos. Abra cada um separadamente.
   *[other] O { -brand-name } abre um livro por vez. Os outros { $count } arquivos não foram abertos. Abra cada um separadamente.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] Falta { $shown } página no capítulo
    [many] Faltam { $shown } de páginas no capítulo
   *[other] Faltam { $shown } páginas no capítulo
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Última página do capítulo
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] Falta { $shown } página no livro
    [many] Faltam { $shown } de páginas no livro
   *[other] Faltam { $shown } páginas no livro
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Nada é salvo
reader-private-saved-page = Sua posição salva continua na p. { $page }
reader-private-saved-place = Sua posição salva continua onde estava
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Voltar a { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · esta página
reader-bookmark-here = esta página
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Nenhum marcador na leitura privada
reader-bookmark-tip-remove = Remover marcador · { $shortcut }
reader-bookmark-tip-add = Adicionar marcador · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Tela cheia
reader-full-screen-tip = Tela cheia · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Sair da tela cheia
reader-full-screen-exit-tip = Sair da tela cheia · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Tela cheia. As barras estão ocultas. { $shortcut } sai da tela cheia.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Tela cheia desativada.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Marca a página { $page }
# The line of the empty list.
reader-bookmarks-empty-private = A leitura privada não salva marcadores.
reader-bookmarks-empty-place = Pressione { $shortcut } para marcar esta posição.
reader-bookmarks-empty-page = Pressione { $shortcut } para marcar esta página.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · você está aqui
reader-contents-here = você está aqui

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Nenhum resultado
reader-find-position = { $current } de { $count }
reader-find-matches = { $count ->
    [one] { $shown } resultado
    [many] { $shown } de resultados
   *[other] { $shown } resultados
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] { $shown } resultado · sem distinguir maiúsculas, também dentro de palavras
    [many] { $shown } de resultados · sem distinguir maiúsculas, também dentro de palavras
   *[other] { $shown } resultados · sem distinguir maiúsculas, também dentro de palavras
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = p. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Baixar { $name }
reader-lookup-stop = Parar
reader-lookup-try-again = Tentar novamente
# The titles of the popover.
reader-lookup-not-ready = Nenhum dicionário está pronto
reader-lookup-downloading = Baixando { $name }
reader-lookup-ready = Dicionário pronto: { $name }
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Parar o download de { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Preparando { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] O Windows não tem um dicionário próprio.
   *[other] O Linux não tem um dicionário próprio.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] O Windows não tem um dicionário próprio. { $offer }
   *[other] O Linux não tem um dicionário próprio. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } funciona offline.
reader-lookup-offer-language = { $name } funciona offline, em { $language }.
reader-lookup-offer-size = { $name } funciona offline: download único de cerca de { $size }.
reader-lookup-offer-language-size = { $name } funciona offline, em { $language }: download único de cerca de { $size }.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Falando, { $voice }
reader-lookup-speaking = Falando

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } não está disponível offline. O livro abre quando a biblioteca dele voltar.
reader-open-away-no-title = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, selecionado
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Fim do livro
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Início do livro
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Linha { $row }, coluna { $column }
reader-caret-cell-header = Linha { $row }, coluna { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Destaque { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Consultar “{ $text }”
reader-find-label = Buscar “{ $text }” no livro

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normal
reader-spacing-custom = Personalizado
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = Não foi possível adicionar “{ $name }”. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Leitura privada · nada é salvo
reader-private-spoken = Leitura privada: nada é salvo
# The back button of a file outside a library, and its tooltip.
reader-back-library = Biblioteca
reader-back-library-tip = Voltar à biblioteca
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Voltar ao livro
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Voltar a { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Fecha este livro e volta para onde você o abriu
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Sumário
reader-find = Buscar
reader-find-tip = Buscar neste livro { $shortcut }
reader-text = Texto
reader-text-tip = Texto e layout
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = Os capítulos e os marcadores
reader-text-holds = O tamanho, a cor da página, o estilo, a fonte, o espaçamento e o layout
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = As teclas de seta para cima e para baixo leem uma linha. Page Down vira a página. Tab vai para o próximo link ou nota, e Return o segue. Shift com uma tecla de seta seleciona texto, e { $word } seleciona uma palavra. { $start } vai para o início do livro, e { $end } vai para o fim do livro. { $page } vai para uma página pelo número. { $menu } abre o menu do texto. { $toolbar } vai para a barra de ferramentas. { $tab ->
    [highlights] { $highlights } abre os destaques do livro. F1 repete estas teclas.
   *[none] F1 repete estas teclas.
}
# The turn buttons beside the pages.
reader-previous-page = Página anterior
reader-next-page = Próxima página
# The text of a page that the app still lays out.
reader-loading = Carregando…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Fechar
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Fechar o painel do sumário
# The tabs of the panel.
reader-contents-tab = Sumário
reader-bookmarks-tab = Marcadores
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Nenhum capítulo tem este nome
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] { $count } capítulo: { $first }. Seta para baixo vai até ele.
    [many] { $count } de capítulos, o primeiro: { $first }. Seta para baixo vai até eles.
   *[other] { $count } capítulos, o primeiro: { $first }. Seta para baixo vai até eles.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Sumário
reader-contents-tabs = Sumário e marcadores
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = As abas Sumário e Marcadores ficam no topo do painel.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, página { $page }
reader-contents-row-page-here = { $title }, página { $page }, você está aqui
reader-contents-row-here = { $title }, você está aqui
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Partes de { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Nenhum marcador ainda
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Remover marcador
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab ou { $menu } vai para Remover.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Marcador removido
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Remover marcador: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Remover marcador: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Marcador adicionado
reader-bookmark-added-page = Marcador adicionado na página { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Marcador adicionado no início da página { $page }, na página dupla de { $page } a { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Nenhum marcador ainda. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Destaques
reader-highlights-tab-tip = Destaques { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Sumário, marcadores e destaques
reader-contents-tabs-highlights = Sumário, marcadores e destaques
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = As abas Sumário, Marcadores e Destaques ficam no topo do painel.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Destaques deste livro
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Destaque { $colour }, { $chapter }, página { $page }: { $text }
reader-highlight-row-spoken-about = Destaque { $colour }, { $chapter }, cerca da página { $page }: { $text }
reader-highlight-row-spoken-no-page = Destaque { $colour }, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = As teclas de seta para cima e para baixo vão de um destaque a outro. Return mostra o destaque na página dele, com as cores, a nota, Copiar e Excluir.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = As teclas de seta para cima e para baixo vão de um destaque a outro. Return mostra o destaque na página dele.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Nenhum destaque ainda
reader-highlights-empty-line = Selecione palavras na página e escolha uma cor.
reader-highlights-empty-private = A leitura privada não cria destaques.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Nenhum destaque ainda. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = Não foi possível carregar os destaques
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = Não foi possível carregar os destaques. { $reason }
reader-highlights-try-again = Tentar novamente
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Exportar
reader-highlights-open-in-notebook = Abrir no Caderno

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Resultado anterior { $shortcut }
reader-find-next-tip = Próximo resultado { $shortcut }
reader-find-done = OK
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Voltar para onde você estava lendo { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Volta para onde você estava lendo
reader-stay-here = Ficar aqui
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Torna esta página sua posição de leitura, onde o livro abre na próxima vez
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Sua posição de leitura continua em { $place }. Pressione Escape e depois Tab para chegar a “Voltar a { $place }” e “Ficar aqui” no rodapé.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Você estava em { $place }. Pressione { $shortcut } para voltar para lá.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Sua posição de leitura agora é aqui
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Resultado { $current } de { $count }: { $context }
reader-find-spoken-position = Resultado { $current } de { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Resultado { $current } de { $count }: { $context }. Return o mostra na página.
    [many] Resultado { $current } de { $count }: { $context }. Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
   *[other] Resultado { $current } de { $count }: { $context }. Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
}
reader-find-spoken-position-keys = { $total ->
    [one] Resultado { $current } de { $count }. Return o mostra na página.
    [many] Resultado { $current } de { $count }. Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
   *[other] Resultado { $current } de { $count }. Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Resultado { $current } de { $count }: { $context } Return o mostra na página.
    [many] Resultado { $current } de { $count }: { $context } Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
   *[other] Resultado { $current } de { $count }: { $context } Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Ir para a página… { $shortcut } · Páginas neste tamanho do texto
# The title of the popover for a screen reader.
reader-go-to-page-title = Ir para a página
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Página
reader-go-to-page-go = Ir

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Ouvir
reader-listen-tip = Ouvir · selecione uma palavra para começar dali
reader-listen-stop-tip = Parar de ouvir
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Voltar à voz
reader-listen-back-to-voice-tip = Mostrar a frase que está sendo lida
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Ouvir daqui
reader-listen-here-tip = Ouvir a partir do topo desta página
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Ainda não há vozes em { $language }.
reader-listen-close = Fechar
# The buttons of the offer of a voice.
reader-listen-offer-stop = Parar
reader-listen-offer-voices = Vozes…
reader-listen-offer-later = Agora não
reader-listen-offer-try-again = Tentar novamente
reader-listen-offer-download = Baixar
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pausar · Espaço
reader-listen-play-tip = Reproduzir · Espaço
# The line of the player bar at the end of the book.
reader-listen-ended = Fim do livro
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Ouvindo com { $voice }. A barra de reprodução fica abaixo da página: Tab chega a ela depois do número da página.
reader-listen-started-no-voice = Ouvindo. A barra de reprodução fica abaixo da página: Tab chega a ela depois do número da página.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Capítulo: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Frase anterior
reader-listen-next = Próxima frase
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Velocidade
reader-listen-voices = Vozes…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Ouvindo
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Ouvindo, { $chapter }, { $left }
reader-listen-player-chapter = Ouvindo, { $chapter }
reader-listen-player-left = Ouvindo, { $left }
reader-listen-speed-spoken = Velocidade, { $speed }
reader-listen-voice-spoken = Voz, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Voz
reader-listen-voice-menu-book = A voz que você escolher aqui se torna a voz deste livro.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = A opção Automática escolheu { $voice }: este livro não tem voz própria. Return torna { $voice } a voz deste livro.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Lê o livro em voz alta: a narração gravada dele, se houver, senão uma voz.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Expressões
reader-lookup-derivatives = Derivados
reader-lookup-origin = Origem
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }:
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = Por exemplo: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Da entrada { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = Em Minhas palavras
reader-lookup-save = Salvar em Minhas palavras
reader-lookup-unsave-tip = Remover de Minhas palavras
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Forma consultada:{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Nenhuma entrada nos dicionários deste Mac.
   *[other] Nenhuma entrada nos dicionários deste computador.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Ative mais dicionários em Dicionário › Ajustes.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Ajustes › Leitura › Consultar
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Ouvir daqui
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Destacar
reader-menu-add-note = Adicionar nota
reader-menu-edit-note = Editar nota
reader-menu-copy = Copiar
reader-menu-delete-highlight = Excluir destaque
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } de “{ $start }” a “{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, com a nota “{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, sem nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, sem nota, de “{ $start }” a “{ $end }”
reader-menu-target-selection = Seleção
reader-menu-target-highlight = Destaque
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Destaque { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Adicionar nota ou alterar a cor
reader-menu-edit-note-colour-spoken = Editar nota ou alterar a cor
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Consultar a palavra “{ $word }”
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Nenhum texto aqui. Selecione texto com Shift e uma tecla de seta e, depois, pressione a tecla de menu.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Escrever uma nota.
reader-find-placeholder = Pesquisar no livro
reader-contents-placeholder = Buscar um capítulo

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Cor
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Destaque
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape volta à página; o destaque permanece.
reader-highlight-delete = Excluir destaque
reader-highlight-copy = Copiar
reader-highlight-add-note = Adicionar nota
reader-highlight-edit-note = Editar nota
reader-highlight-edit-note-tip = Editar nota
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } para uma nova linha
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } para uma nova linha. A cor do destaque fica antes da nota: pressione { $back } duas vezes.
reader-note-cancel = Cancelar
reader-note-save = Salvar nota
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Deixa a nota como estava. Uma nova cor já está salva.
reader-note-save-spoken-tip = Salva a nota. Uma nova cor já está salva.
# The live status after "Save note" closed the editor.
reader-note-saved = Nota salva
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Destaque salvo sem nota
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = O destaque agora é { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Destaque { $colour } criado: “{ $text }”
reader-highlight-made-no-text = Destaque { $colour } criado
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = O destaque não foi salvo. { $reason }
# The popover of a selection.
reader-selection-add-note = Adicionar nota
reader-selection-private = Nenhum destaque na leitura privada
reader-selection-copy-tip = Copiar { $shortcut }
reader-selection-find = Buscar no livro
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Consultar · ou mantenha uma palavra pressionada
reader-selection-listen = Ouvir daqui
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Ir para a nota
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Notas
# The rows of the second level of the panel.
reader-text-font = Fonte
reader-text-spacing = Espaçamento
reader-text-layout = Layout
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Adicionar
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Remover fonte
reader-text-add-font = Adicionar fonte…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Não está neste computador
# The tooltips of the size stepper.
reader-text-smaller = Texto menor
reader-text-larger = Texto maior
# The name of the page colours for a screen reader.
reader-text-page-colour = Cor da página
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } de { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Segue a aparência clara ou escura do app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Personalizar
reader-text-customize-title = Personalizar
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Personalizar, fonte { $font }, visualização { $view }
reader-text-customize-tip = Abre a fonte, o espaçamento e o layout.
# The labels of the groups of the first level.
reader-text-page = Página
reader-text-style = Estilo
# The note under the fonts.
reader-text-fonts-note = Atkinson foi criada para baixa visão. Lexend foi criada para facilitar a leitura.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Criada para baixa visão, { $index } de { $count }
reader-text-font-easier-reading-spoken = Criada para facilitar a leitura, { $index } de { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Segue o tema do app, claro ou escuro, { $index } de { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Linha
reader-text-letters = Letras
reader-text-words = Palavras
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Espaçamento entre linhas
reader-text-letters-spoken = Espaçamento entre letras
reader-text-words-spoken = Espaçamento entre palavras
reader-text-view = Visualização
reader-text-margins = Margens
reader-text-page-turn = Virada de página
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Virada de página, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = “Menos movimento” está ativado: as páginas esmaecem.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Texto
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Voltar a Texto e layout
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Redefinir para { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Aplica-⁠se a todos os livros deste Mac.
   *[other] Aplica-⁠se a todos os livros deste computador.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizar: a fonte, o espaçamento e o layout. Aplica-⁠se a todos os livros deste Mac.
   *[other] Personalizar: a fonte, o espaçamento e o layout. Aplica-⁠se a todos os livros deste computador.
}
# The status of the library window while it opens a book.
reader-opening = Abrindo o livro
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Fora da sua biblioteca
reader-file-not-in-library-tip = Nada é salvo até o livro estar em uma biblioteca
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Adicionar a
# The button that closes a notice of the reader.
reader-notice-dismiss = Dispensar

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Seção { $number }
