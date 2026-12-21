## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = 文件已损坏，或不是完整的图书
conversion-converter-failed = 转换器处理此文件时失败
conversion-damaged = 文件已损坏
conversion-drm = 文件有 DRM
conversion-unsupported = 转换器不转换这种文件
# A reason that a newer version of the app recorded.
conversion-other = 文件未能转换
conversion-note-kf8-part-left-out = 文件的 KF8 部分未能转换：已改用 MOBI 6 部分
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } 太大：略去了超出限制的文本
conversion-note-document-too-complex = { $document } 太复杂：略去了超出限制的文本
conversion-note-book-too-complex = 图书太复杂：略去了 { $document } 中超出限制的文本
conversion-note-links-left-out = 第 { $page } 页的部分链接被略去
conversion-note-image-left-out = 第 { $page } 页的一张图片未能转换
conversion-note-images-over-limit = { $count ->
   *[other] { $count } 张图片超出限制，未能转换
}
# A note that a newer version of the app recorded.
conversion-note-other = 图书的一部分未能转换
