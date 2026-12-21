## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Reinicie o Kindle para ver as coleções
kindle-restart-steps = Depois de aplicar, ejete o Kindle e desconecte-⁠o. No Kindle, pressione Início, depois Menu, escolha Configurações, pressione Menu novamente e escolha Reiniciar. O botão liga/desliga não as carrega. O { -brand-name } faz antes um backup do arquivo de coleções antigo.
# The toast after a sync that wrote collections.
kindle-restart-toast = Reinicie o Kindle para ver as coleções.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Uma coleção do arquivo do Kindle tem uma estrutura que o { -brand-name } não altera.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = O arquivo de coleções do Kindle tem uma estrutura que o { -brand-name } não altera.
kindle-collections-classic-only = Só o Kindle com firmware 1 a 4 guarda as coleções em um arquivo.
kindle-collections-unreadable = Não é possível ler o arquivo de coleções do Kindle: não é um arquivo comum ou é grande demais. O { -brand-name } deixa as coleções como estão.
kindle-collections-book-missing = { $path }: o arquivo do livro não está no Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = A nova leitura do arquivo não mostrou as coleções, então o arquivo antigo foi restaurado. Sincronize novamente.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Um Kindle informa o modelo só no número de série, que o { -brand-name } não lê.
kindle-lacks-firmware = Este Kindle não grava a versão do firmware no armazenamento.
kindle-lacks-status = Um Kindle não guarda o status de leitura nos arquivos que o { -brand-name } pode acessar por USB.
kindle-lacks-rating = Um Kindle não guarda avaliações no armazenamento.
kindle-lacks-time = Um Kindle não guarda o tempo de leitura no armazenamento.
kindle-lacks-colours = Os destaques do Kindle não têm uma cor que o { -brand-name } possa ler. Eles chegam em amarelo, e uma cor definida no { -brand-name } é mantida.
kindle-lacks-modern-colours = Um Kindle guarda a cor de um destaque a partir do software 5.18.1. Os destaques amarelos, rosa, azuis e verdes chegam com a cor deles. Os outros destaques chegam em amarelo, uma cor definida no { -brand-name } é mantida e nenhuma cor vai para o Kindle.
kindle-lacks-classic-highlights = O arquivo de anotações do Kindle com firmware 1 a 4 não tem uma descrição pública de como adicionar um registro, e um arquivo danificado perde as notas do próprio Kindle.
kindle-lacks-classic-words = O Kindle com firmware 1 a 4 não tem o Construtor de Vocabulário.
kindle-lacks-unknown = Este Kindle ainda não abriu nenhum livro, então o { -brand-name } não consegue saber quais arquivos ele guarda.
kindle-lacks-modern-highlights = As posições do Kindle com firmware 5 em livros MOBI não têm uma descrição pública, e o Kindle envia as próprias anotações para a Amazon.
kindle-lacks-modern-words = O Construtor de Vocabulário do Kindle não tem uma descrição pública de como adicionar uma palavra.
kindle-lacks-modern-collections = O Kindle com firmware 5 ou posterior guarda as coleções em um banco de dados próprio, que o modo USB não mostra.
kindle-lacks-modern-progress = A posição da última leitura do Kindle com firmware 5 em um livro MOBI não tem uma descrição pública.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Este Kindle oculta a pasta do sistema via USB (MTP), e a versão do firmware fica nessa pasta.
kindle-mtp-lacks-words = Este Kindle oculta a pasta do sistema via USB (MTP), e o Construtor de Vocabulário fica nessa pasta.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = O arquivo do livro não está no Kindle. Envie o livro novamente.
kindle-no-position = O Kindle não guarda uma posição para um livro neste formato.
kindle-not-opened = O Kindle ainda não abriu este livro. Abra-⁠o uma vez no Kindle.
kindle-file-unreadable = Não é possível ler o arquivo deste livro no Kindle. O { -brand-name } o deixa como está.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = O arquivo deste livro no Kindle tem uma estrutura que o { -brand-name } não altera.
kindle-position-unreadable = { $path }: não é possível ler o arquivo deste livro no Kindle
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: a nova leitura do arquivo não mostra a posição; o arquivo antigo foi restaurado
