importer-format-skipped = { $title }（{ $id }）：不支援格式 { $format }，已略過
importer-file-outside = { $title }（{ $id }）：檔案 { $path } 位於 calibre 書庫之外，已略過
importer-file-missing = { $title }（{ $id }）：缺少檔案 { $path }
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
importer-exclusive-shelves = { $title }（{ $id }）：位於多個互斥的書架 { $shelves }；已保留 { $kept }
importer-review-skipped = { $title }（{ $id }）：Goodreads 書評大於 { $size } MB，已略過
importer-description-cut = { $title }（{ $id }）：簡介超過 { $size } MB，已截短
importer-description-skipped = { $title }（{ $id }）：無法讀取簡介，已略過
importer-column-value-skipped = { $title }（{ $id }）：自訂欄 { $column } 的值過大，已略過
importer-shelves-cut = { $title }（{ $id }）：書籍位於 { $count } 個 Goodreads 書架上，只保留前 { $kept } 個
importer-book-number-changed = { $title }（{ $id }）：calibre 中的編號超出範圍，因此書籍改用編號 { $number }
importer-more-warnings = { $count ->
   *[other] { $title }（{ $id }）：還有 { $count } 個關於這本書的警告未顯示
}
importer-table-skipped = 無法讀取 calibre 資料庫的資料表 { $table }；匯入會在沒有它的情況下繼續
importer-column-skipped = 無法讀取 calibre 資料庫的自訂欄 { $column }；匯入會在沒有它的情況下繼續
importer-column-computed = calibre 資料庫中資料表 { $table } 的欄 { $column } 會自行計算值；匯入會在沒有它的情況下繼續
importer-library-unfinished = 未能讀取 calibre 書庫，因為 calibre 在變更過程中停止了。請在 calibre 中開啟該書庫，然後再試一次。
