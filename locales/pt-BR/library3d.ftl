## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = Ficção
library3d-family-speculative = Ficção especulativa
library3d-family-young-readers = Infantojuvenil
library3d-family-poetry-drama-comics = Poesia, teatro e quadrinhos
library3d-family-nonfiction = Não ficção
library3d-family-other = Outros
library3d-genre-literary-fiction = Ficção literária
library3d-genre-historical-fiction = Ficção histórica
library3d-genre-mystery-thriller = Mistério e suspense
library3d-genre-romance = Romance
library3d-genre-myth-legend = Mitos e lendas
library3d-genre-science-fiction = Ficção científica
library3d-genre-fantasy = Fantasia
library3d-genre-horror = Terror
library3d-genre-young-adult = Jovem adulto
library3d-genre-childrens = Infantil
library3d-genre-poetry = Poesia
library3d-genre-drama = Teatro
library3d-genre-comics = Quadrinhos e romances gráficos
library3d-genre-manga = Mangá
library3d-genre-biography-memoir = Biografias e memórias
library3d-genre-history = História
library3d-genre-science-technology = Ciência e tecnologia
library3d-genre-mind-health = Mente e saúde
library3d-genre-philosophy-religion = Filosofia e religião
library3d-genre-society-politics = Sociedade e política
library3d-genre-business-money = Negócios e finanças
library3d-genre-arts-culture = Artes e cultura
library3d-genre-travel-places = Viagens e lugares
library3d-genre-home-food-hobbies = Casa, culinária e hobbies
library3d-genre-reference-learning = Referência e estudo
library3d-genre-other = Outros
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = Mistério
library3d-short-myth-legend = Mitos
library3d-short-comics = Quadrinhos
library3d-short-biography-memoir = Biografias
library3d-short-science-technology = Ciência
library3d-short-philosophy-religion = Filosofia
library3d-short-society-politics = Sociedade
library3d-short-business-money = Negócios
library3d-short-arts-culture = Artes
library3d-short-travel-places = Viagens
library3d-short-home-food-hobbies = Casa e hobbies
library3d-short-reference-learning = Referência
# The sign of a reading room.
library3d-sign-reading-room = Sala de leitura
# The title of the directory at the entrance of the grand hall.
library3d-directory = Guia
# The names of the floors.
library3d-floor = { $floor ->
    [0] Térreo
    [1] Primeiro andar
    [2] Segundo andar
    [3] Terceiro andar
    [4] Quarto andar
    [5] Quinto andar
    [6] Sexto andar
    [7] Sétimo andar
    [8] Oitavo andar
    [9] Nono andar
    [10] Décimo andar
   *[other] Andar { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] dois andares
    [3] três andares
    [4] quatro andares
    [5] cinco andares
    [6] seis andares
    [7] sete andares
    [8] oito andares
    [9] nove andares
    [10] dez andares
   *[other] { $floors } andares
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = Sala { $number }
library3d-rooms = Salas { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = Sala de leitura { $span }
library3d-floor-reading-rooms = Salas de leitura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala de leitura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · salas de leitura { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = Sala de leitura
library3d-directory-reading-rooms = Salas de leitura

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = Cantinho de leitura
library3d-tier-home = Biblioteca de casa
library3d-tier-gallery = Biblioteca-galeria
library3d-tier-hall = Grande salão
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = Sua biblioteca ficou grande demais para { $from ->
    [nook] o cantinho de leitura
    [home] a biblioteca de casa
    [gallery] a biblioteca-galeria
   *[hall] o grande salão
}. Boas-vindas { $to ->
    [nook] ao seu cantinho de leitura
    [home] à sua biblioteca de casa
    [gallery] à biblioteca-galeria
   *[hall] ao grande salão
}.
library3d-tier-shrank = Sua biblioteca agora cabe em um espaço menor. Boas-vindas { $to ->
    [nook] ao seu cantinho de leitura
    [home] à sua biblioteca de casa
    [gallery] à biblioteca-galeria
   *[hall] ao grande salão
}.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = Entrar na biblioteca 3D
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = Entrar na biblioteca 3D: caminhe entre suas estantes · { $shortcut }
library3d-empty-tip = Adicione livros para preencher sua biblioteca
# The description of the entry button for a screen reader.
library3d-enter-description = Abre a biblioteca 3D: caminhe entre seus livros nas prateleiras.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
# The text over the first frame.
library3d-opening = Abrindo sua biblioteca…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = Não foi possível abrir a biblioteca 3D
# The renderer could not draw the scene.
library3d-failed-renderer = O sistema gráfico deste computador não conseguiu exibi-⁠la. Todos os seus livros estão na biblioteca.
# The books of the visit did not load.
library3d-failed-load = Não foi possível carregar os livros desta biblioteca. Todos os seus livros estão na biblioteca.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = Biblioteca 3D
library3d-back = Voltar à biblioteca
# The label of "‹ Library".
library3d-back-label = Biblioteca
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = Biblioteca 3D, { $tier }, { $books }. As teclas de seta vão de livro em livro e de prateleira em prateleira. L diz onde você está. Escape volta à biblioteca.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Um cartão aparece sobre a biblioteca: Return ou Escape o fecha. Depois, as teclas de seta vão de livro em livro e de prateleira em prateleira, e Escape volta à biblioteca.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = O cartão está fechado. Escape volta à biblioteca.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = Pesquisar
library3d-show-controls = Mostrar os controles
library3d-got-it = Entendi
library3d-controls-title = Caminhe pela sua biblioteca
# After the keys W A S D.
library3d-controls-walk = para andar
library3d-controls-look = Mova o mouse para olhar
library3d-controls-take = Clique em um livro para tirá-⁠lo da prateleira
# After the key of the search.
library3d-controls-search = para pesquisar
library3d-controls-note = As teclas de seta vão de livro em livro e de prateleira em prateleira, Page Up e Page Down vão de sala em sala e L diz onde você está. Shift anda mais rápido, Espaço pula, C agacha, V fica na ponta dos pés e Esc libera o ponteiro.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = Pressione
library3d-controls-again-after = para ver isto novamente
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = W A S D andam, Shift anda mais rápido e Espaço pula. As teclas de seta vão de livro em livro e de prateleira em prateleira, e Page Up e Page Down, de sala em sala. C agacha até as prateleiras baixas e V fica na ponta dos pés para alcançar as altas, até você andar.

### The search and the panel of a book.

library3d-search-placeholder = Buscar um título, um autor ou uma série
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] Títulos, autores e séries · ↑ ↓ para mover · Return para ir ao livro · Esc para fechar
   *[other] Títulos, autores e séries · ↑ ↓ para mover · Enter para ir ao livro · Esc para fechar
}
library3d-put-back-hint = Esc ou uma tecla de movimento
# The button of the panel of a book that opens the book page of that book.
library3d-details = Detalhes
library3d-put-back = Devolver
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, de { $authors }
# The rows of the panel.
library3d-row-series = Série
library3d-row-year = Ano
library3d-row-pages = Páginas
library3d-row-status = Status

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = livro
library3d-walk-shelf = prateleira
library3d-walk-take-out = tirar
library3d-walk-where = onde estou
library3d-walk-library = biblioteca
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = Fileira { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = módulo superior { $letter }
library3d-place-bay = módulo { $letter }
library3d-place-shelf = prateleira { $number }
library3d-place-book = livro { $number } de { $of }
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , de { $authors }
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, de { $authors }
# The note of an edge that a move met.
library3d-edge-top = Prateleira de cima.
library3d-edge-bottom = Prateleira de baixo.
library3d-edge-shelf-end = Fim da prateleira.
library3d-edge-run-end = Fim da fileira.
library3d-edge-room-end = Fim da sala.
library3d-edge-first-run = Primeira fileira.
library3d-edge-first-room = Primeira sala.
library3d-edge-last-run = Última fileira.
library3d-edge-last-room = Última sala.
library3d-edge-one-room = Esta biblioteca tem uma sala.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala de leitura

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = Automático · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · Automático escolhe { $tier ->
    [nook] o cantinho de leitura
    [home] a biblioteca de casa
    [gallery] a biblioteca-galeria
   *[hall] o grande salão
}
library3d-materials-ask = Baixar a madeira, o gesso e os móveis da sua biblioteca? Até lá, ela mostra superfícies lisas.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = Baixando os materiais · { $bytes }
library3d-materials-downloading-left = Baixando os materiais · { $bytes } · { $left }
library3d-materials-not-now = Agora não
library3d-materials-download = Baixar
library3d-materials-retry = Tentar novamente
library3d-materials-stop = Parar
