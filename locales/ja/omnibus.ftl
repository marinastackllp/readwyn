## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
   *[other] { $shown }冊
}
omnibus-pages = { $count ->
   *[other] { $shown }ページ
}
omnibus-more-actions = その他の操作
omnibus-cancel = キャンセル

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = 1冊の本に結合…
omnibus-merge-line = { $books }の本から新しい本を作成
omnibus-merge-needs-epub = どの本にもEPUBが必要です
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = 2冊以上の本を選択してください
# The status while the app reads the books.
omnibus-reading-books = 本を読み込み中
omnibus-merge-title = 1冊の本に結合
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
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
# The placeholder of the series.
omnibus-series-none = なし
omnibus-number = シリーズ番号
omnibus-change-cover = 表紙を変更
omnibus-no-cover = 表紙なし
omnibus-cover-of = { $title }の表紙
omnibus-cover-pages = 各本を表紙から始める
omnibus-cover-pages-line = 各本がそれぞれの表紙ページから始まります。
omnibus-remove-books = 結合した本を取り除く
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = オン：{ $count }冊の本を、ハイライト、進捗、読書回数とともに取り除きます。
omnibus-remove-books-off = オフ：{ $count }冊の本は、ハイライト、進捗、読書回数とともに残ります。
omnibus-summary = 新しい本は1つのEPUBになり、各本の目次の項目が1つずつ入ります。
omnibus-summary-pages = 新しい本は1つのEPUBになり、各本の目次の項目が1つずつ入ります。約{ $pages }です。
# The button: "Merge 3 books".
omnibus-merge = { $books }を結合
omnibus-title-needed = 新しい本にタイトルを付けてください。
omnibus-number-invalid = シリーズ番号が数値ではありません。2や2.5などの数値を入力してください。
# The status while the app merges.
omnibus-merging = 本を結合中
omnibus-merged = { $books }を「{ $title }」に結合しました。

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = 目次を読み込み中
omnibus-no-entry-to-split = この本には、分割の位置にできる目次の項目がありません。
omnibus-split-title = 複数の本に分割
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = 新しい本の始まりになる項目にチェックを入れてください。各本は、次にチェックを入れた項目の手前までです。新しい本にはこの本の著者が付き、表紙は付きません。
# The placeholder of the title of a new book.
omnibus-part-title = 新しい本のタイトル
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = { $number }冊目 · 約{ $pages }
omnibus-before-entry = { $entry }は最初にチェックを入れた項目より前にあるため、どの新しい本にも入りません。
omnibus-before-text = 最初にチェックを入れた項目より前のテキストは、どの新しい本にも入りません。
omnibus-before-entries = 最初にチェックを入れた項目より前の項目は、どの新しい本にも入りません。
omnibus-remove-source = 元の本を取り除く
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = オン：{ $title }を、ハイライト、進捗、読書回数とともに取り除きます。
omnibus-remove-source-off = オフ：{ $title }は、ハイライト、進捗、読書回数とともに残ります。
omnibus-new-books = { $count ->
   *[other] 新しい本が{ $shown }冊できます。
}
omnibus-note-source-goes = 元の本は取り除かれます。
omnibus-note-source-stays = 元の本は変更されません。
# The button: "Split into 3 books".
omnibus-split = { $books }に分割
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = 新しい本の始まりになる項目にチェックを入れてください。
omnibus-part-title-needed = 「{ $entry }」の本にタイトルを付けてください。
# The status while the app splits.
omnibus-splitting = 本を分割中
omnibus-made = 「{ $title }」から{ $books }を作成しました。
