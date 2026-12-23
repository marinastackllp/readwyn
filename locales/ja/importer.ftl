## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title }（{ $id }）：形式{ $format }はサポートされていないため、スキップしました
importer-file-outside = { $title }（{ $id }）：ファイル{ $path }はcalibreライブラリの外にあるため、スキップしました
importer-file-missing = { $title }（{ $id }）：ファイル{ $path }が見つかりません
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title }（{ $id }）：ファイル{ $file }をスキップしました。この本には、この形式のファイルとして{ $kept }を残します
importer-file-repeated = { $title }（{ $id }）：ファイル{ $path }はこの本の別の形式と同じファイルのため、スキップしました
importer-file-not-a-book = { $title }（{ $id }）：ファイル{ $path }は{ $format }の本ではないため、スキップしました
importer-cover-skipped = { $why ->
    [not-image] { $title }（{ $id }）：cover.jpgは画像ではありません
    [too-large] { $title }（{ $id }）：cover.jpgが{ $size } MBより大きいため、スキップしました
    [outside] { $title }（{ $id }）：cover.jpgはcalibreライブラリの外にあるため、スキップしました
    [not-a-file] { $title }（{ $id }）：cover.jpgはファイルではないため、スキップしました
   *[missing] { $title }（{ $id }）：cover.jpgが見つかりません
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title }（{ $id }）：読書ステータスを表す本棚が複数あります（{ $shelves }）。{ $kept }を残しました
importer-review-skipped = { $title }（{ $id }）：Goodreadsのレビューが{ $size } MBより大きいため、スキップしました
importer-description-cut = { $title }（{ $id }）：説明が{ $size } MBより長いため、切り詰めました
importer-description-skipped = { $title }（{ $id }）：説明を読み取れないため、スキップしました
importer-column-value-skipped = { $title }（{ $id }）：カスタム列{ $column }の値が大きすぎるため、スキップしました
importer-shelves-cut = { $title }（{ $id }）：この本は{ $count }個のGoodreadsの本棚にあります。最初の{ $kept }個を残しました
importer-book-number-changed = { $title }（{ $id }）：calibreでの番号が範囲外のため、この本には番号{ $number }を付けました
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
   *[other] { $title }（{ $id }）：この本に関するほか{ $count }件の警告は表示されていません
}
importer-table-skipped = calibreデータベースのテーブル{ $table }を読み取れません。このテーブルなしでインポートを続けます
importer-column-skipped = calibreデータベースのカスタム列{ $column }を読み取れません。この列なしでインポートを続けます
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = calibreデータベースのテーブル{ $table }にある列{ $column }は、値を計算で求めます。この列なしでインポートを続けます
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = calibreが変更の途中で停止したため、calibreライブラリを読み取れませんでした。calibreでライブラリを開いてから、もう一度お試しください。
