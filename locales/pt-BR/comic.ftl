## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Biblioteca
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Voltar à biblioteca
comic-back-to-book = Voltar ao livro
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Voltar a { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Voltar ao tamanho ajustado · { $shortcut }
comic-fit-page = Ajustar à página
comic-fit-width = Ajustar à largura
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Da direita para a esquerda
comic-right-to-left-spoken = Esta HQ é lida da direita para a esquerda
# The pill of private reading, and its text for a screen reader.
comic-private = Leitura privada · nada é salvo
comic-private-spoken = Leitura privada: nada é salvo

### The pages.

comic-page-cant-be-shown = Não é possível mostrar esta página
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Próxima página
comic-previous-page = Página anterior
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = p. { $page } de { $total }
comic-pages = p. { $first }–{ $last } de { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Página { $page }
comic-page-spread-spoken = Página { $page }, uma página dupla
comic-place-spread-spoken = { $place }, uma página dupla
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. A página é uma imagem.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Seta para a direita, Page Down ou Espaço vai para a próxima página, e Seta para a esquerda ou Page Up volta. As teclas de seta para cima e para baixo movem uma página ampliada. { $bookmark } marca a página. { $toolbar } vai para a barra de ferramentas, e Escape ali volta à página. F1 repete estas teclas.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Esta HQ é lida da direita para a esquerda. Seta para a esquerda, Page Down ou Espaço vai para a próxima página, e Seta para a direita ou Page Up volta. As teclas de seta para cima e para baixo movem uma página ampliada. { $bookmark } marca a página. { $toolbar } vai para a barra de ferramentas, e Escape ali volta à página. F1 repete estas teclas.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Fim do livro
comic-start-of-book = Início do livro
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = Tempo restante: { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } h
comic-time-hours-minutes = { $hours } h { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Marcadores
# The head of the panel.
comic-bookmarks-title = Marcadores
# The tooltip of the close button of the panel.
comic-bookmarks-close = Fechar
# A row of the list: "Page 12".
comic-bookmark-page = Página { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = esta página
# The tooltip of the remove button of a row.
comic-bookmark-remove = Remover marcador
# The line of the empty list.
comic-bookmarks-private = A leitura privada não salva marcadores.
comic-bookmarks-press = Pressione { $shortcut } para marcar esta página.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Posição na HQ
