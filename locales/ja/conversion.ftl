## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = ファイルが破損しているか、本の全体ではありません
conversion-converter-failed = このファイルでコンバーターが失敗しました
conversion-damaged = ファイルが破損しています
conversion-drm = ファイルにDRMがあります
conversion-unsupported = コンバーターはこの種類のファイルを変換しません
# A reason that a newer version of the app recorded.
conversion-other = ファイルを変換できませんでした
conversion-note-kf8-part-left-out = ファイルのKF8部分を変換できませんでした：MOBI 6部分を使いました
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document }が大きすぎます：上限を超えた部分のテキストを省きました
conversion-note-document-too-complex = { $document }が複雑すぎます：上限を超えた部分のテキストを省きました
conversion-note-book-too-complex = 本が複雑すぎます：{ $document }の上限を超えた部分のテキストを省きました
conversion-note-links-left-out = { $page }ページのリンクの一部を省きました
conversion-note-image-left-out = { $page }ページの画像を1つ変換できませんでした
conversion-note-images-over-limit = { $count ->
   *[other] { $count }個の画像が上限を超えたため、変換できませんでした
}
# A note that a newer version of the app recorded.
conversion-note-other = 本の一部を変換できませんでした
