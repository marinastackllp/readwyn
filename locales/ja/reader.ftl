reader-image-no-description = 説明のない画像

reader-page-document = ページ
reader-scroll-document = スクロール表示

reader-math-part = { $words }、{ $role }

reader-track = 本の中の位置

reader-page-line = { $page }/{ $total }ページ
reader-page-line-counting = { $page }/…ページ
reader-spoken-place = { $pages }、{ $percent }
reader-spoken-page-of = { $total }ページ中{ $page }ページ目
reader-spoken-page-counting = { $page }ページ
reader-spoken-pages-of = { $total }ページ中{ $first }ページ目から{ $last }ページ目
reader-spoken-pages-counting = { $first }ページから{ $last }ページ
reader-spoken-place-in-view = { $view }：{ $place }
reader-spoken-place-in-view-counting = { $view }：{ $place }。この表示のページ数をカウントし直しています。
reader-pages-view = ページ表示
reader-spoken-place-caret = { $place }。この行は{ $page }ページにあります。
reader-page-no-text = このページにはテキストがありません
reader-page-images-no-text = { $count ->
   *[other] このページには{ $count }枚の画像があり、テキストはありません
}

reader-add-target-books = { $count ->
   *[other] { $count }冊
}
reader-add-to-library = { $library }に追加
reader-file-place-not-saved = 読んだ位置は保存されません
reader-file-place-not-saved-until-add = この本を追加するまで、読んだ位置は保存されません
reader-file-no-highlights = ハイライトを保存するには本を追加してください
reader-file-no-bookmark-tip = ブックマークを保存するには本をライブラリに追加してください
reader-file-no-bookmarks = ブックマークを保存するには本をライブラリに追加してください。
reader-opened-from-own = { $library }から開きました。
reader-opened-from-named = { $library }から開きました。
reader-opened-from = { $library }ライブラリから開きました。
reader-opened-at-device-place = { $device }で読んだ位置から開きました。
reader-other-files = { $count ->
    [1] { -brand-name }で一度に開ける本は1冊だけです。ほかのファイルは開きませんでした。そのファイルを個別に開いてください。
   *[other] { -brand-name }で一度に開ける本は1冊だけです。ほかの{ $count }個のファイルは開きませんでした。それぞれ個別に開いてください。
}

reader-pages-left-chapter = { $count ->
   *[other] 章の残り{ $shown }ページ
}
reader-pages-left-chapter-last = 章の最後のページ
reader-pages-left-book = { $count ->
   *[other] 本の残り{ $shown }ページ
}
reader-private-nothing-saved = 何も保存されません
reader-private-saved-page = 保存された読んだ位置は{ $page }ページのままです
reader-private-saved-place = 保存された読んだ位置は変わりません
reader-back-to-place = { $place }に戻る

reader-bookmark-page = { $page }ページ
reader-bookmark-page-here = { $page }ページ · このページ
reader-bookmark-here = このページ
reader-bookmark-tip-private = プライベート読書ではブックマークを使用できません
reader-bookmark-tip-remove = ブックマークを取り除く · { $shortcut }
reader-bookmark-tip-add = ブックマークを追加 · { $shortcut }
reader-full-screen = フルスクリーン
reader-full-screen-tip = フルスクリーン · { $shortcut }
reader-full-screen-exit = フルスクリーンを終了
reader-full-screen-exit-tip = フルスクリーンを終了 · { $shortcut }
reader-full-screen-spoken = フルスクリーン。バーは非表示です。{ $shortcut }キーでフルスクリーンを終了します。
reader-full-screen-left = フルスクリーンを終了しました。
reader-bookmark-marks-page = { $page }ページにブックマークを追加します
reader-bookmarks-empty-private = プライベート読書ではブックマークは保存されません。
reader-bookmarks-empty-place = { $shortcut }を押すと、この位置にブックマークを追加できます。
reader-bookmarks-empty-page = { $shortcut }を押すと、このページにブックマークを追加できます。

reader-contents-page-here = { $page } · 現在の位置
reader-contents-here = 現在の位置

reader-find-no-matches = 一致なし
reader-find-position = { $current }/{ $count }件
reader-find-matches = { $count ->
   *[other] { $shown }件一致
}
reader-find-count = { $count ->
   *[other] { $shown }件一致 · 大文字と小文字を区別せず、単語の途中も含む
}
reader-find-place-page = { $page }ページ

reader-lookup-download = { $name }をダウンロード
reader-lookup-stop = 停止
reader-lookup-try-again = 再試行
reader-lookup-not-ready = 使用できる辞書がありません
reader-lookup-downloading = { $name }をダウンロード中
reader-lookup-ready = { $name }の準備ができました
reader-lookup-stop-spoken = { $name }のダウンロードを停止
reader-lookup-getting-ready-spoken = { $name }を準備中
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windowsには辞書が付属していません。
   *[other] Linuxには辞書が付属していません。
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windowsには辞書が付属していません。{ $offer }
   *[other] Linuxには辞書が付属していません。{ $offer }
}
reader-lookup-offer = { $name }はオフラインで使用できます。
reader-lookup-offer-language = { $name }は{ $language }の辞書で、オフラインで使用できます。
reader-lookup-offer-size = { $name }はオフラインで使用できます。ダウンロードは1回だけで、約{ $size }です。
reader-lookup-offer-language-size = { $name }は{ $language }の辞書で、オフラインで使用できます。ダウンロードは1回だけで、約{ $size }です。
reader-lookup-speaking-voice = 読み上げ中：{ $voice }
reader-lookup-speaking = 読み上げ中

reader-footnote-title-label = 注{ $label }
reader-footnote-title = 注
reader-open-away = 「{ $title }」はオフラインで利用できません。ライブラリが利用できるようになると開きます。
reader-open-away-no-title = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。
reader-key-selected = { $words }、選択済み
reader-end-of-book = 本の終わり
reader-start-of-book = 本の始め
reader-caret-cell = { $row }行目、{ $column }列目
reader-caret-cell-header = { $row }行目、{ $column }列目、{ $header }
reader-caret-highlight = { $colour }のハイライト
reader-caret-cell-highlight = { $cell }。{ $highlight }
reader-look-up-label = 「{ $text }」を調べる
reader-find-label = 本の中で「{ $text }」を検索

reader-text-size = { $size } pt
reader-spacing-normal = 標準
reader-spacing-custom = カスタム
reader-font-failed = 「{ $name }」を追加できませんでした。{ $reason }

reader-private = プライベート読書 · 何も保存されません
reader-private-spoken = プライベート読書：何も保存されません
reader-back-library = ライブラリ
reader-back-library-tip = ライブラリに戻る
reader-back-book-tip = 本に戻る
reader-back-book-spoken = { $title }に戻る
reader-back-book-spoken-tip = この本を閉じて、本を開いた場所に戻ります
reader-aa = Aa
reader-contents = 目次
reader-find = 検索
reader-find-tip = この本の中を検索 { $shortcut }
reader-text = テキスト
reader-text-tip = テキストとレイアウト
reader-contents-holds = 章とブックマーク
reader-text-holds = サイズ、ページの色、スタイル、フォント、間隔、レイアウト
reader-keys-spoken = 上下の矢印キーで1行ずつ読みます。Page Downでページをめくります。Tabキーで次のリンクや注に移動し、Returnキーでその先に移動します。Shiftキーと矢印キーでテキストを選択し、{ $word }で単語を選択します。{ $start }で本の始めに、{ $end }で本の終わりに移動します。{ $page }で番号を指定してページに移動します。{ $menu }でテキストのメニューを開きます。{ $toolbar }でツールバーに移動します。{ $tab ->
    [highlights] { $highlights }で本のハイライトを開きます。F1キーで、これらのキーをもう一度読み上げます。
   *[none] F1キーで、これらのキーをもう一度読み上げます。
}
reader-previous-page = 前のページ
reader-next-page = 次のページ
reader-loading = 読み込み中…

reader-contents-close = 閉じる
reader-contents-close-spoken = 目次パネルを閉じる
reader-contents-tab = 目次
reader-bookmarks-tab = ブックマーク
reader-contents-no-match = この名前の章はありません
reader-contents-filter-spoken = { $count ->
    [1] 1件の章：{ $first }。下矢印キーで移動します。
   *[other] { $count }件の章、最初は{ $first }。下矢印キーで移動します。
}
reader-contents-panel = 目次
reader-contents-tabs = 目次とブックマーク
reader-contents-panel-spoken = パネルの上部に「目次」と「ブックマーク」のタブがあります。
reader-contents-row-page = { $title }、{ $page }ページ
reader-contents-row-page-here = { $title }、{ $page }ページ、現在の位置
reader-contents-row-here = { $title }、現在の位置
reader-contents-parts = { $title }の下位の項目
reader-bookmarks-none = ブックマークはまだありません
reader-bookmark-remove-tip = ブックマークを取り除く
reader-bookmark-row-spoken = { $title }、{ $page }、{ $date }
reader-bookmark-row-spoken-no-page = { $title }、{ $date }
reader-bookmark-row-remove-hint = Tabキーか{ $menu }で「取り除く」に移動します。
reader-bookmark-row-described = { $passage }。{ $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = ブックマークを取り除きました
reader-bookmark-remove-spoken = ブックマークを取り除く：{ $title }、{ $page }
reader-bookmark-remove-spoken-no-page = ブックマークを取り除く：{ $title }
reader-bookmark-added = ブックマークを追加しました
reader-bookmark-added-page = { $page }ページにブックマークを追加しました
reader-bookmark-added-spread = { $page }ページから{ $last }ページの見開きの、{ $page }ページの先頭にブックマークを追加しました
reader-bookmarks-none-spoken = ブックマークはまだありません。{ $line }
reader-highlights-tab = ハイライト
reader-highlights-tab-tip = ハイライト { $shortcut }
reader-contents-panel-highlights = 目次、ブックマーク、ハイライト
reader-contents-tabs-highlights = 目次、ブックマーク、ハイライト
reader-contents-panel-highlights-spoken = パネルの上部に「目次」、「ブックマーク」、「ハイライト」のタブがあります。
reader-highlights-list = この本のハイライト
reader-highlight-row-spoken = { $colour }のハイライト、{ $chapter }、{ $page }ページ：{ $text }
reader-highlight-row-spoken-about = { $colour }のハイライト、{ $chapter }、約{ $page }ページ：{ $text }
reader-highlight-row-spoken-no-page = { $colour }のハイライト、{ $chapter }：{ $text }
reader-highlight-row-spoken-note = { $row }。メモ：{ $note }
reader-highlight-row-spoken-note-ended = { $row } メモ：{ $note }
reader-highlight-row-keys = 上下の矢印キーでハイライトからハイライトへ移動します。Returnキーでハイライトをそのページに表示し、色、メモ、「コピー」、「ハイライトを削除」を使えます。
reader-highlight-row-keys-private = 上下の矢印キーでハイライトからハイライトへ移動します。Returnキーでハイライトをそのページに表示します。
reader-highlights-none = ハイライトはまだありません
reader-highlights-empty-line = ページで単語を選択してから、色を選択してください。
reader-highlights-empty-private = プライベート読書ではハイライトは作成されません。
reader-highlights-none-spoken = ハイライトはまだありません。{ $line }
reader-highlights-not-in-copy = { $count ->
   *[other] このコピーには{ $count }件のハイライトがありません
}
reader-highlights-not-loaded = ハイライトを読み込めませんでした
reader-highlights-not-loaded-spoken = ハイライトを読み込めませんでした。{ $reason }
reader-highlights-try-again = 再試行
reader-highlights-export = エクスポート
reader-highlights-open-in-notebook = ノートで開く

reader-find-previous-tip = 前の検索結果 { $shortcut }
reader-find-next-tip = 次の検索結果 { $shortcut }
reader-find-done = 完了
reader-back-tip = 読んでいた位置に戻る { $shortcut }
reader-back-spoken-tip = 読んでいた位置に戻ります
reader-stay-here = ここにとどまる
reader-stay-spoken-tip = このページを読んだ位置にして、次回はここから本を開きます
reader-back-kept = 読んだ位置は{ $place }のままです。Escキー、Tabキーの順に押すと、フッターの「{ $place }に戻る」と「ここにとどまる」に移動します。
reader-back-offered = { $place }を読んでいました。{ $shortcut }を押すと、そこに戻ります。
reader-stayed = 読んだ位置をここに変更しました
reader-find-spoken-match = { $count }件中{ $current }件目：{ $context }
reader-find-spoken-position = { $count }件中{ $current }件目
reader-find-spoken-match-keys = { $total ->
    [1] { $count }件中{ $current }件目：{ $context }。Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目：{ $context }。Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}
reader-find-spoken-position-keys = { $total ->
    [1] { $count }件中{ $current }件目。Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目。Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}
reader-find-spoken-match-keys-ended = { $total ->
    [1] { $count }件中{ $current }件目：{ $context } Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目：{ $context } Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}

reader-go-to-page-pages-tip = ページへ移動… { $shortcut } · この文字サイズでのページ
reader-go-to-page-title = ページへ移動
reader-go-to-page-field = ページ
reader-go-to-page-go = 移動

reader-listen = 聴く
reader-listen-tip = 聴く · 単語を選択するとそこから開始
reader-listen-stop-tip = 再生を停止
reader-listen-back-to-voice = 読み上げ位置に戻る
reader-listen-back-to-voice-tip = 読み上げている文を表示
reader-listen-here = ここから聴く
reader-listen-here-tip = このページの先頭から聴く
reader-listen-no-voices = { $language }の音声はまだありません。
reader-listen-close = 閉じる
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 音声…
reader-listen-offer-later = 今はしない
reader-listen-offer-try-again = 再試行
reader-listen-offer-download = ダウンロード
reader-listen-pause-tip = 一時停止 · Space
reader-listen-play-tip = 再生 · Space
reader-listen-ended = 本の終わり
reader-listen-started = { $voice }で聴いています。プレーヤーバーはページの下にあり、ページ番号の次にTabキーで移動できます。
reader-listen-started-no-voice = 聴いています。プレーヤーバーはページの下にあり、ページ番号の次にTabキーで移動できます。
reader-listen-chapter = 章：{ $title }
reader-listen-previous = 前の文
reader-listen-next = 次の文
reader-listen-speed = 速度
reader-listen-voices = 音声…
reader-listen-player = 聴いています
reader-listen-player-chapter-left = 聴いています、{ $chapter }、{ $left }
reader-listen-player-chapter = 聴いています、{ $chapter }
reader-listen-player-left = 聴いています、{ $left }
reader-listen-speed-spoken = 速度、{ $speed }
reader-listen-voice-spoken = 音声、{ $voice }
reader-listen-voice-menu = 音声
reader-listen-voice-menu-book = ここで選択した音声が、この本の音声になります。
reader-listen-voice-automatic-tip = 自動で{ $voice }が選ばれました：この本には本ごとの音声が設定されていません。Returnキーで{ $voice }をこの本の音声にします。
reader-listen-spoken-tip = 本を読み上げます：録音されたナレーションがあればそれを、なければ音声を使います。

reader-lookup-phrases = 成句
reader-lookup-derivatives = 派生語
reader-lookup-origin = 語源
reader-lookup-spoken-part = { $name }：
reader-lookup-spoken-sense = { $number }、{ $text }
reader-lookup-spoken-sense-label = { $number }、{ $label }：{ $text }
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
reader-lookup-spoken-example = 例：{ $example }
reader-lookup-spoken-parent = 項目{ $headword }から：
reader-lookup-spoken-phrase = { $term }：{ $text }
reader-lookup-spoken-section = { $heading }：{ $text }
reader-lookup-saved = 単語帳に保存済み
reader-lookup-save = 単語帳に保存
reader-lookup-unsave-tip = 単語帳から取り除く
reader-lookup-looked-up = 調べた単語{ " " }
reader-lookup-no-entry = { $system ->
    [mac] このMacの辞書には該当する項目がありません。
   *[other] このコンピューターの辞書には該当する項目がありません。
}
reader-lookup-turn-on-more = 辞書 › 設定で、ほかの辞書もオンにしてください。
reader-lookup-settings-path = 設定 › 読書 › 単語の検索
reader-lookup-listen-tip = ここから聴く
reader-menu-highlight = ハイライト
reader-menu-add-note = メモを追加
reader-menu-edit-note = メモを編集
reader-menu-copy = コピー
reader-menu-delete-highlight = ハイライトを削除
reader-menu-spoken = { $target }：「{ $text }」
reader-menu-spoken-long = { $target }、「{ $start }」から「{ $end }」まで
reader-menu-spoken-note = { $menu }、メモ：「{ $note }」
reader-menu-spoken-no-note-first = { $target }、メモなし：「{ $text }」
reader-menu-spoken-long-no-note-first = { $target }、メモなし、「{ $start }」から「{ $end }」まで
reader-menu-target-selection = 選択範囲
reader-menu-target-highlight = ハイライト
reader-menu-target-highlight-colour = { $colour }のハイライト
reader-menu-add-note-colour-spoken = メモを追加、または色を変更
reader-menu-edit-note-colour-spoken = メモを編集、または色を変更
reader-menu-look-up-spoken = 単語「{ $word }」を調べる
reader-menu-no-text = ここにはテキストがありません。Shiftキーと矢印キーでテキストを選択してから、メニューキーを押してください。
reader-note-placeholder = メモを入力
reader-find-placeholder = 本の中を検索
reader-contents-placeholder = 章を検索

reader-highlight-colour = 色
reader-highlight-popover = ハイライト
reader-highlight-popover-spoken = Escキーでページに戻ります。ハイライトはそのまま残ります。
reader-highlight-delete = ハイライトを削除
reader-highlight-copy = コピー
reader-highlight-add-note = メモを追加
reader-highlight-edit-note = メモを編集
reader-highlight-edit-note-tip = メモを編集
reader-note-new-line = { $shortcut }で改行
reader-note-editor-spoken = { $shortcut }で改行します。ハイライトの色はメモの前にあります：{ $back }を2回押してください。
reader-note-cancel = キャンセル
reader-note-save = メモを保存
reader-note-cancel-spoken-tip = メモを元のままにします。新しい色はすでに保存されています。
reader-note-save-spoken-tip = メモを保存します。新しい色はすでに保存されています。
reader-note-saved = メモを保存しました
reader-highlight-saved-no-note = メモなしでハイライトを保存しました
reader-highlight-colour-saved = ハイライトの色を{ $colour }にしました
reader-highlight-made = { $colour }のハイライトを作成しました：「{ $text }」
reader-highlight-made-no-text = { $colour }のハイライトを作成しました
reader-highlight-not-saved = ハイライトは保存されませんでした。{ $reason }
reader-highlight-colour-not-saved = ハイライトの色は保存されませんでした。{ $reason }
reader-highlight-not-deleted = ハイライトは削除されませんでした。{ $reason }
reader-highlight-not-restored = ハイライトは復元されませんでした。{ $reason }
reader-note-not-saved = メモは保存されませんでした。{ $reason }
reader-setting-not-saved = 設定は保存されませんでした。{ $reason }
reader-font-not-removed = フォントは削除されませんでした。{ $reason }
reader-bookmark-not-saved = ブックマークは保存されませんでした。{ $reason }
reader-bookmark-not-removed = ブックマークは取り除かれませんでした。{ $reason }
reader-word-not-saved = 単語は保存されませんでした。{ $reason }
reader-word-not-removed = 単語は取り除かれませんでした。{ $reason }
reader-place-not-saved = 読んだ位置は保存されませんでした。{ $reason }
reader-chapter-not-loaded = 章を読み込めませんでした。{ $reason }
reader-word-not-looked-up = 単語を辞書で調べられませんでした。{ $reason }
reader-search-stopped = 検索が停止しました。{ $reason }
reader-listen-not-started = 再生は開始されませんでした。{ $reason }
reader-listen-not-stopped = 再生は停止されませんでした。{ $reason }
reader-listen-not-moved = 再生は別の位置に移動しませんでした。{ $reason }
reader-listen-voice-not-changed = 音声は変更されませんでした。{ $reason }
reader-listen-not-followed = ページは音声に合わせて進みませんでした。{ $reason }
reader-selection-add-note = メモを追加
reader-selection-private = プライベート読書ではハイライトできません
reader-selection-copy-tip = コピー { $shortcut }
reader-selection-find = 本の中を検索
reader-selection-look-up = 調べる · または単語を長押し
reader-selection-listen = ここから聴く
reader-footnote-go-to-note = 本文の注へ移動
reader-picture-title = 画像
reader-picture-opens = 画像をウィンドウ全体に表示します
reader-picture-back = ページに戻る
reader-picture-back-tip = ページに戻る · Esc
reader-picture-fit = 合わせた表示に戻る · { $shortcut }
reader-picture-keys = Escキーでページに戻ります。{ $larger }で画像を拡大し、矢印キーで動かします。
reader-notes-heading = 注
reader-text-font = フォント
reader-text-spacing = 間隔
reader-text-layout = レイアウト
reader-text-add-font-prompt = 追加
reader-text-remove-font = フォントを削除
reader-text-add-font = フォントを追加…
reader-text-font-missing = 未インストール
reader-text-smaller = 文字を小さく
reader-text-larger = 文字を大きく
reader-text-page-colour = ページの色
reader-text-choice-place-spoken = { $count }件中{ $index }件目
reader-text-page-app-tip = アプリのライトまたはダークの外観に合わせます
reader-text-customize-row = カスタマイズ
reader-text-customize-title = カスタマイズ
reader-text-customize-spoken = カスタマイズ、フォント{ $font }、表示{ $view }
reader-text-customize-tip = フォント、間隔、レイアウトを開きます。
reader-text-page = ページ
reader-text-style = スタイル
reader-text-fonts-note = Atkinsonはロービジョンの人向けに設計されています。Lexendは読みやすさを高めるために設計されています。
reader-text-font-low-vision-spoken = ロービジョン向けの設計、{ $count }件中{ $index }件目
reader-text-font-easier-reading-spoken = 読みやすさを高める設計、{ $count }件中{ $index }件目
reader-text-page-app-spoken = アプリのテーマ（ライトまたはダーク）に合わせる、{ $count }件中{ $index }件目
reader-text-line = 行
reader-text-letters = 文字
reader-text-words = 単語
reader-text-line-spoken = 行間
reader-text-letters-spoken = 文字間隔
reader-text-words-spoken = 単語間隔
reader-text-view = 表示
reader-text-margins = 余白
reader-text-page-turn = ページめくり
reader-text-turn-spoken = ページめくり、{ $turn }
reader-text-row-spoken = { $row }、{ $summary }
reader-text-less-motion-fades = 「動きを減らす」がオンのため、ページはフェードでめくられます。
reader-text-back = テキスト
reader-text-back-spoken = テキストとレイアウトに戻る
reader-text-reset-to-style = { $style }にリセット
reader-text-applies = { $system ->
    [mac] このMacのすべての本に適用されます。
   *[other] このコンピューターのすべての本に適用されます。
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] カスタマイズ：フォント、間隔、レイアウト。このMacのすべての本に適用されます。
   *[other] カスタマイズ：フォント、間隔、レイアウト。このコンピューターのすべての本に適用されます。
}
reader-opening = 本を開いています
reader-file-not-in-library = ライブラリにありません
reader-file-not-in-library-tip = 本をライブラリに追加するまで、何も保存されません
reader-add-menu-heading = 追加先
reader-notice-dismiss = 閉じる

reader-toc-section = セクション{ $number }
