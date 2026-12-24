client-server-needs-app = O servidor do { -brand-name } requer o { -brand-name }.app: o macOS o inicia a partir do pacote do app.
client-server-did-not-start = O servidor do { -brand-name } não foi iniciado. Tente novamente.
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
client-this-mac = { $system ->
    [mac] Este Mac
   *[other] Este computador
}

client-enter-address = { $system ->
    [mac] Digite o endereço do outro Mac.
   *[other] Digite o endereço do outro computador.
}
client-cant-reach = Não é possível contatar { $name }. Verifique se { $name } está ligado e tente novamente.
client-cant-reach-address = Não é possível contatar { $address }. Verifique se os dois dispositivos estão na mesma rede e se o servidor do { -brand-name } está ativado lá.
client-not-readwyn = O dispositivo em { $address } não respondeu como o servidor do { -brand-name } responde. Verifique o endereço e tente novamente.
client-socket-of-another-user = { $path }: o socket pertence a outro usuário
client-stopped-answering = o outro dispositivo parou de responder
client-queue-newer = Uma alteração que aguarda o outro dispositivo vem de uma versão mais recente do { -brand-name }. Atualize o { -brand-name } para enviá-⁠la junto com as alterações seguintes.
client-other-mac-unreachable = { $system ->
    [mac] Não é possível contatar o outro Mac. Verifique se ele está ligado e tente novamente.
   *[other] Não é possível contatar o outro computador. Verifique se ele está ligado e tente novamente.
}
client-connect-first = { $system ->
    [mac] Conecte-⁠se primeiro ao outro Mac.
   *[other] Conecte-⁠se primeiro ao outro computador.
}
client-not-here = { $system ->
    [mac] Quem responde a isto é este Mac, não o Mac com as bibliotecas. Tente novamente.
   *[other] Quem responde a isto é este computador, não o computador com as bibliotecas. Tente novamente.
}

client-waiting-to-allow = { $system ->
    [mac] Aguardando { $name } permitir este Mac.
   *[other] Aguardando { $name } permitir este computador.
}
client-needs-to-know = { $system ->
    [mac] Dispositivo encontrado: { $name }. Ele precisa conhecer este Mac primeiro.
   *[other] Dispositivo encontrado: { $name }. Ele precisa conhecer este computador primeiro.
}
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

client-books-always-available = { $system ->
    [mac] Os livros deste Mac estão sempre disponíveis.
   *[other] Os livros deste computador estão sempre disponíveis.
}
client-not-offline = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.
client-book-not-open = O livro não está aberto. Abra o livro novamente.
client-highlight-cannot-come-back = { $system ->
    [mac] Não é possível restaurar o destaque enquanto não for possível contatar o outro Mac. Tente novamente quando ele voltar.
   *[other] Não é possível restaurar o destaque enquanto não for possível contatar o outro computador. Tente novamente quando ele voltar.
}
client-choose-calibre-folder = Escolha a pasta da biblioteca do calibre.
client-folder-empty = A pasta { $folder } está vazia
client-file-too-large = “{ $name }” é grande demais para enviar ao outro dispositivo: o limite é { $size } GB.
client-no-device = Nenhum dispositivo está conectado.
client-preview-out-of-date = Esta prévia está desatualizada. Abra a sincronização novamente.
client-copy-not-uploaded = A cópia do dispositivo não foi enviada.
client-device-changed = O dispositivo foi alterado durante a sincronização. Abra a sincronização novamente.
client-device-link = Um arquivo ou uma pasta do dispositivo é um link para outro local. O { -brand-name } não grava através de um link. Remova o link e tente novamente.
client-device-copy-gone = { $system ->
    [mac] O outro Mac não tem mais a cópia do e-⁠reader. Tente novamente.
   *[other] O outro computador não tem mais a cópia do e-⁠reader. Tente novamente.
}
client-connect-page-not-web = O outro dispositivo não indicou uma página da web para permitir o acesso.
client-device-name-too-long = { $system ->
    [mac] O nome do arquivo dele no dispositivo é longo demais para uma cópia no outro Mac, por isso o { -brand-name } deixa o arquivo como está. Para sincronizar o livro inteiro, conecte o dispositivo ao Mac da biblioteca.
   *[other] O nome do arquivo dele no dispositivo é longo demais para uma cópia no outro computador, por isso o { -brand-name } deixa o arquivo como está. Para sincronizar o livro inteiro, conecte o dispositivo ao computador da biblioteca.
}
