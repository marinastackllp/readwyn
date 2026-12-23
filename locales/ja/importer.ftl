importer-format-skipped = { $title }（{ $id }）：形式{ $format }はサポートされていないため、スキップしました
importer-file-outside = { $title }（{ $id }）：ファイル{ $path }はcalibreライブラリの外にあるため、スキップしました
importer-file-missing = { $title }（{ $id }）：ファイル{ $path }が見つかりません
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
importer-exclusive-shelves = { $title }（{ $id }）：読書ステータスを表す本棚が複数あります（{ $shelves }）。{ $kept }を残しました
importer-review-skipped = { $title }（{ $id }）：Goodreadsのレビューが{ $size } MBより大きいため、スキップしました
importer-description-cut = { $title }（{ $id }）：説明が{ $size } MBより長いため、切り詰めました
importer-description-skipped = { $title }（{ $id }）：説明を読み取れないため、スキップしました
importer-column-value-skipped = { $title }（{ $id }）：カスタム列{ $column }の値が大きすぎるため、スキップしました
importer-shelves-cut = { $title }（{ $id }）：この本は{ $count }個のGoodreadsの本棚にあります。最初の{ $kept }個を残しました
importer-book-number-changed = { $title }（{ $id }）：calibreでの番号が範囲外のため、この本には番号{ $number }を付けました
importer-more-warnings = { $count ->
   *[other] { $title }（{ $id }）：この本に関するほか{ $count }件の警告は表示されていません
}
importer-table-skipped = calibreデータベースのテーブル{ $table }を読み取れません。このテーブルなしでインポートを続けます
importer-column-skipped = calibreデータベースのカスタム列{ $column }を読み取れません。この列なしでインポートを続けます
importer-column-computed = calibreデータベースのテーブル{ $table }にある列{ $column }は、値を計算で求めます。この列なしでインポートを続けます
importer-library-unfinished = calibreが変更の途中で停止したため、calibreライブラリを読み取れませんでした。calibreでライブラリを開いてから、もう一度お試しください。
