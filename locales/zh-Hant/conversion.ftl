## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = 檔案已損毀，或不是完整的書籍
conversion-converter-failed = 轉換器無法處理這個檔案
conversion-damaged = 檔案已損毀
conversion-drm = 檔案有 DRM
conversion-unsupported = 轉換器不轉換這種檔案
# A reason that a newer version of the app recorded.
conversion-other = 檔案未能轉換
conversion-note-kf8-part-left-out = 檔案的 KF8 部分未能轉換：已改用 MOBI 6 部分
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } 太大：略過了超出限制之後的文字
conversion-note-document-too-complex = { $document } 太複雜：略過了超出限制之後的文字
conversion-note-book-too-complex = 書籍太複雜：略過了 { $document } 超出限制之後的文字
conversion-note-links-left-out = 第 { $page } 頁的部分連結被略過
conversion-note-image-left-out = 第 { $page } 頁有一張圖片未能轉換
conversion-note-images-over-limit = { $count ->
   *[other] { $count } 張圖片超出限制，未能轉換
}
# A note that a newer version of the app recorded.
conversion-note-other = 書籍的一部分未能轉換
