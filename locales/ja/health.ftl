## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = 同じファイル
health-match-same-edition = 同じ版
health-match-same-text = 同じテキスト
health-match-other-edition = 同じ本、別の版
# The groups of the checks.
health-group-details = 詳細
health-group-series = シリーズ
health-group-names = 名前
health-group-files = ファイル
# The names of the checks.
health-check-missing-details = 不足している詳細
health-check-small-cover = 小さい表紙
health-check-invalid-isbn = 無効なISBN
health-check-series-gap = シリーズの欠番
health-check-series-same-number = 同じ番号が2つ
health-check-series-order = シリーズの順序
health-check-series-in-title = タイトル内のシリーズ
# The letter case: a text in capitals or in lower case.
health-check-case = 大文字と小文字
health-check-author-spellings = 同じ著者、2つの表記
health-check-did-not-convert = 変換の失敗
health-check-partly-converted = 一部のみ変換
health-check-broken-epub = 壊れたEPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = これらの本には、対象のフィールドに値がありません。
health-about-small-cover = 表紙の高さが870ピクセル未満です。
health-about-invalid-isbn = ISBNの桁数が正しくないか、チェックディジットが正しくありません。
health-about-series-gap = シリーズの欠けている番号の前と後の本が、ライブラリにあります。
health-about-series-same-number = シリーズの2冊の本が同じ番号です。
health-about-series-order = シリーズ番号の順序が、出版日の順序と異なります。
health-about-series-in-title = 本にシリーズがなく、タイトルにシリーズ情報が含まれています。
health-about-case = タイトルまたは著者が、すべて大文字またはすべて小文字です。
health-about-author-spellings = 2つの著者名が、正規化すると同じになります。
health-about-did-not-convert = ファイルを変換できませんでした。新しいバージョンのコンバーターで、もう一度変換します。
health-about-partly-converted = 一部だけ変換されたファイルです：コンバーターが上限を超えた部分のテキストを省きました。新しいバージョンのコンバーターで、もう一度変換します。
health-about-broken-epub = EPUBのマニフェストとファイルが一致しないか、目次のリンクの参照先がありません。
health-about-drm = EPUBに、難読化されたフォントではない暗号化されたファイルがあります。
# The fields that "Missing details" counts.
health-field-cover = 表紙
health-field-description = 説明
health-field-isbn = ISBN
health-field-publisher = 出版社
health-field-published = 出版日
health-field-language = 言語
health-field-genre = ジャンル
health-field-pages = ページ数
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = 表紙
health-missing-description = 説明
health-missing-isbn = ISBN
health-missing-publisher = 出版社
health-missing-published = 出版日
health-missing-language = 言語
health-missing-genre = ジャンル
health-missing-pages = ページ数
# The fields that a fix changes.
health-fix-title = タイトル
health-fix-authors = 著者
health-fix-series = シリーズ

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = 大文字と小文字を修正…
health-panel-use-one-name = 1つの名前に統一…
health-panel-move-to-series = シリーズに移動…
health-panel-from-the-kept-book = 残す本から
health-panel-from-the-other-book = もう一方の本から
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · 残す本にあります
health-panel-comes-from-another-book = · 別の本から移ります
health-panel-comes-from-other-book = · もう一方の本から移ります

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = 形式
health-rules-size = サイズ
health-rules-added = 追加日
health-rules-status = ステータス
health-rules-highlights = ハイライト
health-rules-shelves = 本棚
health-rules-no-books-look-like-same = 同じ本と思われる本はありません。
health-rules-these-books-look-like-same = これらの本は同じ本と思われます。1冊の本に結合するか、重複ではないとマークしてください。
health-rules-nothing-to-fix = 修正するものはありません。
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = これまでに読み込んだファイルでは、何も見つかりませんでした。
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = 重複ではないとマークしました。
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = 無視したものを非表示
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Open LibraryにもGoogle Booksにも、これより大きい表紙はありません。この本は、表紙が変わるまで「小さい表紙」の対象から外れます。
health-rules-fetch-metadata = 詳細を取得
health-rules-fetch-a-cover = 表紙を取得
health-rules-edit-details = 詳細を編集
health-rules-fix-case = 大文字と小文字を修正…
health-rules-move-to-series = シリーズに移動…
health-rules-fix-case-2 = 大文字と小文字を修正
health-rules-each-title-author-capitals-lower = すべて大文字またはすべて小文字のタイトルと著者を、タイトル用の大文字と小文字に直します。変更するものにチェックを入れてください。保存するまで何も変わりません。
health-rules-use-one-name = 1つの名前に統一
health-rules-these-are-two-spellings-one = これらは同じ著者の2つの表記です。すべての本に使う名前を選択してください。
health-rules-move-to-series-2 = シリーズに移動
health-rules-series-information-moves-from-title = シリーズ情報をタイトルからシリーズに移動します。変更するものにチェックを入れてください。保存するまで何も変わりません。
health-rules-save = 保存
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = 読書回数
health-rules-identifiers = 識別子
health-rules-reading-data = 読書データ
health-rules-data-status = ステータス
health-rules-data-progress = 進捗
health-rules-data-rating = 評価
health-rules-data-review = レビュー
health-rules-data-bookmarks = ブックマーク
health-rules-data-time-read = 読書時間
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = このファイルの扱いを選択してください。
health-rules-choose-what-do-each-these = これらのファイルのそれぞれについて、扱いを選択してください。
health-rules-done = 完了
health-rules-add-to-that-book = その本に追加
health-rules-add-as-new-book = 新しい本として追加
health-rules-skip = スキップ

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = 不足している詳細を取得…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Open LibraryとGoogle Booksから
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] 「{ $library }」でより良い表紙を検索中です。検索は一度に1つしか実行できません。終わるまでお待ちください。
   *[details] 「{ $library }」で不足している詳細を取得中です。検索は一度に1つしか実行できません。終わるまでお待ちください。
}
health-fetch-search-details-stopped-error = 詳細の検索が途中で停止しました。もう一度開始してください。
health-fetch-starting-search-covers = 表紙の検索を開始中
health-fetch-starting-search-details = 詳細の検索を開始中
health-fetch-open-library-asks-one-request = Open Libraryへのリクエストは1秒に1件までのため、時間がかかります。詳細を確認するまで何も変わりません。
health-fetch-nothing-changes-until-you-review = 確認するまで何も変わりません。
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = ライブラリでは何も変わっていません。
health-fetch-page-count = ページ数
health-fetch-genres = ジャンル
health-fetch-published-date = 出版日
health-fetch-no-source-knows-book = どの提供元にもこの本の情報がありません。
health-fetch-no-source-has-missing-fields = どの提供元にも、不足しているフィールドの値がありません。
health-fetch-save-details = 詳細を保存

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = 保存中
health-screen-merging = 結合中
health-screen-fetching-a-cover = 表紙を取得中
health-screen-adding-books = 本を追加中
health-screen-duplicates = 重複
health-screen-checks = 診断項目
health-screen-library-health = クリーンアップ
health-screen-loading = 読み込み中…
health-screen-fields-that-count = 対象のフィールド
health-screen-ignore-for-this-book = この本では無視
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = もう一度表示
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = 元に戻す
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · 両方の本にあります。残すファイルを選択してください。
health-screen-files = ファイル
health-screen-the-kept-book-gets = 残す本に移るもの
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = ほかの本には読書データがありません。移るのはファイルだけです。
health-screen-status-progress-rating-review-kept = 残す本のステータス、進捗、評価、レビューは変わりません。
health-screen-compaction-frees-files-removed-book = 取り除いた本のファイルは、設定 › ライブラリで「容量を解放」をクリックするとディスクから削除されます。
health-screen-cancel = キャンセル
health-screen-merge = 結合
health-screen-nothing-to-change = 変更するものはありません。
health-screen-skip-all = すべてスキップ
health-screen-not-duplicates = 重複ではない
health-screen-merge-2 = コピーを結合…
health-screen-keep-this-book = この本を残す

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = 詳細を保存中
health-fetch-review-details = 詳細を確認
health-fetch-stop = 停止
health-fetch-review-the-missing-details = 不足している詳細を確認

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = 「{ $title }」のコピーを結合しました。
health-rules-saved-changes = { $count ->
   *[other] { $count }件の変更を保存しました。
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
   *[other] { $books }冊の本を追加しました。
}
health-rules-added-files = { $files ->
   *[other] { $files }個のファイルを、対応する本に追加しました。
}
health-rules-added-books-and-files = { $books ->
   *[other] { $books }冊の本
}を追加し、{ $files ->
   *[other] { $files }個のファイルを対応する本に
}追加しました。
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = 読書中 · { $percent }%
health-rules-duplicates-first = これらの本は同じ本と思われます。1冊の本に結合するか、重複ではないとマークしてください。{ $total }グループ中、最初の{ $shown }グループを表示しています。
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
   *[other] { $shown }冊の本は、対象のフィールドに値がありません。
}
health-rules-findings = { $count ->
   *[other] { $shown }件見つかりました。
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = { $shown }件を無視しています。
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = 無視した{ $shown }件を表示
health-rules-no-taller-covers = { $count ->
   *[other] { $shown }冊の本には、これより大きい表紙がありません。
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = 最初の{ $shown }件を表示しています。
health-rules-save-changes = { $count ->
   *[other] { $count }件の変更を保存
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = { $count }冊のコピーを結合
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }。残す本を選択してください。残す本には、{ $others ->
    [1] もう一方の本のファイルと読書データが移り、もう一方の本は取り除かれます
   *[other] ほかの本のファイルと読書データが移り、ほかの本は取り除かれます
}。
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
   *[other] { $count }回
}
health-rules-highlights-count = { $count ->
   *[other] { $count }件のハイライトとメモ
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · { $date }に追加
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
   *[other] { $count }冊の本が、ライブラリにある本と同じと思われます
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
   *[other] ほかの{ $count }冊は追加しました。{ $each }
}
health-rules-review-summary = { $adds }個を追加 · { $skips }個をスキップ
health-rules-add-files = { $count ->
   *[other] { $count }個のファイルを追加
}
health-rules-match-format = · { $format } · 次の本と同じと思われます：
health-rules-match-authors = { $authors }著
health-rules-match-line = { $formats } · { $date }に追加
health-rules-add-note = その本にはすでに{ $format }があるため、このファイルをその本に追加できません。

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = 不足している詳細を取得中 · { $count ->
   *[other] { $total }冊
}中{ $done }冊
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $looked ->
   *[other] { $looked_shown }冊
}中{ $books }冊の本で、不足している詳細が{ $fields ->
   *[other] { $fields_shown }件
}見つかりました
health-fetch-kept-not-found = { $count ->
   *[other] { $shown }冊の本
}は、どの提供元にも情報がありません。
health-fetch-kept-no-values = { $count ->
   *[other] { $shown }冊の本
}の不足しているフィールドの値は、どの提供元にもありません。
health-fetch-kept-failed = { $count ->
   *[other] { $shown }冊の本
}について、提供元から応答がありませんでした。
health-fetch-none = { $count ->
    [1] この本の不足している詳細は、どの提供元にもありません。
   *[other] これらの{ $shown }冊の本の不足している詳細は、どの提供元にもありません。
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [1] この本について、提供元から応答がありませんでした。
   *[other] これらの{ $shown }冊の本について、提供元から応答がありませんでした。
}
health-fetch-review-subtitle = { $books ->
   *[other] { $books_shown }冊
}の本の不足している詳細{ $fields ->
   *[other] { $fields_shown }件
} · 本に値がないフィールドだけです。保存するまで何も変わりません。
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = { $height }ピクセル未満：クリーンアップの「小さい表紙」に表示されます。
health-fetch-ticked = { $count ->
   *[other] { $all }件
}中{ $ticked }件にチェックあり
health-fetch-save-count = { $count ->
   *[other] { $shown }件の詳細を保存
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
   *[other] { $shown }件の詳細を保存しました。
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
   *[other] { $saved }{ $shown }個のフィールドは、取得の後に値が入ったため、その値のままです。
}
# The note while the panel reads the files of the library.
health-panel-reading-files = ライブラリのファイルを読み込み中です。残り{ $left }。
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
   *[other] まだ読み込んでいないファイルが{ $shown }個あります。{ $name }でこのパネルを開くまで、診断の対象外になります。
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
   *[other] まだ読み込んでいないファイルが{ $shown }個あります。診断の対象外になります。
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
   *[other] { $count }冊
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = 「{ $title }」から
