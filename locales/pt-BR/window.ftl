## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Biblioteca
window-place-notebook = Caderno
window-place-stats = Estatísticas
window-place-health = Limpeza
window-place-sync = Sincronização
window-place-settings = Ajustes
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Biblioteca, { $shown } livro
    [many] Biblioteca, { $shown } de livros
   *[other] Biblioteca, { $shown } livros
}
window-place-notebook-spoken = { $count ->
    [one] Caderno, { $shown } destaque
    [many] Caderno, { $shown } de destaques
   *[other] Caderno, { $shown } destaques
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] { $shown } palavra
    [many] { $shown } de palavras
   *[other] { $shown } palavras
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Minhas palavras e suas notas sobre os livros
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] { $count } livro concluído. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
    [many] { $count } de livros concluídos. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
   *[other] { $count } livros concluídos. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] { $count } livro · Ver seu ano
    [many] { $count } de livros · Ver seu ano
   *[other] { $count } livros · Ver seu ano
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Ver seu ano
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: Ejetar dispositivo, as opções deste dispositivo e a revisão das alterações dele.
window-place-health-spoken = { $count ->
    [one] Limpeza, { $shown } resultado
    [many] Limpeza, { $shown } de resultados
   *[other] Limpeza, { $shown } resultados
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Mostrar barra lateral
window-sidebar = Barra lateral
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Pesquisar títulos, autores, séries
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Pesquisar títulos, autores, séries
window-shelf-name-placeholder = Nova estante
window-find-author-placeholder = Buscar um autor
window-find-tag-placeholder = Buscar uma etiqueta
window-review-placeholder = O que você achou do livro?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 diz as teclas da janela.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Nenhuma biblioteca
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, uma biblioteca de { $device }, acesso: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Mudar para outra ou criar uma nova
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = Escolha uma biblioteca. Seu acesso: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotecas neste Mac
   *[other] Bibliotecas neste computador
}
window-create-library = Criar biblioteca…
window-import-calibre = Importar do calibre…
window-use-libraries-here = { $system ->
    [mac] Usar as bibliotecas deste Mac
   *[other] Usar as bibliotecas deste computador
}
window-use-libraries-other = Usar as bibliotecas em outro computador…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Gerenciar bibliotecas…
# The title of the device card without a device.
window-no-device = Nenhum dispositivo
# The buttons of a request to pair.
window-pair-deny = Negar
window-pair-allow = Permitir
window-device-access = Dar acesso…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Abrir Sincronização
window-device-review = Revisar alterações
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Mais opções deste dispositivo
window-device-more-spoken = Mais opções de { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Sincronização
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Ejetar { $name }
window-importing-calibre = Importando do calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Parar a importação do calibre e encerrar?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Parar a importação do { $device } e encerrar?
window-quit-importing-text = { $count ->
    [one] A importação é interrompida depois do livro atual. { $count } livro que chegou continua em “{ $library }”.
    [many] A importação é interrompida depois do livro atual. Os { $count } de livros que chegaram continuam em “{ $library }”.
   *[other] A importação é interrompida depois do livro atual. Os { $count } livros que chegaram continuam em “{ $library }”.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Parar as importações e encerrar?
window-quit-imports-text = Cada importação é interrompida depois do seu livro atual. Os livros que chegaram continuam nas suas bibliotecas.
window-quit-importing-keep = Continuar importando
window-quit-importing-quit = Parar e encerrar
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Parando a importação…
window-waiting-to-send = Aguardando envio

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Leitura privada
# The badge of the card. It shows in capitals.
window-guest-badge = CONVIDADO
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Conectado a { $name }
window-guest-unreachable-line = Não é possível contatar { $name }
window-guest-open = Abrir e ler todos os livros
window-guest-nothing-saved = Nada é salvo: nenhum progresso, destaque ou avaliação

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Erro
window-toast-dismiss = Dispensar
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Desfazer
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Desfazer está no aviso.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Abrindo o seletor de arquivos…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, bibliotecas em { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Escolha uma biblioteca. O nível Leitura permite definir o status de leitura de um livro, guardar sua posição, destacar, manter livros offline e sincronizar um Kobo.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Abre Outros dispositivos em Ajustes: a conexão, seu acesso e Desconectar.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } está na barra lateral: pressione { $back } três vezes a partir da pesquisa.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } pede para se conectar, com o número de pareamento { $number }. Permitir e Negar estão na barra lateral: pressione { $back } a partir da pesquisa para chegar até eles. Em Outros dispositivos, em Ajustes, também é possível escolher o acesso desse dispositivo.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Mostrando as bibliotecas em { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = A janela agora mostra { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab vai da barra lateral para a pesquisa e os livros, e { $back } volta. A barra lateral contém a Biblioteca, o Caderno com seus destaques e Minhas palavras, as Estatísticas e a Sincronização, com a revisão de um e-⁠reader e Ejetar dispositivo. As teclas de seta vão de livro em livro, e Return abre a ficha de um livro. { $menu } abre o menu de um livro. { $search } vai para a pesquisa. { $add } adiciona livros. { $settings } abre os Ajustes, com as vozes, os e-⁠readers e os outros dispositivos. Escape volta à biblioteca. F1 repete estas teclas.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Nas abas, as teclas de seta para a esquerda e para a direita mostram Destaques ou Minhas palavras. Tab vai para a pesquisa, os livros e a lista. Na lista, as teclas de seta para cima e para baixo vão de item em item. Em um destaque, Return vai para as ações dele. Em uma palavra, Return mostra a entrada completa, e Tab vai para Remover. Escape volta à biblioteca. F1 repete estas teclas.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab percorre as ações do livro e vai até as abas dele, e { $back } volta. Nas abas, as teclas de seta para a esquerda e para a direita mostram Visão geral, Destaques, Resenha e Detalhes. Visão geral contém as estantes do livro. Escape volta à biblioteca. F1 repete estas teclas.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab vai para a próxima caixa de seleção ou seção, e { $back } volta. Espaço marca uma caixa de seleção ou escolhe uma opção. Em uma seção de opções, as teclas de seta para a esquerda e para a direita vão de opção em opção. Escape fecha o filtro. F1 repete estas teclas.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab percorre esta página e depois a barra lateral, e { $back } volta. Escape volta à biblioteca. { $search } vai para a pesquisa. { $settings } abre os Ajustes. F1 repete estas teclas.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = Não foi possível iniciar o { -brand-name }
window-start-failed-text = { $reason } Encerre o { -brand-name } e abra-⁠o novamente.
window-start-failed-quit = Encerrar
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = O sistema não abriu uma janela para o { -brand-name }.
