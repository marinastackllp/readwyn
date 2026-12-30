omnibus-books = { $count ->
   *[other] { $shown }冊
}
omnibus-pages = { $count ->
   *[other] { $shown }ページ
}
omnibus-more-actions = その他の操作
omnibus-cancel = キャンセル

omnibus-merge-menu = 1冊の本に結合…
omnibus-merge-line = { $books }の本から新しい本を作成
omnibus-merge-needs-epub = どの本にもEPUBが必要です
omnibus-merge-needs-two = 2冊以上の本を選択してください
omnibus-reading-books = 本を読み込み中
omnibus-merge-title = 1冊の本に結合
omnibus-heading-many-authors = { $books } · { $first }、{ $second }、{ $others ->
   *[other] ほか{ $others }人の著者
}
omnibus-books-in-order = 本の順序
omnibus-move-up = 上へ移動
omnibus-move-down = 下へ移動
omnibus-title = タイトル
omnibus-authors = 著者
omnibus-add-author = 著者を追加
omnibus-series = シリーズ
omnibus-series-none = なし
omnibus-number = シリーズ番号
omnibus-change-cover = 表紙を変更
omnibus-no-cover = 表紙なし
omnibus-cover-of = { $title }の表紙
omnibus-cover-pages = 各本を表紙から始める
omnibus-cover-pages-line = 各本がそれぞれの表紙ページから始まります。
omnibus-remove-books = 結合した本を取り除く
omnibus-remove-books-on = オン：{ $count }冊の本を、ハイライト、進捗、読書回数とともに取り除きます。
omnibus-remove-books-off = オフ：{ $count }冊の本は、ハイライト、進捗、読書回数とともに残ります。
omnibus-summary = 新しい本は1つのEPUBになり、各本の目次の項目が1つずつ入ります。
omnibus-summary-pages = 新しい本は1つのEPUBになり、各本の目次の項目が1つずつ入ります。約{ $pages }です。
omnibus-merge = { $books }を結合
omnibus-title-needed = 新しい本にタイトルを付けてください。
omnibus-number-invalid = シリーズ番号が数値ではありません。2や2.5などの数値を入力してください。
omnibus-merging = 本を結合中
omnibus-merged = { $books }を「{ $title }」に結合しました。

omnibus-reading-contents = 目次を読み込み中
omnibus-no-entry-to-split = この本には、分割の位置にできる目次の項目がありません。
omnibus-split-title = 複数の本に分割
omnibus-split-help = 新しい本の始まりになる項目にチェックを入れてください。各本は、次にチェックを入れた項目の手前までです。新しい本にはこの本の著者が付き、表紙は付きません。
omnibus-part-title = 新しい本のタイトル
omnibus-part-checked-spoken = チェックが入りました。Tabキーで新しい本のタイトルに移動します。
omnibus-split-count = { $number }冊目 · 約{ $pages }
omnibus-before-entry = { $entry }は最初にチェックを入れた項目より前にあるため、どの新しい本にも入りません。
omnibus-before-text = 最初にチェックを入れた項目より前のテキストは、どの新しい本にも入りません。
omnibus-before-entries = 最初にチェックを入れた項目より前の項目は、どの新しい本にも入りません。
omnibus-remove-source = 元の本を取り除く
omnibus-remove-source-on = オン：{ $title }を、ハイライト、進捗、読書回数とともに取り除きます。
omnibus-remove-source-off = オフ：{ $title }は、ハイライト、進捗、読書回数とともに残ります。
omnibus-new-books = { $count ->
   *[other] 新しい本が{ $shown }冊できます。
}
omnibus-note-source-goes = 元の本は取り除かれます。
omnibus-note-source-stays = 元の本は変更されません。
omnibus-split = { $books }に分割
omnibus-check-an-entry = 新しい本の始まりになる項目にチェックを入れてください。
omnibus-part-title-needed = 「{ $entry }」の本にタイトルを付けてください。
omnibus-splitting = 本を分割中
omnibus-made = 「{ $title }」から{ $books }を作成しました。
omnibus-contents-not-loaded = 本の目次を読み込めませんでした。{ $reason }
omnibus-not-merged = 本は結合されませんでした。{ $reason }
omnibus-not-split = 本は分割されませんでした。{ $reason }
