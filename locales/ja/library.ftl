## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = ライブラリ
library-add-books = 本を追加
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = 本を追加するほかの方法
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = ファイルを選択…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = calibreからインポート…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Goodreadsからインポート…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = 開く
library-loading = 読み込み中…
# The button of the 3D library, for a screen reader.
library-enter-3d = 3Dライブラリに入る
library-try-again = 再試行
library-empty = 一致する本はありません。
library-empty-on-device = このリストの本はデバイスにありません。

### The toolbar, the sort, and the layout.

library-filter = フィルター
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] フィルター
   *[other] フィルター、{ $count }個適用中
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = 本棚とスマート本棚、ジャンル、タグ、著者、シリーズ、言語、形式
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = 並べ替え：{ $key }
library-sort-by = 並べ替えの基準
library-sort-newest = 新しい順
library-sort-oldest = 古い順
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = 読了率の高い順
library-sort-least-read = 読了率の低い順
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = 高い順
library-sort-lowest = 低い順
library-sort-z-a = Z～A
library-sort-a-z = A～Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = 追加日で並べ替え（新しい順）
library-group-series = シリーズをまとめる
library-group-series-line = シリーズごとに1つのタイル
library-layout-grid = グリッド
library-layout-list = リスト
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = 読書ステータス
library-tab-all = すべて
library-tab-reading = 読書中
library-tab-next-up = 次に読む
library-tab-to-read = 読みたい
library-tab-read = 読了
library-tab-did-not-finish = 中断
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }、{ $books }
library-status-tab-spoken-filtered = { $label }、フィルターに一致する{ $books }
# The tabs of the library of another device.
library-offline-all = すべて
library-offline-only = オフラインで利用可能
# The columns of the list.
library-column-title = タイトル
library-column-author = 著者
library-column-status = ステータス
library-column-progress = 進捗
library-column-rating = 評価
library-column-last-read = 最後に読んだ日
library-column-added = 追加日
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = 並べ替え：{ $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = 表示
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = 本の順序と、シリーズの本を1つのグループとして表示するかどうかを選択します

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = 読書ステータスなし
# The language of a book: "in Tamil".
library-book-language = 言語：{ $language }
library-book-comic = コミック
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = シリーズ「{ $series }」の{ $number }作目
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }、{ $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }、ステータス：{ $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = 選択中
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = 位置：{ $count }件中{ $index }件目
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = 全{ $size ->
   *[other] { $size }冊
}中、ここに{ $books }冊
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }、{ $read }冊読了
# A book of another computer that is kept on this computer, in its description.
library-book-kept = オフラインで利用可能
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = { $device }上のみ
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = オーディオブックを作成中
library-book-audiobook-ready = オーディオブック作成済み
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Returnキーで本のページを開きます
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Returnキーでシリーズのページを開きます
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series }シリーズ
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = 最後に読んだ日：{ $date }
library-book-not-read = まだ読んでいません
library-book-added = 追加日：{ $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }、{ $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }、{ $own }

### The search.

library-clear-search = 検索をクリア
library-search-books = 本
library-search-authors = 著者
library-search-series = シリーズ
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓で移動 · Returnで開く · Escで閉じる
   *[other] ↑ ↓で移動 · Enterで開く · Escで閉じる
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = タイトル、著者、シリーズで「{ $query }」に一致する本{ $count ->
    [0] はありません
   *[other] が{ $shown }冊あります
}
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · これらのみ表示
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }（「{ $tab }」タブ）。{ $all ->
    [0] 「すべて」タブにも一致する本はありません。
   *[other] 「すべて」タブでは{ $shown }冊が一致します。
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }、結果{ $count }件中{ $place }件目
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }。上下の矢印キーで結果を移動し、Returnキーで本のページを開きます
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }。上下の矢印キーで結果を移動し、Returnキーでこれらの本のみを表示します
library-search-spoken-book = { $title }、本
library-search-spoken-book-sub = { $title }、{ $sub }、本
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }、{ $kind ->
    [author] 著者
   *[series] シリーズ
}、{ $books }

### The Filter panel.

library-filter-title = フィルター
# The count of the filters that are on: "2 on".
library-filters-on = { $count }個適用中
library-clear-all = すべてクリア
library-new-smart-shelf = 新規スマート本棚
library-filter-shelf = 本棚
library-filter-genre = ジャンル
library-filter-tag = タグ
library-filter-author = 著者
library-filter-series = シリーズ
library-filter-language = 言語
library-filter-format = 形式
library-filter-no-tag = この名前のタグはありません。
library-filter-no-author = この名前の著者はいません。
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }。{ $total }人中{ $shown }人の著者を表示しています。入力すると、ほかの著者を検索できます。
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }。{ $total }個中{ $shown }個のタグを表示しています。入力すると、ほかのタグを検索できます。
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $count }件中{ $index }件目
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = { $count }件中1件目、左右の矢印キーでほかの項目に移動します
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = { $count }件中1件目、上下の矢印キーでほかの項目に移動します
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = チェックを入れた{ $kind ->
    [shelf] 本棚
    [tag] タグ
   *[author] 著者
}が先頭に表示されます
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = スマート本棚
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1個を選択中
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = 未選択
library-filter-any-series = すべてのシリーズ
library-show-all-shelves = { $count }個の本棚をすべて表示
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = スマート本棚「{ $name }」を編集
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
   *[other] { $total }個中{ $shown }個のタグ · 入力してさらに検索
}
library-filter-more-authors = { $count ->
   *[other] { $total }人中{ $shown }人の著者 · 入力してさらに検索
}
# The button that shows every genre: "All 14".
library-all-genres = すべて（{ $count }）
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = { $name }にある本のみ
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = { $name }上
library-on-the-device = デバイス上
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = { $maker }に送信
library-send-to-device = デバイスに送信
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = 送信
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = 本棚：{ $value }
library-chip-author = 著者：{ $value }
library-chip-series = シリーズ：{ $value }
library-chip-language = 言語：{ $value }
library-chip-format = 形式：{ $value }
library-chip-genre = ジャンル：{ $value }
library-chip-tag = タグ：{ $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = { $books }中{ $shown }冊を表示：
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line }{ $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab }タブ
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = このフィルターを取り除きます

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $size }冊中{ $books }冊
library-with-read = { $count } · { $read }冊読了
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = 全{ $size }冊中、ここに{ $books }冊
library-series-page-here = ここに{ $books }
library-series-start = { $title }を読み始める
library-series-continue = { $title }の続きを読む
library-series-read-again = { $title }をもう一度読む
# The books of a series that the library does not have.
library-series-gap-book = { $number }作目
library-series-gap-books = { $from }～{ $to }作目

### The welcome screen.

library-welcome = { -brand-name }へようこそ
library-welcome-lead = 本、ハイライト、電子書籍リーダーをひとつの場所に。まずは、手元にある本から始めましょう。
library-welcome-add = 本を追加
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB、MOBI、AZW3、PDF、OEBのファイルと、CBZ、CB7、CBTのコミック。古い形式のファイルには、読書用にEPUB 3のコピーを作成します。
library-welcome-choose = ファイルを選択…
library-welcome-import = calibreからインポート
library-welcome-import-line = 表紙、シリーズ、タグ、評価、レビュー、Goodreadsの本棚、Koboのデータを引き継ぎます。インポートは1回だけで、calibreはそのまま残ります。
library-welcome-remote = 別のコンピューターのライブラリを使用
library-welcome-remote-line = { $system ->
    [mac] 本は別のコンピューターにあります。このMacでも読めます。
   *[other] 本は別のコンピューターにあります。このコンピューターでも読めます。
}
library-welcome-drop = または、このウィンドウのどこかに本のファイルをドロップしてください。
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }、{ $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }。{ $line }

### The import from calibre and the jobs.

library-scan-none = 本が見つかりませんでした
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = { $books }（{ $size }）が見つかりました
library-estimate-short = このライブラリでは1分もかかりません。
library-estimate-minutes = { $minutes ->
   *[other] このライブラリでは約{ $minutes }分かかります。
}
library-estimate-hours = { $hours ->
   *[other] このライブラリでは約{ $hours }時間かかります。
}
library-estimate-hours-minutes = このライブラリでは約{ $hours ->
   *[other] { $hours }時間
}{ $minutes ->
   *[other] { $minutes }分
}かかります。
# The button that starts the import from calibre, without a count. A verb.
library-import = インポート
# The same button with the count: "Import 1,204 books".
library-import-books = { $books }をインポート
# The progress of a job: "12 of 1,204".
library-done-of-total = { $total }冊中{ $done }冊
library-import-headline = { $total }{ $count ->
   *[other] 冊
}中{ $done }冊をインポート中
# The book that the import copies now.
library-import-now = 現在：{ $title }
library-import-now-copying = 現在：{ $title }、コピー中
library-import-now-converting = 現在：{ $title }、{ $format }をEPUB 3に変換中
library-import-note = 本は届いた順に下に表示されます。インポート中も、本を読んだり同期したりできます。
library-stop-import = インポートを停止
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = 残り1分未満
library-left-about = 残り約{ $time }
library-time-minutes = { $minutes }分
library-time-hours = { $hours }時間
library-time-hours-minutes = { $hours }時間{ $minutes }分
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · 残り{ $time }
library-stack-left-short = { $progress } · 残り1分未満
# The line of the switcher of the libraries during an import.
library-importing = インポート中 · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] calibreからのインポートが停止しました。
    [compact] 容量の解放が停止しました。
    [covers] 表紙の検索が停止しました。
   *[details] 詳細の検索が停止しました。
}{ $reason }
library-import-stopped = インポートを停止しました。{ $books }のうち{ $done }冊が{ $library }にあります。
library-imported = { $books }を{ $library }にインポートしました。
library-import-problems = { $count ->
   *[other] { $count }冊の本で問題が発生しました。
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
   *[other] ほかに{ $count }冊の本で問題が発生しました。
}
library-compact-stopped = 容量の解放を停止しました。何も変更されていません。
library-compacted = { $library }の容量を解放しました。
library-covers-stopped = 表紙の検索を停止しました。
library-covers-ended = 表紙の検索が終了しました。
library-details-stopped = 詳細の検索を停止しました。
library-details-ended = 詳細の検索が終了しました。

### The library of another device and the status card.

library-unreachable = { $name }に接続できません。
library-unreachable-text = オフラインで利用可能な本は引き続き開けます。進捗とハイライトは、{ $name }に再び接続できたときに送信されます。{ -brand-name }は30秒ごとに再試行します。
# The Sync button while the other device cannot be reached.
library-sync-needs = 同期には{ $name }が必要
library-sending-to = { $name }に送信中
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = オフライン中の変更{ $count ->
   *[other] { $shown }件
}中{ $sent }件
# The levels are names of server-level-*.
library-access-request = { $level }アクセスをリクエストしています。現在のアクセスレベルは{ $current }です。
library-pair-request = ライブラリへのアクセスをリクエストしています。アクセスレベルは{ $level }になります。設定で変更できます。
library-libraries-on = { $name }のライブラリ
library-connection-to = { $name }への接続…
library-libraries = { $count ->
    [0] ライブラリはまだありません
   *[other] { $shown }個のライブラリ
}
# The books of a library that are available offline: "12 offline".
library-offline-count = オフライン{ $count }冊
