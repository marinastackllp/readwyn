edit-title = 詳細を編集
edit-fetch-metadata = 詳細を取得
edit-fetching-metadata = 詳細を取得中
edit-cancel = キャンセル
edit-saving = 詳細を保存中

edit-label-title = タイトル
edit-authors = 著者
edit-genres = ジャンル
edit-tags = タグ
edit-label-series = シリーズ
edit-label-number = シリーズ番号
edit-label-publisher = 出版社
edit-label-published = 出版日
edit-label-language = 言語
edit-label-pages = ページ数
edit-label-voice = 音声
edit-label-section = 3Dライブラリのセクション
edit-label-description = 説明
edit-identifiers = 識別子
edit-identifiers-none = 識別子はありません
edit-add-identifier = 識別子を追加
edit-placeholder-title = タイトル
edit-placeholder-none = 未設定
edit-placeholder-count-words = 先に語数をカウント
edit-placeholder-description = 説明なし
edit-placeholder-author = 著者を追加
edit-placeholder-genre = ジャンルを追加
edit-placeholder-tag = タグを追加
edit-add-name-hint = Returnキーで名前を追加します。Tabキーでも追加して、次へ移動します。
edit-remove-name = { $name }を取り除く
edit-not-set = 未設定
edit-automatic = 自動
edit-section-automatic = 自動（{ $section }）
edit-automatic-line = ジャンルとタグから
edit-pages-from-word-count = { $pages }（語数から算出）
edit-note-word-count = 語数から算出

edit-more-details = その他の詳細
edit-more-details-changes = その他の詳細 · { $count ->
   *[other] { $count }件の変更
}
edit-more-details-changes-spoken = その他の詳細、{ $count ->
   *[other] { $count }件の変更
}

edit-was = 変更前
edit-added = 追加：{ $names }
edit-undo = 元に戻す

edit-voice-note = 本と調べた単語を読み上げます。
edit-system-voice = システムの音声
edit-voice-name = { $language }（{ $region }）
edit-region-au = オーストラリア
edit-region-gb = イギリス
edit-region-us = アメリカ
edit-region-ca = カナダ
edit-region-in = インド
edit-region-ie = アイルランド
edit-region-nz = ニュージーランド
edit-region-za = 南アフリカ
edit-region-fr = フランス
edit-region-be = ベルギー
edit-region-ch = スイス
edit-region-es = スペイン
edit-region-mx = メキシコ
edit-region-br = ブラジル
edit-voice-automatic-from = 自動 · { $source }
edit-voice-from-setting = 物語の舞台から
edit-voice-from-spelling = つづりから
edit-voice-from-isbn = ISBNから
edit-voice-from-publisher = 出版社から
edit-voice-from-language-tag = 言語タグから
edit-voice-from-settings = 自動 · 設定から
edit-voice-automatic-none = { $system ->
    [mac] 自動 · このMacには{ $language }の音声がまだありません
   *[other] 自動 · このコンピューターには{ $language }の音声がまだありません
}
edit-voice-chosen = 自分で選択
edit-voice-chosen-lookup = 自分で選択 · 調べた単語のみ
edit-voice-automatic = 自動 · { $voice }
edit-voice-line-settings = 設定の{ $language }の音声
edit-voice-line-accent = 本に最も近いアクセント
edit-voice-line-none = { $system ->
    [mac] このMacには{ $language }の音声がまだありません
   *[other] このコンピューターには{ $language }の音声がまだありません
}
edit-voice-system-line = 調べた単語のみ · { $accent }

edit-change-cover = 表紙を変更
edit-choose-image = 画像を選択…
edit-choose-prompt = 選択
edit-paste-image = 画像をペースト
edit-clipboard-no-image = クリップボードに画像がありません。
edit-cover-from-file = 本のファイルの表紙を使用
edit-fetch-cover = 表紙を取得
edit-cover-from-open-library = Open Libraryから
edit-cover-from-google = Google Booksから
edit-fetching-cover = 表紙を取得中
edit-remove-cover = 表紙を取り除く
edit-no-cover = 表紙なし
edit-new-cover = 新しい表紙
edit-new-cover-from = 新しい表紙 · { $source }
edit-spine = 背表紙
edit-change-spine = 背表紙を変更
edit-spine-from-file = 本のファイルの背表紙を使用
edit-remove-spine = 背表紙を取り除く
edit-no-spine = 背表紙の画像なし
edit-new-spine = 新しい背表紙
edit-spine-chosen = 選択した画像
edit-spine-book-file = 本のファイルから
edit-spine-from-cover = 表紙から作成

edit-fetch-nothing-new = { $sources }から新しい情報はありませんでした。
edit-fetch-nothing-new-line = フィールドの値は変わりません。
edit-fetched = { $sources }から取得しました。{ $count ->
   *[other] { $count }個のフィールドが変わりました
}。
edit-fetched-line = 内容を確認し、不要な変更を元に戻してから保存してください。取得でタグが変わることはありません。

edit-summary = { $count ->
    [0] 変更なし
   *[other] { $count }件の変更
}
edit-summary-device = { $count ->
   *[other] { $count }件の変更
} · お使いの{ $kind }には、本をもう一度送信するまで古い詳細が残ります
edit-save = { $count ->
    [0] 保存
   *[other] { $count }件の変更を保存
}
edit-changes = { $count ->
    [0] 変更はありません。
   *[other] { $count }件の変更があります。
}
edit-device-keeps = お使いの{ $kind }には、本をもう一度送信するまで古い詳細が残ります。
edit-saved = { $count ->
    [0] 何も変更されませんでした。
   *[other] { $count }件の変更を保存しました。
}

edit-discard-title = { $count ->
   *[other] { $count }件の変更を破棄しますか？
}
edit-field-title = タイトル
edit-field-authors = 著者
edit-field-series = シリーズ
edit-field-number = シリーズ番号
edit-field-publisher = 出版社
edit-field-published = 出版日
edit-field-language = 言語
edit-field-pages = ページ数
edit-field-voice = 音声
edit-field-genres = ジャンル
edit-field-tags = タグ
edit-field-section = 3Dライブラリのセクション
edit-field-description = 説明
edit-field-cover = 表紙
edit-field-spine = 背表紙
edit-field-isbn = ISBN
edit-field-identifier = { $scheme }のID
edit-identifier-spoken = 識別子、{ $scheme }
edit-fields-others = { $first }、{ $second }、{ $others ->
   *[other] ほか{ $others }個のフィールド
}
edit-discard-text = { $fields }{ $number ->
   *[other] は元の値に戻ります。
}
edit-keep-editing = 編集を続ける
edit-discard = 変更を破棄

edit-label-with-note = { $label }（{ $note }）
edit-choice-spoken = { $label }：{ $value }
edit-voice-spoken = { $voice }、{ $note }
edit-undo-spoken = { $field }の変更を元に戻す
edit-was-spoken = 変更前：{ $old }
edit-added-spoken = 追加：{ $names }
edit-name-added-spoken = { $field }に{ $name }を追加しました
edit-name-removed-spoken = { $field }から{ $name }を取り除きました
edit-fetched-spoken = { $title }{ $line }
edit-name-place-spoken = { $kind ->
    [authors] 著者、{ $count }人中{ $index }人目
    [genres] ジャンル、{ $count }個中{ $index }個目
   *[tags] タグ、{ $count }個中{ $index }個目
}
edit-note-number-default = 空欄の場合は1
edit-saved-with-number = { $saved }シリーズ番号は{ $number }です。
edit-dialog-spoken = 詳細を編集、{ $title }、{ $authors }著
edit-dialog-spoken-no-author = 詳細を編集、{ $title }
edit-reader-closed-spoken = リーダーを閉じました。本のページの上に「詳細を編集」が開きます。
edit-dialog-keys = フィールドでReturnキーを押すと保存します。説明の後にある「その他の詳細」で、ほかのフィールドを表示します。「保存」の後は、Tabキーで「詳細を取得」と表紙へ移動します。
edit-not-saved = 詳細は保存されませんでした。{ $reason }
edit-cover-not-loaded = 表紙を読み込めませんでした。{ $reason }
edit-spine-not-loaded = 背表紙を読み込めませんでした。{ $reason }
