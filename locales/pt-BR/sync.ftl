## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Status
sync-field-progress = Progresso
sync-field-rating = Avaliação
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Tempo de leitura
# What a row of the preview does.
sync-action-add = Adicionar
sync-action-update = Atualizar
sync-action-delete = Excluir
sync-action-keep = Manter
sync-action-set = Definir
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Adicionar
sync-change-update = Atualizar
sync-change-delete = Excluir
sync-change-keep = Manter
# The thing that a change changes: "Add · Note".
sync-item-note = Nota
sync-item-highlight = Destaque
sync-item-colour = Cor
sync-item-date = Data
sync-item-word = Palavra
sync-item-shelf = Estante

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Modelo
sync-feature-firmware = Versão do firmware
sync-feature-progress = Progresso
sync-feature-status = Status de leitura
sync-feature-rating = Avaliação
sync-feature-time-read = Tempo de leitura
sync-feature-progress-to-device = Progresso para o dispositivo
sync-feature-reading-to-device = Status de leitura, avaliação e tempo de leitura para o dispositivo
sync-feature-highlight-colours = Cores dos destaques
sync-feature-highlight-deletions = Exclusões de destaques
sync-feature-highlights-to-device = Destaques e notas para o dispositivo
sync-feature-my-words = Minhas palavras
sync-feature-my-words-to-device = Minhas palavras para o dispositivo
sync-feature-collections = Estantes como coleções
sync-feature-collections-to-device = Estantes para o dispositivo
# The title of a sync in the history.
sync-record-from-device = Dispositivo → { -brand-name }
sync-record-to-device = { -brand-name } → Dispositivo
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Arquivo
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = progresso
sync-carries-highlights = destaques
sync-carries-notes = notas
sync-carries-status = status
sync-carries-rating = avaliação
# How long the reader read the book.
sync-carries-time-read = tempo de leitura
sync-carries-shelves = estantes
sync-carries-my-words = Minhas palavras

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Dispositivo → { -brand-name }
sync-rules-app-device = { -brand-name } → Dispositivo
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Revisar novamente
sync-rules-review = Revisar
sync-rules-counted-again-after-last-sync = Nova contagem após a última sincronização.
sync-rules-connected = Conectado
sync-rules-app-can-see-model-books = O { -brand-name } pode ver o modelo e seus livros depois que você der acesso.
sync-rules-not-yet-added-by-device = ainda não adicionado pelo dispositivo
sync-rules-not-opened = não aberto
sync-rules-on-the-sd-card = no cartão SD
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Estantes, avaliações, resenhas e datas de leitura
sync-rules-convert-epub-kepub-when-sending = Converter EPUB em KEPUB ao enviar
sync-rules-kobos-own-format-better-page = Formato próprio do Kobo: números de página e estatísticas de leitura melhores. O texto continua o mesmo.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Enviar livros como documentos pessoais
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = O Kindle os mostra em Documentos, não em Livros.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Manter livros concluídos
sync-rules-device-app-leaves-out-status = Dispositivo → { -brand-name } não altera o status, o progresso nem o tempo de leitura de um livro que está 100% lido no { -brand-name }.
sync-rules-merge-highlights-notes-words = Mesclar destaques, notas e palavras
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Desativado: substitui esses itens, para que cada livro no destino fique exatamente como na origem.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Permita o acesso no navegador e conclua a conexão.
sync-rules-not-connected = Não conectado
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Requer uma chave de desenvolvedor · Ajustes › Serviços de leitura
sync-rules-connected-needs-access = Conectado · precisa de acesso
sync-rules-connected-up-to-date = Conectado · atualizado
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Conectado · ocupado
sync-rules-connected-in-use = Conectado · em uso
sync-rules-connected-no-permission = Conectado · sem permissão
sync-rules-connect-kobo-kindle-usb-cable = Conecte um Kobo ou um Kindle com um cabo USB
sync-rules-in-app = no { -brand-name }
sync-rules-on-the-device = no dispositivo
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Nada
sync-rules-no-note = Sem nota
sync-rules-a-shelf-in-app = uma estante no { -brand-name }
sync-rules-not-device-replacing-deletes-here = Não está no dispositivo. Ao substituir, este item é excluído daqui.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = nenhuma marcada

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Conectado.
sync-state-allow-access-browser-then-click = Permita o acesso no navegador e clique em Concluir conexão.
sync-state-disconnected = Desconectado.
sync-state-apply = Aplicar

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Sincronização
sync-screen-eject-device = Ejetar dispositivo
sync-screen-no-device-connected = Nenhum dispositivo conectado
sync-screen-connect-kobo-kindle-sync-reads = Conecte seu Kobo ou Kindle com um cabo USB. Em um Kobo, toque em Conectar na tela dele. Uma sincronização só lê o dispositivo até você revisá-⁠la.
sync-screen-options = Opções
sync-screen-your-devices = Seus e-⁠readers
sync-screen-finder-window-opens-at-device = Uma janela do Finder é aberta no dispositivo. Clique em Permitir.
sync-screen-choose-what-to-sync = Escolha o que sincronizar
sync-screen-run-either-direction-first-only = Execute primeiro qualquer um dos sentidos, ou apenas um. Você vê cada alteração antes que algo seja gravado.
sync-screen-where-two-differ-target-takes = Onde os dois diferem, o destino recebe o valor da origem.
sync-screen-so-order-matters-after-you = Por isso a ordem importa: depois que você aplica um sentido, o outro conta suas alterações novamente.
sync-screen-up-to-date = Atualizado
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Ainda não há nenhum livro nos dois lados
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Primeiro envie um livro para o { $maker }
sync-screen-how-to-send = Uma sincronização não copia livros. Na biblioteca, coloque o ponteiro sobre uma capa e clique em “{ $button }”.
# The button of the notice: it shows the library.
sync-screen-open-library = Abrir a biblioteca
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Nenhuma alteração
sync-screen-counting-changes = Contando alterações…
sync-screen-hide = Ocultar
sync-screen-show = Mostrar
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] A sincronização o ignora. Uma sincronização nunca adiciona nem remove livros do dispositivo: envie ou remova um livro pela ficha do livro.
    [many] A sincronização os ignora. Uma sincronização nunca adiciona nem remove livros do dispositivo: envie ou remova um livro pela ficha do livro.
   *[other] A sincronização os ignora. Uma sincronização nunca adiciona nem remove livros do dispositivo: envie ou remova um livro pela ficha do livro.
}
sync-screen-keep-one-app-add-its = Para manter um deles no { -brand-name }, adicione o arquivo dele com Adicionar livros. A próxima sincronização passa a incluí-⁠lo.
sync-screen-app-leaves-these-out-every = O { -brand-name } deixa estes recursos de fora de toda sincronização com este dispositivo.
sync-screen-options-for-this-device = Opções deste dispositivo
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Até a primeira sincronização ou o primeiro envio deste dispositivo, estas opções alteram os padrões de Ajustes › E-⁠readers, para todo e-⁠reader sem opções próprias.
sync-screen-reading-services = Serviços de leitura
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Desconectar…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Cancelar
sync-screen-recent-syncs = Sincronizações recentes
sync-screen-wait = Aguardar
sync-screen-stop-and-eject = Parar e ejetar
sync-screen-wait-sync-finish-before-you = Aguarde o fim da sincronização antes de desconectar o dispositivo, ou ele pode perder os destaques.
sync-screen-ejecting-the-device = Ejetando o dispositivo
sync-screen-allow = Permitir
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Renomear…
sync-screen-rename-spoken = Renomear { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Nome do dispositivo
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Salvar

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Mesclar destaques, notas e palavras
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Manter livros concluídos
sync-review-review-the-sync = Revisar a sincronização
sync-review-nothing-change-device-app-agree = Nada a alterar: o dispositivo e o { -brand-name } coincidem.
sync-review-left-out = Deixados de fora

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Experimental

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Lendo o dispositivo
sync-ui-actions-syncing = Sincronizando
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Conectando

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = dispositivo
sync-not-available = Não disponível neste { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Não disponível neste dispositivo
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = O { $maker } está ocupado
sync-blocked-held = Outro programa está usando o { $maker }
sync-blocked-no-permission = O { -brand-name } não consegue abrir o { $maker }
sync-try-again = Tentar novamente
sync-changes = { $count ->
    [one] { $count } alteração
    [many] { $count } de alterações
   *[other] { $count } alterações
}
sync-in-books = { $count ->
    [one] em { $count } livro
    [many] em { $count } de livros
   *[other] em { $count } livros
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Revisar { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Nova contagem após a última sincronização: o progresso de { $books } não retrocede mais.
sync-counted-again-many = Nova contagem após a última sincronização: o progresso de { $books } não retrocede mais.
sync-nothing-goes = Nada vai da biblioteca para este { $maker }. A lista abaixo explica o motivo.
# The same text for a device without a model name.
sync-nothing-goes-device = Nada vai da biblioteca para este dispositivo. A lista abaixo explica o motivo.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Envie e remova livros pela ficha do livro: EPUB, PDF e TXT vão para a pasta Books, e um livro de uma estante vai para uma pasta da estante. Nada mais vai para este Tolino. A lista abaixo explica o motivo.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } e { $last }
# $library is the name of the open library.
sync-bring = Traz { $list } do { $maker } para { $library }.
sync-send = Envia { $list } de { $library } para o { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = O { $maker } adiciona os livros que você enviou quando você o ejeta. Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente para enviar estas alterações.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Aplicado { $when }: { $changes }.
sync-applied-unticked = { $applied } Não marcadas: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] { $count } livro no dispositivo
    [many] { $count } de livros no dispositivo
   *[other] { $count } livros no dispositivo
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] { $count } enviado, adicionado depois que você ejetar
    [many] { $count } enviados, adicionados depois que você ejetar
   *[other] { $count } enviados, adicionados depois que você ejetar
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Ejete para adicionar { $count } livro
    [many] Ejete para adicionar { $count } de livros
   *[other] Ejete para adicionar { $count } livros
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] Há mais { $count } e-⁠reader conectado
    [many] Há mais { $count } de e-⁠readers conectados
   *[other] Há mais { $count } e-⁠readers conectados
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } livres
sync-firmware = firmware { $version }
sync-since = sincronizando desde { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] { $count } livro sincronizado
    [many] { $count } de livros sincronizados
   *[other] { $count } livros sincronizados
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Escolha o que sincronizar · { $changes }
sync-menu-sync-up-to-date = Escolha o que sincronizar · atualizado
sync-connected-over = Conectado via { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = esta biblioteca
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } em { $device } não está em { $library }
    [many] { $books } em { $device } não estão em { $library }
   *[other] { $books } em { $device } não estão em { $library }
}
sync-read-on-device = { $percent } lido no dispositivo
# A time of a sync: "Today, 14:02".
sync-today-at = Hoje, { $time }
sync-yesterday-at = Ontem, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = hoje, { $time }
sync-yesterday-at-in-line = ontem, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = hoje
sync-yesterday = ontem
sync-last-synced = última sincronização: { $when }
sync-service-line = { $what } · última sincronização: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Concluir conexão com { $name }
sync-connect = Conectar { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Adicionar chave…
# The result of a sync in the list of recent syncs.
sync-applied = Aplicado: { $changes }
sync-applied-left-out = Aplicado: { $changes } · deixadas de fora: { $left_out }
sync-books-changed = { $count ->
    [one] { $count } livro alterado
    [many] { $count } de livros alterados
   *[other] { $count } livros alterados
}
sync-connected-changes = Conectado · { $changes } para revisar
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Conectado · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] { $count } alteração do { $maker }
    [many] { $count } de alterações do { $maker }
   *[other] { $count } alterações do { $maker }
}
sync-changes-to-maker = { $count ->
    [one] { $count } alteração para o { $maker }
    [many] { $count } de alterações para o { $maker }
   *[other] { $count } alterações para o { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Conectado · { $count } livro fora desta biblioteca
    [many] Conectado · { $count } de livros fora desta biblioteca
   *[other] Conectado · { $count } livros fora desta biblioteca
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Última: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }” continua { $place }; ao mesclar, nada é excluído.
sync-on-maker = no { $maker }
sync-shelf-stays = O livro continua em “{ $shelf }” { $place }; ao mesclar, nada é excluído.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = o livro sai de { $place }
sync-collection-on = uma coleção no { $maker }
sync-moves-back = O { $maker } está à frente. Isto o faz voltar para { $to }. Execute Dispositivo → { -brand-name } primeiro para manter { $keep }.
sync-here = aqui
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · alterado { $side } depois
sync-changed-later-on = · alterado { $side } depois, em { $date }
sync-not-in-app = Não está no { -brand-name }. Ao substituir, este item é excluído do { $maker }.
sync-highlight-stays = Continua { $place }; ao mesclar, nada é excluído.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = marcadas: { $on }
sync-kept = mantidos pela mesclagem: { $kept }
sync-ticked-of = { $on } de { $all ->
    [one] { $all } alteração marcada
    [many] { $all } de alterações marcadas
   *[other] { $all } alterações marcadas
}
sync-left-out-word = Palavra · “{ $word }”
sync-left-out-highlight = Destaque · { $title }
sync-left-out-shelf = Estante · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Aplicado de { $device }: { $changes }.
sync-applied-to = Aplicado em { $device }: { $changes }.
sync-backed-up-kobo = Foi feito backup do banco de dados do dispositivo.
sync-backed-up-kindle = Foi feito backup dos arquivos do Kindle.
sync-review-subtitle = { $device } · marque o que alterar. Nada é gravado até você aplicar.
sync-quote-note = Nota: “{ $note }”
sync-still-writing = O { -brand-name } ainda está gravando no { $maker }
sync-state-sent-received = Livros enviados: { $sent }, livros recebidos: { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] { $count } livro não foi sincronizado. { $first }
    [many] { $count } de livros não foram sincronizados. O primeiro: { $first }
   *[other] { $count } livros não foram sincronizados. O primeiro: { $first }
}
sync-state-ejected = Dispositivo { $name } ejetado. Você pode desconectá-⁠lo.
sync-state-apply-changes = { $count ->
    [one] Aplicar { $count } alteração
    [many] Aplicar { $count } de alterações
   *[other] Aplicar { $count } alterações
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Selecione o dispositivo { $name }, não uma pasta.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· estes não são sincronizados
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Dar ao { -brand-name } acesso a { $name }
sync-screen-pick-once = O macOS pede que você escolha o dispositivo uma vez. O { -brand-name } se lembra dele, então você não verá isto novamente para este { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = O macOS pede que você escolha o dispositivo uma vez. O { -brand-name } se lembra dele, então você não verá isto novamente para este dispositivo.
sync-screen-select = Selecionar { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Atualizado. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Ainda não há nenhum livro nos dois lados. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Contando alterações. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Nenhuma alteração. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] { $count } livro em { $device } não está nesta biblioteca
    [many] { $count } de livros em { $device } não estão nesta biblioteca
   *[other] { $count } livros em { $device } não estão nesta biblioteca
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Alterações
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = de { $old } para { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, a adicionar
sync-review-change-changed-spoken = { $field }, a alterar
sync-review-change-deleted-spoken = { $field }, a excluir
sync-review-change-kept-spoken = { $field }, a manter
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = cerca da página { $page }
sync-review-page-spoken = página { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] { $count } estrela
    [many] { $count } de estrelas
   *[other] { $count } estrelas
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = sincronizado com o { -brand-name } desde { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Ativado: mantém os destaques, as notas e as palavras que só o lado que recebe tem. Desativado: substitui esses itens, para que cada livro fique igual na biblioteca e no { $maker }.
sync-merge-spoken-from-device = Ativado: mantém os destaques, as notas e as palavras que só a biblioteca tem. Desativado: substitui esses itens, para que cada livro na biblioteca fique exatamente como no { $maker }.
sync-merge-spoken-to-device = Ativado: mantém os destaques, as notas e as palavras que só o { $maker } tem. Desativado: substitui esses itens, para que cada livro no { $maker } fique exatamente como na biblioteca.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Ativado: mantém concluídos na biblioteca os livros que estão 100% lidos; uma sincronização do { $maker } deixa de fora o status, o progresso e o tempo de leitura deles. Desativado: recebe esses dados do { $maker }, também para um livro concluído.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Livros que não estão nesta biblioteca
sync-device-book-spoken = { $title }, de { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] status
    [many] { $count } de alterações do status
   *[other] { $count } alterações do status
}
sync-review-kind-progress = { $count ->
    [one] progresso
    [many] { $count } de alterações do progresso
   *[other] { $count } alterações do progresso
}
sync-review-kind-rating = { $count ->
    [one] avaliação
    [many] { $count } de alterações da avaliação
   *[other] { $count } alterações da avaliação
}
sync-review-kind-time-read = { $count ->
    [one] tempo de leitura
    [many] { $count } de alterações do tempo de leitura
   *[other] { $count } alterações do tempo de leitura
}
sync-review-kind-highlight = { $count ->
    [one] { $count } destaque
    [many] { $count } de destaques
   *[other] { $count } destaques
}
sync-review-kind-note = { $count ->
    [one] { $count } nota
    [many] { $count } de notas
   *[other] { $count } notas
}
sync-review-kind-colour = { $count ->
    [one] { $count } cor
    [many] { $count } de cores
   *[other] { $count } cores
}
sync-review-kind-date = { $count ->
    [one] { $count } data
    [many] { $count } de datas
   *[other] { $count } datas
}
sync-review-kind-word = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
}
sync-review-kind-shelf = { $count ->
    [one] { $count } estante
    [many] { $count } de estantes
   *[other] { $count } estantes
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · marque as alterações a sincronizar. Nada é enviado até você sincronizar.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Ainda não está em { $service }
sync-service-review-removed-on-service = Removido de { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = alterado em { $service } em { $date }
sync-service-review-ticked-changes = { $on } de { $all ->
    [one] { $all } alteração marcada
    [many] { $all } de alterações marcadas
   *[other] { $all } alterações marcadas
}
sync-service-review-sync-changes = { $count ->
    [one] Sincronizar { $count } alteração
    [many] Sincronizar { $count } de alterações
   *[other] Sincronizar { $count } alterações
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } faz estas alterações juntas.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Progresso
sync-service-review-progress-tail = { "\u00A0" }· fora da sincronização
sync-service-review-progress-note = A sincronização não envia o progresso. Para enviar o progresso de um livro, use “Enviar progresso para { $service }” no menu do livro.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · último envio: { $last }% em { $date }
sync-service-review-progress-never = { $percent }% · nunca enviado
sync-service-review-review-date = { $service } dá a uma resenha nova ou alterada a data do dia em que a recebe.
sync-service-review-fetching = Lendo suas estantes em { $service }…
sync-service-review-fetching-note = { $service } aceita uma solicitação por segundo, então uma biblioteca grande leva algum tempo.
sync-service-review-nothing = Nada a sincronizar
sync-service-review-nothing-note = Suas estantes, avaliações, resenhas e datas de leitura são iguais no { -brand-name } e em { $service }.
sync-service-review-nothing-left-out-note = Os outros livros são iguais no { -brand-name } e em { $service }.
sync-service-review-done = OK
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Status
sync-service-field-shelf = Estante
sync-service-field-rating = Avaliação
sync-service-field-review = Resenha
sync-service-field-spoilers = Spoilers
sync-service-field-date-read = Data de leitura
sync-service-spoilers-yes = Contém spoilers
sync-service-spoilers-no = Sem spoilers
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] { $count } livro mudou após a revisão e ficou de fora: sincronize novamente para vê-⁠lo.
    [many] { $count } de livros mudaram após a revisão e ficaram de fora: sincronize novamente para vê-⁠los.
   *[other] { $count } livros mudaram após a revisão e ficaram de fora: sincronize novamente para vê-⁠los.
}
sync-service-review-sync-plain = Sincronizar
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Sincronizando com { $service }…
sync-service-syncing-changes = { $count ->
    [one] { $count } alteração marcada
    [many] { $count } de alterações marcadas
   *[other] { $count } alterações marcadas
} · nada mais muda.
sync-service-syncing-send-take = Enviando { $sent ->
    [one] { $sent } livro
    [many] { $sent } de livros
   *[other] { $sent } livros
} e trazendo { $taken ->
    [one] { $taken } livro
    [many] { $taken } de livros
   *[other] { $taken } livros
}
sync-service-syncing-send = Enviando { $sent ->
    [one] { $sent } livro
    [many] { $sent } de livros
   *[other] { $sent } livros
}
sync-service-syncing-take = Trazendo { $taken ->
    [one] { $taken } livro
    [many] { $taken } de livros
   *[other] { $taken } livros
}
sync-service-syncing-note = { $service } aceita uma solicitação por segundo, então cada livro leva alguns segundos. Mantenha o app aberto até o fim da sincronização.
sync-service-syncing-button = Sincronizando…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Sincronização com { $service } concluída
sync-service-done-counts = { $sent ->
    [one] { $sent } livro enviado
    [many] { $sent } de livros enviados
   *[other] { $sent } livros enviados
}, { $received ->
    [one] { $received } livro recebido
    [many] { $received } de livros recebidos
   *[other] { $received } livros recebidos
}
sync-service-done-sent-books = { $sent ->
    [one] { $sent } livro enviado
    [many] { $sent } de livros enviados
   *[other] { $sent } livros enviados
}
sync-service-done-received-books = { $received ->
    [one] { $received } livro recebido
    [many] { $received } de livros recebidos
   *[other] { $received } livros recebidos
}
sync-service-done-nothing = Nada foi enviado nem recebido.
sync-service-done-sent = Enviados para { $service }
sync-service-done-received = Recebidos de { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
sync-service-done-didnt-sync = { " " }· estes não foram sincronizados
sync-service-done-added = Adicionado a { $service }
sync-service-left-unticked = Não marcada. Aparece novamente na próxima revisão.
sync-service-left-changed = Mudou após a revisão. Sincronize novamente para ver a alteração.
sync-service-left-while-syncing = Mudou durante a sincronização. A próxima sincronização envia a alteração.
