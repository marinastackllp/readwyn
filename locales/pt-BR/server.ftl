server-level-guest = Convidado
server-level-read = Leitura
server-level-admin = Administrador
server-level-guest-summary = Ler livros. Nada é salvo; todo livro abre em modo privado.
server-level-read-summary = Também guardar o progresso, destaques, notas e Minhas palavras, manter livros offline e sincronizar um e-⁠reader.
server-level-admin-summary = Tudo, inclusive adicionar e remover livros, editar detalhes, bibliotecas e estes ajustes.
server-level-read-summary-spoken = Ler livros e guardar o progresso, destaques, notas e Minhas palavras, manter livros offline e sincronizar um e-⁠reader.
server-level-admin-caution = Somente para um dispositivo seu. Ele pode excluir livros e bibliotecas para todos os dispositivos.
server-access = acesso de { $level }
server-ask-for = Pedir { $access }…
server-ask-name-for = Pedir { $access } a { $name }…
server-your-access-guest = Ler todos os livros em modo privado. Nada é salvo.
server-your-access-read = Ler, guardar sua posição, destacar, manter livros offline e sincronizar um e-⁠reader.
server-your-access-admin = Tudo, inclusive adicionar e remover livros, editar detalhes, bibliotecas e os ajustes do servidor.

server-key-unreadable = O { -brand-name } não consegue ler a chave armazenada deste servidor, por isso outros dispositivos não conseguem se conectar. Uma versão mais recente do { -brand-name } pode tê-⁠la armazenado, ou a chave está danificada. O { -brand-name } mantém a chave como está.
server-key-not-stored = O { -brand-name } não consegue ler ou armazenar a chave deste servidor, por isso outros dispositivos não conseguem se conectar. { $reason }
server-key-reset-reads = O { -brand-name } já consegue ler a chave armazenada deste servidor, por isso não cria uma chave nova.
server-devices-connected = { $count ->
    [0] Nenhum dispositivo conectado
    [one] { $count } dispositivo conectado
    [many] { $count } de dispositivos conectados
   *[other] { $count } dispositivos conectados
}
server-requests = { $count ->
    [one] { $count } pede para se conectar
    [many] { $count } pedem para se conectar
   *[other] { $count } pedem para se conectar
}
server-access-requests = { $count ->
    [one] { $count } pede mais acesso
    [many] { $count } pedem mais acesso
   *[other] { $count } pedem mais acesso
}
server-requests-spoken = { $count ->
    [one] { $count } dispositivo pede para se conectar
    [many] { $count } de dispositivos pedem para se conectar
   *[other] { $count } dispositivos pedem para se conectar
}
server-access-requests-spoken = { $count ->
    [one] { $count } dispositivo pede mais acesso
    [many] { $count } de dispositivos pedem mais acesso
   *[other] { $count } dispositivos pedem mais acesso
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Somente este Mac
   *[other] Somente este computador
}
server-listen-all = Todas as redes
server-listen-warning-all = { $system ->
    [mac] Qualquer dispositivo nas suas redes pode contatar este Mac. Somente dispositivos pareados podem abrir as bibliotecas.
   *[other] Qualquer dispositivo nas suas redes pode contatar este computador. Somente dispositivos pareados podem abrir as bibliotecas.
}
server-listen-warning-network = { $system ->
    [mac] Qualquer dispositivo na sua rede { $network } pode contatar este Mac. Somente dispositivos pareados podem abrir as bibliotecas.
   *[other] Qualquer dispositivo na sua rede { $network } pode contatar este computador. Somente dispositivos pareados podem abrir as bibliotecas.
}
server-listen-warning-address = { $system ->
    [mac] Qualquer dispositivo na rede de { $address } pode contatar este Mac. Somente dispositivos pareados podem abrir as bibliotecas.
   *[other] Qualquer dispositivo na rede de { $address } pode contatar este computador. Somente dispositivos pareados podem abrir as bibliotecas.
}

server-too-many-wrong-codes = Códigos incorretos demais. Crie um novo código.
server-same-number = Permita somente se { $name } mostrar o mesmo número.
server-sent-nothing = O { -brand-name } fechou a conexão sem enviar nada ao outro dispositivo.
server-pair-title-headless = Digite o código que { $name } fornece
server-pair-title = Digite o código que { $name } mostra
server-pair-hint-headless = Em { $name }, execute
server-pair-hint = Em { $name }: Ajustes › Outros dispositivos › Parear um dispositivo…

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Nenhum livro guardado neste Mac
       *[other] Nenhum livro guardado neste computador
    }
    [one] { $system ->
        [mac] { $count } livro guardado neste Mac · { $size }
       *[other] { $count } livro guardado neste computador · { $size }
    }
    [many] { $system ->
        [mac] { $count } de livros guardados neste Mac · { $size }
       *[other] { $count } de livros guardados neste computador · { $size }
    }
   *[other] { $system ->
        [mac] { $count } livros guardados neste Mac · { $size }
       *[other] { $count } livros guardados neste computador · { $size }
    }
}
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
server-pending-books = { $count ->
    [one] Progresso em { $count } livro
    [many] Progresso em { $count } de livros
   *[other] Progresso em { $count } livros
}
server-pending-highlights = { $count ->
    [one] { $count } destaque
    [many] { $count } de destaques
   *[other] { $count } destaques
}
server-pending-bookmarks = { $count ->
    [one] { $count } marcador
    [many] { $count } de marcadores
   *[other] { $count } marcadores
}
server-pending-words = { $count ->
    [one] { $count } palavra salva
    [many] { $count } de palavras salvas
   *[other] { $count } palavras salvas
}
server-list-and = { $rest } e { $last }
server-pending-one = { $list } vai para { $name } quando ele voltar.
server-pending-many = { $list } vão para { $name } quando ele voltar.
server-offline-refused = { $more ->
    [0] { $name } não aceitou suas alterações offline em { $title }. O livro mostra o que { $name } tem.
    [one] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } livro. Os livros mostram o que { $name } tem.
    [many] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } de livros. Os livros mostram o que { $name } tem.
   *[other] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } livros. Os livros mostram o que { $name } tem.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } não aceitou suas alterações offline em { $count } livro. O livro mostra o que { $name } tem.
    [many] { $name } não aceitou suas alterações offline em { $count } de livros. Os livros mostram o que { $name } tem.
   *[other] { $name } não aceitou suas alterações offline em { $count } livros. Os livros mostram o que { $name } tem.
}
server-note-refused = { $name } não aceitou a nota que você escreveu offline em { $title }. Ela fica aqui até você copiar ou dispensar.
server-notes-refused = { $count ->
    [one] { $name } não aceitou { $count } nota que você escreveu offline. Ela fica aqui até você copiar ou dispensar.
    [many] { $name } não aceitou { $count } de notas que você escreveu offline. Elas ficam aqui até você copiar ou dispensar.
   *[other] { $name } não aceitou { $count } notas que você escreveu offline. Elas ficam aqui até você copiar ou dispensar.
}
server-note-refused-copy = Copiar

server-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
server-not-offline = { $title } não está disponível offline. O livro abre quando a biblioteca dele voltar.
server-not-offline-untitled = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
server-waiting-for = Aguardando { $name }…
server-cant-reach = Não é possível contatar { $name }. Verifique se { $name } está ligado e tente novamente.
server-connecting = Conectando

server-fallback-name = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Outra cópia do { -brand-name } está usando as bibliotecas deste Mac.
   *[other] Outra cópia do { -brand-name } está usando as bibliotecas deste computador.
}
server-cannot-listen = O servidor do { -brand-name } não pode usar a porta { $port }. Feche o programa que a usa ou escolha outra porta.
server-catalogue-cannot-listen = O catálogo não pode usar a porta { $port }. Feche o programa que a usa ou escolha outra porta.
server-socket-folder-not-private = Uma pasta de que o { -brand-name } precisa está aberta a outro usuário deste computador. Reinicie este computador.
server-turn-on-to-connect = Ative o servidor do { -brand-name } para permitir que outros dispositivos se conectem.
server-sharing-paused = { $system ->
    [mac] O compartilhamento está pausado: este Mac está em uma rede em que você não compartilhou. Para parear um dispositivo, primeiro clique em “Compartilhar nesta rede” em Ajustes › Outros dispositivos.
   *[other] O compartilhamento está pausado: este computador está em uma rede em que você não compartilhou. Para parear um dispositivo, primeiro clique em “Compartilhar nesta rede” em Ajustes › Outros dispositivos.
}
server-not-the-command-host = Este processo não é o host de comandos do readwyn-cli. Inicie o readwyn-cli de novo e tente novamente.
server-command-host-no-network = O host de comandos do readwyn-cli mantém as bibliotecas agora: ele não abre nenhuma porta de rede. Abra o { -brand-name } para ativar o servidor do { -brand-name }.
server-port-range = A porta deve estar entre 1 e 65535.
server-not-an-ip = { $ip } não é um endereço IP. Digite um endereço como 192.168.1.20.
server-upload-interrupted = O envio foi interrompido. Inicie-⁠o novamente.
server-too-many-uploads = Envios em andamento neste dispositivo: { $count }. Aguarde até que sejam adicionados e envie mais.
server-answer-not-sent = O servidor do { -brand-name } não conseguiu enviar a resposta. Tente novamente.
server-almost-out-of-space = { $name } está quase sem espaço.
server-removed-this-mac = { $name } removeu este dispositivo.
server-stopped-sharing = { $name } parou de compartilhar suas bibliotecas. Ative o servidor do { -brand-name } em { $name } e tente novamente.
server-only-the-app = Somente o app em { $name } pode fazer isso.
server-app-has-every-level = O app deste dispositivo tem todos os níveis.
server-level-too-low = Este dispositivo tem o nível { $level } em { $name }. Isto requer o nível { $needed }. Peça o nível { $needed } a { $name }.
server-call-too-large = Este dispositivo tem o nível { $level } em { $name }. Uma chamada neste nível tem no máximo { $size } MiB. Envie menos de cada vez.
server-call-too-many-values = Esta chamada contém valores demais para { $name }. Uma chamada contém no máximo { $count } valores. Envie menos de cada vez.
server-other-version = Este dispositivo tem outra versão do { -brand-name }.
server-call-unknown = { $name } tem uma versão mais antiga do { -brand-name } e não consegue fazer isso. Atualize o { -brand-name } em { $name }.
server-device-name-too-long = O nome deste dispositivo é longo demais. Dê a ele um nome mais curto.
server-device-id-not-valid = O ID deste dispositivo não é válido. Pareie este dispositivo novamente.
server-other-macos-user = { $system ->
    [mac] Outro usuário do macOS não pode usar estas bibliotecas.
    [windows] Outro usuário do Windows não pode usar estas bibliotecas.
   *[other] Outro usuário deste computador não pode usar estas bibliotecas.
}
server-must-pair-first = Este dispositivo precisa ser pareado primeiro.
server-code-not-right-headless = O código não está correto. Execute ryn-server code em { $name } novamente.
server-code-not-right = O código não está correto. Verifique-⁠o em { $name }.
server-no-code-headless = { $name } não tem código de pareamento. Execute ryn-server code lá primeiro.
server-no-code = { $name } não mostra nenhum código de pareamento. Escolha “Parear um dispositivo” lá primeiro.
server-blocked-headless = Códigos incorretos demais deste dispositivo. Execute ryn-server code em { $name } novamente.
server-blocked = Códigos incorretos demais deste dispositivo. Crie um novo código em { $name }.
server-key-did-not-match = A chave deste dispositivo não correspondeu ao código. Gere um novo código e pareie novamente.
server-key-not-valid = A chave deste dispositivo não é válida. Pareie este dispositivo novamente.
server-too-many-requests = { $name } tem solicitações de pareamento demais. Use um código para parear.
server-request-waits = Outra solicitação deste dispositivo aguarda em { $name }. Responda a ela lá primeiro.
server-request-not-open = A solicitação não está mais aberta. Faça a solicitação novamente.
server-request-changed = A solicitação mudou.
server-mac-not-paired = O dispositivo não está pareado. Pareie-o primeiro.
server-has-access-already = Este dispositivo já tem { $access }.
server-sync-not-previewed = Este dispositivo não fez a prévia desta sincronização. Abra a sincronização novamente.
server-only-files-it-sends = Este dispositivo pode usar somente os arquivos que ele envia. Ele não pode usar um arquivo de { $name }.
server-device-of-another-mac = Um dispositivo funciona com o computador ao qual está conectado. Este computador não pode usar um dispositivo de { $name }.
server-device-copy-unknown = Esta cópia do dispositivo é desconhecida.
server-file-does-not-exist = Este arquivo não está mais nas bibliotecas. Sincronize novamente e depois tente novamente.
server-not-a-file-of-libraries = Este arquivo não é um arquivo das bibliotecas, por isso o servidor do { -brand-name } não o envia.
server-not-a-plain-file-name = “{ $name }” não é um nome de arquivo simples. Use um nome sem pasta.
server-file-name-too-long = O nome de arquivo “{ $name }” é longo demais. Dê ao arquivo um nome mais curto e tente novamente.
server-upload-folder-not-valid = A pasta de envio desta solicitação não é válida. Tente novamente.

server-reader-app-needs-name = Dê um nome ao app de leitura.
server-reader-app-removed = Este app de leitura foi removido.
server-catalogue-not-found = Esta página não está no catálogo. Volte ao início do catálogo.
server-catalogue-could-not-answer = O catálogo não pôde responder a esta solicitação. Tente novamente.
server-catalogue-no-page = Esta página não está no catálogo. Volte ao início do catálogo.
server-catalogue-sign-in = Este catálogo requer o nome de usuário e a senha de um app de leitura. Crie-⁠os em { -brand-name } › Ajustes › Outros dispositivos › Apps de leitura.
server-catalogue-too-many = Conexões demais. Tente novamente mais tarde.
server-catalogue-bad-request = O catálogo não conhece esta solicitação. Volte ao início do catálogo.
server-catalogue-moved = O catálogo mudou de lugar. Conecte-⁠se novamente.
server-catalogue-other-name = { $system ->
    [mac] Este Mac não oferece o catálogo com este nome. Use o endereço dele ou adicione o nome em { -brand-name } › Ajustes › Outros dispositivos › Apps de leitura › Outros nomes.
   *[other] Este computador não oferece o catálogo com este nome. Use o endereço dele ou adicione o nome em { -brand-name } › Ajustes › Outros dispositivos › Apps de leitura › Outros nomes.
}
server-catalogue-name-bad = “{ $name }” não é um nome de computador. Um nome tem letras, dígitos e hifens, com pontos entre as partes, por exemplo mac.home.
server-catalogue-names-too-many = A lista pode ter no máximo { $count } nomes.
server-catalogue-off = O catálogo está desativado.
server-catalogue-read-only = O catálogo é somente leitura.
server-catalogue-other-site = O catálogo responde a apps de leitura, não às páginas de um site.
server-catalogue-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
server-catalogue-recent = Adicionados recentemente
server-catalogue-recent-summary = Os últimos livros adicionados.
server-catalogue-reading = Lendo agora
server-catalogue-all = Todos os livros
server-catalogue-all-summary = { $books }, por título.
server-catalogue-search = Pesquisa: { $words }
server-catalogue-search-library = Pesquisar na biblioteca { $library } em { $name }
server-catalogue-by-author = Por autor
server-catalogue-by-author-summary = Os livros de cada autor.
server-catalogue-by-series = Por série
server-catalogue-by-series-summary = Os livros de cada série, em ordem.
server-catalogue-by-shelf = Por estante
server-catalogue-by-shelf-summary = Os livros de cada estante.
server-catalogue-series-book = { $series }, livro { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (original)
server-showing-this-device-libraries = { $system ->
    [mac] Mostrando as bibliotecas deste Mac.
   *[other] Mostrando as bibliotecas deste computador.
}
server-code-not-made = O código não foi criado. { $reason }
server-connection-not-changed = A conexão não foi alterada. { $reason }
server-not-connected = { -brand-name } não se conectou. { $reason }
server-not-loaded = O { -brand-name } não conseguiu verificar a conexão. { $reason }
server-request-not-answered = A solicitação não foi respondida. { $reason }
server-request-not-sent = A solicitação não foi enviada. { $reason }
