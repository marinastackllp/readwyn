library-title = ライブラリ
library-add-books = 本を追加
library-add-books-more = 本を追加するほかの方法
library-add-choose-files = ファイルを選択…
library-add-import-calibre = calibreからインポート…
library-add-import-goodreads = Goodreadsからインポート…
library-browse-source = { $source }を見る
library-menu-open = 開く
library-loading = 読み込み中…
library-enter-3d = 3Dライブラリに入る
library-try-again = 再試行
library-empty = 一致する本はありません。
library-empty-on-device = このリストの本はデバイスにありません。

library-filter = フィルター
library-filter-spoken = { $count ->
    [0] フィルター
   *[other] フィルター、{ $count }個適用中
}
library-filter-description = 本棚とスマート本棚、ジャンル、タグ、著者、シリーズ、言語、形式
library-sort-button = 並べ替え：{ $key }
library-sort-by = 並べ替えの基準
library-sort-newest = 新しい順
library-sort-oldest = 古い順
library-sort-most-read = 読了率の高い順
library-sort-least-read = 読了率の低い順
library-sort-highest = 高い順
library-sort-lowest = 低い順
library-sort-z-a = Z～A
library-sort-a-z = A～Z
library-sorted-default = 追加日で並べ替え（新しい順）
library-group-series = シリーズをまとめる
library-group-series-line = シリーズごとに1つのタイル
library-layout-grid = グリッド
library-layout-list = リスト
library-status-tabs = 読書ステータス
library-tab-all = すべて
library-tab-reading = 読書中
library-tab-next-up = 次に読む
library-tab-to-read = 読みたい
library-tab-read = 読了
library-tab-did-not-finish = 中断
library-status-tab-spoken = { $label }、{ $books }
library-status-tab-spoken-filtered = { $label }、フィルターに一致する{ $books }
library-offline-all = すべて
library-offline-only = オフラインで利用可能
library-column-title = タイトル
library-column-author = 著者
library-column-status = ステータス
library-column-progress = 進捗
library-column-rating = 評価
library-column-last-read = 最後に読んだ日
library-column-added = 追加日
library-column-sorted = 並べ替え：{ $order }
library-layout-tabs = 表示
library-sort-description = 本の順序と、シリーズの本を1つのグループとして表示するかどうかを選択します

library-book-no-status = 読書ステータスなし
library-book-language = 言語：{ $language }
library-book-comic = コミック
library-book-series = シリーズ「{ $series }」の{ $number }作目
library-book-facts-and = { $facts }、{ $fact }
library-book-spoken-status = { $book }、ステータス：{ $status }
library-book-selected = 選択中
library-book-place = 位置：{ $count }件中{ $index }件目
library-book-series-group = 全{ $size ->
   *[other] { $size }冊
}中、ここに{ $books }冊
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }、{ $read }冊読了
library-book-kept = オフラインで利用可能
library-book-only-on = { $device }上のみ
library-book-audiobook-making = オーディオブックを作成中
library-book-audiobook-ready = オーディオブック作成済み
library-book-opens-page = Returnキーで本のページを開きます
library-series-opens-page = Returnキーでシリーズのページを開きます
library-series-item = { $series }シリーズ
library-book-last-read = 最後に読んだ日：{ $date }
library-book-not-read = まだ読んでいません
library-book-no-last-read = 最後に読んだ日：日付なし
library-book-added = 追加日：{ $date }
library-filter-option-spoken = { $name }、{ $books }
library-filter-language-spoken = { $name }、{ $own }

library-clear-search = 検索をクリア
library-search-books = 本
library-search-authors = 著者
library-search-series = シリーズ
library-search-hint = { $system ->
    [mac] ↑ ↓で移動 · Returnで開く · Escで閉じる
   *[other] ↑ ↓で移動 · Enterで開く · Escで閉じる
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = タイトル、著者、シリーズで「{ $query }」に一致する本{ $count ->
    [0] はありません
   *[other] が{ $shown }冊あります
}
library-search-name-line = { $books } · これらのみ表示
library-search-spoken = { $words }、結果{ $count }件中{ $place }件目
library-search-spoken-keys-book = { $result }。上下の矢印キーで結果を移動し、Returnキーで本のページを開きます
library-search-spoken-keys-name = { $result }。上下の矢印キーで結果を移動し、Returnキーでこれらの本のみを表示します
library-search-spoken-book = { $title }、本
library-search-spoken-book-sub = { $title }、{ $sub }、本
library-search-spoken-name = { $name }、{ $kind ->
    [author] 著者
   *[series] シリーズ
}、{ $books }

library-filter-title = フィルター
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
library-filter-find-author-cut = { $find }。{ $total }人中{ $shown }人の著者を表示しています。入力すると、ほかの著者を検索できます。
library-filter-find-tag-cut = { $find }。{ $total }個中{ $shown }個のタグを表示しています。入力すると、ほかのタグを検索できます。
library-filter-chip-place = { $count }件中{ $index }件目
library-filter-chip-first = { $count }件中1件目、左右の矢印キーでほかの項目に移動します
library-filter-check-first = { $count }件中1件目、上下の矢印キーでほかの項目に移動します
library-filter-checked-first = チェックを入れた{ $kind ->
    [shelf] 本棚
    [tag] タグ
   *[author] 著者
}が先頭に表示されます
library-filter-smart-shelf = スマート本棚
library-filter-one-chosen = 1個を選択中
library-filter-none-chosen = 未選択
library-filter-any-series = すべてのシリーズ
library-show-all-shelves = { $count }個の本棚をすべて表示
library-edit-smart-shelf = スマート本棚「{ $name }」を編集
library-filter-more-tags = { $count ->
   *[other] { $total }個中{ $shown }個のタグ · 入力してさらに検索
}
library-filter-more-authors = { $count ->
   *[other] { $total }人中{ $shown }人の著者 · 入力してさらに検索
}
library-all-genres = すべて（{ $count }）
library-only-on-device = { $name }にある本のみ
library-on-device = { $name }上
library-on-the-device = デバイス上
library-send-to = { $maker }に送信
library-send-to-device = デバイスに送信
library-send-short = 送信
library-chip-shelf = 本棚：{ $value }
library-chip-author = 著者：{ $value }
library-chip-series = シリーズ：{ $value }
library-chip-language = 言語：{ $value }
library-chip-format = 形式：{ $value }
library-chip-genre = ジャンル：{ $value }
library-chip-tag = タグ：{ $value }
library-showing = { $books }中{ $shown }冊を表示：
library-showing-spoken = { $line }{ $filters }
library-showing-tab = { $tab }タブ
library-filter-chip-description = このフィルターを取り除きます

library-series-of = { $size }冊中{ $books }冊
library-with-read = { $count } · { $read }冊読了
library-series-page-of = 全{ $size }冊中、ここに{ $books }冊
library-series-page-here = ここに{ $books }
library-series-start = { $title }を読み始める
library-series-continue = { $title }の続きを読む
library-series-read-again = { $title }をもう一度読む
library-series-gap-book = { $number }作目
library-series-gap-books = { $from }～{ $to }作目

library-welcome = { -brand-name }へようこそ
library-welcome-lead = 本、ハイライト、電子書籍リーダーをひとつの場所に。まずは、手元にある本から始めましょう。
library-welcome-add = 本を追加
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
library-welcome-spoken = { $name }、{ $line }
library-welcome-add-spoken = { $place }。{ $line }

library-scan-none = 本が見つかりませんでした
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
library-import = インポート
library-import-books = { $books }をインポート
library-done-of-total = { $total }冊中{ $done }冊
library-import-headline = { $total }{ $count ->
   *[other] 冊
}中{ $done }冊をインポート中
library-import-now = 現在：{ $title }
library-import-now-copying = 現在：{ $title }、コピー中
library-import-now-converting = 現在：{ $title }、{ $format }をEPUB 3に変換中
library-import-note = 本は届いた順に下に表示されます。インポート中も、本を読んだり同期したりできます。
library-stop-import = インポートを停止
library-left-short = 残り1分未満
library-left-about = 残り約{ $time }
library-time-minutes = { $minutes }分
library-time-hours = { $hours }時間
library-time-hours-minutes = { $hours }時間{ $minutes }分
library-stack-left = { $progress } · 残り{ $time }
library-stack-left-short = { $progress } · 残り1分未満
library-importing = インポート中 · { $progress }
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
library-import-more-warnings = { $count ->
   *[other] ほかに{ $count }件の問題があります。
}
library-compact-stopped = 容量の解放を停止しました。何も変更されていません。
library-compacted = { $library }の容量を解放しました。
library-covers-stopped = 表紙の検索を停止しました。
library-covers-ended = 表紙の検索が終了しました。
library-details-stopped = 詳細の検索を停止しました。
library-details-ended = 詳細の検索が終了しました。

library-unreachable = { $name }に接続できません。
library-unreachable-text = オフラインで利用可能な本は引き続き開けます。進捗とハイライトは、{ $name }に再び接続できたときに送信されます。{ -brand-name }は30秒ごとに再試行します。
library-connection-unread = { -brand-name }はライブラリを開けません
library-connection-unread-text = { $system ->
    [mac] { -brand-name }はそれまで何も変更しません。このMacのライブラリを使用することもできます。
   *[other] { -brand-name }はそれまで何も変更しません。このコンピューターのライブラリを使用することもできます。
}
library-connection-unread-here = { $system ->
    [mac] このMacのライブラリを使用
   *[other] このコンピューターのライブラリを使用
}
library-sync-needs = 同期には{ $name }が必要
library-sending-to = { $name }に送信中
library-sending = オフライン中の変更{ $count ->
   *[other] { $shown }件
}中{ $sent }件
library-access-request = { $level }アクセスをリクエストしています。現在のアクセスレベルは{ $current }です。
library-pair-request = ライブラリへのアクセスをリクエストしています。アクセスレベルは{ $level }になります。設定で変更できます。
library-libraries-on = { $name }のライブラリ
library-connection-to = { $name }への接続…
library-libraries = { $count ->
    [0] ライブラリはまだありません
   *[other] { $shown }個のライブラリ
}
library-offline-count = オフライン{ $count }冊
