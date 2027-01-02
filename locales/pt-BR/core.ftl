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

core-icon-helper-not-made = Não foi possível configurar o ícone desta cor de ênfase. Tente novamente.
core-icon-no-program = Falta uma parte do { -brand-name }, por isso não é possível configurar o ícone desta cor de ênfase. Instale o { -brand-name } novamente.
core-icon-stopped = foi interrompido
core-icon-of-the-app = A cor de ênfase { $accent } não tem ícone para baixar: ela usa o ícone do app.

core-dictionary-not-found = { $system ->
    [mac] Não há nenhum dicionário “{ $name }” neste Mac. Escolha outro dicionário.
   *[other] Não há nenhum dicionário “{ $name }” neste computador. Escolha outro dicionário.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } está neste Mac e não precisa de download.
   *[other] { $name } está neste computador e não precisa de download.
}
core-dictionary-not-removed = { $name } não foi removido. Tente novamente.

core-materials-no-tier = Não há um tamanho “{ $id }”.
core-materials-not-removed = Os materiais não foram removidos. Tente novamente.
core-script-font-not-removed = A fonte não foi removida. Tente novamente.

core-voice-not-found = Não há nenhuma voz “{ $voice }”. Escolha outra voz.
core-voice-language-needed = É necessário um idioma.
core-voice-other-language = { $voice } não fala este idioma.
core-voices-not-removed = As vozes não foram removidas. Tente novamente.
core-voice-did-not-load = A voz não carregou. Escolha outra voz.
core-voice-no-sample = { $voice } ainda não tem amostra.
core-voice-none-for-book = Nenhuma voz do idioma do livro está neste computador.
core-audiobook-cannot-start = Não foi possível começar a criar o audiolivro. Encerre outros apps e tente novamente.
core-audiobook-not-removed = O audiolivro não foi removido. Tente novamente.

core-not-a-book-file = não é um arquivo EPUB, MOBI, PDF, OEB ou de HQ
core-file-does-not-read = o arquivo está danificado ou não é um livro completo
core-file-protected = o arquivo tem proteção contra cópia, e o { -brand-name } não o abre
core-file-needs-password = o arquivo precisa de uma senha, e o { -brand-name } não o abre
core-file-changed-while-added = o arquivo mudou enquanto era adicionado; adicione o arquivo novamente
core-reader-failed = não é possível ler o arquivo: o leitor de arquivos falhou neste arquivo
core-format-already = O livro já tem um arquivo { $format }.
core-no-book-file = { $title } não tem arquivo de livro
core-no-text-to-count = O livro não tem texto para contar. A contagem de palavras e o número de páginas continuam como estavam.
core-book-gone = O livro não está mais na biblioteca. Escolha outro livro.
core-highlight-gone = O destaque não está mais no livro. Escolha outro destaque.
core-page-too-large = A página é grande demais para mostrar: { $width } x { $height } pixels. Vire a página para continuar lendo.
core-page-damaged = A página está danificada ou não é uma imagem. Vire a página para continuar lendo.
core-page-too-complex = A página é complexa demais para mostrar. Vire a página para continuar lendo.
core-page-names-files = A página usa arquivos de fora da HQ, por isso não é mostrada. Vire a página para continuar lendo.
core-book-needs-title = Um livro precisa de um título.
core-cover-not-image = A capa não é uma imagem JPEG, PNG ou GIF. Escolha outra imagem.
core-cover-no-font = O { -brand-name } não encontrou nenhuma fonte para o texto da capa. Escolha outra imagem.
core-file-has-no-cover = O arquivo do livro não tem capa.
core-bookmark-too-long = O texto do marcador é longo demais. Use um texto mais curto.

core-covers-select-books = Selecione os livros para buscar capas.
core-covers-wait = Aguarde até que as capas sejam encontradas.
core-no-metadata-source = Não há origem de metadados.
core-details-wait = Aguarde até que os detalhes sejam encontrados.

core-no-access = O macOS não deu ao { -brand-name } acesso a { $folder }. Escolha a pasta novamente.
core-command-line-no-access = O { -brand-name } não tem acesso a { $folder }. Permita a pasta em Ajustes › Bibliotecas › Linha de comando e tente novamente.

core-device-id-unreadable = O { -brand-name } não consegue ler o ID deste e-⁠reader no arquivo .readwyn/device-id. Uma versão mais recente do { -brand-name } pode tê-⁠lo gravado, ou o arquivo está danificado. O { -brand-name } mantém o arquivo e não grava no e-⁠reader. Atualize o { -brand-name } ou remova o arquivo para que o e-⁠reader passe a ser um novo dispositivo.
core-sync-state-unread = Não lido
core-sync-state-reading = Lendo
core-sync-state-finished = Concluído
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
core-sync-time-and-seconds = { $time } { $seconds } s
core-sync-progress-read-on = { $progress } · lido em { $date }
core-sync-kobo-product = Kobo (produto { $product })
core-sync-no-place = Sem posição na cópia do dispositivo ({ $reason }).
core-sync-progress-stays = O progresso fica no { -brand-name }. { $reason }
core-sync-no-epub = o livro não tem EPUB na biblioteca
core-sync-highlight-in-another-copy = o destaque está em outra cópia no dispositivo
core-sync-no-highlights-kindle = os destaques não vão para um Kindle
core-sync-out-of-date = Esta prévia está desatualizada. Abra a sincronização novamente.
core-sync-other-device = Outro dispositivo está conectado agora. Abra a sincronização novamente.
core-sync-kobo-adding-files = { $count ->
    [one] O { $maker } ainda está adicionando o livro { $files }. Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
    [many] O { $maker } ainda está adicionando { $count } de livros ({ $files }). Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
   *[other] O { $maker } ainda está adicionando { $count } livros ({ $files }). Ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente.
}
core-sync-send-first = Não está no dispositivo. Envie-⁠o primeiro pela ficha do livro.
core-sync-not-in-library = Não está nesta biblioteca.
core-sync-words-left-out = Não é possível ler as palavras de Minhas palavras do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
core-sync-highlights-left-out = Não é possível ler os destaques do dispositivo, por isso esta sincronização os deixa de fora. O resto da sincronização continua.
core-sync-ratings-left-out = Não é possível ler as avaliações do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
core-sync-collections-left-out = Não é possível ler as coleções do dispositivo, por isso esta sincronização as deixa de fora. O resto da sincronização continua.
core-sync-highlights-of-another-book = Alguns destaques do dispositivo podem ser deste livro ou de outro, por isso esta sincronização os deixa de fora. O resto da sincronização continua.
core-sync-highlights-not-written = Não é possível alterar os destaques do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações deles. O resto da sincronização continua.
core-sync-ratings-not-written = Não é possível alterar as avaliações do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
core-sync-reading-not-written = Não é possível alterar o progresso de leitura do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações dele. O resto da sincronização continua.
core-sync-collections-not-written = Não é possível alterar as coleções do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
core-sync-words-not-written = Não é possível alterar as palavras de Minhas palavras do dispositivo com segurança, por isso esta sincronização deixa de fora as alterações delas. O resto da sincronização continua.
core-sync-highlight-too-long = Um destaque ou uma nota do dispositivo é longo demais para sincronizar, por isso esta sincronização o deixa de fora. O resto da sincronização continua.
core-device-not-ejected = Não foi possível ejetar o dispositivo. Aguarde um momento e tente novamente.
core-device-in-use = Não foi possível ejetar o dispositivo: outro programa o está usando. Feche esse programa e tente novamente.
core-device-eject-timed-out = Não foi possível ejetar o dispositivo a tempo. Tente novamente.
core-device-unknown = Nenhuma biblioteca conhece este dispositivo.
core-device-not-renamed = O e-⁠reader não foi renomeado, porque a biblioteca “{ $library }” não pode salvar a alteração. { $reason }
core-device-not-forgotten = O e-⁠reader não foi esquecido, porque a biblioteca “{ $library }” não pode salvar a alteração. { $reason }
core-device-name = Dispositivo
core-device-book-not-there = Este livro não está no dispositivo. Sincronize novamente para ver os livros do dispositivo.
core-device-not-connected = O dispositivo não está conectado. Conecte-o e tente novamente.
core-backup-not-found = Não há nenhum backup com este nome. Escolha outro backup.
core-backup-other-kind = Este backup é de outro tipo de e-⁠reader. Escolha um backup deste e-⁠reader.
core-backup-other-device = Este backup é de outro e-⁠reader. Escolha um backup deste e-⁠reader.
core-kindle-converter-failed = o conversor falhou neste livro
core-kindle-no-comics = um Kindle não lê HQs
core-book-no-epub = o livro não tem arquivo EPUB
core-kindle-link-out = a pasta do livro no dispositivo é um link para fora do dispositivo
core-tolino-no-comics = um Tolino não lê HQs
core-tolino-no-file = um Tolino lê EPUB, PDF e TXT, e o livro não tem arquivo EPUB nem PDF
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
core-sync-tolino-no-book = { $count ->
    [one] { $count } destaque do notes.txt é de um livro que o { -brand-name } não encontra no Tolino, por isso esta sincronização o deixa de fora.
    [many] { $count } de destaques do notes.txt são de livros que o { -brand-name } não encontra no Tolino, por isso esta sincronização os deixa de fora.
   *[other] { $count } destaques do notes.txt são de livros que o { -brand-name } não encontra no Tolino, por isso esta sincronização os deixa de fora.
}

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

core-word-not-in-library = O livro da palavra, “{ $title }”, não está nesta biblioteca.
core-word-book-not-on-device = O livro da palavra não está no dispositivo.
core-word-book-no-readable-file = O livro da palavra, “{ $title }”, não tem no dispositivo nenhum arquivo que o { -brand-name } consiga ler.
core-word-other-library = O livro da palavra está em outra biblioteca.
core-word-title-not-on-device = O livro da palavra, “{ $title }”, não está no dispositivo.
core-word-no-book = A palavra não tem livro no { -brand-name }.

core-health-missing = Sem { $fields }
core-health-small-cover = A capa tem { $height } pixels de altura
core-health-isbn = { $why ->
    [digit] O ISBN { $isbn } tem um dígito verificador errado
    [number] Nenhum livro tem o ISBN { $isbn }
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
core-health-more-problems = { $more ->
    [one] { $first } E mais { $more } problema.
    [many] { $first } E mais { $more } de problemas.
   *[other] { $first } E mais { $more } problemas.
}
core-health-drm = O EPUB tem um arquivo criptografado que não é uma fonte
core-selection-nothing-missing = Os livros selecionados têm todos os detalhes que a Limpeza considera.
core-health-series-gap-one = { $series }: sem o livro { $number }
core-health-series-gap = { $series }: sem os livros { $first }–{ $last }
core-health-series-same = Livro { $number } de { $series }, assim como “{ $title }”
core-health-series-order = Livro { $number } publicado em { $year }, antes do livro { $before } ({ $before_year })
core-health-spelling = “{ $name }”, outra grafia de “{ $main }”
core-health-epub-not-open = O EPUB não abre: o arquivo está danificado.
core-blob-not-a-file = O arquivo do livro é um link, um pipe ou um dispositivo, não um arquivo. O { -brand-name } não o lê. Adicione o livro novamente a partir do arquivo dele.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Edição { $id } do Open Library
core-health-same-text = O texto dos livros é o mesmo
core-health-same-volume = Mesma série, número e volume
core-health-same-work = Obra { $id } do Open Library
core-health-same-title = Mesmo título e autor
core-health-same-file = Mesmo arquivo
core-health-merge-progress-changed = O progresso de uma cópia foi alterado desde a prévia. Abra “Combinar cópias…” novamente.
core-health-merge-comic-and-text = Uma HQ e um livro com texto não podem ser combinados: cada um continua sendo um livro separado. Combine só HQs ou só livros com texto.
core-health-series-book = { $series }, livro { $number }
core-health-changed-since-preview = O livro “{ $title }” foi alterado desde a prévia. Abra a verificação novamente.
core-health-title-needed = um livro precisa de um título

core-first-library = Minha biblioteca
core-library-exists = Já existe uma biblioteca chamada “{ $name }”.
core-library-newer = Uma versão mais recente do { -brand-name } criou esta biblioteca. Atualize o { -brand-name } para abri-⁠la.
core-library-damaged = Esta biblioteca está danificada, e o { -brand-name } não consegue lê-⁠la. Restaure a pasta dela a partir de um backup ou abra outra biblioteca.
core-library-unread = O { -brand-name } não consegue ler a biblioteca “{ $name }” na lista de bibliotecas do app. Uma versão mais recente do { -brand-name } pode ter gravado a entrada, ou a lista está danificada. O { -brand-name } mantém a entrada como está e abre as outras bibliotecas.
core-library-unread-nameless = O { -brand-name } não consegue ler uma biblioteca na lista de bibliotecas do app. Uma versão mais recente do { -brand-name } pode ter gravado a entrada, ou a lista está danificada. O { -brand-name } mantém a entrada como está e abre as outras bibliotecas.
core-file-unreadable = O { -brand-name } não consegue ler { $what ->
    [server] os ajustes do servidor do { -brand-name }
    [access] a lista das pastas que o readwyn-cli pode usar
    [tasks] a lista das tarefas que o { -brand-name } continua
    [connection] o arquivo da conexão com o outro dispositivo
    [devices] a lista dos dispositivos pareados
    [apps] a lista dos apps de leitura
   *[other] um arquivo dos ajustes do app
}. Uma versão mais recente do { -brand-name } pode ter gravado esses dados, ou eles estão danificados. O { -brand-name } os mantém como estão.
core-reset-file-reads = O { -brand-name } já consegue ler { $what ->
    [server] os ajustes do servidor do { -brand-name }
    [access] a lista das pastas que o readwyn-cli pode usar
    [tasks] a lista das tarefas que o { -brand-name } continua
    [connection] o arquivo da conexão com o outro dispositivo
    [devices] a lista dos dispositivos pareados
    [apps] a lista dos apps de leitura
   *[other] este arquivo
}, por isso não faz a redefinição.
core-library-last = Não é possível excluir a única biblioteca. Crie outra biblioteca primeiro.
core-library-folder-stays = A biblioteca foi excluída, mas a pasta dela continua: { $folder }. Exclua a pasta manualmente.
core-jobs-busy = A biblioteca está executando uma importação, liberando espaço ou pesquisando capas ou detalhes. Aguarde até que termine.
core-job-stopped-unexpectedly = O { -brand-name } encontrou um problema inesperado. Comece de novo.
core-job-no-converted-epub = livro { $book }: o original fica sem um EPUB 3 convertido: { $reason }
core-job-more-warnings = { $count ->
    [one] Mais { $count } aviso não é mostrado
    [many] Mais { $count } de avisos não são mostrados
   *[other] Mais { $count } avisos não são mostrados
}
core-calibre-choose-folder = Escolha a pasta da biblioteca do calibre.
core-calibre-not-a-library = { $folder } não é uma biblioteca do calibre: não tem o arquivo metadata.db. Escolha a pasta da sua biblioteca do calibre.
core-calibre-not-read = Não é possível ler { $folder }: o arquivo metadata.db está danificado ou não é um banco de dados do calibre. Abra a biblioteca no calibre para verificá-la ou escolha outra pasta.
core-calibre-too-large = Não é possível importar { $folder }: o arquivo metadata.db contém mais dados do que o { -brand-name } consegue ler. Abra a biblioteca no calibre para verificá-la ou escolha outra pasta.
core-calibre-library-name = Biblioteca do calibre
core-import-stopped = A importação parou antes do fim. Inicie-a novamente.
core-call-not-run = As bibliotecas ficaram ocupadas por um momento. Tente novamente.
core-libraries-moving = As bibliotecas estão sendo movidas para o servidor do { -brand-name } ou de volta. Tente novamente em instantes.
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
core-source-busy = { $source } está ocupado. Tente novamente em alguns minutos.
core-source-unreachable = O { -brand-name } não conseguiu contatar { $source }. Verifique a conexão com a internet.
core-source-failed = { $source } não conseguiu responder agora. Tente novamente mais tarde.
core-source-unreadable = { $source } deu uma resposta que o { -brand-name } não conseguiu ler. Tente novamente mais tarde.
core-source-cover-unreadable = A capa de { $source } não é uma imagem que o { -brand-name } possa usar. Escolha uma capa de outra origem.
core-source-not-found = { $source } não conhece este livro. Verifique o título e o autor ou tente outra origem.
core-connect-account-first = Conecte primeiro sua conta { $service }.
core-service-unreachable = O { -brand-name } não conseguiu contatar { $service }. Verifique a conexão com a internet.
core-service-busy = { $service } está ocupado. Tente novamente em alguns minutos.
core-service-failed = { $service } não conseguiu responder agora. Tente novamente mais tarde.
core-service-unreadable = { $service } deu uma resposta que o { -brand-name } não conseguiu ler. Tente novamente mais tarde.
core-service-another-book = Outro livro desta biblioteca já é sincronizado com este livro em { $service }.
core-service-access-refused = { $service } recusou o acesso. Conecte sua conta de { $service } novamente.
core-service-needs-key = Primeiro adicione uma chave de desenvolvedor para { $service } em Ajustes › Serviços de leitura.
core-service-key-blank = Digite a chave e o segredo.
core-service-key-too-long = Esta chave ou este segredo é longo demais para { $service }. Verifique os dois e salve novamente.
core-service-key-refused = { $service } não aceitou esta chave e este segredo. Verifique os dois e salve novamente.
core-goodreads-export-no-column = Este arquivo não é uma exportação da biblioteca do Goodreads: não tem a coluna “{ $column }”. Escolha o arquivo gerado por Export Library.
core-goodreads-export-not-csv = Este arquivo não é uma exportação da biblioteca do Goodreads: não é um arquivo CSV. Escolha o arquivo gerado por Export Library.
core-goodreads-export-too-large = Este arquivo é grande demais para uma importação: o { -brand-name } lê até { $size } MB e 100.000 livros. Nada foi importado. Divida o arquivo e importe cada parte.
core-service-progress-not-reading = Na última sincronização, este livro não estava na estante “currently-reading” de { $service }. Sincronize primeiro o status dele com { $service }.
core-secret-store-failed = { $system ->
    [mac] O { -brand-name } não conseguiu usar o chaveiro deste Mac. Desbloqueie o chaveiro ou permita o acesso e tente novamente.
   *[other] O { -brand-name } não conseguiu usar o armazenamento de segredos deste computador. Desbloqueie-⁠o e tente novamente.
}
core-secret-refused = O macOS não deixou o { -brand-name } ler uma chave ou um login no chaveiro. Permita o acesso e tente novamente.
core-secret-not-decrypted = O { -brand-name } não conseguiu descriptografar uma chave ou um login que salvou neste computador. O { -brand-name } mantém os dados salvos como estão.
core-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}

core-open-unreadable = O { -brand-name } não consegue abrir “{ $name }”. O arquivo está danificado ou não é um livro. Abra outra cópia do livro.
core-open-protected = O { -brand-name } não consegue abrir “{ $name }”. O arquivo tem proteção contra cópia. Abra-o em um app compatível com essa proteção, por exemplo, o app da loja que o vendeu.
core-open-needs-password = O { -brand-name } não consegue abrir “{ $name }”. O arquivo precisa de uma senha. Abra-o em um app que peça a senha, por exemplo, um leitor de PDF.
core-open-gone = “{ $name }” não está mais lá. Encontre o arquivo e abra-o novamente.
core-open-no-access = O { -brand-name } não tem acesso a “{ $name }”. Escolha o arquivo novamente para dar acesso ao { -brand-name }.
core-open-cannot-read = O { -brand-name } não consegue ler “{ $name }”. Copie o arquivo novamente e abra a cópia.
core-open-folder = “{ $name }” é uma pasta, não um arquivo de livro. Escolha um arquivo de livro.
core-open-not-a-book = “{ $name }” não é um arquivo de livro. Escolha um arquivo de livro.
core-open-too-large = “{ $name }” é grande demais para abrir: o limite é { $size } GB.
core-reader-no-epub = { $title } não tem arquivo EPUB
core-narration-no-part = Esta parte da narração não está no livro. Ouça a partir de outro ponto.
core-narration-audio = O áudio deste livro está danificado, por isso não é reproduzido.

core-omnibus-comic = “{ $title }” é uma HQ. HQs não podem ser mescladas nem divididas.
core-omnibus-no-epub = “{ $title }” não tem EPUB.
core-omnibus-two-books = Uma mesclagem precisa de dois ou mais livros.
core-omnibus-check-entry = Marque uma entrada para começar um novo livro.

core-font-unreadable = O { -brand-name } não conseguiu ler este arquivo. Escolha o arquivo de fonte novamente.
core-font-damaged = Este arquivo de fonte está danificado. Escolha outro arquivo de fonte.
core-font-exists = O { -brand-name } já tem uma fonte chamada “{ $family }”.
core-font-too-many = O { -brand-name } não pode guardar mais fontes. Remova uma fonte primeiro.
core-font-not-kept = O { -brand-name } não conseguiu guardar a fonte. Tente novamente.
core-font-not-removed = O { -brand-name } não conseguiu remover a fonte. Tente novamente.

core-smart-shelf-exists = Já existe uma estante com este nome.
core-smart-needs-name = Uma estante inteligente precisa de um nome.
core-smart-name-too-long = O nome da estante é longo demais. Use um nome mais curto.
core-smart-rules-too-long = Estas regras são longas demais. Remova algumas regras.
core-smart-needs-rule = Uma estante inteligente precisa de pelo menos uma regra, e cada regra deve estar completa.
core-smart-gone = Esta estante inteligente não existe mais. Crie uma nova estante inteligente.
core-smart-too-many = Esta biblioteca tem estantes inteligentes demais. Remova uma estante inteligente primeiro.
core-smart-name-taken = Já existe uma estante inteligente com este nome.

core-spine-none = O arquivo do livro não tem imagem de lombada.
core-spine-not-image = A lombada não é uma imagem JPEG, PNG, GIF, TIFF, WebP ou BMP. Escolha outra imagem.
core-word-none = Não há palavra para salvar.
core-notebook-search-too-long = A pesquisa é longa demais: ela pode ter no máximo { $max } caracteres.
core-service-book-error = { $title }: { $reason }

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

core-command-line-install-failed = O { -brand-name } não conseguiu instalar o readwyn-cli. Tente novamente ou copie o comando e execute-⁠o no Terminal.
core-command-line-not-in-app = O readwyn-cli faz parte do { -brand-name }.app. Instale-⁠o pelo app.
core-command-line-sandboxed = O { -brand-name } não pode instalar o readwyn-cli sozinho. Copie o comando e execute-⁠o no Terminal.
