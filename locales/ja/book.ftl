## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = 読みたい
book-status-next-up = 次に読む
book-status-reading = 読書中
book-status-read = 読了
book-status-did-not-finish = 中断
# The first button of the book page.
book-action-read = 読む
book-action-continue = 続きを読む
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = もう一度読む
book-action-read-privately = プライベートで読む
book-action-open = 開く
# The kinds of book in the filter of the library.
book-kind-ebooks = 電子書籍
book-kind-comics = コミック

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = アクセシビリティ
# The line at the top of the tab.
book-accessibility-lead = この本のファイルの出版社が、アクセシビリティについて表明している内容です。
# The tab while the metadata loads.
book-accessibility-loading = 読み込み中…
# A group or a statement without metadata.
book-accessibility-no-information = 情報はありません

## The titles of the groups.

book-accessibility-ways-of-reading = 読み方
book-accessibility-conformance = 適合性
book-accessibility-navigation = ナビゲーション
book-accessibility-rich-content = リッチコンテンツ
book-accessibility-hazards = 危険要素
book-accessibility-summary = アクセシビリティの概要
book-accessibility-legal = 法的事項
book-accessibility-additional = その他のアクセシビリティ情報
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = 適合性の詳細情報

## Ways of reading.

book-accessibility-visual-modifiable = 表示を変更可能
book-accessibility-visual-unmodifiable = 表示を変更不可
book-accessibility-visual-unknown = 表示を変更できるかどうかの情報はありません
book-accessibility-nonvisual-readable = 読み上げまたはダイナミック点字で読むことが可能
book-accessibility-nonvisual-not-fully = 読み上げまたはダイナミック点字では一部を読むことができません
book-accessibility-nonvisual-none = 読み上げまたはダイナミック点字では読むことができません
book-accessibility-nonvisual-unknown = 視覚を使わない読み方についての情報はありません
book-accessibility-alt-text = 代替テキストあり
book-accessibility-audio-synchronized = テキストと同期した録音済みの音声
book-accessibility-audio-only = 録音済みの音声のみ
book-accessibility-audio-clips = 録音済みの音声クリップ

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = この出版物は、アクセシビリティの最低限の基準を満たしています
book-accessibility-conformance-aa = この出版物は、一般に認められたアクセシビリティの基準を満たしています
book-accessibility-conformance-aaa = この出版物は、一般に認められたアクセシビリティの基準を上回っています
book-accessibility-conformance-unknown = この出版物が一般に認められたアクセシビリティの基準に適合しているかどうかは判断できません
book-accessibility-certifier = この出版物は{ $certifier }によって認証されています
book-accessibility-credential = 認証機関の資格は{ $credential }です
book-accessibility-claim = この出版物は、EPUB Accessibility { $epub } WCAG { $wcag }のレベル{ $level }を満たしていると表明しています
book-accessibility-certified-on = この出版物は{ $date }に認証されました
# A link that opens the report of the certifier in the browser.
book-accessibility-report = 詳しくは、認証機関のレポートを参照してください

## Navigation.

book-accessibility-toc = 目次
book-accessibility-index = 索引
book-accessibility-headings = 見出し
book-accessibility-page-navigation = ページへ移動

## Rich content.

book-accessibility-math-mathml = MathMLによる数式
book-accessibility-math-latex = LaTeXによる数式
book-accessibility-math-described = 数式のテキストによる説明あり
book-accessibility-chemistry-mathml = MathMLによる化学式
book-accessibility-chemistry-latex = LaTeXによる化学式
book-accessibility-extended-descriptions = 情報量の多い画像に詳しい説明あり
book-accessibility-closed-captions = 動画にクローズドキャプションあり
book-accessibility-open-captions = 動画にオープンキャプションあり
book-accessibility-transcript = 書き起こしあり

## Hazards.

book-accessibility-hazards-none = 危険要素なし
book-accessibility-hazards-unknown = 危険要素があるかどうかは不明です
book-accessibility-flashing = 点滅するコンテンツ
book-accessibility-motion = 動きのシミュレーション
book-accessibility-sound = 音
book-accessibility-flashing-unknown = 点滅の危険要素は不明
book-accessibility-motion-unknown = 動きのシミュレーションの危険要素は不明
book-accessibility-sound-unknown = 音の危険要素は不明
book-accessibility-flashing-none = 点滅の危険要素なし
book-accessibility-motion-none = 動きのシミュレーションの危険要素なし
book-accessibility-sound-none = 音の危険要素なし

## Legal considerations.

book-accessibility-exemption = 一部の法域で、アクセシビリティの要件の適用除外を表明しています

## Additional accessibility information.

book-accessibility-page-breaks = ページ区切りあり
book-accessibility-aria = ARIAロールあり
book-accessibility-audio-descriptions = 音声解説
book-accessibility-braille = 点字
book-accessibility-full-ruby = すべてにルビあり
book-accessibility-high-contrast-audio = 前景の音声と背景の音声のコントラストが高い
book-accessibility-high-contrast-display = 前景のテキストと背景のコントラストが高い
book-accessibility-large-print = 大活字
book-accessibility-some-ruby = 一部にルビあり
book-accessibility-sign-language = 手話
book-accessibility-tactile-graphics = 触図あり
book-accessibility-tactile-objects = 触覚で確かめられる3Dオブジェクト
book-accessibility-tts-hinting = テキスト読み上げのヒントあり

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest }と{ $last }
# The status while the app loads.
book-loading = 読み込み中…
# The back button.
book-back-library = ライブラリ
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = ライブラリに戻る
book-back-stats-spoken = 統計に戻る
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = { $book }のページ
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }、ステータス：{ $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = { $title }を読む
book-action-continue-spoken = { $title }の続きを読む
book-action-read-privately-spoken = { $title }をプライベートで読む
book-action-open-spoken = { $title }を開く
book-action-read-again-spoken = { $title }をもう一度読む
# What an author of the page does, for a screen reader.
book-author-description = この著者の本をライブラリに表示します
book-more-actions = その他の操作
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = { $title }のその他の操作
book-edit-details = 詳細を編集
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = タイトル、著者、シリーズ、表紙などの詳細と、本を読み上げる音声を編集します。
book-cancel = キャンセル
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = ライブラリ

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = 著者不明
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = 読了率
book-stat-of = 全{ $pages }ページ中
book-stat-time-read = 読書時間
book-stat-left = 残り
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $label }、{ $value }
book-about-hours = 約{ $hours }時間
book-about-minutes = 約{ $minutes }分
# The place of a comic: "p. 12".
book-comic-page = { $page }ページ
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = 全{ $pages }ページ中{ $page }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = 印刷版の本のページ数（推定）
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = EPUB 3に変換済み
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format } ({ $size })
book-status-button = ステータス：{ $status }
book-set-status = ステータスを設定
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = ステータスを設定、ステータスなし
# What a screen reader hears once the book has no status any more.
book-said-no-status = ステータスなし
book-status-heading = ステータス
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = 今日（{ $date }）読了 · 進捗を100%に
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = この本を読了にし、読了日を今日（{ $date }）にします
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = 再読を開始 · 進捗を0%に
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = いつか読みたい本に使います。
book-status-next-up-spoken = 次に読む本に使います。
book-status-reading-spoken = 今読んでいる本に使います。
book-status-read-spoken = 読み終えた本に使います。
book-status-did-not-finish-spoken = 途中でやめて、最後まで読むつもりのない本に使います。
book-no-status = ステータスなし
book-no-status-line = この本はどのステータスのタブにも表示されなくなります。進捗はそのまま残ります。
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = { $date }に読了
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = 再読を開始します。{ $date }の読了の記録は残ります。
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = 「{ $title }」の再読を開始しました。{ $date }の読了の記録は読書履歴に残ります。
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = { $title }の評価は保存されませんでした。{ $reason }
book-status-not-saved = { $title }のステータスは保存されませんでした。{ $reason }
book-shelf-on-not-saved = { $title }は{ $shelf }に追加されませんでした。{ $reason }
book-shelf-off-not-saved = { $title }は{ $shelf }から取り除かれませんでした。{ $reason }
book-progress-not-saved = { $title }の進捗は保存されませんでした。{ $reason }
# The words under the stars.
book-your-rating-small = 自分の評価
book-your-rating = 自分の評価
# The name of the stars for a screen reader.
book-your-rating-spoken = 自分の評価
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = 自分の評価：{ $rating }
book-well-rating-description = 矢印キーで評価を設定できる「レビュー」タブを開きます
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = 進捗を設定できる「詳細」タブを開きます
book-clear-rating = 評価をクリア
book-not-rated = 未評価
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = 5段階中{ $stars }½
book-rating-quarter = 5段階中{ $stars }¼
book-rating-three-quarters = 5段階中{ $stars }¾
book-rating-whole = 5段階中{ $stars }
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = { $date }に読了した読書の評価にもなります。
# The same line for a finished read without a date.
book-rating-of-last-read = 前回の読書の評価にもなります。
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = 次に読了する読書にも、この評価が付きます。

### The "More actions" menu.

book-read-privately = プライベートで読む
book-available-offline = オフラインで利用可能
book-offline-kept = { $system ->
    [mac] このMacに保存済み
   *[other] このコンピューターに保存済み
}
book-offline-kept-size = { $system ->
    [mac] このMacに保存済み · { $size }
   *[other] このコンピューターに保存済み · { $size }
}
book-offline-keeps = { $system ->
    [mac] このMacにコピーを保存
   *[other] このコンピューターにコピーを保存
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] この本をこのMacに保存中
   *[other] この本をこのコンピューターに保存中
}
book-edit-details-menu = 詳細を編集…
book-fetch-metadata = 詳細を取得
book-fetch-again = もう一度取得
book-fetch-metadata-line = Open LibraryとGoogle Booksから
# The status while the app fetches.
book-fetching-metadata = 詳細を取得中
book-metadata-up-to-date = 詳細は最新です（{ $sources }）。
book-metadata-updated = { $fields }を更新しました。
# The name of a changed field in book-metadata-updated.
book-field-title = タイトル
book-field-authors = 著者
book-field-series = シリーズ
book-field-publisher = 出版社
book-field-published = 出版日
book-field-language = 言語
book-field-voice = 音声
book-field-section = セクション
book-field-pages = ページ
book-field-page-count = ページ数
book-field-genres = ジャンル
book-field-tags = タグ
book-field-description = 説明
book-field-cover = 表紙
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme }の識別子
book-count-words = 語数をカウント
# The status while the app counts.
book-counting-words = 語数をカウント中
book-words-counted-toast = { $words }語、約{ $pages }ページです。
book-split = 複数の本に分割…
book-split-line = パートごとに新しい本を作成
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = ほかの本と結合…
book-send = デバイスに送信
book-send-again = もう一度デバイスに送信
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }。本はKoboの形式であるKEPUBで送信されます。「同期」ページの「このデバイスのオプション」で変更できます。
book-send-as-epub = { $device }。本はEPUBで送信されます。「同期」ページの「このデバイスのオプション」で変更できます。
book-send-as-either = { $device }。本は、「同期」ページの「このデバイスのオプション」の設定に従って、KEPUBまたはEPUBで送信されます。
# The status while the app copies.
book-copying-to-device = デバイスにコピー中
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = コピーできませんでした：{ $reason }。デバイスは変更されていません。
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = コピーできませんでした：{ $reason }デバイスは変更されていません。
book-send-already = この本はすでにデバイスにあります。
book-send-copied = デバイスにコピーしました。デバイスを取り出すと、デバイスに本が追加されます。
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = { $service }に進捗を送信
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · 最終送信：{ $last }%（{ $date }）
book-send-progress-never = { $percent }% · 未送信
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = 先に{ $service }とステータスを同期してください
# The status while the app sends the progress.
book-sending-progress = 進捗を送信中
book-progress-sent = { $service }に{ $percent }%を送信しました。
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Finderで表示
    [windows] エクスプローラーで表示
   *[other] フォルダーで表示
}
book-open-in = { $app }で開く
book-open-in-default = デフォルトのアプリで開く
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = { $format }ファイルのデフォルトのアプリ
book-default-app = 本のファイルのデフォルトのアプリ
book-remove-menu = ライブラリから取り除く…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = 聴く
book-menu-set-progress = 進捗を設定…
book-menu-highlights = ハイライト
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = レビューを共有…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = 自分の評価：{ $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent }読了 · 「詳細」タブ
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] まだありません · 「ハイライト」タブ
   *[other] { $count }件のハイライト · 「ハイライト」タブ
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · ライブラリには残ります
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = 右矢印キーで選択肢を開きます。左矢印キーかEscキーで戻ります。
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = { $title }のステータス
book-menu-shelves-spoken = { $title }の本棚
book-menu-rating-spoken = { $title }の自分の評価
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = 自分の評価
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
   *[other] 星{ $count }つ
}
book-menu-clear-rating = 評価をクリア

### The alert of "Remove from library…".

book-remove-title = 「{ $title }」を{ $library }から取り除きますか？
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = ファイル
book-remove-highlights = { $count ->
   *[other] { $count }件のハイライト
}
book-remove-review = レビュー
book-remove-go-too = { $items }も取り除かれます。
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = お使いの{ $kind }にあるコピーは残ります。
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = 取り除いた後に表示される通知から、数秒間は元に戻せます。その後は元に戻せません。ライブラリの容量を解放すると、本のデータはディスクから削除されます。
book-remove-button = 本を取り除く
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = 「{ $title }」を取り除きました。

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = 「{ $title }」を{ $device }から取り除きますか？
book-remove-device-text = { -brand-name }にまだない、この本のハイライト、メモ、読書の進捗は、{ $device }から失われます。残すには、先にデバイス → { -brand-name }の同期を実行してください。本はライブラリに残ります。
book-remove-device-sync-first = 先に同期してから取り除く
book-remove-device-now = 同期せずに取り除く
book-send-again-title = 「{ $title }」を{ $device }にもう一度送信しますか？
book-send-again-text = 新しいコピーが{ $device }上の本を置き換えます。{ -brand-name }にまだない、この本のハイライト、メモ、読書の進捗が、デバイスから失われることがあります。残すには、先にデバイス → { -brand-name }の同期を実行してください。
book-send-again-sync-first = 先に同期してから送信
book-send-again-now = 同期せずに送信
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = デバイスから同期中
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = デバイス → { -brand-name }の同期が完了しなかったため、{ $device }は変更されていません。{ $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = デバイス上のハイライトまたはメモの一部は、読み取れないか、長すぎて同期できません。それらを残さずに続けるには、同期せずにもう一度お試しください。

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = { $service }に進捗を送信しますか？
book-send-progress-text = { -brand-name }は「{ $title }」の進捗として{ $percent }%を送信します。前回送信した進捗は{ $date }の{ $last }%です。{ $service }はこれをフィードに投稿します。
book-send-progress-text-first = { -brand-name }は「{ $title }」の進捗として{ $percent }%を送信します。{ $service }はこれをフィードに投稿します。
book-send-progress-button = { $percent }%を送信

### The Overview tab.

book-shelves = 本棚
book-shelves-menu = 本棚
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = この本の本棚
book-add-to-shelf = 本棚に追加
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = この本棚の本をライブラリに表示します
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = もっと見る
book-description-less = 折りたたむ
book-shelf-add = 追加
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = 本棚の後には、「新規本棚」（新しい本棚の名前を入力するフィールド）と「追加」があります。最後の本棚で下矢印キーを押すと、このフィールドに移動します。
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = { $shelf }に追加しました
book-said-shelf-off = { $shelf }から取り除きました
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = 進捗：{ $percent }%
book-reading-history = 読書履歴
book-read-since = { $date }から
book-read-in-progress = 現在読書中
book-read-finished = 読了
book-read-abandoned = 中断
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = 再読
book-words = { $count ->
   *[other] { $shown }語
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = 本のタブ
book-tab-overview = 概要
book-tab-highlights = ハイライト
book-tab-review = レビュー
book-tab-details = 詳細

### The Highlights tab.

book-highlights-loading = 読み込み中…
book-no-highlights = ハイライトはまだありません。リーダーでハイライトするか、デバイスを同期してください。
book-copy-all = すべてコピー
book-open-in-notebook = ノートで開く
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }。Returnキーでその操作に移動します。
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = このコピーにはありません
# The label of such a highlight: "From Kobo".
book-unplaced-from = { $source }から
book-editing-note = メモを編集中
# The label above a highlight while the text around it shows.
book-in-context = 前後の文脈
book-copy = コピー
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = コピーしました。
book-hide-context = 前後の文脈を非表示
book-show-context = 前後の文脈を表示
book-show-in-book = 本の中で表示
book-edit-note = メモを編集
book-add-note = メモを追加
book-note-placeholder = メモを入力
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save }で保存 · { $new_line }で改行 · 空のメモは削除されます
book-save-note = メモを保存
# The status while the app saves the note.
book-saving-note = メモを保存中
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = メモを保存しました。
book-note-removed = メモを削除しました。
book-delete-highlight = ハイライトを削除
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = ハイライトとメモを削除
# The status while the app deletes the highlight.
book-deleting-highlight = ハイライトを削除中
book-highlight-deleted = ハイライトを削除しました。
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = ハイライトとメモを削除しました。
book-undo = 元に戻す
# The status while the app restores the highlight.
book-restoring-highlight = ハイライトを復元中

### The Review tab.

book-your-review = 自分のレビュー
book-spoilers = ネタバレを含む
book-review-saving = 保存中…
book-review-saved = 入力すると自動で保存されます

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = レビューを共有…
# The head of the sheet.
book-share-title = レビューを共有
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = 画像の形
book-share-portrait = 縦長
book-share-wide = 横長
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = 「{ $title }」のレビューの画像
book-share-copy = 画像をコピー
book-share-save = 画像として保存…
book-share-close = 閉じる
# The toasts after "Copy image" and "Save as image…".
book-share-copied = 画像をコピーしました。
book-share-saved = 画像を保存しました。
book-share-not-copied = 画像はコピーされませんでした。もう一度お試しください。
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = 画像は保存されませんでした。{ $reason }
# The kicker of the card, above the title.
book-share-kicker = レビュー
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = ネタバレを含む
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = { $date }に読了
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – レビュー.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = 本のレビュー.png
book-sync-now = 今すぐ同期
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = 次回の{ -brand-name } ⇄ { $name }の同期で、{ $name }に送信されます。
book-review-sync-shows = 同期では、何かを変更する前に両方が表示されます。
book-review-updated = { $name }のレビューの最終更新日は{ $date }です。同期では、何かを変更する前に両方が表示されます。

### The Details tab.

book-your-reading = 自分の読書
book-row-progress = 進捗
# The name of the progress field for a screen reader.
book-progress-spoken = 進捗（パーセント）
# The button that sets the progress.
book-set-progress = 設定
book-progress-note = 本を開かずに、読んだ位置を移動します。リーダーはそのページの先頭から開きます。
book-progress-note-comic = コミックを開かずに、読んだ位置を移動します。リーダーはそのページから開きます。
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = 次回の{ -brand-name } → デバイスの同期で、お使いの{ $device }に反映されます。
book-files = ファイル
book-file-for-reading = 読書用
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = オリジナル
book-file = ファイル
book-file-converted = 変換済み
book-file-converted-from = { $format }から変換
book-file-on-device = デバイス上
book-file-sent = · { $date }に送信
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = { $devices }に保存済み
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Finderで表示
    [windows] エクスプローラーで表示
   *[other] フォルダーで表示
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name }は各ファイルのコピーを独自に保存します。元のファイルは元の場所に残ります。
book-remove-from-device = デバイスから取り除く
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }：{ $file }、{ $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }：{ $file }、{ $format }、{ $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = { $device }から{ $title }（{ $format }）を取り除く
# The status while the app removes the book from the device.
book-removing-from-device = デバイスから本を取り除き中
book-removed-from-device = { $device }から本を取り除きました。
book-about-edition = この版について
book-row-publisher = 出版社
book-row-published = 出版日
book-row-series = シリーズ
book-row-language = 言語
book-row-pages = ページ数
# The row of the reading direction of a comic.
book-row-reading = 読む方向
book-row-words = 語数
book-row-genres = ジャンル
book-row-tags = タグ
book-row-section = 3Dライブラリ内
book-row-details-from = 詳細の提供元
book-row-in-library = ライブラリ内
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = 未設定
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = タグから：{ $genre }
book-count-again = もう一度カウント
book-section-change = 変更…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = 3Dライブラリのセクションを変更…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }：{ $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }：{ $value }、{ $note }
book-left-to-right = 左から右
book-right-to-left = 右から左
book-from-comicinfo = ComicInfo.xmlから
# The notes of the values.
book-voice = 音声：{ $voice }
book-voice-chosen = 音声：{ $voice }、自分で選択
# "source" is a text of edit-voice-from-*.
book-voice-from = 音声：{ $voice }、{ $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = アーカイブから
book-pages-from-word-count = 語数から
book-words-counted = { $date }にカウント
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = 自動
book-identifiers = 識別子と提供元
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = { $site }で開く
book-identifier-copy = コピー
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = { $label }をコピー
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = { $date }に取得
book-metadata-sources = メタデータの提供元
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = まだ取得していません
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = { $date }から
book-origin-added = 追加
book-origin-calibre = calibreからインポート、本の番号{ $book }
