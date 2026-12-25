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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = Sala de leitura
library3d-directory = Guia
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
library3d-room = Sala { $number }
library3d-rooms = Salas { $span }
library3d-floor-reading-room = Sala de leitura { $span }
library3d-floor-reading-rooms = Salas de leitura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala de leitura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · salas de leitura { $span }
library3d-directory-reading-room = Sala de leitura
library3d-directory-reading-rooms = Salas de leitura

library3d-tier-nook = Cantinho de leitura
library3d-tier-home = Biblioteca de casa
library3d-tier-gallery = Biblioteca-galeria
library3d-tier-hall = Grande salão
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

library3d-enter = Entrar na biblioteca 3D
library3d-enter-tip = Entrar na biblioteca 3D: caminhe entre suas estantes · { $shortcut }
library3d-empty-tip = Adicione livros para preencher sua biblioteca
library3d-enter-description = Abre a biblioteca 3D: caminhe entre seus livros nas prateleiras.
library3d-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
library3d-opening = Abrindo sua biblioteca…
library3d-failed-title = Não foi possível abrir a biblioteca 3D
library3d-failed-renderer = O sistema gráfico deste computador não conseguiu exibi-⁠la. Todos os seus livros estão na biblioteca.
library3d-failed-load = Não foi possível carregar os livros desta biblioteca. Todos os seus livros estão na biblioteca.
library3d-screen = Biblioteca 3D
library3d-back = Voltar à biblioteca
library3d-back-label = Biblioteca
library3d-entered = Biblioteca 3D, { $tier }, { $books }. As teclas de seta vão de livro em livro e de prateleira em prateleira. L diz onde você está. Escape volta à biblioteca.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Um cartão aparece sobre a biblioteca: Return ou Escape o fecha. Depois, as teclas de seta vão de livro em livro e de prateleira em prateleira, e Escape volta à biblioteca.
library3d-entered-question = Biblioteca 3D, { $tier }, { $books }. Uma pergunta aparece sobre a biblioteca. { $question } Tab vai para as respostas. Escape significa { $answer }.
library3d-card-closed = O cartão está fechado. Escape volta à biblioteca.
library3d-card-closed-next = O cartão está fechado. Outro cartão aparece: Escape o fecha.
library3d-card-closed-book = O cartão está fechado. Escape devolve o livro.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = Pesquisar
library3d-show-controls = Mostrar os controles
library3d-got-it = Entendi
library3d-controls-title = Caminhe pela sua biblioteca
library3d-controls-walk = para andar
library3d-controls-look = Mova o mouse para olhar
library3d-controls-take = Clique em um livro para tirá-⁠lo da prateleira
library3d-controls-search = para pesquisar
library3d-controls-note = As teclas de seta vão de livro em livro e de prateleira em prateleira, Page Up e Page Down vão de sala em sala e L diz onde você está. Shift anda mais rápido, Espaço pula, C agacha, V fica na ponta dos pés e Esc libera o ponteiro.
library3d-controls-again-before = Pressione
library3d-controls-again-after = para ver isto novamente
library3d-settings-moving = W A S D andam, Shift anda mais rápido e Espaço pula. As teclas de seta vão de livro em livro e de prateleira em prateleira, e Page Up e Page Down, de sala em sala. C agacha até as prateleiras baixas e V fica na ponta dos pés para alcançar as altas, até você andar.

library3d-search-placeholder = Buscar um título, um autor ou uma série
library3d-search-hint = { $system ->
    [mac] Títulos, autores e séries · ↑ ↓ para mover · Return para ir ao livro · Esc para fechar
   *[other] Títulos, autores e séries · ↑ ↓ para mover · Enter para ir ao livro · Esc para fechar
}
library3d-put-back-hint = Esc ou uma tecla de movimento
library3d-details = Detalhes
library3d-put-back = Devolver
library3d-panel-name = { $title }, de { $authors }
library3d-row-series = Série
library3d-row-year = Ano
library3d-row-pages = Páginas
library3d-row-status = Status

library3d-walk-book = livro
library3d-walk-shelf = prateleira
library3d-walk-take-out = tirar
library3d-walk-where = onde estou
library3d-walk-library = biblioteca
library3d-place-run = Fileira { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = módulo superior { $letter }
library3d-place-bay = módulo { $letter }
library3d-place-shelf = prateleira { $number }
library3d-place-book = livro { $number } de { $of }
library3d-by = , de { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, de { $authors }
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala de leitura

library3d-tier-automatic = Automático · { $tier }
library3d-tier-line = { $books } · Automático escolhe { $tier ->
    [nook] o cantinho de leitura
    [home] a biblioteca de casa
    [gallery] a biblioteca-galeria
   *[hall] o grande salão
}
library3d-materials-ask = Baixar a madeira, o gesso e os móveis da sua biblioteca? Até lá, ela mostra superfícies lisas.
library3d-materials-downloading = Baixando os materiais · { $bytes }
library3d-materials-downloading-left = Baixando os materiais · { $bytes } · { $left }
library3d-materials-not-now = Agora não
library3d-materials-download = Baixar
library3d-materials-retry = Tentar novamente
library3d-materials-stop = Parar
