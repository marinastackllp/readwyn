## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title }（{ $id }）：不支援格式 { $format }，已略過
importer-file-outside = { $title }（{ $id }）：檔案 { $path } 位於 calibre 書庫之外，已略過
importer-file-missing = { $title }（{ $id }）：缺少檔案 { $path }
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title }（{ $id }）：已略過檔案 { $file }：書籍只保留一個同格式的檔案，即 { $kept }
importer-file-repeated = { $title }（{ $id }）：檔案 { $path } 與書籍的另一個格式是同一個檔案，已略過
importer-file-not-a-book = { $title }（{ $id }）：檔案 { $path } 不是 { $format } 書籍，已略過
importer-cover-skipped = { $why ->
    [not-image] { $title }（{ $id }）：cover.jpg 不是影像
    [too-large] { $title }（{ $id }）：cover.jpg 大於 { $size } MB，已略過
    [outside] { $title }（{ $id }）：cover.jpg 位於 calibre 書庫之外，已略過
    [not-a-file] { $title }（{ $id }）：cover.jpg 不是檔案，已略過
   *[missing] { $title }（{ $id }）：缺少 cover.jpg
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title }（{ $id }）：位於多個互斥的書架 { $shelves }；已保留 { $kept }
importer-review-skipped = { $title }（{ $id }）：Goodreads 書評大於 { $size } MB，已略過
importer-description-cut = { $title }（{ $id }）：簡介超過 { $size } MB，已截短
importer-description-skipped = { $title }（{ $id }）：無法讀取簡介，已略過
importer-column-value-skipped = { $title }（{ $id }）：自訂欄 { $column } 的值過大，已略過
importer-shelves-cut = { $title }（{ $id }）：書籍位於 { $count } 個 Goodreads 書架上，只保留前 { $kept } 個
importer-book-number-changed = { $title }（{ $id }）：calibre 中的編號超出範圍，因此書籍改用編號 { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
   *[other] { $title }（{ $id }）：還有 { $count } 個關於這本書的警告未顯示
}
importer-table-skipped = 無法讀取 calibre 資料庫的資料表 { $table }；匯入會在沒有它的情況下繼續
importer-column-skipped = 無法讀取 calibre 資料庫的自訂欄 { $column }；匯入會在沒有它的情況下繼續
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = calibre 資料庫中資料表 { $table } 的欄 { $column } 會自行計算值；匯入會在沒有它的情況下繼續
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = 未能讀取 calibre 書庫，因為 calibre 在變更過程中停止了。請在 calibre 中開啟該書庫，然後再試一次。
