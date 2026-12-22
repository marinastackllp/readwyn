## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = ステータス
sync-field-progress = 進捗
sync-field-rating = 評価
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = 読書時間
# What a row of the preview does.
sync-action-add = 追加
sync-action-update = 更新
sync-action-delete = 削除
sync-action-keep = 保持
sync-action-set = 設定
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = 追加
sync-change-update = 更新
sync-change-delete = 削除
sync-change-keep = 保持
# The thing that a change changes: "Add · Note".
sync-item-note = メモ
sync-item-highlight = ハイライト
sync-item-colour = 色
sync-item-date = 日付
sync-item-word = 単語
sync-item-shelf = 本棚

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = モデル
sync-feature-firmware = ファームウェアのバージョン
sync-feature-progress = 進捗
sync-feature-status = 読書ステータス
sync-feature-rating = 評価
sync-feature-time-read = 読書時間
sync-feature-progress-to-device = デバイスへの進捗の送信
sync-feature-reading-to-device = デバイスへの読書ステータス、評価、読書時間の送信
sync-feature-highlight-colours = ハイライトの色
sync-feature-highlight-deletions = ハイライトの削除
sync-feature-highlights-to-device = デバイスへのハイライトとメモの送信
sync-feature-my-words = 単語帳
sync-feature-my-words-to-device = デバイスへの単語帳の送信
sync-feature-collections = コレクションとしての本棚
sync-feature-collections-to-device = デバイスへの本棚の送信
# The title of a sync in the history.
sync-record-from-device = デバイス → { -brand-name }
sync-record-to-device = { -brand-name } → デバイス
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = ファイル
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = 進捗
sync-carries-highlights = ハイライト
sync-carries-notes = メモ
sync-carries-status = ステータス
sync-carries-rating = 評価
# How long the reader read the book.
sync-carries-time-read = 読書時間
sync-carries-shelves = 本棚
sync-carries-my-words = 単語帳

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = デバイス → { -brand-name }
sync-rules-app-device = { -brand-name } → デバイス
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = もう一度確認
sync-rules-review = 確認
sync-rules-counted-again-after-last-sync = 前回の同期の後で再集計しました。
sync-rules-connected = 接続済み
sync-rules-app-can-see-model-books = アクセスを許可すると、{ -brand-name }はモデルと本を確認できます。
sync-rules-not-yet-added-by-device = デバイスに未登録
sync-rules-not-opened = まだ開いていない
sync-rules-on-the-sd-card = SDカード内
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = 本棚、評価、レビュー、読んだ日付
sync-rules-convert-epub-kepub-when-sending = 送信時にEPUBをKEPUBに変換
sync-rules-kobos-own-format-better-page = Kobo独自の形式です。ページ番号と読書統計がより正確になります。テキストは変わりません。
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = 本をパーソナルドキュメントとして送信
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Kindleでは「本」ではなく「ドキュメント」に表示されます。
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = 読み終えた本を残す
sync-rules-device-app-leaves-out-status = デバイス → { -brand-name }では、{ -brand-name }で100%読んだ本のステータス、進捗、読書時間を変更しません。
sync-rules-merge-highlights-notes-words = ハイライト、メモ、単語を結合
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = オフにするとこれらを置き換えるため、同期先の各本は同期元とまったく同じになります。
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = ブラウザーでアクセスを許可してから、接続を完了してください。
sync-rules-not-connected = 未接続
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = 開発者キーが必要 · 設定 › 読書サービス
sync-rules-connected-needs-access = 接続済み · アクセスが必要
sync-rules-connected-up-to-date = 接続済み · 最新
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = 接続済み · ビジー
sync-rules-connected-in-use = 接続済み · 使用中
sync-rules-connected-no-permission = 接続済み · 権限なし
sync-rules-connect-kobo-kindle-usb-cable = KoboまたはKindleをUSBケーブルで接続
sync-rules-in-app = { -brand-name }内
sync-rules-on-the-device = デバイス上
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = なし
sync-rules-no-note = メモなし
sync-rules-a-shelf-in-app = { -brand-name }の本棚
sync-rules-not-device-replacing-deletes-here = デバイスにありません。置き換えると、こちらから削除されます。
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = チェックなし

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = 接続しました。
sync-state-allow-access-browser-then-click = ブラウザーでアクセスを許可してから、「接続を完了」をクリックしてください。
sync-state-disconnected = 接続を解除しました。
sync-state-apply = 適用

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = 同期
sync-screen-eject-device = デバイスを取り出す
sync-screen-no-device-connected = デバイスが接続されていません
sync-screen-connect-kobo-kindle-sync-reads = お使いのKoboまたはKindleをUSBケーブルで接続してください。Koboでは、画面の「接続」（Connect）をタップしてください。確認するまで、同期はデバイスを読み込むだけです。
sync-screen-options = オプション
sync-screen-your-devices = お使いの電子書籍リーダー
sync-screen-finder-window-opens-at-device = デバイスを表示するFinderウィンドウが開きます。「許可」をクリックしてください。
sync-screen-choose-what-to-sync = 同期する内容を選択
sync-screen-run-either-direction-first-only = どちらの方向から実行しても、片方だけを実行してもかまいません。何かが書き込まれる前に、すべての変更を確認できます。
sync-screen-where-two-differ-target-takes = 2つの値が異なる場合、同期先は同期元の値になります。
sync-screen-so-order-matters-after-you = そのため、順序が重要です。一方の方向を適用すると、もう一方の方向の変更は再集計されます。
sync-screen-up-to-date = 最新
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = 両方にある本はまだありません
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = まず{ $maker }に本を送信してください
sync-screen-how-to-send = 同期では本はコピーされません。ライブラリで表紙にポインタを合わせ、「{ $button }」をクリックしてください。
# The button of the notice: it shows the library.
sync-screen-open-library = ライブラリを開く
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = 変更なし
sync-screen-counting-changes = 変更を集計中…
sync-screen-hide = 非表示
sync-screen-show = 表示
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [1] 同期ではこの本をスキップします。同期でデバイス上の本を追加したり取り除いたりすることはありません。本の送信や取り除きは、その本のページから行ってください。
   *[other] 同期ではこれらをスキップします。同期でデバイス上の本を追加したり取り除いたりすることはありません。本の送信や取り除きは、その本のページから行ってください。
}
sync-screen-keep-one-app-add-its = { -brand-name }に残すには、「本を追加」でそのファイルを追加してください。次回の同期から、その本も同期の対象になります。
sync-screen-app-leaves-these-out-every = { -brand-name }は、このデバイスとのすべての同期でこれらを除外します。
sync-screen-options-for-this-device = このデバイスのオプション
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = このデバイスで最初の同期または送信を行うまで、これらのスイッチは設定 › 電子書籍リーダーのデフォルトを変更します。このデフォルトは、独自のオプションがないすべての電子書籍リーダーに適用されます。
sync-screen-reading-services = 読書サービス
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = 接続解除…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = キャンセル
sync-screen-recent-syncs = 最近の同期
sync-screen-wait = 待つ
sync-screen-stop-and-eject = 停止して取り出す
sync-screen-wait-sync-finish-before-you = 同期が終わるまで待ってから、ケーブルを抜いてください。途中で抜くと、デバイスのハイライトが失われることがあります。
sync-screen-ejecting-the-device = デバイスを取り出し中
sync-screen-allow = 許可
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = 名前を変更…
sync-screen-rename-spoken = { $device }の名前を変更…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = デバイスの名前
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = 保存

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = ハイライト、メモ、単語を結合
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = 読み終えた本を残す
sync-review-review-the-sync = 同期を確認
sync-review-nothing-change-device-app-agree = 変更はありません：デバイスと{ -brand-name }は一致しています。
sync-review-left-out = 除外

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = 試験運用

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = デバイスを読み込み中
sync-ui-actions-syncing = 同期中
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = 接続中

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = デバイス
sync-not-available = この{ $maker }では利用できません
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = このデバイスでは利用できません
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = { $maker }はビジー状態です
sync-blocked-held = 別のプログラムが{ $maker }を使用しています
sync-blocked-no-permission = { -brand-name }は{ $maker }を開けません
sync-try-again = 再試行
sync-changes = { $count ->
   *[other] { $count }件の変更
}
sync-in-books = { $count ->
   *[other] （{ $count }冊の本）
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes }{ $books }
sync-review-changes = { $changes }を確認
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = 前回の同期の後で再集計しました：{ $books }は巻き戻されなくなりました。
sync-counted-again-many = 前回の同期の後で再集計しました：{ $books }は巻き戻されなくなりました。
sync-nothing-goes = ライブラリからこの{ $maker }に送るものはありません。理由は下の一覧のとおりです。
# The same text for a device without a model name.
sync-nothing-goes-device = ライブラリからこのデバイスに送るものはありません。理由は下の一覧のとおりです。
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = 本は各本のページで送信したり取り除いたりできます：EPUB、PDF、TXTはフォルダーBooksに入り、本棚の本はその本棚のフォルダーに入ります。このTolinoにはほかに何も送られません。理由は下の一覧のとおりです。
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest }と{ $last }
# $library is the name of the open library.
sync-bring = { $maker }から{ $list }を{ $library }に取り込みます。
sync-send = { $library }から{ $maker }に{ $list }を送信します。
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = { $maker }は、送信した本を取り出したときに追加します。取り出して追加が終わるのを待ってから、もう一度接続して、これらの変更を送信してください。
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $when }、{ $changes }を適用しました。
sync-applied-unticked = { $applied }{ $count }件はチェックなしのままです。
# The facts of the device box.
sync-books-on-device = { $count ->
   *[other] デバイス上の本{ $count }冊
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
   *[other] { $count }冊を送信済み、取り出した後に追加
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
   *[other] 取り出すと{ $count }冊の本が追加されます
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
   *[other] ほかに{ $count }台の電子書籍リーダーが接続されています
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }。{ $hint }
sync-free = 空き{ $size }
sync-firmware = ファームウェア{ $version }
sync-since = { $date }から同期
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
   *[other] { $count }冊を同期済み
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = 同期する内容を選択 · { $changes }
sync-menu-sync-up-to-date = 同期する内容を選択 · 最新
sync-connected-over = { $connection }で接続済み
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB（MTP）
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
   *[other] { $count }冊
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = このライブラリ
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
   *[other] { $books }が{ $device }にあり、{ $library }にはありません
}
sync-read-on-device = デバイスで{ $percent }読了
# A time of a sync: "Today, 14:02".
sync-today-at = 今日、{ $time }
sync-yesterday-at = 昨日、{ $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = 今日、{ $time }
sync-yesterday-at-in-line = 昨日、{ $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date } { $time }
sync-today = 今日
sync-yesterday = 昨日
sync-last-synced = 最終同期：{ $when }
sync-service-line = { $what } · 最終同期：{ $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = { $name }の接続を完了
sync-connect = { $name }に接続
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = キーを追加…
# The result of a sync in the list of recent syncs.
sync-applied = { $changes }を適用済み
sync-applied-left-out = { $changes }を適用済み · { $left_out }件を除外済み
sync-books-changed = { $count ->
   *[other] { $count }冊を変更済み
}
sync-connected-changes = 接続済み · 確認待ちの{ $changes }
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = 接続済み · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
   *[other] { $maker }から{ $count }件の変更
}
sync-changes-to-maker = { $count ->
   *[other] { $maker }へ{ $count }件の変更
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }、{ $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
   *[other] 接続済み · このライブラリにない本{ $count }冊
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = 前回：{ $name }、{ $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = 「{ $word }」は{ $place }に残ります。結合しても何も削除されません。
sync-on-maker = { $maker }上
sync-shelf-stays = 本は{ $place }の「{ $shelf }」に残ります。結合しても何も削除されません。
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = 本はこの{ $place }から外れます
sync-collection-on = { $maker }のコレクション
sync-moves-back = { $maker }の方が先に進んでいます。この変更で{ $to }に戻ります。{ $keep }を残すには、先にデバイス → { -brand-name }を実行してください。
sync-here = こちら
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · 後で{ $side }で変更
sync-changed-later-on = · 後で{ $side }で変更（{ $date }）
sync-not-in-app = { -brand-name }にありません。置き換えると、{ $maker }から削除されます。
sync-highlight-stays = { $place }に残ります。結合しても何も削除されません。
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = { $on }件にチェックあり
sync-kept = { $kept }件は結合で保持
sync-ticked-of = { $all ->
   *[other] { $all }件の変更
}中{ $on }件にチェックあり
sync-left-out-word = 単語 · 「{ $word }」
sync-left-out-highlight = ハイライト · { $title }
sync-left-out-shelf = 本棚 · 「{ $shelf }」
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = { $device }から{ $changes }を適用しました。
sync-applied-to = { $device }に{ $changes }を適用しました。
sync-backed-up-kobo = デバイスのデータベースをバックアップしました。
sync-backed-up-kindle = Kindleのファイルをバックアップしました。
sync-review-subtitle = { $device } · 変更するものにチェックを入れてください。適用するまで何も書き込まれません。
sync-quote-note = メモ：「{ $note }」
sync-still-writing = { -brand-name }は{ $maker }にまだ書き込み中です
sync-state-sent-received = { $sent }冊の本を送信し、{ $received }冊の本を受信しました。
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [1] 1冊の本が同期されませんでした。{ $first }
   *[other] { $count }冊の本が同期されませんでした。最初の本：{ $first }
}
sync-state-ejected = { $name }を取り出しました。ケーブルを抜いてもかまいません。
sync-state-apply-changes = { $count ->
   *[other] { $count }件の変更を適用
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = { $name }そのものを選択してください。
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· これらは同期されません
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = { -brand-name }に{ $name }へのアクセスを許可
sync-screen-pick-once = macOSでは、デバイスを一度選択する必要があります。{ -brand-name }はその選択を記憶するため、この{ $maker }でこの画面が再び表示されることはありません。
# The same text for a device without a model name.
sync-screen-pick-once-device = macOSでは、デバイスを一度選択する必要があります。{ -brand-name }はその選択を記憶するため、このデバイスでこの画面が再び表示されることはありません。
sync-screen-select = { $name }を選択…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }、{ $connection }。
sync-device-spoken-facts = { $name }、{ $connection }。{ $facts }。
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = 最新。{ $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = 両方にある本はまだありません。{ $text }
sync-direction-spoken-count = { $changes }{ $books }。{ $text }
sync-direction-spoken-counting = 変更を集計中。{ $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = 変更なし。{ $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }、{ $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
   *[other] { $device }上の{ $count }冊の本は、このライブラリにありません
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = 変更
sync-review-book-spoken = { $title }、{ $summary }
sync-review-change-spoken = { $label }：{ $content }
sync-review-change-spoken-hint = { $label }：{ $content }。{ $hint }
sync-review-values-spoken = { $old }から{ $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }、新規
sync-review-change-changed-spoken = { $field }、変更
sync-review-change-deleted-spoken = { $field }、削除予定
sync-review-change-kept-spoken = { $field }、保持
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = 約{ $page }ページ
sync-review-page-spoken = { $page }ページ
sync-review-quote-spoken = { $text }。{ $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text }{ $note }
sync-review-shelf-spoken = { $name }、{ $tail }
sync-review-stars-spoken = { $count ->
   *[other] 星{ $count }つ
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = { $date }から{ -brand-name }と同期
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = オンにすると、受け取る側にしかないハイライト、メモ、単語を保持します。オフにするとこれらを置き換えるため、各本はライブラリと{ $maker }でまったく同じになります。
sync-merge-spoken-from-device = オンにすると、ライブラリにしかないハイライト、メモ、単語を保持します。オフにするとこれらを置き換えるため、ライブラリの各本は{ $maker }とまったく同じになります。
sync-merge-spoken-to-device = オンにすると、{ $maker }にしかないハイライト、メモ、単語を保持します。オフにするとこれらを置き換えるため、{ $maker }の各本はライブラリとまったく同じになります。
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = オンにすると、ライブラリで100%読んだ本を読了のままにします。{ $maker }からの同期では、これらの本のステータス、進捗、読書時間を除外します。オフにすると、読了した本でも{ $maker }の値を取り込みます。
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = このライブラリにない本
sync-device-book-spoken = { $title }、{ $author }著。{ $facts }
sync-device-book-spoken-no-author = { $title }。{ $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }、{ $summary }：{ $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [1] ステータス
   *[other] { $count }件のステータスの変更
}
sync-review-kind-progress = { $count ->
    [1] 進捗
   *[other] { $count }件の進捗の変更
}
sync-review-kind-rating = { $count ->
    [1] 評価
   *[other] { $count }件の評価の変更
}
sync-review-kind-time-read = { $count ->
    [1] 読書時間
   *[other] { $count }件の読書時間の変更
}
sync-review-kind-highlight = { $count ->
   *[other] { $count }件のハイライト
}
sync-review-kind-note = { $count ->
   *[other] { $count }件のメモ
}
sync-review-kind-colour = { $count ->
   *[other] { $count }件の色
}
sync-review-kind-date = { $count ->
   *[other] { $count }件の日付
}
sync-review-kind-word = { $count ->
   *[other] { $count }語
}
sync-review-kind-shelf = { $count ->
   *[other] { $count }個の本棚
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · 同期する変更にチェックを入れてください。同期するまで何も送信されません。
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = まだ{ $service }にありません
sync-service-review-removed-on-service = { $service }から削除済み
# $date is a short date: "20 Nov".
sync-service-review-changed-on = { $date }に{ $service }で変更
sync-service-review-ticked-changes = { $all ->
   *[other] { $all }件の変更
}中{ $on }件にチェックあり
sync-service-review-sync-changes = { $count ->
   *[other] { $count }件の変更を同期
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service }はこれらをまとめて変更します。
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = 進捗
sync-service-review-progress-tail = { "\u00A0" }· 同期の対象外
sync-service-review-progress-note = 同期では進捗は送信されません。本の進捗を送信するには、本のメニューの「{ $service }に進捗を送信」を使用してください。
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · 最終送信：{ $last }%（{ $date }）
sync-service-review-progress-never = { $percent }% · 未送信
sync-service-review-review-date = { $service }は、新しいレビューや変更されたレビューに、受け取った日の日付を付けます。
sync-service-review-fetching = { $service }の本棚を読み込み中…
sync-service-review-fetching-note = { $service }へのリクエストは1秒に1件までのため、大きなライブラリでは時間がかかります。
sync-service-review-nothing = 同期するものはありません
sync-service-review-nothing-note = 本棚、評価、レビュー、読んだ日付は、{ -brand-name }と{ $service }で同じです。
sync-service-review-nothing-left-out-note = ほかの本は、{ -brand-name }と{ $service }で同じです。
sync-service-review-done = 完了
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = ステータス
sync-service-field-shelf = 本棚
sync-service-field-rating = 評価
sync-service-field-review = レビュー
sync-service-field-spoilers = ネタバレ
sync-service-field-date-read = 読んだ日付
sync-service-spoilers-yes = ネタバレを含む
sync-service-spoilers-no = ネタバレなし
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
   *[other] { $count }冊の本は確認の後に変更されたため、同期されませんでした。表示するには、もう一度同期してください。
}
sync-service-review-sync-plain = 同期
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = { $service }と同期中…
sync-service-syncing-changes = { $count ->
   *[other] { $count }件の変更にチェックあり
} · ほかは何も変更されません。
sync-service-syncing-send-take = { $sent ->
   *[other] { $sent }冊の本
}を送信し、{ $taken ->
   *[other] { $taken }冊の本
}を受信中
sync-service-syncing-send = { $sent ->
   *[other] { $sent }冊の本
}を送信中
sync-service-syncing-take = { $taken ->
   *[other] { $taken }冊の本
}を受信中
sync-service-syncing-note = { $service }へのリクエストは1秒に1件までのため、1冊ごとに数秒かかります。同期が終わるまで、アプリを開いたままにしてください。
sync-service-syncing-button = 同期中…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = { $service }と同期しました
sync-service-done-counts = { $sent ->
   *[other] { $sent }冊の本
}を送信し、{ $received ->
   *[other] { $received }冊の本
}を受信しました
sync-service-done-sent-books = { $sent ->
   *[other] { $sent }冊の本
}を送信しました
sync-service-done-received-books = { $received ->
   *[other] { $received }冊の本
}を受信しました
sync-service-done-nothing = 送信または受信されたものはありません。
sync-service-done-sent = { $service }に送信
sync-service-done-received = { $service }から受信
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
   *[other] { $count }冊
}
sync-service-done-didnt-sync = { " " }· これらは同期されませんでした
sync-service-done-added = { $service }に追加
sync-service-left-unticked = チェックなし。次回の確認で再び表示されます。
sync-service-left-changed = 確認の後に変更されました。変更を表示するには、もう一度同期してください。
sync-service-left-while-syncing = 同期中に変更されました。次回の同期で変更を送信します。
