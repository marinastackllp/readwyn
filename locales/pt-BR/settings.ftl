## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Texto
settings-accessibility-seeing = Visão
settings-accessibility-motion = Movimento
settings-accessibility-sound = Som
settings-larger-text = Texto maior
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Texto maior no app e nos livros. Também no menu Visualizar.
   *[other] Texto maior no app e nos livros. { $larger } e { $smaller } também o alteram.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Desativado
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } de { $count }
settings-easy-books = Livros de fácil leitura
settings-easy-books-explanation = Os livros abrem no estilo Legível do leitor: uma fonte fácil de ler, com mais espaço. Outra fonte, outro espaçamento ou outra margem o desativa.
settings-stronger-contrast = Contraste mais forte
settings-stronger-contrast-explanation = Bordas e linhas mais fortes e a página Alto contraste no leitor.
settings-shapes = Formas, não apenas cores
settings-shapes-explanation = O status de leitura e os erros mostram uma forma ou uma palavra.
settings-less-motion = Menos movimento
settings-less-motion-explanation = Sem curvatura de página e sem deslizamentos. A biblioteca 3D esmaece em vez de deslizar.
settings-sound-cues = Sinais sonoros na biblioteca 3D
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Ouça a borda de uma prateleira, o fim de uma fileira e uma porta, a partir de onde estão.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Começa com o valor de “Aumentar contraste” deste Mac.
    [windows] Começa com o valor de “Temas de contraste” deste computador.
   *[other] Começa com o valor de “Alto contraste” deste computador.
}
settings-motion-system = { $system ->
    [mac] Começa com o valor de “Reduzir movimento” deste Mac.
    [windows] Começa com o valor de “Efeitos de animação” deste computador.
   *[other] Começa com o valor das animações da área de trabalho.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Começa com o valor de “Diferenciar sem cor” deste Mac.
# The line at the foot of the tab.
settings-accessibility-foot = As alterações são aplicadas imediatamente.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Natural
settings-voice-standard = Padrão

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Nome
settings-mod-save = Salvar
settings-mod-cancel = Cancelar
settings-mod-settings = Ajustes
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Abre um menu de opções.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Salvo. Uma alteração em Ajustes é aplicada imediatamente.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Tema
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = As cores das janelas. Um livro também as usa, a menos que você o abra e escolha outra cor de página em Texto.
settings-appearance-accent-colour = Cor de ênfase
settings-appearance-show-progress-under-covers = Mostrar progresso sob as capas
settings-appearance-bar-under-each-book-you = Uma barra sob cada livro que você está lendo.
settings-appearance-show-counts-sidebar = Mostrar contagens na barra lateral
settings-appearance-show-covers-larger = Mostrar capas maiores
settings-appearance-fewer-books-row-more-each = Menos livros por linha, mais de cada capa.
settings-appearance-library = Biblioteca
settings-appearance-changes-apply-right-away = As alterações são aplicadas imediatamente.
settings-appearance-about-app = Sobre o { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Atalhos de teclado
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = Ajuda do { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Introdução ao { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = aberta agora
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Abrir
settings-libraries-rename = Renomear…
settings-libraries-stop = Parar
settings-libraries-compact = Liberar espaço
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Excluir…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Mostrar no Finder
    [windows] Mostrar no Explorador de Arquivos
   *[other] Mostrar na pasta
}
settings-libraries-create = Criar
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Nome da nova biblioteca
settings-libraries-new-name-hint-spoken = Digite o nome e pressione Return para criar a biblioteca.
settings-libraries-cancel = Cancelar
settings-libraries-create-library = Criar biblioteca…
settings-libraries-import-from-calibre = Importar do calibre…
settings-libraries-libraries = Bibliotecas
settings-libraries-storage = Armazenamento
settings-libraries-app-keeps-every-change-log = O { -brand-name } guarda cada alteração em um registro, para que outros dispositivos possam se atualizar. Um livro removido fica no registro, com seus arquivos, até você liberar o espaço da biblioteca dele.
settings-libraries-compact-deletes-removed-books = Clique em Liberar espaço na linha de uma biblioteca, acima. Isso exclui definitivamente os livros removidos. Os outros livros, destaques e notas são mantidos.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Serviços de leitura
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = A sincronização com um serviço de leitura é feita na tela Sincronização, em Serviços de leitura.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Linha de comando
settings-command-line-intro = Use suas bibliotecas no Terminal, ou deixe um agente de IA usá-⁠las, com o readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Instalar…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Instalar o readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Instalando…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Instalar coloca o readwyn-cli em { $folder }, para que o Terminal o encontre pelo nome. O macOS pede sua senha.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } é outro programa. Instalar o substitui.
# The line of the group when the link leads to this app.
settings-command-line-installed = Instalado. Digite readwyn-cli help no Terminal para ver os comandos.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Copiar comando
settings-command-line-copied = Copiado
settings-command-line-copy-note = Execute este comando no Terminal para que o Terminal encontre o readwyn-cli pelo nome.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = O readwyn-cli lê livros na sua pasta Downloads. Adicione uma pasta para que ele possa ler e gravar os arquivos dela.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Adicionar pasta…
settings-command-line-allow-folder = Permitir
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Remover
settings-command-line-remove-folder-spoken = Remover { $folder }
settings-libraries-disconnect = Desconectar…
settings-libraries-allow-access-browser-then-click = Permita o acesso no navegador e clique em Concluir conexão.
settings-libraries-finish-connecting = Concluir conexão
settings-libraries-not-connected = Não conectado
settings-libraries-connect = Conectar…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Requer uma chave de desenvolvedor
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Adicionar chave…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Chave de desenvolvedor…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Chave de desenvolvedor de { $service }
settings-service-key-intro = { $service } não fornece novas chaves de desenvolvedor. Se você tem uma chave e o segredo dela, o { -brand-name } sincroniza sua conta de { $service } com eles.
# The label of the field of the key.
settings-service-key-key = Chave
# The label of the field of the secret of the key.
settings-service-key-secret = Segredo
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] O { -brand-name } verifica a chave com { $service } e a guarda no chaveiro deste Mac.
   *[other] O { -brand-name } verifica a chave com { $service } e a guarda no armazenamento de segredos deste computador.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = O { -brand-name } verifica a chave com { $service } e a guarda em { $name }.
# The note of a connected account.
settings-service-key-disconnects = Sua conta de { $service } está conectada com a chave em uso. Outra chave a desconecta: conecte novamente depois de salvar.
settings-service-key-remove = Remover chave
settings-service-key-cancel = Cancelar
settings-service-key-save = Salvar
# The button Save while the app checks the key with the service.
settings-service-key-checking = Verificando…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Espaço
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = O espaço de cada biblioteca
settings-library3d-look-speed = Velocidade do olhar
settings-library3d-slower = Mais lento
settings-library3d-faster = Mais rápido
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Movimentação
settings-library3d-materials = Materiais
settings-library3d-changes-apply-right-away = As alterações são aplicadas imediatamente.
settings-library3d-remove = Remover…
settings-library3d-stop = Parar
settings-library3d-automatic-chooses-space-from-number = O modo Automático escolhe o espaço pelo número de livros. Você pode escolher um espaço maior, não um menor: cada livro sempre tem seu lugar.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …pois o bem crescente do mundo depende em parte de atos não históricos; e se as coisas não vão tão mal para você e para mim como poderiam ter ido, isso se deve em parte ao número daqueles que viveram fielmente uma vida oculta e descansam em túmulos que ninguém visita.
settings-reading-text = Texto
settings-reading-two-pages-when-window-wide = Duas páginas quando a janela é larga
settings-reading-side-by-side-from-1000 = Lado a lado a partir de 1000 px, como um livro aberto.
settings-reading-always-one-page = Sempre uma página
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Páginas
settings-reading-turning-pages = Virada de página
settings-reading-animation = Virada de página
settings-reading-slide-cover-fade-curl-flip = Deslizar, Cobrir, Esmaecer, Curvar, Virar ou Nenhuma
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = “Menos movimento” está ativado: as páginas esmaecem.
settings-reading-turn-page-click-its-left = Virar a página com um clique no lado esquerdo ou direito
settings-reading-look-up = Consultar
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = O primeiro que tiver a palavra
settings-reading-speak = Ouvir
settings-reading-one-voice-each-language = Uma voz para cada idioma
settings-reading-font = Fonte
settings-reading-size = Tamanho
settings-reading-line-spacing = Espaçamento entre linhas
settings-reading-margins = Margens
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Tamanho do texto em pontos
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } de { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Cor da página
settings-reading-look-speed = Velocidade do olhar
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Passo { $stop } de { $count }, do mais lento ao mais rápido
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Pronto
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = As teclas de seta para cima e para baixo o movem na lista
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Pronto
settings-reading-remove = Remover…
settings-reading-stop = Parar

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Alterar…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Vozes…
settings-speak-another-language = Outro idioma…
settings-speak-open-spoken-content-settings = Abrir ajustes de Conteúdo Falado
settings-speak-stop = Parar
settings-speak-remove = Remover…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = as vozes naturais

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Nenhum e-⁠reader foi sincronizado ainda. Conecte um Kobo ou um Kindle com um cabo USB para sincronizá-⁠lo.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = O dispositivo { $name } está conectado. Ele aparece aqui após a primeira sincronização ou o primeiro envio.
settings-ereaders-connected = ● Conectado
settings-ereaders-rename = Renomear…
settings-ereaders-forget = Esquecer…
settings-ereaders-your-e-readers = Seus e-⁠readers
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Mostrar Sincronização com as alterações contadas
settings-ereaders-stay-where-i-am = Ficar onde estou
settings-ereaders-sidebar-still-shows-device-its = A barra lateral continua mostrando o dispositivo e as alterações dele.
settings-ereaders-when-e-reader-connects = Quando um e-⁠reader se conecta
settings-ereaders-sending-books = Envio de livros
settings-ereaders-convert-epub-kepub-kobo-e = Converter EPUB em KEPUB ao enviar
settings-ereaders-same-text-kobos-page-numbers = O mesmo texto, com os números de página e as estatísticas de leitura do Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Enviar livros para o Kindle como
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Livros
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = O Kindle os mostra em Livros.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = O Kindle mostra a capa do arquivo do livro.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Documentos pessoais
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = O Kindle os mostra em Documentos.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = O Kindle mostra a capa do arquivo do livro.
settings-ereaders-syncing = Sincronização
settings-ereaders-defaults-each-review-can-change = Valores padrão; cada revisão pode alterá-⁠los
settings-ereaders-merge-highlights-notes-words-instead = Mesclar destaques, notas e palavras
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Desativado: substitui esses itens, para que cada livro no destino fique exatamente como na origem.
settings-ereaders-keep-finished-books = Manter livros concluídos
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Dispositivo → { -brand-name } não altera o status, o progresso nem o tempo de leitura de um livro que está 100% lido no { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Desativado: substitui esses itens, para que cada livro no destino fique exatamente como na origem.
settings-ereaders-backups = Backups
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Antes que uma sincronização grave em um e-⁠reader, ou que um envio altere o banco de dados de um Kobo, o { -brand-name } salva neste Mac uma cópia de cada arquivo que a gravação altera.
   *[other] Antes que uma sincronização grave em um e-⁠reader, ou que um envio altere o banco de dados de um Kobo, o { -brand-name } salva neste computador uma cópia de cada arquivo que a gravação altera.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Mostrar backups no Finder
    [windows] Mostrar backups no Explorador de Arquivos
   *[other] Mostrar a pasta de backups
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Não conectado. Conecte-⁠o para restaurar um backup.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Outros backups do { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = O banco de dados do Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] { $count } arquivo: { $names }
    [many] { $count } de arquivos: { $names }
   *[other] { $count } arquivos: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } e mais { $more }
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Mostrar todos os { $count } backups
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Restaurar…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Restaurar o backup de { $time } em { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Restaurando…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Conecte { $device } para restaurar este backup.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Conecte o { $maker } deste backup para restaurá-⁠lo.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Conecte só um { $maker } para restaurar este backup.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } está conectado, mas o { -brand-name } não consegue lê-⁠lo agora. Abra Sincronização para ver o motivo.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Restaurar o backup de { $time } em { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = O banco de dados do backup substitui o banco de dados em { $device }: o Kobo perde o progresso, os destaques e as notas que recebeu depois do backup. O { -brand-name } primeiro salva o banco de dados do Kobo em um novo backup, no topo desta lista. Para desfazer a restauração, restaure esse backup.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = O backup devolve seus arquivos para { $device }: { $files }. O { $maker } perde o progresso, os destaques e as notas desses arquivos que recebeu depois do backup. O { -brand-name } primeiro salva os arquivos que a restauração substitui em um novo backup, no topo desta lista. Para desfazer a restauração, restaure esse backup.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Para manter sua leitura no { -brand-name }, sincronize Dispositivo → { -brand-name } primeiro.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Sincronizar primeiro e depois restaurar
settings-ereaders-restore-now = Restaurar sem sincronizar
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Restaurar
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = O backup de { $time } foi restaurado em { $device }. O backup de { $new } guarda o que a restauração substituiu: restaure-⁠o para desfazer a restauração.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } já tinha os arquivos do backup de { $time }. Nada mudou.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = Servidor do { -brand-name }
settings-devices-show-libraries-from = Mostrar bibliotecas de
settings-devices-your-access = Seu acesso
settings-devices-offline-books = Livros offline
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Desativado enquanto este Mac mostra as bibliotecas de outro dispositivo.
   *[other] Desativado enquanto este computador mostra as bibliotecas de outro dispositivo.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] O servidor compartilha as bibliotecas deste Mac. Escolha Este Mac acima para ativá-⁠lo e parear dispositivos.
   *[other] O servidor compartilha as bibliotecas deste computador. Escolha Este computador acima para ativá-⁠lo e parear dispositivos.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Ativado. Outros dispositivos ainda podem abrir as bibliotecas deste Mac.
   *[other] Ativado. Outros dispositivos ainda podem abrir as bibliotecas deste computador.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] O servidor compartilha as bibliotecas deste Mac. Escolha Este Mac acima para desativá-⁠lo ou parear dispositivos.
   *[other] O servidor compartilha as bibliotecas deste computador. Escolha Este computador acima para desativá-⁠lo ou parear dispositivos.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Rede
settings-devices-paired-devices = Dispositivos pareados
settings-devices-reader-apps = Apps de leitura
settings-devices-while-server-shows-who-connected = Enquanto o servidor está ativado. Mostra quem está conectado e permite parear um dispositivo.
settings-devices-loading = Carregando…
settings-devices-on = Ativado
settings-devices-off = Desativado
settings-devices-no-other-device-can-open = { $system ->
    [mac] Nenhum outro dispositivo pode abrir as bibliotecas deste Mac. Ative o servidor para compartilhá-⁠las com os dispositivos que você parear.
   *[other] Nenhum outro dispositivo pode abrir as bibliotecas deste computador. Ative o servidor para compartilhá-⁠las com os dispositivos que você parear.
}
settings-devices-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
settings-devices-another-device = Outro dispositivo
settings-devices-address = Endereço
settings-devices-connect = Conectar
settings-devices-pair = Parear
settings-devices-choose-allow-there-notification-settings = Escolha Permitir lá, na notificação ou em Ajustes › Outros dispositivos.
settings-devices-pairing-number = Número de pareamento
settings-devices-cancel = Cancelar
settings-devices-try-again = Tentar novamente
settings-devices-disconnect = Desconectar…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Remover tudo…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Porta para dispositivos
settings-devices-turn-app-server-let-other = Ative o servidor do { -brand-name } para que outros dispositivos possam se conectar.
settings-devices-devices-below-connect-again-when = Os dispositivos abaixo se conectam novamente quando ele estiver ativado.
settings-devices-turn-on = Ativar
settings-devices-deny = Negar
settings-devices-allow = Permitir
settings-devices-no-device-paired-yet = Nenhum dispositivo pareado ainda.
settings-devices-pair-a-device = Parear um dispositivo…
settings-devices-remove = Remover…
settings-devices-copy = Copiar
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Este Mac escuta apenas a si mesmo. Escolha primeiro uma rede em “Rede”.
   *[other] Este computador escuta apenas a si mesmo. Escolha primeiro uma rede em “Rede”.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Funciona uma vez, nos próximos 10 minutos, mesmo depois de clicar em OK.
settings-devices-new-code = Novo código
settings-devices-pair-a-device-2 = Parear um dispositivo
settings-devices-other-device-connect-then-code = No outro dispositivo, abra { -brand-name } › Ajustes › Outros dispositivos, escolha Outro dispositivo, digite o endereço e clique em Conectar. Depois, digite o código.
settings-devices-code = Código
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Acesso
settings-devices-done = OK

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Carregando…
settings-reader-apps-share-reader-apps-opds = Compartilhar com apps de leitura (OPDS)
settings-reader-apps-address = Endereço
settings-reader-apps-copy = Copiar
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Porta do catálogo
settings-reader-apps-other-names = Outros nomes
settings-reader-apps-other-names-example = Por exemplo: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Para um app de leitura que contata este Mac por outro nome, por exemplo, um nome do seu roteador. Separe os nomes com vírgulas. O endereço e o nome .local deste Mac sempre funcionam.
   *[other] Para um app de leitura que contata este computador por outro nome, por exemplo, um nome do seu roteador. Separe os nomes com vírgulas. O endereço e o nome .local deste computador sempre funcionam.
}
settings-reader-apps-no-reader-apps-yet-add = Nenhum app de leitura ainda. Adicione um para obter o nome de usuário e a senha dele.
settings-reader-apps-add-a-reader-app = Adicionar um app de leitura…
settings-reader-apps-currently-reading = Lendo agora
settings-reader-apps-remove = Remover…
settings-reader-apps-name = Nome
settings-reader-apps-name-helps-you-tell-reader = O nome ajuda a distinguir os apps de leitura.
settings-reader-apps-show-currently-reading = Mostrar Lendo agora
settings-reader-apps-reader-app-also-lists-books = O app de leitura também lista os livros que você está lendo agora. Ele nunca recebe seu progresso, suas avaliações ou suas resenhas.
settings-reader-apps-add = Adicionar
settings-reader-apps-cancel = Cancelar
settings-reader-apps-add-a-reader-app-2 = Adicionar um app de leitura
settings-reader-apps-app-makes-user-name-password = O { -brand-name } cria um nome de usuário e uma senha para um app de leitura. Remova o app aqui para bloqueá-⁠lo imediatamente.
settings-reader-apps-catalogue-off-turn-share-reader = O catálogo está desativado. Ative primeiro “Compartilhar com apps de leitura”.
settings-reader-apps-user-name = Nome de usuário
settings-reader-apps-password = Senha
settings-reader-apps-shows-only-now-if-you = Mostrada só desta vez. Se você a perder, remova o app de leitura e adicione-⁠o novamente.
settings-reader-apps-done = OK
settings-reader-apps-reader-app-add-opds-catalogue = No app de leitura, adicione um catálogo OPDS e digite:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Aparência
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = O idioma do app e as fontes para os idiomas dos seus livros.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Tema, cor de ênfase e a biblioteca: progresso sob as capas, contagens na barra lateral e capas maiores.
settings-state-reading = Leitura
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Texto, páginas, virada de página, consulta e Ouvir, com as vozes que leem livros em voz alta. Para outra cor de página, abra um livro e escolha-⁠a em Texto.
settings-state-accessibility = Acessibilidade
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Texto maior, livros de fácil leitura, contraste mais forte, formas, menos movimento e os sinais sonoros da biblioteca 3D.
settings-state-libraries = Bibliotecas
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Renomear e abrir bibliotecas, liberar o espaço delas no disco, criar e excluir bibliotecas, mostrar as pastas delas e importar do calibre.
settings-state-3d-library = Biblioteca 3D
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = O espaço de cada biblioteca, velocidade do olhar, movimentação e materiais. Os sinais sonoros estão em Acessibilidade.
settings-state-e-readers = E-⁠readers
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Renomear ou esquecer um e-⁠reader, o que acontece quando um e-⁠reader se conecta, o envio de livros, os valores padrão da sincronização e os backups.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Serviços de leitura
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Conectar ou desconectar o Goodreads e a chave de desenvolvedor dele. A sincronização é feita na tela Sincronização.
settings-state-other-devices = Outros dispositivos
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = As bibliotecas de outro computador, o pareamento, o servidor do { -brand-name } deste computador e os apps de leitura.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Barra de menus
    [windows] Área de notificação
   *[other] Bandeja do sistema
}
settings-state-tray-option = { $system ->
    [mac] Mostrar o ícone do { -brand-name } na barra de menus
    [windows] Mostrar o ícone do { -brand-name } na área de notificação
   *[other] Mostrar o ícone do { -brand-name } na bandeja do sistema
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] O ícone da barra de menus está oculto. Para mostrá-⁠lo novamente, ative “Mostrar o ícone do { -brand-name } na barra de menus”.
    [windows] O ícone da área de notificação está oculto. Para mostrá-⁠lo novamente, ative “Mostrar o ícone do { -brand-name } na área de notificação”.
   *[other] O ícone da bandeja do sistema está oculto. Para mostrá-⁠lo novamente, ative “Mostrar o ícone do { -brand-name } na bandeja do sistema”.
}
settings-state-colours-main-button-current-place = Colore o botão principal, o local atual e o progresso.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Colore o botão principal, o local atual, o progresso e o ícone do app no Dock.
settings-state-how-far-view-turns-when = Quanto a vista gira quando você move o mouse, ou um dedo no touchpad, enquanto o ponteiro está bloqueado.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Quanto a vista gira quando você move o mouse, ou um dedo no trackpad, enquanto o ponteiro está bloqueado.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Com “Reduzir movimento” ativado em Ajustes do Sistema › Acessibilidade › Tela, o deslizamento até um livro é um breve esmaecimento.
    [windows] Com a opção “Efeitos de animação” desativada em Configurações, o deslizamento até um livro é um breve esmaecimento.
   *[other] Com as animações desativadas nas configurações da área de trabalho, o deslizamento até um livro é um breve esmaecimento.
}
settings-state-nothing-to-free = Nada a liberar
settings-state-never-compacted = espaço nunca liberado
settings-state-on-this-mac-2 = { $system ->
    [mac] Neste Mac
   *[other] Neste computador
}
settings-state-not-on-this-mac = { $system ->
    [mac] Não está neste Mac
   *[other] Não está neste computador
}
settings-state-off = Desativado
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Outros dispositivos podem abrir as bibliotecas deste Mac. O servidor continua em execução quando você encerra o { -brand-name } e inicia com o login.
   *[other] Outros dispositivos podem abrir as bibliotecas deste computador. O servidor continua em execução quando você fecha o { -brand-name } e inicia com o login.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Outros dispositivos podem abrir as bibliotecas deste Mac enquanto o { -brand-name } está aberto. Desative e ative novamente o servidor do { -brand-name } para mantê-⁠lo em execução quando você encerrar o app.
   *[other] Outros dispositivos podem abrir as bibliotecas deste computador enquanto o { -brand-name } está aberto. Desative e ative novamente o servidor do { -brand-name } para mantê-⁠lo em execução quando você fechar o app.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Apenas este Mac pode contatar o servidor agora. Para compartilhar as bibliotecas com outro dispositivo, escolha a rede deste Mac em “Rede”.
   *[other] Apenas este computador pode contatar o servidor agora. Para compartilhar as bibliotecas com outro dispositivo, escolha a rede deste computador em “Rede”.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] O compartilhamento está pausado: este Mac está em uma rede em que você não compartilhou. Outros dispositivos nesta rede não conseguem contatá-⁠lo.
   *[other] O compartilhamento está pausado: este computador está em uma rede em que você não compartilhou. Outros dispositivos nesta rede não conseguem contatá-⁠lo.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Compartilhar nesta rede
settings-state-connected = Conectado
settings-state-never-connected = Nunca conectado
settings-state-1-week-ago = há 1 semana
settings-state-just-now = Agora mesmo
settings-state-no-code-is-open = Nenhum código aberto.
settings-state-waiting-other-device = Aguardando o outro dispositivo…
settings-state-no-libraries-yet = Nenhuma biblioteca ainda
settings-state-shelves-ratings-reviews-progress-dates = estantes, avaliações, resenhas e datas de leitura
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Ele não poderá abrir estas bibliotecas até parear novamente. O que ele salvou continua aqui.
settings-state-remove-device = Remover dispositivo
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Ele não poderá mais abrir o catálogo. Os livros que ele baixou continuam no dispositivo.
settings-state-remove-reader-app = Remover app de leitura
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = As sincronizações e as opções dele são removidas. Os livros, os destaques e os dados de leitura dele continuam nas suas bibliotecas. A próxima sincronização dele o adiciona novamente.
settings-state-forget-e-reader = Esquecer e-⁠reader
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Ele é removido deste Mac. Você pode baixá-⁠lo novamente.
   *[other] Ele é removido deste computador. Você pode baixá-⁠lo novamente.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Remover
settings-state-disconnect = Desconectar
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Este Mac volta a mostrar as próprias bibliotecas. Para conectar novamente, digite o endereço do dispositivo.
   *[other] Este computador volta a mostrar as próprias bibliotecas. Para conectar novamente, digite o endereço do dispositivo.
}
settings-state-forget = Esquecer
settings-state-remove-all-offline-books = Remover todos os livros offline?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Remover tudo
settings-state-remove-materials-3d-library = Remover os materiais da biblioteca 3D?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Excluir biblioteca
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = Ela não tem livros. Não é possível desfazer esta ação.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = Não é possível excluir a única biblioteca. Crie outra biblioteca primeiro.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Aguarde o fim da tarefa desta biblioteca.
settings-state-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
settings-state-wood-plaster-furniture-3d-libraries = A madeira, o gesso e os móveis das suas bibliotecas 3D. Uma biblioteca maior baixa apenas o que ela acrescenta.
settings-state-not-downloaded-3d-library-asks = Não baixados. A biblioteca 3D pergunta quando você a abrir.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Apenas este Mac
   *[other] Apenas este computador
}
settings-devices-all-networks = Todas as redes
settings-devices-port-number-from-1-65535 = A porta é um número de 1 a 65535.
settings-devices-read-from-device-that-keeps = Ler de um dispositivo que guarda suas bibliotecas. As bibliotecas daqui continuam como estão.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Ler de um dispositivo que guarda suas bibliotecas. O servidor do { -brand-name } não precisa estar ativado.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Iniciando…
settings-devices-stopping = Parando…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Apps de leitura como KOReader, Thorium ou Moon+ Reader podem navegar pelas bibliotecas deste Mac e baixar livros. Eles não alteram nada.
   *[other] Apps de leitura como KOReader, Thorium ou Moon+ Reader podem navegar pelas bibliotecas deste computador e baixar livros. Eles não alteram nada.
}
settings-reader-apps-turn-app-server-share-reader = Ative o servidor do { -brand-name } para compartilhar com apps de leitura.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Baixar
settings-reading-try-again = Tentar novamente

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Mover { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Fonte: { $font }
settings-reading-page-turn-spoken = Animação da virada de página: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = A animação da virada de página e a virada com um clique em um lado da página.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = O padrão para todos os e-⁠readers. “Opções deste dispositivo” na tela Sincronização de um e-⁠reader altera o padrão para esse e-⁠reader.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } de { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } de { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Para uma coluna que rola, abra um livro e escolha Rolagem em Texto, Personalizar, Layout.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Lado a lado, como um livro aberto.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Uma voz para cada idioma.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = O { -brand-name } consulta uma palavra no primeiro dicionário da lista que a tiver.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Aberta agora. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Aberta agora. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, conectado. { $line }.
settings-reading-remove-spoken = Remover { $name }…
settings-reading-stop-spoken = Parar o download de { $name }
settings-reading-download-spoken = Baixar { $name }
settings-reading-try-again-spoken = Tentar novamente o download de { $name }
settings-speak-change-spoken = Alterar a voz em { $language }…
settings-speak-play-sample = Reproduzir uma amostra da voz em { $language }
settings-speak-stop-sample = Parar a amostra da voz em { $language }
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Abrir { $name }
settings-libraries-rename-spoken = Renomear { $name }…
settings-libraries-compact-spoken = Liberar espaço em { $name }
settings-libraries-delete-spoken = Excluir { $name }…
settings-libraries-stop-spoken = Parar de liberar espaço em { $name }
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Mostrar { $name } no Finder
   *[other] Mostrar a pasta de { $name }
}
settings-libraries-disconnect-spoken = Desconectar { $name }…
settings-libraries-connect-spoken = Conectar { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Espaço 3D de { $name }: { $tier }
settings-ereaders-rename-spoken = Renomear { $name }…
settings-ereaders-forget-spoken = Esquecer { $name }…
settings-devices-listen-on-spoken = Rede: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Acesso de { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Acesso de { $name }
settings-devices-deny-spoken = Negar { $name }
settings-devices-allow-spoken = Permitir { $name }
settings-devices-remove-spoken = Remover { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Desconectar de { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Código de pareamento
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Seis dígitos. O pareamento começa após o sexto dígito.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Vazio. Por exemplo, { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Se o outro dispositivo pedir, o código de pareamento vem em seguida.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Conectado
settings-devices-unreachable-spoken = Não é possível contatá-⁠lo

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Este Mac:{ "\u00A0" }
   *[other] Este computador:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }pede para se conectar

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] { $shown } biblioteca
    [many] { $shown } de bibliotecas
   *[other] { $shown } bibliotecas
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · em “{ $volume }”
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } a liberar
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = espaço liberado: { $date }
settings-state-compacting = Liberando espaço · { $percent }%
# A day in a line, in lower case.
settings-state-today = hoje
settings-state-yesterday = ontem
settings-state-days-ago = há { $days } dias
settings-state-weeks-ago = há { $weeks } semanas
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Última conexão: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · última sincronização: { $date }
settings-state-ereader-since = { $books } · sincronizando desde { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } neste Mac
   *[other] { $size } neste computador
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = atualizado: { $date }
settings-state-kept = Parte guardada: { $size }. O download continua daí.
settings-state-offline-size = Cerca de { $size } para uso offline
settings-state-getting-ready = Preparando · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Tentando novamente…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } A parte baixada até agora ({ $size }) fica guardada.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } de { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Em execução · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Em execução. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Em { $name }
settings-state-connected-scope = Conectado · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = Remover “{ $name }”?
settings-state-forget-quoted-title = Esquecer “{ $name }”?
settings-state-remove-title = Remover { $name }?
settings-state-dictionary-leaves = { $system ->
    [mac] Isso libera { $size } neste Mac. Você pode baixá-⁠lo novamente.
   *[other] Isso libera { $size } neste computador. Você pode baixá-⁠lo novamente.
}
settings-state-voices-leave = { $system ->
    [mac] Isso libera { $size } neste Mac. Você pode baixá-⁠las novamente.
   *[other] Isso libera { $size } neste computador. Você pode baixá-⁠las novamente.
}
settings-state-disconnect-service-title = Desconectar { $name }?
settings-state-disconnect-service = O { -brand-name } para de sincronizar com { $name }. Seus livros e os dados de leitura deles são mantidos.
settings-state-disconnect-title = Desconectar de “{ $name }”?
settings-state-forget-server = { $system ->
    [mac] Este Mac esquece a chave de { $name }. Pareie novamente para usar as bibliotecas desse dispositivo. Faça isso apenas se { $name } recebeu uma nova chave, por exemplo, após uma reinstalação.
   *[other] Este computador esquece a chave de { $name }. Pareie novamente para usar as bibliotecas desse dispositivo. Faça isso apenas se { $name } recebeu uma nova chave, por exemplo, após uma reinstalação.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. As alterações feitas offline ainda vão para { $name } quando a conexão voltar.
settings-state-materials-leave = { $system ->
    [mac] Isso libera { $size } neste Mac. A biblioteca 3D pede os materiais novamente quando precisar deles.
   *[other] Isso libera { $size } neste computador. A biblioteca 3D pede os materiais novamente quando precisar deles.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Redefinir…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Redefinir
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Redefinir os ajustes do servidor do { -brand-name }?
settings-state-reset-server-settings = O servidor do { -brand-name } recebe os ajustes padrão: ele fica desativado, e outros dispositivos não conseguem se conectar até você ativá-⁠lo. Os dispositivos pareados e os apps de leitura continuam. O { -brand-name } mantém o arquivo antigo com um novo nome na mesma pasta.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Redefinir a chave deste servidor?
settings-state-reset-server-key = { $system ->
    [mac] O { -brand-name } cria uma chave nova para este Mac. Depois, cada dispositivo pareado recusa este Mac: em cada um, escolha Esquecer e pareie novamente. Os apps de leitura continuam. O { -brand-name } mantém a chave antiga com um novo nome.
   *[other] O { -brand-name } cria uma chave nova para este computador. Depois, cada dispositivo pareado recusa este computador: em cada um, escolha Esquecer e pareie novamente. Os apps de leitura continuam. O { -brand-name } mantém a chave antiga com um novo nome.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Redefinir o acesso às suas pastas?
settings-state-reset-folder-access = O { -brand-name } esquece as pastas, as bibliotecas do calibre e os e-⁠readers que você permitiu. Selecione cada um novamente quando o { -brand-name } pedir. O { -brand-name } mantém o arquivo antigo com um novo nome na mesma pasta.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = Excluir “{ $name }”?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] { $books } desta biblioteca é excluído definitivamente, com os destaques, as notas e o progresso, em todos os dispositivos. Isso libera { $size }. Não é possível desfazer esta ação.
    [many] { $books } desta biblioteca são excluídos definitivamente, com os destaques, as notas e o progresso, em todos os dispositivos. Isso libera { $size }. Não é possível desfazer esta ação.
   *[other] { $books } desta biblioteca são excluídos definitivamente, com os destaques, as notas e o progresso, em todos os dispositivos. Isso libera { $size }. Não é possível desfazer esta ação.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Mover { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Definido em { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Dispositivo encontrado: { $name }. Ele precisa conhecer este Mac primeiro.
   *[other] Dispositivo encontrado: { $name }. Ele precisa conhecer este computador primeiro.
}
settings-devices-forget-device = Esquecer { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Pedir a { $name } que permita este Mac em vez disso
   *[other] Pedir a { $name } que permita este computador em vez disso
}
settings-devices-waiting-for = Aguardando { $name }
settings-devices-unreachable-at = Não é possível contatar · { $address }
settings-devices-connected-at = Conectado · { $address }
settings-devices-asked = Você pediu { $access } a { $name }. A resposta é dada no outro dispositivo.
settings-devices-offline-note = Ative “Disponível offline” no menu … de um livro. O progresso, os destaques e as notas feitos offline vão para { $name } quando a conexão voltar.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }pede { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Agora: { $level } · { $when }
settings-devices-paired = Dispositivo pareado: { $name }.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } pede para se conectar. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Número de pareamento { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } pede { $access }. { $when }. Acesso atual: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Seu acesso: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = Dispositivo pareado: { $name }, com { $access }.
settings-devices-answer-not-paired-spoken = Dispositivo não pareado: { $name }.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } agora tem { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } mantém { $access }.
