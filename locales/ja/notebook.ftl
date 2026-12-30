notebook-format-markdown = Markdown
notebook-format-plain-text = プレーンテキスト
notebook-export-file = { $title } - ハイライト.{ $extension }
notebook-untitled = 無題
notebook-word-in-book = （「{ $title }」より）

notebook-title = ノート
notebook-tab-highlights = ハイライト
notebook-tab-words = 単語帳
notebook-search-highlights = ハイライトとメモを検索
notebook-search-words = 単語帳を検索
notebook-export = エクスポート
notebook-exported = エクスポートしました。
notebook-exported-file = 「{ $file }」をエクスポートしました。
notebook-show-in-folder = { $system ->
    [mac] Finderで表示
    [windows] エクスプローラーで表示
   *[other] フォルダーで表示
}
notebook-exported-spoken = 「{ $file }」を{ $folder }に保存しました。
notebook-export-chooser-opens = { $folder }でファイル選択ダイアログを開いています…
notebook-could-not-save = ファイルは保存されませんでした。別のフォルダーを選択してから、もう一度お試しください。
notebook-copy-all-highlights = すべてコピー
notebook-open-book = 本を開く
notebook-opening-book = 本を開いています
notebook-not-offline = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。

notebook-book-line = { $highlights ->
   *[other] { $highlights }件のハイライト
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights }件のハイライト
} · { $notes ->
   *[other] { $notes }件のメモ
}
notebook-chip-all = すべて { $count }
notebook-source-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
notebook-from-a-kobo = { $maker }
notebook-unplaced = { $system ->
    [mac] これらのハイライトは{ $from }から取り込まれました。このMacにあるコピーは別の版で、ハイライトのテキストを含まないため、ページも前後の文脈もありません。ハイライトはノートとデバイスに残ります。
   *[other] これらのハイライトは{ $from }から取り込まれました。このコンピューターにあるコピーは別の版で、ハイライトのテキストを含まないため、ページも前後の文脈もありません。ハイライトはノートとデバイスに残ります。
}
notebook-unplaced-tolino = これらのハイライトはTolinoから取り込まれました。ファイルnotes.txtには本の中の位置がなく、マークされたテキストも本の中で1か所に特定できないため、ページも前後の文脈もありません。ハイライトはノートに残ります。
notebook-matches = { $count ->
   *[other] { $count }件一致
}
notebook-no-hits = 「{ $query }」を含むハイライトやメモはありません。
notebook-no-highlights-yet = ハイライトはまだありません。リーダーでハイライトするか、デバイスを同期してください。
notebook-loading = 読み込み中…
notebook-highlights-not-loaded = ハイライトを読み込めませんでした
notebook-try-again = 再試行
notebook-highlight-spoken = { $colour }のハイライト
notebook-highlight-spoken-page = { $colour }のハイライト、{ $page }
notebook-highlight-spoken-note = { $highlight }。メモ：{ $note }
notebook-page-spoken = { $page }ページ
notebook-page-estimated-spoken = 約{ $page }ページ
notebook-percent-spoken = 約{ $percent }%の位置
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上下の矢印キーでハイライトからハイライトへ移動し、Returnキーでそのハイライトの操作に移動します。
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }：「{ $highlight }」
notebook-export-format = { $format }…
notebook-export-count = { $count ->
   *[other] { $count }件のハイライトをエクスポート
}
notebook-highlight-colour = 色：{ $colour }
notebook-colour-menu = 色
notebook-book-first-row = { $highlight } Shift+Tabキーで「ノートで開く」、「エクスポート」、「すべてコピー」に移動します。

notebook-words = { $count ->
   *[other] { $count }語
}
notebook-all-words = { $count ->
   *[other] { $count }語
} · すべてのライブラリ
notebook-all-books = すべての本
notebook-words-loading = 読み込み中…
notebook-words-not-loaded = 単語を読み込めませんでした
notebook-no-words-yet = 単語はまだありません
notebook-no-words-help = リーダーで単語を長押しして調べてから、単語帳に保存してください。
notebook-no-words-help-sync = リーダーで単語を長押しして調べてから、単語帳に保存してください。KoboやKindleで保存した単語は同期で取り込まれます：「同期」ページでデバイス → { -brand-name }を確認してください。
notebook-go-to-sync = 同期へ移動
notebook-no-words-hold = 「{ $query }」を含む単語はありません。
notebook-words-order = 新しい順 · 単語をクリックすると項目全体を表示します
notebook-copy-all-words = すべてコピー
notebook-term-in-book = 「{ $title }」より
notebook-no-entry = { $system ->
    [mac] このMacの辞書には該当する項目がありません。
   *[other] このコンピューターの辞書には該当する項目がありません。
}
notebook-no-dictionary = 準備できている辞書がありません。設定 › 読書 › 単語の検索でダウンロードしてください。
notebook-remove-words = { $count ->
    [0] 取り除く
    [1] 取り除く
   *[other] { $count }語を取り除く
}
notebook-remove-words-name = { $count ->
    [0] 取り除く：{ $word }
    [1] 取り除く：{ $word }
   *[other] { $count }語を取り除く：{ $word }
}
notebook-word-remove-keys = Tabキーで「{ $remove }」に移動します。
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [1] 単語帳から{ $word }を取り除きました。
   *[other] 単語帳から{ $word }を取り除きました（{ $count }語）。
}
notebook-not-exported = ハイライトはエクスポートされませんでした。{ $reason }
notebook-word-not-spoken = 単語は読み上げられませんでした。{ $reason }
notebook-words-not-loaded-reason = 単語を読み込めませんでした。{ $reason }
