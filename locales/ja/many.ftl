many-books = { $count ->
   *[other] { $shown }冊
}

many-selected = { $books }を選択中
many-bar-spoken = 選択した{ $books }の本の操作
many-merge-hint = { $system ->
    [mac] ⌘キーを押しながらほかの本をクリックしてから、… › 1冊の本に結合…を選択
   *[other] Ctrlキーを押しながらほかの本をクリックしてから、… › 1冊の本に結合…を選択
}
many-bar-edit = 詳細を編集…
many-bar-shelf = 本棚に追加
many-bar-status = ステータス
many-bar-remove = 取り除く…
many-bar-clear = クリア
many-key-esc = Esc
many-selection-cleared = 選択を解除しました
many-status-heading = { $books }のステータス
many-status-set = { $books }の本のステータスを{ $status }に設定しました
many-no-status = ステータスなし
many-no-status-line = 本はどのステータスのタブにも表示されなくなります。進捗はそのまま残ります。
many-reread-line = 100%の本は、0%から再読を開始します
many-shelves-heading = { $books }を本棚に追加
many-shelf-share = { $count }冊中{ $on }冊
many-shelf-add = 追加
many-shelves-after = 本棚の後には、「新規本棚」（新しい本棚の名前を入力するフィールド）と「追加」があります。最後の本棚で下矢印キーを押すと、このフィールドに移動します。
many-shelf-first-share = { $count }冊中{ $on }冊。本棚の後には、「新規本棚」（新しい本棚の名前を入力するフィールド）と「追加」があります。最後の本棚で下矢印キーを押すと、このフィールドに移動します。
many-shelf-added = { $books }の本を{ $shelf }に追加しました
many-cancel = キャンセル

many-remove-title = { $books }を{ $library }から取り除きますか？
many-the-library = ライブラリ
many-quoted-title = 「{ $title }」
many-remove-others = { $named }、ほか{ $others ->
   *[other] { $others }冊
}
many-remove-go = { $subject }は、ファイルとともに取り除かれます。
many-remove-go-highlights = { $subject }は、ファイルと{ $highlights ->
   *[other] { $highlights }件のハイライト
}とともに取り除かれます。
many-remove-go-reviews = { $subject }は、ファイルと{ $reviews ->
   *[other] レビュー
}とともに取り除かれます。
many-remove-go-highlights-reviews = { $subject }は、ファイル、{ $highlights ->
   *[other] { $highlights }件のハイライト
}、{ $reviews ->
   *[other] レビュー
}とともに取り除かれます。
many-remove-copies-stay = お使いの{ $kind }にあるコピーは残ります。
many-remove-cant-undo = 取り除いた後に表示される通知から、数秒間は元に戻せます。その後は元に戻せません。ライブラリの容量を解放すると、本のデータはディスクから削除されます。
many-remove-button = { $books }を取り除く
many-removed = { $count ->
   *[other] { $shown }冊
}を取り除きました。

many-title = { $books }の詳細を編集
many-more = ほか{ $count }冊
many-authors-others = { $first }、{ $second }、ほか{ $others ->
   *[other] { $others }人の著者
}
many-reading = 詳細を読み込み中
many-authors = 著者
many-genres = ジャンル
many-tags = タグ
many-series = シリーズ
many-number = シリーズ番号
many-number-in-order = 順に番号を付ける
many-number-from = 開始番号
many-publisher = 出版社
many-published = 出版日
many-language = 言語
many-section = 3Dライブラリのセクション
many-mode-replace = 置き換える
many-mode-add = 追加
many-mode-remove = 取り除く
many-mixed = 複数の値
many-add-author = 著者を追加
many-add-genre = ジャンルを追加
many-add-tag = タグを追加
many-not-set = 未設定
many-automatic = 自動
many-automatic-line = ジャンルとタグから
many-was = 変更前
many-undo = 元に戻す
many-was-add = { $field ->
    [authors] 各本のほかの著者は残ります。
    [genres] 各本のほかのジャンルは残ります。
   *[tags] 各本のほかのタグは残ります。
}
many-was-remove = この値を持つ本からは取り除かれます。
many-was-number = { $from }～{ $last }、ライブラリの順序：{ $order }
many-changes = { $count ->
    [0] 変更はありません。
   *[other] { $count }件の変更があります。
}
many-on-device = { $count ->
   *[other] これらの本のうち{ $count }冊はお使いの{ $kind }にあります。もう一度送信するまで、デバイス上の本の詳細は古いままです。
}
many-save = { $books }を保存
many-saving = 詳細を保存中
many-nothing-changed = 何も変更されていません。
many-saved = { $count ->
   *[other] { $shown }冊
}を保存しました。

many-discard-title = { $count ->
   *[other] { $count }件の変更を破棄しますか？
}
many-field-authors = 著者
many-field-series = シリーズ
many-field-number = シリーズ番号
many-field-publisher = 出版社
many-field-published = 出版日
many-field-language = 言語
many-field-genres = ジャンル
many-field-tags = タグ
many-field-section = 3Dライブラリのセクション
many-fields-others = { $first }、{ $second }、ほか{ $others ->
   *[other] { $others }個のフィールド
}
many-discard-text = { $fields }は{ $number ->
   *[other] 元の値に戻ります。
}
many-keep-editing = 編集を続ける
many-discard = 変更を破棄

many-field-mixed-spoken = { $label }、複数の値
many-from-spoken = 最初の番号（空欄の場合は1）
many-undo-spoken = { $field }の変更を元に戻す
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }、{ $more }
many-status-not-saved = 本のステータスは保存されませんでした。{ $reason }
many-shelf-on-not-saved = 本は{ $shelf }に追加されませんでした。{ $reason }
many-shelf-off-not-saved = 本は{ $shelf }から取り除かれませんでした。{ $reason }
many-details-not-loaded = 選択した本の詳細を読み込めませんでした。{ $reason }
many-not-removed = 本は取り除かれませんでした。{ $reason }
