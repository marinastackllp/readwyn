kobo-still-adding-files = { $count ->
    [one] o { $maker } ainda está adicionando o livro { $files }; ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
    [many] o { $maker } ainda está adicionando { $count } de livros ({ $files }); ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
   *[other] o { $maker } ainda está adicionando { $count } livros ({ $files }); ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
}
kobo-still-adding-highlights-files = { $count ->
    [one] o { $maker } ainda está adicionando o livro { $files }; os destaques são gravados na próxima sincronização
    [many] o { $maker } ainda está adicionando { $count } de livros ({ $files }); os destaques são gravados na próxima sincronização
   *[other] o { $maker } ainda está adicionando { $count } livros ({ $files }); os destaques são gravados na próxima sincronização
}
kobo-card-not-mounted = o cartão não está montado
kobo-book-not-on-device = o arquivo do livro não está no dispositivo
kobo-not-opened = o { $maker } ainda não abriu o livro, por isso os capítulos dele não estão no banco de dados do { $maker }
kobo-not-a-folder-open = { $path } não é uma pasta; o { -brand-name } não abre o banco de dados deste dispositivo
kobo-not-a-file-open = { $path } não é um arquivo; o { -brand-name } não abre o banco de dados deste dispositivo
kobo-not-a-file-write = { $path } não é um arquivo; o { -brand-name } não grava neste dispositivo
kobo-too-large-write = { $path } é maior que { $size } MB; o { -brand-name } não grava neste dispositivo
kobo-database-unreadable = o { -brand-name } não consegue ler o banco de dados do dispositivo
kobo-database-unusable = o banco de dados do dispositivo não tem uma tabela de livros que o { -brand-name } possa ler; o { -brand-name } não o abre
kobo-linked-file-open = { $path } tem outro nome no dispositivo; o { -brand-name } não abre o banco de dados deste dispositivo
kobo-damaged-write = o banco de dados do dispositivo está danificado; o { -brand-name } não grava neste dispositivo
kobo-damaged-backup = o banco de dados deste backup está danificado; o { -brand-name } não o copia para o { $maker }
kobo-layout-no-version = O banco de dados deste { $maker } não tem versão do banco de dados, por isso o { -brand-name } não grava nada nele.
kobo-layout-too-old = O firmware deste { $maker } é anterior à versão 3.19 (versão do banco de dados { $version }), por isso o { -brand-name } não grava nada no banco de dados dele. Atualize o { $maker }.
kobo-layout-too-new = O { -brand-name } não conhece o banco de dados deste { $maker } (versão do banco de dados { $version }), por isso não grava nada nele. Atualize o { -brand-name }.
kobo-layout-table = O { -brand-name } não conhece a tabela { $table } do banco de dados deste { $maker } (versão do banco de dados { $version }), por isso não grava nada nele. Atualize o { -brand-name }.
kobo-lacks-time = Este { $maker } não guarda o tempo de leitura: o banco de dados dele vem do firmware 3.19, que deixou essa coluna de fora.
kobo-lacks-time-old-firmware = O firmware do Kobo anterior à versão 4.0 não guarda o tempo de leitura.
kobo-lacks-colours = Este firmware do { $maker } não guarda a cor dos destaques. Os destaques chegam em amarelo, e uma cor definida no { -brand-name } é mantida.
kobo-lacks-words = O firmware do Kobo anterior à versão 4.3 não tem Minhas palavras.
kobo-lacks-collections = O banco de dados deste { $maker } não tem coleções.
kobo-system-collection = O { $maker } reserva a coleção “{ $name }” para si, por isso o { -brand-name } não a grava.
