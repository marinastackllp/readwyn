importer-format-skipped = { $title } ({ $id }): o formato { $format } não é compatível e foi ignorado
importer-file-outside = { $title } ({ $id }): o arquivo { $path } está fora da biblioteca do calibre e foi ignorado
importer-file-missing = { $title } ({ $id }): o arquivo { $path } está ausente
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
importer-exclusive-shelves = { $title } ({ $id }): várias estantes exclusivas: { $shelves }; status mantido: { $kept }
importer-review-skipped = { $title } ({ $id }): a resenha do Goodreads é maior que { $size } MB e foi ignorada
importer-description-cut = { $title } ({ $id }): a descrição é maior que { $size } MB e foi cortada
importer-description-skipped = { $title } ({ $id }): não é possível ler a descrição, e ela foi ignorada
importer-column-value-skipped = { $title } ({ $id }): o valor da coluna personalizada { $column } é grande demais e foi ignorado
importer-shelves-cut = { $title } ({ $id }): o livro está em { $count } estantes do Goodreads e mantém as primeiras { $kept }
importer-book-number-changed = { $title } ({ $id }): o número no calibre está fora do intervalo, por isso o livro recebe o número { $number }
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): mais { $count } aviso sobre o livro não é mostrado
    [many] { $title } ({ $id }): mais { $count } de avisos sobre o livro não são mostrados
   *[other] { $title } ({ $id }): mais { $count } avisos sobre o livro não são mostrados
}
importer-table-skipped = Não é possível ler a tabela { $table } do banco de dados do calibre; a importação continua sem ela
importer-column-skipped = Não é possível ler a coluna personalizada { $column } do banco de dados do calibre; a importação continua sem ela
importer-column-computed = A coluna { $column } da tabela { $table } do banco de dados do calibre calcula os próprios valores; a importação continua sem ela
importer-library-unfinished = A biblioteca do calibre não foi lida, porque o calibre parou no meio de uma alteração. Abra a biblioteca no calibre e tente novamente.
