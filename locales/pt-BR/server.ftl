## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Convidado
server-level-read = Leitura
server-level-admin = Administrador
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Ler livros. Nada é salvo; todo livro abre em modo privado.
server-level-read-summary = Também guardar o progresso, destaques, notas e Minhas palavras, manter livros offline e sincronizar um Kobo.
server-level-admin-summary = Tudo, inclusive adicionar e remover livros, editar detalhes, bibliotecas e estes ajustes.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Ler livros e guardar o progresso, destaques, notas e Minhas palavras, manter livros offline e sincronizar um Kobo.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Somente para um dispositivo seu. Ele pode excluir livros e bibliotecas para todos os dispositivos.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = acesso de { $level }
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Pedir { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Pedir { $access } a { $name }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Ler todos os livros em modo privado. Nada é salvo.
server-your-access-read = Ler, guardar sua posição, destacar, manter livros offline e sincronizar um Kobo.
server-your-access-admin = Tudo, inclusive adicionar e remover livros, editar detalhes, bibliotecas e os ajustes do servidor.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = O { -brand-name } não consegue ler a chave armazenada deste servidor, por isso outros dispositivos não conseguem se conectar. Uma versão mais recente do { -brand-name } pode tê-⁠la armazenado, ou a chave está danificada. O { -brand-name } mantém a chave como está.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = O { -brand-name } já consegue ler a chave armazenada deste servidor, por isso não cria uma chave nova.
server-devices-connected = { $count ->
    [0] Nenhum dispositivo conectado
    [one] { $count } dispositivo conectado
    [many] { $count } de dispositivos conectados
   *[other] { $count } dispositivos conectados
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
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
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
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
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Somente este Mac
   *[other] Somente este computador
}
server-listen-all = Todas as redes
# The warning under "Network" while other computers can reach the server.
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

### Pairing.

server-too-many-wrong-codes = Códigos incorretos demais. Crie um novo código.
# The check of a pairing number before Allow.
server-same-number = Permita somente se { $name } mostrar o mesmo número.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = O { -brand-name } fechou a conexão sem enviar nada ao outro dispositivo.
# The heading of the code entry.
server-pair-title-headless = Digite o código que { $name } fornece
server-pair-title = Digite o código que { $name } mostra
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Em { $name }, execute
server-pair-hint = Em { $name }: Ajustes › Outros dispositivos › Parear um dispositivo…

### The books and the changes on this computer.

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
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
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
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } e { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } vai para { $name } quando ele voltar.
server-pending-many = { $list } vão para { $name } quando ele voltar.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } não aceitou suas alterações offline em { $title }. O livro mostra o que { $name } tem.
    [one] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } livro. Os livros mostram o que { $name } tem.
    [many] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } de livros. Os livros mostram o que { $name } tem.
   *[other] { $name } não aceitou suas alterações offline em { $title } e em mais { $more } livros. Os livros mostram o que { $name } tem.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } não aceitou suas alterações offline em { $count } livro. O livro mostra o que { $name } tem.
    [many] { $name } não aceitou suas alterações offline em { $count } de livros. Os livros mostram o que { $name } tem.
   *[other] { $name } não aceitou suas alterações offline em { $count } livros. Os livros mostram o que { $name } tem.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
# The toast of a book that is not available offline.
server-not-offline = { $title } não está disponível offline. O livro abre quando a biblioteca dele voltar.
# The same toast for a book without a known title.
server-not-offline-untitled = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Aguardando { $name }…
# The error of Try Again.
server-cant-reach = Não é possível contatar { $name }. Verifique se { $name } está ligado e tente novamente.
# The status while the app connects again.
server-connecting = Conectando

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Este Mac
   *[other] Este computador
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Outro processo está usando as bibliotecas deste Mac.
   *[other] Outro processo está usando as bibliotecas deste computador.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = O servidor do { -brand-name } não pode usar a porta { $port }. Feche o programa que a usa ou escolha outra porta.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = O catálogo não pode usar a porta { $port }. Feche o programa que a usa ou escolha outra porta.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Uma pasta de que o { -brand-name } precisa está aberta a outro usuário deste computador. Reinicie este computador.
server-turn-on-to-connect = Ative o servidor do { -brand-name } para permitir que outros dispositivos se conectem.
server-not-the-command-host = Este processo não é o host de comandos do readwyn-cli. Inicie o readwyn-cli de novo e tente novamente.
server-command-host-no-network = O host de comandos do readwyn-cli mantém as bibliotecas agora: ele não abre nenhuma porta de rede. Abra o { -brand-name } para ativar o servidor do { -brand-name }.
server-port-range = A porta deve estar entre 1 e 65535.
server-not-an-ip = { $ip } não é um endereço IP. Digite um endereço como 192.168.1.20.
server-upload-interrupted = O envio foi interrompido. Inicie-⁠o novamente.
server-too-many-uploads = Envios em andamento neste Mac: { $count }. Aguarde até que sejam adicionados e envie mais.
server-answer-not-sent = O servidor do { -brand-name } não conseguiu enviar a resposta. Tente novamente.
server-almost-out-of-space = { $name } está quase sem espaço.
server-removed-this-mac = { $name } removeu este Mac.
server-stopped-sharing = { $name } parou de compartilhar suas bibliotecas. Ative o servidor do { -brand-name } em { $name } e tente novamente.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Somente o app em { $name } pode fazer isso.
server-app-has-every-level = O app deste Mac tem todos os níveis.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Este Mac tem o nível { $level } em { $name }. Isto requer o nível { $needed }. Peça o nível { $needed } a { $name }.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Este Mac tem o nível { $level } em { $name }. Uma chamada neste nível tem no máximo { $size } MiB. Envie menos de cada vez.
server-call-too-many-values = Esta chamada contém valores demais para { $name }. Uma chamada contém no máximo { $count } valores. Envie menos de cada vez.
server-other-version = Este Mac tem outra versão do { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } tem uma versão mais antiga do { -brand-name } e não consegue fazer isso. Atualize o { -brand-name } em { $name }.
server-device-name-too-long = O nome deste dispositivo é longo demais. Dê a ele um nome mais curto.
server-device-id-not-valid = O ID deste dispositivo não é válido. Pareie este dispositivo novamente.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Outro usuário do macOS não pode usar estas bibliotecas.
    [windows] Outro usuário do Windows não pode usar estas bibliotecas.
   *[other] Outro usuário deste computador não pode usar estas bibliotecas.
}
server-must-pair-first = Este Mac precisa ser pareado primeiro.
server-code-not-right-headless = O código não está correto. Execute ryn-server code em { $name } novamente.
server-code-not-right = O código não está correto. Verifique-⁠o em { $name }.
server-no-code-headless = { $name } não tem código de pareamento. Execute ryn-server code lá primeiro.
server-no-code = { $name } não mostra nenhum código de pareamento. Escolha “Parear um dispositivo” lá primeiro.
server-blocked-headless = Códigos incorretos demais deste Mac. Execute ryn-server code em { $name } novamente.
server-blocked = Códigos incorretos demais deste Mac. Crie um novo código em { $name }.
server-key-did-not-match = A chave deste Mac não correspondeu ao código. Gere um novo código e pareie novamente.
server-key-not-valid = A chave deste Mac não é válida. Pareie este Mac novamente.
server-too-many-requests = { $name } tem solicitações de pareamento demais. Use um código para parear.
server-request-waits = Outra solicitação deste Mac aguarda em { $name }. Responda a ela lá primeiro.
server-request-not-open = A solicitação não está mais aberta. Faça a solicitação novamente.
server-request-changed = A solicitação mudou.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] O Mac não está pareado. Pareie-o primeiro.
   *[other] O computador não está pareado. Pareie-o primeiro.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Este Mac já tem { $access }.
server-sync-not-previewed = Este Mac não fez a prévia desta sincronização. Abra a sincronização novamente.
server-only-files-it-sends = Este Mac pode usar somente os arquivos que ele envia. Ele não pode usar um arquivo de { $name }.
server-device-of-another-mac = Um dispositivo funciona com o computador ao qual está conectado. Este Mac não pode usar um dispositivo de { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Esta cópia do dispositivo é desconhecida.
server-file-does-not-exist = Este arquivo não está mais nas bibliotecas. Sincronize novamente e depois tente novamente.
server-not-a-file-of-libraries = Este arquivo não é um arquivo das bibliotecas, por isso o servidor do { -brand-name } não o envia.
server-not-a-plain-file-name = “{ $name }” não é um nome de arquivo simples. Use um nome sem pasta.
server-upload-folder-not-valid = A pasta de envio desta solicitação não é válida. Tente novamente.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Dê um nome ao app de leitura.
server-reader-app-removed = Este app de leitura foi removido.
server-catalogue-not-found = Esta página não está no catálogo. Volte ao início do catálogo.
server-catalogue-could-not-answer = O catálogo não pôde responder a esta solicitação. Tente novamente.
server-catalogue-no-page = Esta página não está no catálogo. Volte ao início do catálogo.
server-catalogue-sign-in = Este catálogo requer o nome de usuário e a senha de um app de leitura. Crie-⁠os em { -brand-name } › Ajustes › Outros dispositivos › Apps de leitura.
server-catalogue-too-many = Conexões demais. Tente novamente mais tarde.
server-catalogue-bad-request = O catálogo não conhece esta solicitação. Volte ao início do catálogo.
server-catalogue-moved = O catálogo mudou de lugar. Conecte-⁠se novamente.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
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
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, por título.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Pesquisa: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Pesquisar na biblioteca { $library } em { $name }
server-catalogue-by-author = Por autor
server-catalogue-by-author-summary = Os livros de cada autor.
server-catalogue-by-series = Por série
server-catalogue-by-series-summary = Os livros de cada série, em ordem.
server-catalogue-by-shelf = Por estante
server-catalogue-by-shelf-summary = Os livros de cada estante.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, livro { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (original)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Mostrando as bibliotecas deste Mac.
   *[other] Mostrando as bibliotecas deste computador.
}
