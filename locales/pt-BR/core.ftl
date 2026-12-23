## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = O download parou: { $reason }.
core-download-unreachable = { $system ->
    [mac] este Mac não conseguiu contatar o servidor
   *[other] este computador não conseguiu contatar o servidor
}
core-download-busy = o servidor está ocupado. Tente novamente em um minuto
core-download-server-answered = o servidor não forneceu o arquivo. Tente novamente mais tarde
core-download-not-written = não é possível gravar o arquivo neste computador
core-download-not-read = não é possível ler um arquivo baixado
core-download-not-kept = não é possível guardar um arquivo baixado
core-download-lost = a conexão foi perdida
core-download-too-large = { $what ->
    [icon] o servidor enviou mais do que o tamanho do ícone
    [materials] o servidor enviou mais do que o tamanho dos materiais
    [font] o servidor enviou mais do que o tamanho da fonte
    [voice] o servidor enviou mais do que o tamanho da voz
   *[dictionary] o servidor enviou mais do que o tamanho do dicionário
}
core-download-not-expected = Um arquivo baixado não é o esperado. Tente baixá-⁠lo novamente.
core-download-cannot-start = Não foi possível iniciar o download. Encerre outros apps e tente novamente.
core-icon-gone = O servidor não tem mais este ícone. Atualize o { -brand-name } e tente novamente.
core-materials-gone = O servidor não tem mais estes materiais. Atualize o { -brand-name } e tente novamente.
core-script-font-gone = O servidor não tem mais esta fonte. Atualize o { -brand-name } e tente novamente.
core-voice-gone = O servidor não tem mais esta voz. Atualize o { -brand-name } e tente novamente.
core-dictionary-gone = O servidor não tem mais este dicionário. Atualize o { -brand-name } e tente novamente.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = Não foi possível configurar o ícone desta cor de ênfase. Tente novamente.
core-icon-no-program = Falta uma parte do { -brand-name }, por isso não é possível configurar o ícone desta cor de ênfase. Instale o { -brand-name } novamente.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = foi interrompido
core-icon-of-the-app = A cor de ênfase { $accent } não tem ícone para baixar: ela usa o ícone do app.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] Não há nenhum dicionário “{ $name }” neste Mac. Escolha outro dicionário.
   *[other] Não há nenhum dicionário “{ $name }” neste computador. Escolha outro dicionário.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } está neste Mac e não precisa de download.
   *[other] { $name } está neste computador e não precisa de download.
}
core-dictionary-not-removed = { $name } não foi removido. Tente novamente.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = Não há um tamanho “{ $id }”.
core-materials-not-removed = Os materiais não foram removidos. Tente novamente.
core-script-font-not-removed = A fonte não foi removida. Tente novamente.

### The voices and Listen.

core-voice-not-found = Não há nenhuma voz “{ $voice }”. Escolha outra voz.
core-voice-language-needed = É necessário um idioma.
core-voice-other-language = { $voice } não fala este idioma.
core-voices-not-removed = As vozes não foram removidas. Tente novamente.
core-voice-did-not-load = A voz não carregou. Escolha outra voz.
core-voice-no-sample = { $voice } ainda não tem amostra.
core-voice-none-for-book = Nenhuma voz do idioma do livro está neste computador.
core-audiobook-cannot-start = Não foi possível começar a criar o audiolivro. Encerre outros apps e tente novamente.
core-audiobook-not-removed = O audiolivro não foi removido. Tente novamente.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = não é um arquivo EPUB, MOBI, PDF, OEB ou de HQ
core-file-does-not-read = o arquivo está danificado ou não é um livro completo
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = o arquivo tem proteção contra cópia, e o { -brand-name } não o abre
core-file-changed-while-added = o arquivo mudou enquanto era adicionado; adicione o arquivo novamente
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = não é possível ler o arquivo: o leitor de arquivos falhou neste arquivo
# The book has a file of this format: "The book has a PDF file already."
core-format-already = O livro já tem um arquivo { $format }.
core-no-book-file = { $title } não tem arquivo de livro
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = O livro não tem texto para contar. A contagem de palavras e o número de páginas continuam como estavam.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = O livro não está mais na biblioteca. Escolha outro livro.
core-page-too-large = A página é grande demais para mostrar: { $width } x { $height } pixels. Vire a página para continuar lendo.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = A página está danificada ou não é uma imagem. Vire a página para continuar lendo.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = A página é complexa demais para mostrar. Vire a página para continuar lendo.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = A página usa arquivos de fora da HQ, por isso não é mostrada. Vire a página para continuar lendo.
core-book-needs-title = Um livro precisa de um título.
core-cover-not-image = A capa não é uma imagem JPEG, PNG ou GIF. Escolha outra imagem.
core-file-has-no-cover = O arquivo do livro não tem capa.
core-bookmark-too-long = O texto do marcador é longo demais. Use um texto mais curto.

### Find better covers and Fetch missing details.

core-covers-select-books = Selecione os livros para buscar capas.
core-covers-wait = Aguarde até que as capas sejam encontradas.
core-no-metadata-source = Não há origem de metadados.
core-details-wait = Aguarde até que os detalhes sejam encontrados.

### The access of the app to a folder.

core-no-access = O macOS não deu ao { -brand-name } acesso a { $folder }. Escolha a pasta novamente.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = O { -brand-name } não tem acesso a { $folder }. Permita a pasta em Ajustes › Bibliotecas › Linha de comando e tente novamente.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = O { -brand-name } não consegue ler o ID deste e-⁠reader no arquivo .readwyn/device-id. Uma versão mais recente do { -brand-name } pode tê-⁠lo gravado, ou o arquivo está danificado. O { -brand-name } mantém o arquivo e não grava no e-⁠reader. Atualize o { -brand-name } ou remova o arquivo para que o e-⁠reader passe a ser um novo dispositivo.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Não lido
core-sync-state-reading = Lendo
core-sync-state-finished = Concluído
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } s
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · lido em { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (produto { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = Sem posição na cópia do dispositivo ({ $reason }).
core-sync-progress-stays = O progresso fica no { -brand-name }. { $reason }
core-sync-no-epub = o livro não tem EPUB na biblioteca
core-sync-no-highlights-kindle = os destaques não vão para um Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: os destaques não podem ir para o dispositivo: { $reason }
core-sync-out-of-date = Esta prévia está desatualizada. Abra a sincronização novamente.
core-sync-other-device = Outro dispositivo está conectado agora. Abra a sincronização novamente.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] O Kobo ainda está adicionando o livro { $files }. Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
    [many] O Kobo ainda está adicionando { $count } de livros ({ $files }). Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
   *[other] O Kobo ainda está adicionando { $count } livros ({ $files }). Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = Não está no dispositivo. Envie-⁠o primeiro pela ficha do livro.
core-sync-not-in-library = Não está nesta biblioteca.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = Não é possível ler as palavras de Minhas palavras do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = Não é possível ler os destaques do dispositivo, por isso esta sincronização os deixa de fora. O resto da sincronização continua.
core-sync-ratings-left-out = Não é possível ler as avaliações do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
core-sync-collections-left-out = Não é possível ler as coleções do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = Não é possível alterar os destaques do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações deles. O resto da sincronização continua.
core-sync-ratings-not-written = Não é possível alterar as avaliações do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
core-sync-reading-not-written = Não é possível alterar o progresso de leitura do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações dele. O resto da sincronização continua.
core-sync-collections-not-written = Não é possível alterar as coleções do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
core-sync-words-not-written = Não é possível alterar as palavras de Minhas palavras do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = Um destaque ou uma nota do dispositivo é longo demais para sincronizar, por isso esta sincronização o deixa de fora. O resto da sincronização continua.
core-device-not-ejected = Não foi possível ejetar o dispositivo. Aguarde um momento e tente novamente.
core-device-in-use = Não foi possível ejetar o dispositivo: outro programa o está usando. Feche esse programa e tente novamente.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = Não foi possível ejetar o dispositivo a tempo. Tente novamente.
core-device-unknown = Nenhuma biblioteca conhece este dispositivo.
# The name of a device that has no name.
core-device-name = Dispositivo
core-device-book-not-there = Este livro não está no dispositivo. Sincronize novamente para ver os livros do dispositivo.
core-device-not-connected = O dispositivo não está conectado. Conecte-o e tente novamente.
core-device-still-writing = O { -brand-name } ainda está gravando no dispositivo. Tente novamente quando a sincronização terminar.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = Não há nenhum backup com este nome. Escolha outro backup.
core-backup-other-kind = Este backup é de outro tipo de e-⁠reader. Escolha um backup deste e-⁠reader.
core-backup-other-device = Este backup é de outro e-⁠reader. Escolha um backup deste e-⁠reader.
core-kindle-converter-failed = o conversor falhou neste livro
core-kindle-no-comics = um Kindle não lê HQs
core-book-no-epub = o livro não tem arquivo EPUB
core-kindle-link-out = a pasta do livro no dispositivo é um link para fora do dispositivo
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = um Tolino não lê HQs
core-tolino-no-file = um Tolino lê EPUB, PDF e TXT, e o livro não tem arquivo EPUB nem PDF
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] O texto marcado de { $count } destaque não aparece exatamente uma vez no livro, por isso o destaque chega sem uma posição no livro.
    [many] O texto marcado de { $count } de destaques não aparece exatamente uma vez no livro, por isso os destaques chegam sem uma posição no livro.
   *[other] O texto marcado de { $count } destaques não aparece exatamente uma vez no livro, por isso os destaques chegam sem uma posição no livro.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] { $count } entrada do notes.txt tem uma estrutura que o { -brand-name } não conhece, por isso esta sincronização a deixa de fora.
    [many] { $count } de entradas do notes.txt têm uma estrutura que o { -brand-name } não conhece, por isso esta sincronização as deixa de fora.
   *[other] { $count } entradas do notes.txt têm uma estrutura que o { -brand-name } não conhece, por isso esta sincronização as deixa de fora.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = O armazenamento de um Tolino não informa o modelo dele.
core-tolino-lacks-firmware = Este Tolino não grava a versão do firmware no armazenamento.
core-tolino-lacks-progress = Um Tolino guarda o progresso em um banco de dados dentro do dispositivo, onde um computador não consegue acessá-⁠lo.
core-tolino-lacks-status = Um Tolino guarda o status de leitura dentro do dispositivo, onde um computador não consegue acessá-⁠lo.
core-tolino-lacks-rating = Um Tolino não guarda avaliações que um computador consiga acessar.
core-tolino-lacks-time = Um Tolino não guarda um tempo de leitura que um computador consiga acessar.
core-tolino-lacks-colours = O arquivo notes.txt de um Tolino não tem cores. Os destaques chegam em amarelo, e uma cor definida no { -brand-name } é mantida.
core-tolino-lacks-deletions = O arquivo notes.txt só cresce: um destaque que você exclui no Tolino continua no arquivo, por isso continua também no { -brand-name }.
core-tolino-lacks-highlights-to-device = Um Tolino guarda os destaques dentro do dispositivo. Um computador só consegue ler a cópia deles no notes.txt.
core-tolino-lacks-words = Um Tolino não guarda uma lista de palavras salvas que um computador consiga acessar.
core-tolino-lacks-collections = Um Tolino guarda as coleções dentro do dispositivo. Quando você envia um livro de uma estante, ele vai para uma pasta da estante, e o Tolino cria uma coleção a partir da pasta.
core-tolino-lacks-collections-old = Um Tolino guarda as coleções dentro do dispositivo, e este firmware não cria coleções a partir de pastas. Um livro que você envia vai para a pasta Books.
core-tolino-lacks-collections-unknown = Um Tolino guarda as coleções dentro do dispositivo. Este Tolino não informa a versão do firmware, por isso um livro que você envia vai para a pasta Books, onde todo firmware o encontra.

### My Words on a device.

core-word-not-in-library = O livro da palavra, “{ $title }”, não está nesta biblioteca.
core-word-book-not-on-device = O livro da palavra não está no dispositivo.
core-word-other-library = O livro da palavra está em outra biblioteca.
core-word-title-not-on-device = O livro da palavra, “{ $title }”, não está no dispositivo.
core-word-no-book = A palavra não tem livro no { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = Sem { $fields }
core-health-small-cover = A capa tem { $height } pixels de altura
core-health-isbn = { $why ->
    [digit] O ISBN { $isbn } tem um dígito verificador errado
   *[length] O ISBN { $isbn } tem o número de dígitos errado
}
core-health-series-in-title = “{ $part }” no título
core-health-title-case = { $case ->
    [upper] Título em maiúsculas
   *[lower] Título em minúsculas
}
core-health-author-case = { $case ->
    [upper] Autor em maiúsculas: { $author }
   *[lower] Autor em minúsculas: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } E mais { $more } problema.
    [many] { $first } E mais { $more } de problemas.
   *[other] { $first } E mais { $more } problemas.
}
core-health-drm = O EPUB tem um arquivo criptografado que não é uma fonte
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = Os livros selecionados têm todos os detalhes que a Limpeza considera.
core-health-series-gap-one = { $series }: sem o livro { $number }
core-health-series-gap = { $series }: sem os livros { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Livro { $number } de { $series }, assim como “{ $title }”
core-health-series-order = Livro { $number } publicado em { $year }, antes do livro { $before } ({ $before_year })
core-health-spelling = “{ $name }”, outra grafia de “{ $main }”
core-health-epub-not-open = O EPUB não abre: o arquivo está danificado.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = O arquivo do livro é um link, um pipe ou um dispositivo, não um arquivo. O { -brand-name } não o lê. Adicione o livro novamente a partir do arquivo dele.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Edição { $id } do Open Library
core-health-same-text = O texto dos livros é o mesmo
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Mesma série, número e volume
core-health-same-work = Obra { $id } do Open Library
core-health-same-title = Mesmo título e autor
core-health-same-file = Mesmo arquivo
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, livro { $number }
core-health-changed-since-preview = O livro “{ $title }” foi alterado desde a prévia. Abra a verificação novamente.
core-health-title-needed = um livro precisa de um título

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = Minha biblioteca
core-library-exists = Já existe uma biblioteca chamada “{ $name }”.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = Uma versão mais recente do { -brand-name } criou esta biblioteca. Atualize o { -brand-name } para abri-⁠la.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = O { -brand-name } não consegue ler { $what ->
    [server] os ajustes do servidor do { -brand-name }
    [access] a lista das pastas que o readwyn-cli pode usar
    [tasks] a lista das tarefas que o { -brand-name } continua
    [connection] o arquivo da conexão com o outro dispositivo
   *[other] um arquivo dos ajustes do app
}. Uma versão mais recente do { -brand-name } pode ter gravado esses dados, ou eles estão danificados. O { -brand-name } os mantém como estão.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = O { -brand-name } já consegue ler { $what ->
    [server] os ajustes do servidor do { -brand-name }
    [access] a lista das pastas que o readwyn-cli pode usar
    [tasks] a lista das tarefas que o { -brand-name } continua
    [connection] o arquivo da conexão com o outro dispositivo
   *[other] este arquivo
}, por isso não faz a redefinição.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = Não é possível excluir a única biblioteca. Crie outra biblioteca primeiro.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = A biblioteca foi excluída, mas a pasta dela continua: { $folder }. Exclua a pasta manualmente.
core-jobs-busy = A biblioteca está executando uma importação, liberando espaço ou pesquisando capas ou detalhes. Aguarde até que termine.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = O { -brand-name } encontrou um problema inesperado. Comece de novo.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = livro { $book }: o original fica sem um EPUB 3 convertido: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] Mais { $count } aviso não é mostrado
    [many] Mais { $count } de avisos não são mostrados
   *[other] Mais { $count } avisos não são mostrados
}
core-calibre-choose-folder = Escolha a pasta da biblioteca do calibre.
core-calibre-not-a-library = { $folder } não é uma biblioteca do calibre: não tem o arquivo metadata.db. Escolha a pasta da sua biblioteca do calibre.
# The name of a new library of an import from calibre, if the folder has no name.
core-calibre-library-name = Biblioteca do calibre
core-import-stopped = A importação parou antes do fim. Inicie-a novamente.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = As bibliotecas passaram para outro processo antes que a chamada fosse executada. Tente novamente em instantes.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = As bibliotecas estão sendo movidas para o servidor do { -brand-name } ou de volta. Tente novamente em instantes.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] A lombada não é uma imagem JPEG, PNG ou GIF. Escolha outra imagem.
   *[cover] A capa não é uma imagem JPEG, PNG ou GIF. Escolha outra imagem.
}
core-image-too-large = { $what ->
    [spine] A imagem da lombada tem mais de { $size } MB. Escolha uma imagem menor.
   *[cover] A imagem da capa tem mais de { $size } MB. Escolha uma imagem menor.
}
core-no-device = Nenhum dispositivo está conectado.
core-no-source-cover = Nenhuma origem tem uma capa para este livro.
core-source-no-cover = { $source } não tem uma capa para este livro.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } está ocupado. Tente novamente em alguns minutos.
# The request did not reach the source.
core-source-unreachable = O { -brand-name } não conseguiu contatar { $source }. Verifique a conexão com a internet.
# The source answered with an error of its own.
core-source-failed = { $source } não conseguiu responder agora. Tente novamente mais tarde.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } deu uma resposta que o { -brand-name } não conseguiu ler. Tente novamente mais tarde.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = A capa de { $source } não é uma imagem que o { -brand-name } possa usar. Escolha uma capa de outra origem.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } não conhece este livro. Verifique o título e o autor ou tente outra origem.
core-connect-account-first = Conecte primeiro sua conta { $service }.
# The request did not reach the service.
core-service-unreachable = O { -brand-name } não conseguiu contatar { $service }. Verifique a conexão com a internet.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } está ocupado. Tente novamente em alguns minutos.
# The service answered with an error of its own.
core-service-failed = { $service } não conseguiu responder agora. Tente novamente mais tarde.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } deu uma resposta que o { -brand-name } não conseguiu ler. Tente novamente mais tarde.
core-service-another-book = Outro livro desta biblioteca já é sincronizado com este livro em { $service }.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } recusou o acesso. Conecte sua conta de { $service } novamente.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Primeiro adicione uma chave de desenvolvedor para { $service } em Ajustes › Serviços de leitura.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Digite a chave e o segredo.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = Esta chave ou este segredo é longo demais para { $service }. Verifique os dois e salve novamente.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } não aceitou esta chave e este segredo. Verifique os dois e salve novamente.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = Este arquivo não é uma exportação da biblioteca do Goodreads: não tem a coluna “{ $column }”. Escolha o arquivo gerado por Export Library.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = Este arquivo não é uma exportação da biblioteca do Goodreads: não é um arquivo CSV. Escolha o arquivo gerado por Export Library.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = Este arquivo é grande demais para uma importação: o { -brand-name } lê até { $size } MB e 100.000 livros. Nada foi importado. Divida o arquivo e importe cada parte.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = Na última sincronização, este livro não estava na estante “currently-reading” de { $service }. Sincronize primeiro o status dele com { $service }.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] O { -brand-name } não conseguiu usar o chaveiro deste Mac. Desbloqueie o chaveiro e tente novamente.
   *[other] O { -brand-name } não conseguiu usar o armazenamento de segredos deste computador. Desbloqueie-⁠o e tente novamente.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = O { -brand-name } não consegue abrir “{ $name }”. O arquivo está danificado ou não é um livro. Abra outra cópia do livro.
core-open-gone = “{ $name }” não está mais lá. Encontre o arquivo e abra-o novamente.
core-open-no-access = O { -brand-name } não tem acesso a “{ $name }”. Escolha o arquivo novamente para dar acesso ao { -brand-name }.
core-open-cannot-read = O { -brand-name } não consegue ler “{ $name }”. Copie o arquivo novamente e abra a cópia.
core-open-folder = “{ $name }” é uma pasta, não um arquivo de livro. Escolha um arquivo de livro.
core-open-not-a-book = “{ $name }” não é um arquivo de livro. Escolha um arquivo de livro.
core-open-too-large = “{ $name }” é grande demais para abrir: o limite é { $size } GB.
core-reader-no-epub = { $title } não tem arquivo EPUB
core-narration-no-part = Esta parte da narração não está no livro. Ouça a partir de outro ponto.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = O áudio deste livro está danificado, por isso não é reproduzido.

### Merge and split of books.

core-omnibus-comic = “{ $title }” é uma HQ. HQs não podem ser mescladas nem divididas.
core-omnibus-no-epub = “{ $title }” não tem EPUB.
core-omnibus-two-books = Uma mesclagem precisa de dois ou mais livros.
core-omnibus-check-entry = Marque uma entrada para começar um novo livro.

### The fonts of the reader.

core-font-unreadable = O { -brand-name } não conseguiu ler este arquivo. Escolha o arquivo de fonte novamente.
core-font-damaged = Este arquivo de fonte está danificado. Escolha outro arquivo de fonte.
core-font-exists = O { -brand-name } já tem uma fonte chamada “{ $family }”.
core-font-too-many = O { -brand-name } não pode guardar mais fontes. Remova uma fonte primeiro.
core-font-not-kept = O { -brand-name } não conseguiu guardar a fonte. Tente novamente.
core-font-not-removed = O { -brand-name } não conseguiu remover a fonte. Tente novamente.

### Smart shelves.

core-smart-shelf-exists = Já existe uma estante com este nome.
core-smart-needs-name = Uma estante inteligente precisa de um nome.
core-smart-name-too-long = O nome da estante é longo demais. Use um nome mais curto.
core-smart-rules-too-long = Estas regras são longas demais. Remova algumas regras.
core-smart-needs-rule = Uma estante inteligente precisa de pelo menos uma regra, e cada regra deve estar completa.
core-smart-gone = Esta estante inteligente não existe mais. Crie uma nova estante inteligente.
core-smart-too-many = Esta biblioteca tem estantes inteligentes demais. Remova uma estante inteligente primeiro.
core-smart-name-taken = Já existe uma estante inteligente com este nome.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = O arquivo do livro não tem imagem de lombada.
core-spine-not-image = A lombada não é uma imagem JPEG, PNG, GIF, TIFF, WebP ou BMP. Escolha outra imagem.
core-word-none = Não há palavra para salvar.
core-notebook-search-too-long = A pesquisa é longa demais: ela pode ter no máximo { $max } caracteres.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = Americano
core-accent-brazilian = Brasileiro
core-accent-british = Britânico
core-accent-british-scottish = Britânico · Escocês
core-accent-chinese = Chinês
core-accent-czech = Tcheco
core-accent-dutch = Holandês
core-accent-finnish = Finlandês
core-accent-flemish = Flamengo
core-accent-french = Francês
core-accent-german = Alemão
core-accent-italian = Italiano
core-accent-polish = Polonês
core-accent-russian = Russo
core-accent-spanish = Espanhol

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = O { -brand-name } não conseguiu instalar o readwyn-cli. Tente novamente ou copie o comando e execute-⁠o no Terminal.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = O readwyn-cli faz parte do { -brand-name }.app. Instale-⁠o pelo app.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = O { -brand-name } não pode instalar o readwyn-cli sozinho. Copie o comando e execute-⁠o no Terminal.
