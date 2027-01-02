window-place-library = ライブラリ
window-place-notebook = ノート
window-place-stats = 統計
window-place-health = クリーンアップ
window-place-sync = 同期
window-place-settings = 設定
window-place-library-spoken = { $count ->
   *[other] ライブラリ、{ $shown }冊
}
window-place-notebook-spoken = { $count ->
   *[other] ノート、{ $shown }件のハイライト
}
window-place-notebook-words-spoken = { $notebook }、{ $count ->
   *[other] { $shown }語
}
window-place-notebook-description = 単語帳と、本に付けたメモ
window-place-year-review-description = 1年の読書を、カードごとに短いストーリーで振り返ります。すべての年は統計にあります。
window-place-year-review-description-books = { $count ->
   *[other] { $count }冊を読了。1年の読書を、カードごとに短いストーリーで振り返ります。すべての年は統計にあります。
}
window-year-review-line = { $count ->
   *[other] { $count }冊 · 1年を振り返る
}
window-year-review-line-see = 1年を振り返る
window-sync-description = { $device }：「デバイスを取り出す」、このデバイスのオプション、変更の確認があります。
window-place-health-spoken = { $count ->
   *[other] クリーンアップ、{ $shown }件
}
window-show-sidebar = サイドバーを表示
window-sidebar = サイドバー
window-title = { -brand-name }
window-search-placeholder = タイトル、著者、シリーズを検索
window-search-spoken = タイトル、著者、シリーズを検索
window-shelf-name-placeholder = 新規本棚
window-find-author-placeholder = 著者を検索
window-find-tag-placeholder = タグを検索
window-review-placeholder = 本の感想を入力
window-search-description = F1キーで、ウィンドウのキー操作を読み上げます。

window-no-library = ライブラリなし
window-switcher-spoken = { $name }、{ $line }
window-switcher-spoken-remote = { $name }、{ $device }のライブラリ、アクセスレベル：{ $level }
window-switcher-switch-or-create = 別のものに切り替えるか、新規作成します
window-switcher-description-remote = ライブラリを選択。自分のアクセスレベル：{ $access }
window-libraries-here = { $system ->
    [mac] このMacのライブラリ
   *[other] このコンピューターのライブラリ
}
window-create-library = ライブラリを作成…
window-import-calibre = calibreからインポート…
window-use-libraries-here = { $system ->
    [mac] このMacのライブラリを使用
   *[other] このコンピューターのライブラリを使用
}
window-use-libraries-other = 別のコンピューターのライブラリを使用…
window-manage-libraries = ライブラリを管理…
window-no-device = デバイスなし
window-pair-deny = 拒否
window-pair-allow = 許可
window-device-access = アクセスを許可…
window-device-open-sync = 同期を開く
window-device-review = 変更を確認
window-device-more = このデバイスのその他の操作
window-device-more-spoken = { $device }のその他の操作
window-device-menu-sync = 同期
window-eject-device = { $name }を取り出す
window-importing-calibre = calibreからインポート中
window-quit-importing-title = calibreからのインポートを停止して終了しますか？
window-quit-importing-device-title = { $device }からのインポートを停止して終了しますか？
window-quit-importing-text = { $count ->
   *[other] インポートは、処理中の本を取り込んだ後で停止します。届いた{ $count }冊の本は「{ $library }」に残ります。
}
window-quit-imports-title = インポートをすべて停止して終了しますか？
window-quit-imports-text = 各インポートは、処理中の本を取り込んだ後で停止します。届いた本はそれぞれのライブラリに残ります。
window-quit-importing-keep = インポートを続ける
window-quit-importing-quit = 停止して終了
window-quit-stopping-import = インポートを停止中…
window-quit-merge-title = 結合を停止して終了しますか？
window-quit-split-title = 分割を停止して終了しますか？
window-quit-add-title = 本の追加を停止して終了しますか？
window-quit-fetch-title = 本の詳細の取得を停止して終了しますか？
window-quit-covers-title = 表紙の検索を停止して終了しますか？
window-quit-count-title = 語数のカウントを停止して終了しますか？
window-quit-convert-title = 本の変換を停止して終了しますか？
window-quit-check-title = 本のファイルの確認を停止して終了しますか？
window-quit-sync-title = 同期を停止して終了しますか？
window-quit-send-title = デバイスへの送信を停止して終了しますか？
window-quit-remove-title = デバイスから本を取り除く処理を停止して終了しますか？
window-quit-eject-title = デバイスの取り出しを停止して終了しますか？
window-quit-restore-title = バックアップの復元を停止して終了しますか？
window-quit-goodreads-title = Goodreadsからのインポートを停止して終了しますか？
window-quit-offline-title = 本のダウンロードを停止して終了しますか？
window-quit-tasks-title = これらの処理を停止して終了しますか？
window-quit-whole-text = 完了していない場合、本は元のまま残ります。
window-quit-parts-text = ここまでに完了した分は残ります。
window-quit-search-text = 検索でこれまでに見つかった内容は、本に反映されません。後でもう一度検索できます。
window-quit-device-text = { -brand-name }は、最長1分間、デバイスへの書き込みを続けてから終了します。{ -brand-name }が終了するまでデバイスを接続したままにしてください。
window-quit-tasks-device-text = ここまでに完了した分は残ります。デバイスが接続されている場合は、{ -brand-name }が終了するまで接続したままにしてください。
window-quit-tasks-keep = 処理を続ける
window-quit-tasks-quit = 停止して終了
window-quit-stopping-tasks = 処理を停止中…
window-quit-lost-notes-title = { $count ->
   *[other] メモは保存されていません。
}
window-quit-lost-notes-text = { $count ->
   *[other] { -brand-name }は、ライブラリにもこのコンピューターにも保存できません。今終了すると、メモは失われます。
}
window-quit-lost-reviews-title = { $count ->
   *[other] レビューは保存されていません。
}
window-quit-lost-reviews-text = { $count ->
   *[other] { -brand-name }は、ライブラリにもこのコンピューターにも保存できません。今終了すると、レビューは失われます。
}
window-quit-lost-both-title = メモとレビューは保存されていません。
window-quit-lost-both-text = { -brand-name }は、ライブラリにもこのコンピューターにも保存できません。今終了すると、メモとレビューは失われます。
window-quit-lost-quit = それでも終了
window-quit-lost-cancel = キャンセル
window-quit-saving-title = 変更をまだ保存しています
window-quit-saving-text = 今終了すると、保存されていない変更は失われます。
window-quit-saving-keep = 待ち続ける
window-quit-saving-quit = それでも終了
window-waiting-to-send = 送信待ち

window-guest-private = プライベート読⁠書
window-guest-badge = ゲスト
window-guest-connected-line = 接続先：{ $name }
window-guest-unreachable-line = 接続できません：{ $name }
window-guest-open = すべての本を開いて読めます
window-guest-nothing-saved = 何も保存されません（進捗、ハイライト、評価）

window-toast-error = エラー
window-toast-dismiss = 閉じる
window-toast-undo = 元に戻す
window-toast-held-spoken = { $text } 通知に「元に戻す」があります。
window-toast-more-failures = { $more ->
   *[other] { $shown }ほかに{ $more }件の問題があります。
}
window-chooser-opens = ファイル選択ダイアログを開いています…
window-chooser-failed = { $system ->
    [mac] ファイル選択ダイアログを開けませんでした。{ -brand-name }を再起動してから、もう一度お試しください。
    [windows] { -brand-name }はファイル選択ダイアログからファイルやフォルダーを受け取れませんでした。このコンピューターのディスクにあるものを選択してから、もう一度お試しください。
   *[other] ファイル選択ダイアログを開けませんでした。xdg-desktop-portal-gtkをインストールしてから、もう一度お試しください。
}
window-device-spoken = { $device }、{ $line }
window-title-remote = { -brand-name }、{ $name }上のライブラリ
window-switcher-description-remote-read = ライブラリを選択。閲覧では、本の読書ステータスの設定、読んだ位置の記録、ハイライト、本のオフライン保存、電子書籍リーダーの同期ができます。
window-connection-description = 設定の「ほかのデバイス」を開きます。接続、自分のアクセスレベル、「接続解除」があります。
window-device-status-spoken = { $device }、{ $line }。「{ $action }」はサイドバーにあります。検索から{ $back }を3回押してください。
window-pair-request-spoken = { $name }が、ペアリング番号{ $number }で接続をリクエストしています。「許可」と「拒否」はサイドバーにあります。検索から{ $back }で移動できます。設定の「ほかのデバイス」でも、そのデバイスのアクセスレベルを選択できます。
window-remote-status-spoken = { $name }上のライブラリを表示しています。
window-library-opened-spoken = ウィンドウに{ $place }が表示されました。
window-keys-spoken = Tabキーでサイドバーから検索と本へ移動し、{ $back }で戻ります。サイドバーには、ライブラリ、ハイライトと単語帳があるノート、統計、同期があります。同期には、電子書籍リーダーの変更の確認と「デバイスを取り出す」があります。矢印キーで本から本へ移動し、Returnキーで本のページを開きます。{ $menu }で本のメニューを開きます。{ $search }で検索へ移動します。{ $add }で本を追加します。{ $settings }で設定を開きます。設定には、音声、電子書籍リーダー、ほかのデバイスがあります。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
window-keys-notebook-spoken = タブで左右の矢印キーを押すと、ハイライトまたは単語帳を表示します。Tabキーで検索、本、リストへ移動します。リストでは、上下の矢印キーで1件ずつ移動します。ハイライトでReturnキーを押すと、その操作へ移動します。単語でReturnキーを押すと辞書の項目全体を表示し、Tabキーで「取り除く」へ移動します。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
window-keys-book-spoken = Tabキーで本の操作とタブを順に移動し、{ $back }で戻ります。タブで左右の矢印キーを押すと、概要、ハイライト、レビュー、詳細を表示します。「概要」には、この本の本棚があります。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
window-keys-filter-spoken = Tabキーで次のチェックボックスまたはセクションへ移動し、{ $back }で戻ります。Spaceキーでチェックボックスにチェックを入れるか、チップを選択します。チップのセクションでは、左右の矢印キーでチップからチップへ移動します。Escキーでフィルターを閉じます。F1キーで、これらのキーをもう一度読み上げます。
window-keys-place-spoken = Tabキーでこのページを順に移動してからサイドバーへ移動し、{ $back }で戻ります。Escキーでライブラリに戻ります。{ $search }で検索へ移動します。{ $settings }で設定を開きます。F1キーで、これらのキーをもう一度読み上げます。
window-start-failed-title = { -brand-name }を起動できませんでした
window-start-failed-text = { $reason } { -brand-name }を終了して、もう一度開いてください。
window-start-failed-quit = 終了
window-start-failed-no-window = システムが{ -brand-name }のウィンドウを開きませんでした。
