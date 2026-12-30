book-sources-back = ライブラリに戻る
book-sources-about = Readwynが制作した版で読む古典作品です。{ $free }
book-sources-free = どの本も無料です。
book-sources-count = { $count ->
   *[other] { $shown }冊 · { $size }
}
book-sources-count-owned = { $line } · { $library }に{ $owned }冊
book-sources-count-genre = { $count ->
   *[other] { $all }冊中{ $shown }冊 · { $size }
}
book-sources-genre = ジャンル：{ $genre }
book-sources-genre-all = すべて
book-sources-genre-menu-spoken = ジャンル
book-sources-download-all = すべてダウンロード…
book-sources-download-genre = { $count ->
   *[other] { $shown }冊をダウンロード…
}

book-sources-sentence = { $title }。
book-sources-genre-spoken = { $count ->
   *[other] { $all }冊中{ $shown }冊
}
book-sources-books-spoken = { $count ->
   *[other] { $shown }冊
}
book-sources-loading = 読み込み中…
book-sources-cancelled = ダウンロードをキャンセルしました

book-sources-download = ダウンロード
book-sources-read = 読む
book-sources-try-again = 再試行
book-sources-skip = ダウンロードしない
book-sources-stop = 停止
book-sources-continue = 続行
book-sources-open = 開く
book-sources-select = 選択
book-sources-deselect = 選択を解除
book-sources-not-downloaded = ダウンロード失敗
book-sources-in-library = { $library }にあります
book-sources-download-spoken = { $title }をダウンロード
book-sources-download-size-spoken = { $title }をダウンロード、{ $size }
book-sources-read-spoken = { $title }を読む
book-sources-try-again-spoken = { $title }のダウンロードを再試行
book-sources-skip-spoken = { $title }をダウンロードしない
book-sources-stop-spoken = ダウンロードを停止
book-sources-continue-spoken = ダウンロードを続行
book-sources-menu-spoken = { $title }のその他の操作
book-sources-owned-state = { $library }にあります
book-sources-waits-state = 待機中
book-sources-downloading-state = ダウンロード中
book-sources-failed-state = ダウンロード失敗

book-sources-selected = { $count ->
   *[other] { $shown }冊を選択中
}
book-sources-selected-owned = { $count ->
    [1] { $selected }、{ $library }にあります
   *[other] { $selected }、すべて{ $library }にあります
}
book-sources-selected-nothing = { $selected }、ダウンロードする本はもうありません
book-sources-download-size = ダウンロード · { $size }
book-sources-download-some = { $count ->
   *[other] { $shown }冊をダウンロード · { $size }
}

book-sources-ask-title = { $count ->
   *[other] { $shown }冊の本をダウンロードしますか？
}
book-sources-ask-size = { $count ->
   *[other] ダウンロードのサイズは{ $size }です。本は届きしだい{ $library }に追加されます。
}
book-sources-ask-owned = { $count ->
   *[other] すでにある{ $shown }冊の本はそのまま変わりません。
}
book-sources-ask-download = { $count ->
   *[other] { $shown }冊をダウンロード
}
book-sources-ask-cancel = キャンセル

book-sources-empty = まだ本がありません
book-sources-empty-line = 最初の本はまもなく公開されます。
book-sources-offline = 接続がありません
book-sources-offline-line = これは{ $date }時点のリストです。本をダウンロードするには、インターネットに接続してください。
book-sources-offline-line-no-date = これは最後に取得したリストです。本をダウンロードするには、インターネットに接続してください。
book-sources-old-list = 新しいリストを読み込めません
book-sources-old-list-line = これは{ $date }時点のリストです。後でもう一度お試しください。
book-sources-old-list-line-no-date = これは最後に取得したリストです。後でもう一度お試しください。
book-sources-no-list = 本を読み込めません
book-sources-no-list-offline = インターネット接続を確認してください。
book-sources-no-list-line = サーバーからリストを取得できませんでした。後でもう一度お試しください。
book-sources-list-try-again = 再試行

book-sources-translators = { $names }訳
book-sources-words = { $count ->
   *[other] { $shown }語
}
book-sources-year-bc = 紀元前{ $year }年
book-sources-genres = ジャンル
book-sources-more = もっと見る
book-sources-less = 折りたたむ

book-sources-running = { $count ->
   *[other] { $shown }冊中{ $place }冊目をダウンロード中
}
book-sources-running-to = { $count ->
   *[other] { $shown }冊中{ $place }冊目を{ $library }にダウンロード中
}
book-sources-running-one = { $title }をダウンロード中
book-sources-running-now = · 現在：{ $title }
book-sources-bytes = { $done } / { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = 残り約{ $minutes }分
book-sources-left-hours = 残り約{ $hours }時間
book-sources-left-alone-minutes = 残り約{ $minutes }分
book-sources-left-alone-hours = 残り約{ $hours }時間
book-sources-bytes-failed = { $count ->
   *[other] ダウンロードできなかった本{ $shown }冊 · { $line }
}

book-sources-stopped = ダウンロードが停止しました
book-sources-stopped-disk-full = ダウンロードが停止しました：ディスクがいっぱいです。
book-sources-stopped-disk-error = ダウンロードが停止しました：Readwynはディスクに書き込めません。
book-sources-stopped-library = ダウンロードが停止しました：{ $computer }に接続できません。
book-sources-stopped-library-here = ダウンロードが停止しました：{ $library }を開けません。
book-sources-stopped-network = ダウンロードが停止しました：接続が切れました。
book-sources-stopped-library-full = ダウンロードが停止しました：{ $computer }の空き容量がほとんどありません。
book-sources-stopped-access = ダウンロードが停止しました：本を追加するには、{ $computer }の管理者アクセスが必要です。
book-sources-stopped-gone = ダウンロードが停止しました：{ $library }はもう存在しません。
book-sources-reason-disk-full = ディスクがいっぱいです。
book-sources-reason-disk-error = Readwynはディスクに書き込めません。
book-sources-reason-library = { $computer }に接続できません。
book-sources-reason-library-here = { $library }を開けません。
book-sources-reason-network = 接続が切れました。
book-sources-reason-library-full = { $computer }の空き容量がほとんどありません。
book-sources-reason-access = 本を追加するには、{ $computer }の管理者アクセスが必要です。
book-sources-reason-gone = { $library }はもう存在しません。
book-sources-step-space = ディスクの空き容量を増やしてください。
book-sources-step-space-there = そのコンピューターの空き容量を増やしてください。
book-sources-arrived = { $count ->
   *[other] { $shown }冊中{ $added }冊が{ $library }にあります。
}
book-sources-arrived-somewhere = { $count ->
   *[other] { $shown }冊中{ $added }冊をダウンロードしました。
}
book-sources-arrived-one = { $title }はまだ{ $library }にありません。
book-sources-wait = { $count ->
   *[other] { $shown }冊の本が待機中です。
}
book-sources-wait-for = { $count ->
   *[other] { $shown }冊の本が{ $library }への追加を待っています。
}
book-sources-lost = { $count ->
   *[other] { $shown }冊の本はダウンロードされませんでした。
}
book-sources-cancel = ダウンロードをキャンセル

book-sources-failed = { $count ->
   *[other] { $shown }冊中{ $failed }冊をダウンロードできませんでした
}
book-sources-failed-all = { $count ->
   *[other] { $shown }冊の本は1冊もダウンロードできませんでした
}
book-sources-failed-one = { $title }をダウンロードできませんでした
book-sources-fault-damaged = { $title }：届いたファイルが破損しています。
book-sources-fault-missing = { $title }：サーバーにファイルがありません。
book-sources-fault-refused = { $title }：{ $library }はファイルを受け付けませんでした。
book-sources-fault-gone = { $title }：{ $library }はもう存在しません。
book-sources-fault-access = { $title }：本を追加するには、{ $computer }の管理者アクセスが必要です。
book-sources-fault-alone-damaged = 届いたファイルが破損しています。
book-sources-fault-alone-missing = サーバーにファイルがありません。
book-sources-fault-alone-refused = { $library }はファイルを受け付けませんでした。
book-sources-fault-alone-gone = { $library }はもう存在しません。
book-sources-fault-alone-access = 本を追加するには、{ $computer }の管理者アクセスが必要です。
book-sources-others = { $count ->
   *[other] ほかの{ $shown }冊は{ $library }にあります。
}
book-sources-others-somewhere = { $count ->
   *[other] ほかの{ $shown }冊はダウンロードしました。
}
book-sources-try-again-many-spoken = { $count ->
   *[other] { $shown }冊の本のダウンロードを再試行
}

book-sources-card = 本をダウンロード中
book-sources-card-one = 1冊の本をダウンロード中
book-sources-card-place = { $count }冊中{ $place }冊目
book-sources-card-place-to = { $count }冊中{ $place }冊目を{ $library }へ
book-sources-card-opens = { $source }を開きます。
book-sources-show = 表示
book-sources-show-spoken = { $source }でダウンロードを表示
book-sources-rail-spoken = ダウンロードが停止しました

book-sources-added = { $count ->
   *[other] { $library }に{ $shown }冊の本を追加しました。
}
book-sources-added-failed = { $count ->
   *[other] { $shown }冊の本をダウンロードできませんでした。
}
book-sources-added-none = { $count ->
   *[other] { $shown }冊の本は1冊もダウンロードできませんでした。
}
book-sources-added-one-failed = { $title }をダウンロードできませんでした。

book-sources-waits-for = { $count ->
   *[other] ほかの{ $shown }冊の完了を待機中
}
book-sources-not-loaded = ページを読み込めませんでした。{ $reason }
book-sources-queue-not-changed = ダウンロードは変更されませんでした。{ $reason }
book-sources-queue-not-loaded = { -brand-name }はダウンロードを確認できませんでした。{ $reason }
