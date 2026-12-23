## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): o formato { $format } não é compatível e foi ignorado
importer-file-outside = { $title } ({ $id }): o arquivo { $path } está fora da biblioteca do calibre e foi ignorado
importer-file-missing = { $title } ({ $id }): o arquivo { $path } está ausente
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): o arquivo { $file } foi ignorado: o livro mantém um só arquivo do seu formato, { $kept }
importer-file-repeated = { $title } ({ $id }): o arquivo { $path } é o mesmo arquivo de outro formato do livro e foi ignorado
importer-file-not-a-book = { $title } ({ $id }): o arquivo { $path } não é um livro { $format } e foi ignorado
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): o arquivo cover.jpg não é uma imagem
    [too-large] { $title } ({ $id }): o arquivo cover.jpg é maior que { $size } MB e foi ignorado
    [outside] { $title } ({ $id }): o arquivo cover.jpg está fora da biblioteca do calibre e foi ignorado
    [not-a-file] { $title } ({ $id }): cover.jpg não é um arquivo e foi ignorado
   *[missing] { $title } ({ $id }): o arquivo cover.jpg está ausente
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): várias estantes exclusivas: { $shelves }; status mantido: { $kept }
importer-review-skipped = { $title } ({ $id }): a resenha do Goodreads é maior que { $size } MB e foi ignorada
importer-description-cut = { $title } ({ $id }): a descrição é maior que { $size } MB e foi cortada
importer-description-skipped = { $title } ({ $id }): não é possível ler a descrição, e ela foi ignorada
importer-column-value-skipped = { $title } ({ $id }): o valor da coluna personalizada { $column } é grande demais e foi ignorado
importer-shelves-cut = { $title } ({ $id }): o livro está em { $count } estantes do Goodreads e mantém as primeiras { $kept }
importer-book-number-changed = { $title } ({ $id }): o número no calibre está fora do intervalo, por isso o livro recebe o número { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): mais { $count } aviso sobre o livro não é mostrado
    [many] { $title } ({ $id }): mais { $count } de avisos sobre o livro não são mostrados
   *[other] { $title } ({ $id }): mais { $count } avisos sobre o livro não são mostrados
}
importer-table-skipped = Não é possível ler a tabela { $table } do banco de dados do calibre; a importação continua sem ela
importer-column-skipped = Não é possível ler a coluna personalizada { $column } do banco de dados do calibre; a importação continua sem ela
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = A coluna { $column } da tabela { $table } do banco de dados do calibre calcula os próprios valores; a importação continua sem ela
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = A biblioteca do calibre não foi lida, porque o calibre parou no meio de uma alteração. Abra a biblioteca no calibre e tente novamente.
