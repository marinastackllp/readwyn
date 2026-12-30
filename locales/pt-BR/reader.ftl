reader-image-no-description = Imagem sem descrição

reader-page-document = Página
reader-scroll-document = Visualização em rolagem

reader-math-part = { $words } { $role }

reader-track = Posição no livro

reader-page-line = p. { $page } de { $total }
reader-page-line-counting = p. { $page } de …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Página { $page } de { $total }
reader-spoken-page-counting = Página { $page }
reader-spoken-pages-of = Páginas { $first } a { $last } de { $total }
reader-spoken-pages-counting = Páginas { $first } a { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. As páginas desta visualização são contadas novamente.
reader-pages-view = Visualização em páginas
reader-spoken-place-caret = { $place }. Esta linha está na página { $page }.
reader-page-no-text = Nenhum texto nesta página
reader-page-images-no-text = { $count ->
    [one] { $count } imagem e nenhum texto nesta página
    [many] { $count } de imagens e nenhum texto nesta página
   *[other] { $count } imagens e nenhum texto nesta página
}

reader-add-target-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
reader-add-to-library = Adicionar a { $library }
reader-file-place-not-saved = Sua posição não é salva
reader-file-place-not-saved-until-add = Sua posição não é salva até você adicionar este livro
reader-file-no-highlights = Adicione o livro para guardar destaques
reader-file-no-bookmark-tip = Adicione o livro a uma biblioteca para guardar um marcador
reader-file-no-bookmarks = Adicione o livro a uma biblioteca para guardar um marcador.
reader-opened-from-own = Aberto de { $library }.
reader-opened-from-named = Aberto da sua { $library }.
reader-opened-from = Aberto da sua biblioteca { $library }.
reader-opened-at-device-place = Aberto na sua posição do { $device }.
reader-other-files = { $count ->
    [one] O { -brand-name } abre um livro por vez. O outro arquivo não foi aberto. Abra-o separadamente.
    [many] O { -brand-name } abre um livro por vez. Os outros { $count } de arquivos não foram abertos. Abra cada um separadamente.
   *[other] O { -brand-name } abre um livro por vez. Os outros { $count } arquivos não foram abertos. Abra cada um separadamente.
}

reader-pages-left-chapter = { $count ->
    [one] Falta { $shown } página no capítulo
    [many] Faltam { $shown } de páginas no capítulo
   *[other] Faltam { $shown } páginas no capítulo
}
reader-pages-left-chapter-last = Última página do capítulo
reader-pages-left-book = { $count ->
    [one] Falta { $shown } página no livro
    [many] Faltam { $shown } de páginas no livro
   *[other] Faltam { $shown } páginas no livro
}
reader-private-nothing-saved = Nada é salvo
reader-private-saved-page = Sua posição salva continua na p. { $page }
reader-private-saved-place = Sua posição salva continua onde estava
reader-back-to-place = Voltar a { $place }

reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · esta página
reader-bookmark-here = esta página
reader-bookmark-tip-private = Nenhum marcador na leitura privada
reader-bookmark-tip-remove = Remover marcador · { $shortcut }
reader-bookmark-tip-add = Adicionar marcador · { $shortcut }
reader-full-screen = Tela cheia
reader-full-screen-tip = Tela cheia · { $shortcut }
reader-full-screen-exit = Sair da tela cheia
reader-full-screen-exit-tip = Sair da tela cheia · { $shortcut }
reader-full-screen-spoken = Tela cheia. As barras estão ocultas. { $shortcut } sai da tela cheia.
reader-full-screen-left = Tela cheia desativada.
reader-bookmark-marks-page = Marca a página { $page }
reader-bookmarks-empty-private = A leitura privada não salva marcadores.
reader-bookmarks-empty-place = Pressione { $shortcut } para marcar esta posição.
reader-bookmarks-empty-page = Pressione { $shortcut } para marcar esta página.

reader-contents-page-here = { $page } · você está aqui
reader-contents-here = você está aqui

reader-find-no-matches = Nenhum resultado
reader-find-position = { $current } de { $count }
reader-find-matches = { $count ->
    [one] { $shown } resultado
    [many] { $shown } de resultados
   *[other] { $shown } resultados
}
reader-find-count = { $count ->
    [one] { $shown } resultado · sem distinguir maiúsculas, também dentro de palavras
    [many] { $shown } de resultados · sem distinguir maiúsculas, também dentro de palavras
   *[other] { $shown } resultados · sem distinguir maiúsculas, também dentro de palavras
}
reader-find-place-page = p. { $page }

reader-lookup-download = Baixar { $name }
reader-lookup-stop = Parar
reader-lookup-try-again = Tentar novamente
reader-lookup-not-ready = Nenhum dicionário está pronto
reader-lookup-downloading = Baixando { $name }
reader-lookup-ready = Dicionário pronto: { $name }
reader-lookup-stop-spoken = Parar o download de { $name }
reader-lookup-getting-ready-spoken = Preparando { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] O Windows não tem um dicionário próprio.
   *[other] O Linux não tem um dicionário próprio.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] O Windows não tem um dicionário próprio. { $offer }
   *[other] O Linux não tem um dicionário próprio. { $offer }
}
reader-lookup-offer = { $name } funciona offline.
reader-lookup-offer-language = { $name } funciona offline, em { $language }.
reader-lookup-offer-size = { $name } funciona offline: download único de cerca de { $size }.
reader-lookup-offer-language-size = { $name } funciona offline, em { $language }: download único de cerca de { $size }.
reader-lookup-speaking-voice = Falando, { $voice }
reader-lookup-speaking = Falando

reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
reader-open-away = { $title } não está disponível offline. O livro abre quando a biblioteca dele voltar.
reader-open-away-no-title = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
reader-key-selected = { $words }, selecionado
reader-end-of-book = Fim do livro
reader-start-of-book = Início do livro
reader-caret-cell = Linha { $row }, coluna { $column }
reader-caret-cell-header = Linha { $row }, coluna { $column }, { $header }
reader-caret-highlight = Destaque { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Consultar “{ $text }”
reader-find-label = Buscar “{ $text }” no livro

reader-text-size = { $size } pt
reader-spacing-normal = Normal
reader-spacing-custom = Personalizado
reader-font-failed = Não foi possível adicionar “{ $name }”. { $reason }

reader-private = Leitura privada · nada é salvo
reader-private-spoken = Leitura privada: nada é salvo
reader-back-library = Biblioteca
reader-back-library-tip = Voltar à biblioteca
reader-back-book-tip = Voltar ao livro
reader-back-book-spoken = Voltar a { $title }
reader-back-book-spoken-tip = Fecha este livro e volta para onde você o abriu
reader-aa = Aa
reader-contents = Sumário
reader-find = Buscar
reader-find-tip = Buscar neste livro { $shortcut }
reader-text = Texto
reader-text-tip = Texto e layout
reader-contents-holds = Os capítulos e os marcadores
reader-text-holds = O tamanho, a cor da página, o estilo, a fonte, o espaçamento e o layout
reader-keys-spoken = As teclas de seta para cima e para baixo leem uma linha. Page Down vira a página. Tab vai para o próximo link ou nota, e Return o segue. Shift com uma tecla de seta seleciona texto, e { $word } seleciona uma palavra. { $start } vai para o início do livro, e { $end } vai para o fim do livro. { $page } vai para uma página pelo número. { $menu } abre o menu do texto. { $toolbar } vai para a barra de ferramentas. { $tab ->
    [highlights] { $highlights } abre os destaques do livro. F1 repete estas teclas.
   *[none] F1 repete estas teclas.
}
reader-previous-page = Página anterior
reader-next-page = Próxima página
reader-loading = Carregando…

reader-contents-close = Fechar
reader-contents-close-spoken = Fechar o painel do sumário
reader-contents-tab = Sumário
reader-bookmarks-tab = Marcadores
reader-contents-no-match = Nenhum capítulo tem este nome
reader-contents-filter-spoken = { $count ->
    [one] { $count } capítulo: { $first }. Seta para baixo vai até ele.
    [many] { $count } de capítulos, o primeiro: { $first }. Seta para baixo vai até eles.
   *[other] { $count } capítulos, o primeiro: { $first }. Seta para baixo vai até eles.
}
reader-contents-panel = Sumário
reader-contents-tabs = Sumário e marcadores
reader-contents-panel-spoken = As abas Sumário e Marcadores ficam no topo do painel.
reader-contents-row-page = { $title }, página { $page }
reader-contents-row-page-here = { $title }, página { $page }, você está aqui
reader-contents-row-here = { $title }, você está aqui
reader-contents-parts = Partes de { $title }
reader-bookmarks-none = Nenhum marcador ainda
reader-bookmark-remove-tip = Remover marcador
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab ou { $menu } vai para Remover.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Marcador removido
reader-bookmark-remove-spoken = Remover marcador: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Remover marcador: { $title }
reader-bookmark-added = Marcador adicionado
reader-bookmark-added-page = Marcador adicionado na página { $page }
reader-bookmark-added-spread = Marcador adicionado no início da página { $page }, na página dupla de { $page } a { $last }
reader-bookmarks-none-spoken = Nenhum marcador ainda. { $line }
reader-highlights-tab = Destaques
reader-highlights-tab-tip = Destaques { $shortcut }
reader-contents-panel-highlights = Sumário, marcadores e destaques
reader-contents-tabs-highlights = Sumário, marcadores e destaques
reader-contents-panel-highlights-spoken = As abas Sumário, Marcadores e Destaques ficam no topo do painel.
reader-highlights-list = Destaques deste livro
reader-highlight-row-spoken = Destaque { $colour }, { $chapter }, página { $page }: { $text }
reader-highlight-row-spoken-about = Destaque { $colour }, { $chapter }, cerca da página { $page }: { $text }
reader-highlight-row-spoken-no-page = Destaque { $colour }, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
reader-highlight-row-keys = As teclas de seta para cima e para baixo vão de um destaque a outro. Return mostra o destaque na página dele, com as cores, a nota, Copiar e Excluir.
reader-highlight-row-keys-private = As teclas de seta para cima e para baixo vão de um destaque a outro. Return mostra o destaque na página dele.
reader-highlights-none = Nenhum destaque ainda
reader-highlights-empty-line = Selecione palavras na página e escolha uma cor.
reader-highlights-empty-private = A leitura privada não cria destaques.
reader-highlights-none-spoken = Nenhum destaque ainda. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Esta cópia não tem o seu destaque
    [many] Esta cópia não tem os seus { $count } de destaques
   *[other] Esta cópia não tem os seus { $count } destaques
}
reader-highlights-not-loaded = Não foi possível carregar os destaques
reader-highlights-not-loaded-spoken = Não foi possível carregar os destaques. { $reason }
reader-highlights-try-again = Tentar novamente
reader-highlights-export = Exportar
reader-highlights-open-in-notebook = Abrir no Caderno

reader-find-previous-tip = Resultado anterior { $shortcut }
reader-find-next-tip = Próximo resultado { $shortcut }
reader-find-done = OK
reader-back-tip = Voltar para onde você estava lendo { $shortcut }
reader-back-spoken-tip = Volta para onde você estava lendo
reader-stay-here = Ficar aqui
reader-stay-spoken-tip = Torna esta página sua posição de leitura, onde o livro abre na próxima vez
reader-back-kept = Sua posição de leitura continua em { $place }. Pressione Escape e depois Tab para chegar a “Voltar a { $place }” e “Ficar aqui” no rodapé.
reader-back-offered = Você estava em { $place }. Pressione { $shortcut } para voltar para lá.
reader-stayed = Sua posição de leitura agora é aqui
reader-find-spoken-match = Resultado { $current } de { $count }: { $context }
reader-find-spoken-position = Resultado { $current } de { $count }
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
reader-find-spoken-match-keys-ended = { $total ->
    [one] Resultado { $current } de { $count }: { $context } Return o mostra na página.
    [many] Resultado { $current } de { $count }: { $context } Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
   *[other] Resultado { $current } de { $count }: { $context } Return o mostra na página, e Return novamente ou { $next } vai para o próximo resultado.
}

reader-go-to-page-pages-tip = Ir para a página… { $shortcut } · Páginas neste tamanho do texto
reader-go-to-page-title = Ir para a página
reader-go-to-page-field = Página
reader-go-to-page-go = Ir

reader-listen = Ouvir
reader-listen-tip = Ouvir · selecione uma palavra para começar dali
reader-listen-stop-tip = Parar de ouvir
reader-listen-back-to-voice = Voltar à voz
reader-listen-back-to-voice-tip = Mostrar a frase que está sendo lida
reader-listen-here = Ouvir daqui
reader-listen-here-tip = Ouvir a partir do topo desta página
reader-listen-no-voices = Ainda não há vozes em { $language }.
reader-listen-close = Fechar
reader-listen-offer-stop = Parar
reader-listen-offer-voices = Vozes…
reader-listen-offer-later = Agora não
reader-listen-offer-try-again = Tentar novamente
reader-listen-offer-download = Baixar
reader-listen-pause-tip = Pausar · Espaço
reader-listen-play-tip = Reproduzir · Espaço
reader-listen-ended = Fim do livro
reader-listen-started = Ouvindo com { $voice }. A barra de reprodução fica abaixo da página: Tab chega a ela depois do número da página.
reader-listen-started-no-voice = Ouvindo. A barra de reprodução fica abaixo da página: Tab chega a ela depois do número da página.
reader-listen-chapter = Capítulo: { $title }
reader-listen-previous = Frase anterior
reader-listen-next = Próxima frase
reader-listen-speed = Velocidade
reader-listen-voices = Vozes…
reader-listen-player = Ouvindo
reader-listen-player-chapter-left = Ouvindo, { $chapter }, { $left }
reader-listen-player-chapter = Ouvindo, { $chapter }
reader-listen-player-left = Ouvindo, { $left }
reader-listen-speed-spoken = Velocidade, { $speed }
reader-listen-voice-spoken = Voz, { $voice }
reader-listen-voice-menu = Voz
reader-listen-voice-menu-book = A voz que você escolher aqui se torna a voz deste livro.
reader-listen-voice-automatic-tip = A opção Automática escolheu { $voice }: este livro não tem voz própria. Return torna { $voice } a voz deste livro.
reader-listen-spoken-tip = Lê o livro em voz alta: a narração gravada dele, se houver, senão uma voz.

reader-lookup-phrases = Expressões
reader-lookup-derivatives = Derivados
reader-lookup-origin = Origem
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Por exemplo: { $example }
reader-lookup-spoken-parent = Da entrada { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = Em Minhas palavras
reader-lookup-save = Salvar em Minhas palavras
reader-lookup-unsave-tip = Remover de Minhas palavras
reader-lookup-looked-up = Forma consultada:{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Nenhuma entrada nos dicionários deste Mac.
   *[other] Nenhuma entrada nos dicionários deste computador.
}
reader-lookup-turn-on-more = Ative mais dicionários em Dicionário › Ajustes.
reader-lookup-settings-path = Ajustes › Leitura › Consultar
reader-lookup-listen-tip = Ouvir daqui
reader-menu-highlight = Destacar
reader-menu-add-note = Adicionar nota
reader-menu-edit-note = Editar nota
reader-menu-copy = Copiar
reader-menu-delete-highlight = Excluir destaque
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } de “{ $start }” a “{ $end }”
reader-menu-spoken-note = { $menu }, com a nota “{ $note }”
reader-menu-spoken-no-note-first = { $target }, sem nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, sem nota, de “{ $start }” a “{ $end }”
reader-menu-target-selection = Seleção
reader-menu-target-highlight = Destaque
reader-menu-target-highlight-colour = Destaque { $colour }
reader-menu-add-note-colour-spoken = Adicionar nota ou alterar a cor
reader-menu-edit-note-colour-spoken = Editar nota ou alterar a cor
reader-menu-look-up-spoken = Consultar a palavra “{ $word }”
reader-menu-no-text = Nenhum texto aqui. Selecione texto com Shift e uma tecla de seta e, depois, pressione a tecla de menu.
reader-note-placeholder = Escrever uma nota.
reader-find-placeholder = Pesquisar no livro
reader-contents-placeholder = Buscar um capítulo

reader-highlight-colour = Cor
reader-highlight-popover = Destaque
reader-highlight-popover-spoken = Escape volta à página; o destaque permanece.
reader-highlight-delete = Excluir destaque
reader-highlight-copy = Copiar
reader-highlight-add-note = Adicionar nota
reader-highlight-edit-note = Editar nota
reader-highlight-edit-note-tip = Editar nota
reader-note-new-line = { $shortcut } para uma nova linha
reader-note-editor-spoken = { $shortcut } para uma nova linha. A cor do destaque fica antes da nota: pressione { $back } duas vezes.
reader-note-cancel = Cancelar
reader-note-save = Salvar nota
reader-note-cancel-spoken-tip = Deixa a nota como estava. Uma nova cor já está salva.
reader-note-save-spoken-tip = Salva a nota. Uma nova cor já está salva.
reader-note-saved = Nota salva
reader-highlight-saved-no-note = Destaque salvo sem nota
reader-highlight-colour-saved = O destaque agora é { $colour }
reader-highlight-made = Destaque { $colour } criado: “{ $text }”
reader-highlight-made-no-text = Destaque { $colour } criado
reader-highlight-not-saved = O destaque não foi salvo. { $reason }
reader-highlight-colour-not-saved = A cor do destaque não foi salva. { $reason }
reader-highlight-not-deleted = O destaque não foi excluído. { $reason }
reader-highlight-not-restored = O destaque não foi restaurado. { $reason }
reader-note-not-saved = A nota não foi salva. { $reason }
reader-setting-not-saved = O ajuste não foi salvo. { $reason }
reader-font-not-removed = A fonte não foi removida. { $reason }
reader-bookmark-not-saved = O marcador não foi salvo. { $reason }
reader-bookmark-not-removed = O marcador não foi removido. { $reason }
reader-word-not-saved = A palavra não foi salva. { $reason }
reader-word-not-removed = A palavra não foi removida. { $reason }
reader-place-not-saved = Sua posição não foi salva. { $reason }
reader-chapter-not-loaded = Não foi possível carregar o capítulo. { $reason }
reader-word-not-looked-up = A palavra não foi pesquisada no dicionário. { $reason }
reader-search-stopped = A pesquisa parou. { $reason }
reader-listen-not-started = A leitura em voz alta não foi iniciada. { $reason }
reader-listen-not-stopped = A leitura em voz alta não foi interrompida. { $reason }
reader-listen-not-moved = A leitura em voz alta não passou para o outro ponto. { $reason }
reader-listen-voice-not-changed = A voz não foi alterada. { $reason }
reader-listen-not-followed = A página não acompanhou a voz. { $reason }
reader-selection-add-note = Adicionar nota
reader-selection-private = Nenhum destaque na leitura privada
reader-selection-copy-tip = Copiar { $shortcut }
reader-selection-find = Buscar no livro
reader-selection-look-up = Consultar · ou mantenha uma palavra pressionada
reader-selection-listen = Ouvir daqui
reader-footnote-go-to-note = Ir para a nota
reader-picture-title = Imagem
reader-picture-opens = Abre a imagem na janela inteira
reader-picture-back = Voltar à página
reader-picture-back-tip = Voltar à página · Esc
reader-picture-fit = Voltar ao tamanho ajustado · { $shortcut }
reader-picture-keys = Escape volta à página. { $larger } amplia a imagem, e as teclas de seta a movem.
reader-notes-heading = Notas
reader-text-font = Fonte
reader-text-spacing = Espaçamento
reader-text-layout = Layout
reader-text-add-font-prompt = Adicionar
reader-text-remove-font = Remover fonte
reader-text-add-font = Adicionar fonte…
reader-text-font-missing = Não está neste computador
reader-text-smaller = Texto menor
reader-text-larger = Texto maior
reader-text-page-colour = Cor da página
reader-text-choice-place-spoken = { $index } de { $count }
reader-text-page-app-tip = Segue a aparência clara ou escura do app
reader-text-customize-row = Personalizar
reader-text-customize-title = Personalizar
reader-text-customize-spoken = Personalizar, fonte { $font }, visualização { $view }
reader-text-customize-tip = Abre a fonte, o espaçamento e o layout.
reader-text-page = Página
reader-text-style = Estilo
reader-text-fonts-note = Atkinson foi criada para baixa visão. Lexend foi criada para facilitar a leitura.
reader-text-font-low-vision-spoken = Criada para baixa visão, { $index } de { $count }
reader-text-font-easier-reading-spoken = Criada para facilitar a leitura, { $index } de { $count }
reader-text-page-app-spoken = Segue o tema do app, claro ou escuro, { $index } de { $count }
reader-text-line = Linha
reader-text-letters = Letras
reader-text-words = Palavras
reader-text-line-spoken = Espaçamento entre linhas
reader-text-letters-spoken = Espaçamento entre letras
reader-text-words-spoken = Espaçamento entre palavras
reader-text-view = Visualização
reader-text-margins = Margens
reader-text-page-turn = Virada de página
reader-text-turn-spoken = Virada de página, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = “Menos movimento” está ativado: as páginas esmaecem.
reader-text-back = Texto
reader-text-back-spoken = Voltar a Texto e layout
reader-text-reset-to-style = Redefinir para { $style }
reader-text-applies = { $system ->
    [mac] Aplica-⁠se a todos os livros deste Mac.
   *[other] Aplica-⁠se a todos os livros deste computador.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizar: a fonte, o espaçamento e o layout. Aplica-⁠se a todos os livros deste Mac.
   *[other] Personalizar: a fonte, o espaçamento e o layout. Aplica-⁠se a todos os livros deste computador.
}
reader-opening = Abrindo o livro
reader-file-not-in-library = Fora da sua biblioteca
reader-file-not-in-library-tip = Nada é salvo até o livro estar em uma biblioteca
reader-add-menu-heading = Adicionar a
reader-notice-dismiss = Dispensar

reader-toc-section = Seção { $number }
