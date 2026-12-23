## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title }（{ $id }）：不支持格式 { $format }，已跳过
importer-file-outside = { $title }（{ $id }）：文件 { $path } 位于 calibre 书库之外，已跳过
importer-file-missing = { $title }（{ $id }）：缺少文件 { $path }
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title }（{ $id }）：已跳过文件 { $file }：这本书的每种格式只保留一个文件，即 { $kept }
importer-file-repeated = { $title }（{ $id }）：文件 { $path } 与这本书的另一种格式是同一个文件，已跳过
importer-file-not-a-book = { $title }（{ $id }）：文件 { $path } 不是 { $format } 图书，已跳过
importer-cover-skipped = { $why ->
    [not-image] { $title }（{ $id }）：cover.jpg 不是图像
    [too-large] { $title }（{ $id }）：cover.jpg 大于 { $size } MB，已跳过
    [outside] { $title }（{ $id }）：cover.jpg 位于 calibre 书库之外，已跳过
    [not-a-file] { $title }（{ $id }）：cover.jpg 不是文件，已跳过
   *[missing] { $title }（{ $id }）：缺少 cover.jpg
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title }（{ $id }）：位于多个互斥书架 { $shelves }；已保留 { $kept }
importer-review-skipped = { $title }（{ $id }）：Goodreads 书评大于 { $size } MB，已跳过
importer-description-cut = { $title }（{ $id }）：简介超过 { $size } MB，已截断
importer-description-skipped = { $title }（{ $id }）：无法读取简介，已跳过
importer-column-value-skipped = { $title }（{ $id }）：自定义列 { $column } 的值过大，已跳过
importer-shelves-cut = { $title }（{ $id }）：这本书位于 { $count } 个 Goodreads 书架上，仅保留前 { $kept } 个
importer-book-number-changed = { $title }（{ $id }）：calibre 中的编号超出范围，因此这本书获得编号 { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
   *[other] { $title }（{ $id }）：另有 { $count } 条关于这本书的警告未显示
}
importer-table-skipped = 无法读取 calibre 数据库的表 { $table }；导入将跳过它继续进行
importer-column-skipped = 无法读取 calibre 数据库的自定义列 { $column }；导入将跳过它继续进行
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = calibre 数据库中表 { $table } 的列 { $column } 由计算得出其值；导入将跳过它继续进行
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = 未能读取 calibre 书库，因为 calibre 在更改过程中停止了。请在 calibre 中打开该书库，然后重试。
