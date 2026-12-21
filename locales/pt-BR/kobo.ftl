## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] o Kobo ainda está adicionando o livro { $files }; ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
    [many] o Kobo ainda está adicionando { $count } de livros ({ $files }); ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
   *[other] o Kobo ainda está adicionando { $count } livros ({ $files }); ejete-⁠o, deixe-⁠o terminar e conecte-⁠o novamente
}
kobo-still-adding-highlights-files = { $count ->
    [one] o Kobo ainda está adicionando o livro { $files }; os destaques são gravados na próxima sincronização
    [many] o Kobo ainda está adicionando { $count } de livros ({ $files }); os destaques são gravados na próxima sincronização
   *[other] o Kobo ainda está adicionando { $count } livros ({ $files }); os destaques são gravados na próxima sincronização
}
kobo-card-not-mounted = o cartão não está montado
kobo-book-not-on-device = o arquivo do livro não está no dispositivo
kobo-not-opened = o Kobo ainda não abriu o livro, por isso os capítulos dele não estão no banco de dados do Kobo
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } não é uma pasta; o { -brand-name } não abre o banco de dados deste dispositivo
kobo-not-a-file-open = { $path } não é um arquivo; o { -brand-name } não abre o banco de dados deste dispositivo
kobo-not-a-file-write = { $path } não é um arquivo; o { -brand-name } não grava neste dispositivo
kobo-too-large-write = { $path } é maior que { $size } MB; o { -brand-name } não grava neste dispositivo
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = o { -brand-name } não consegue ler o banco de dados do dispositivo
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = o banco de dados do dispositivo não tem uma tabela de livros que o { -brand-name } possa ler; o { -brand-name } não o abre
kobo-linked-file-open = { $path } tem outro nome no dispositivo; o { -brand-name } não abre o banco de dados deste dispositivo
# The check of the pages of the device database fails before a write.
kobo-damaged-write = o banco de dados do dispositivo está danificado; o { -brand-name } não grava neste dispositivo
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = o banco de dados deste backup está danificado; o { -brand-name } não o copia para o Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = O banco de dados deste Kobo não tem versão do banco de dados, por isso o { -brand-name } não grava nada nele.
kobo-layout-too-old = O firmware deste Kobo é anterior à versão 3.19 (versão do banco de dados { $version }), por isso o { -brand-name } não grava nada no banco de dados dele. Atualize o Kobo.
kobo-layout-too-new = O { -brand-name } não conhece o banco de dados deste Kobo (versão do banco de dados { $version }), por isso não grava nada nele. Atualize o { -brand-name }.
kobo-layout-table = O { -brand-name } não conhece a tabela { $table } do banco de dados deste Kobo (versão do banco de dados { $version }), por isso não grava nada nele. Atualize o { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Este Kobo não guarda o tempo de leitura: o banco de dados dele vem do firmware 3.19, que deixou essa coluna de fora.
kobo-lacks-colours = Este firmware do Kobo não guarda a cor dos destaques. Os destaques chegam em amarelo, e uma cor definida no { -brand-name } é mantida.
kobo-lacks-words = O firmware do Kobo anterior à versão 4.3 não tem Minhas palavras.
kobo-lacks-collections = O banco de dados deste Kobo não tem coleções.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = O Kobo reserva a coleção “{ $name }” para si, por isso o { -brand-name } não a grava.
