## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = O servidor do { -brand-name } requer o { -brand-name }.app: o macOS o inicia a partir do pacote do app.
client-server-did-not-start = O servidor do { -brand-name } não foi iniciado. Tente novamente.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } enviou uma resposta que esta versão do { -brand-name } não consegue ler. Atualize o { -brand-name } nos dois dispositivos.
client-server-did-not-stop = O servidor do { -brand-name } não parou. Encerre-⁠o no Monitor de Atividade.
client-server-switch-in-the-app = Ative ou desative o servidor do { -brand-name } no { -brand-name }: o readwyn-cli não mantém as bibliotecas.
client-choose-this-mac-for-server = { $system ->
    [mac] Escolha Este Mac em “Mostrar bibliotecas de” para ativar o servidor do { -brand-name }.
   *[other] Escolha Este computador em “Mostrar bibliotecas de” para ativar o servidor do { -brand-name }.
}
client-libraries-held = { $system ->
    [mac] Outro processo está usando as bibliotecas deste Mac.
   *[other] Outro processo está usando as bibliotecas deste computador.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Digite o endereço do outro Mac.
   *[other] Digite o endereço do outro computador.
}
client-cant-reach = Não é possível contatar { $name }. Verifique se { $name } está ligado e tente novamente.
client-cant-reach-address = Não é possível contatar { $address }. Verifique se os dois dispositivos estão na mesma rede e se o servidor do { -brand-name } está ativado lá.
client-not-readwyn = O dispositivo em { $address } não respondeu como o servidor do { -brand-name } responde. Verifique o endereço e tente novamente.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: o socket pertence a outro usuário
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = o outro dispositivo parou de responder
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Uma alteração que aguarda o outro dispositivo vem de uma versão mais recente do { -brand-name }. Atualize o { -brand-name } para enviá-⁠la junto com as alterações seguintes.
client-other-mac-unreachable = { $system ->
    [mac] Não é possível contatar o outro Mac. Verifique se ele está ligado e tente novamente.
   *[other] Não é possível contatar o outro computador. Verifique se ele está ligado e tente novamente.
}
client-connect-first = { $system ->
    [mac] Conecte-⁠se primeiro ao outro Mac.
   *[other] Conecte-⁠se primeiro ao outro computador.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] Quem responde a isto é este Mac, não o Mac com as bibliotecas. Tente novamente.
   *[other] Quem responde a isto é este computador, não o computador com as bibliotecas. Tente novamente.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Aguardando { $name } permitir este Mac.
   *[other] Aguardando { $name } permitir este computador.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] Dispositivo encontrado: { $name }. Ele precisa conhecer este Mac primeiro.
   *[other] Dispositivo encontrado: { $name }. Ele precisa conhecer este computador primeiro.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } não permitiu { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } não permitiu este Mac.
   *[other] { $name } não permitiu este computador.
}
client-removed-this-mac = { $system ->
    [mac] { $name } removeu este Mac. Pareie novamente.
   *[other] { $name } removeu este computador. Pareie novamente.
}
client-not-the-paired = { $system ->
    [mac] Este não é o dispositivo { $name } com o qual este Mac foi pareado.
   *[other] Este não é o dispositivo { $name } com o qual este computador foi pareado.
}
client-not-the-asked = { $system ->
    [mac] Este não é o dispositivo { $name } com o qual este Mac pediu para parear. Verifique o endereço e pareie novamente.
   *[other] Este não é o dispositivo { $name } com o qual este computador pediu para parear. Verifique o endereço e pareie novamente.
}
client-code-not-right = O código não está correto. Verifique-⁠o em { $name }.
client-mac-paired = O Mac está pareado.
client-forget-only-another-key = { $system ->
    [mac] Este Mac só pode esquecer um dispositivo que mostrou outra chave.
   *[other] Este computador só pode esquecer um dispositivo que mostrou outra chave.
}
client-no-access-request-here = { $system ->
    [mac] As bibliotecas deste Mac não precisam de solicitação de acesso: este Mac tem todos os níveis.
   *[other] As bibliotecas deste computador não precisam de solicitação de acesso: este computador tem todos os níveis.
}
client-guest-needs-read = { $system ->
    [mac] Este Mac tem o nível Convidado em { $name }. Isto requer o nível Leitura.
   *[other] Este computador tem o nível Convidado em { $name }. Isto requer o nível Leitura.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] Os livros deste Mac estão sempre disponíveis.
   *[other] Os livros deste computador estão sempre disponíveis.
}
client-not-offline = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
client-book-not-open = O livro não está aberto. Abra o livro novamente.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] Não é possível restaurar o destaque enquanto não for possível contatar o outro Mac. Tente novamente quando ele voltar.
   *[other] Não é possível restaurar o destaque enquanto não for possível contatar o outro computador. Tente novamente quando ele voltar.
}
client-choose-calibre-folder = Escolha a pasta da biblioteca do calibre.
# The folder of an import from calibre has no file.
client-folder-empty = A pasta { $folder } está vazia
client-no-device = Nenhum dispositivo está conectado.
client-preview-out-of-date = Esta prévia está desatualizada. Abra a sincronização novamente.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = A cópia do dispositivo não foi enviada.
client-device-changed = O dispositivo foi alterado durante a sincronização. Abra a sincronização novamente.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Um arquivo ou uma pasta do dispositivo é um link para outro local. O { -brand-name } não grava através de um link. Remova o link e tente novamente.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] O outro Mac não tem mais a cópia do e-⁠reader. Tente novamente.
   *[other] O outro computador não tem mais a cópia do e-⁠reader. Tente novamente.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = O outro dispositivo não indicou uma página da web para permitir o acesso.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] O nome do arquivo dele no dispositivo é longo demais para uma cópia no outro Mac, por isso o { -brand-name } deixa o arquivo como está. Para sincronizar o livro inteiro, conecte o dispositivo ao Mac da biblioteca.
   *[other] O nome do arquivo dele no dispositivo é longo demais para uma cópia no outro computador, por isso o { -brand-name } deixa o arquivo como está. Para sincronizar o livro inteiro, conecte o dispositivo ao computador da biblioteca.
}
