## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
   *[other] { $shown }冊
}

### The selection bar.

many-selected = { $books }を選択中
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = 選択した{ $books }の本の操作
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘キーを押しながらほかの本をクリックしてから、… › 1冊の本に結合…を選択
   *[other] Ctrlキーを押しながらほかの本をクリックしてから、… › 1冊の本に結合…を選択
}
many-bar-edit = 詳細を編集…
many-bar-shelf = 本棚に追加
many-bar-status = ステータス
many-bar-remove = 取り除く…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = クリア
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = 選択を解除しました
many-status-heading = { $books }のステータス
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = { $books }の本のステータスを{ $status }に設定しました
many-no-status = ステータスなし
many-no-status-line = 本はどのステータスのタブにも表示されなくなります。進捗はそのまま残ります。
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = 100%の本は、0%から再読を開始します
many-shelves-heading = { $books }を本棚に追加
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $count }冊中{ $on }冊
many-shelf-add = 追加
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = 本棚の後には、「新規本棚」（新しい本棚の名前を入力するフィールド）と「追加」があります。最後の本棚で下矢印キーを押すと、このフィールドに移動します。
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $count }冊中{ $on }冊。本棚の後には、「新規本棚」（新しい本棚の名前を入力するフィールド）と「追加」があります。最後の本棚で下矢印キーを押すと、このフィールドに移動します。
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = { $books }の本を{ $shelf }に追加しました
many-cancel = キャンセル

### The alert of "Remove…".

many-remove-title = { $books }を{ $library }から取り除きますか？
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = ライブラリ
# A title of a book in the text of the alert.
many-quoted-title = 「{ $title }」
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = お使いの{ $kind }にあるコピーは残ります。
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = 取り除いた後に表示される通知から、数秒間は元に戻せます。その後は元に戻せません。ライブラリの容量を解放すると、本のデータはディスクから削除されます。
many-remove-button = { $books }を取り除く
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
   *[other] { $shown }冊
}を取り除きました。

### The sheet "Edit details of many books".

many-title = { $books }の詳細を編集
# The books after the first covers: "and 7 more".
many-more = ほか{ $count }冊
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }、{ $second }、ほか{ $others ->
   *[other] { $others }人の著者
}
# The status while the app reads the details.
many-reading = 詳細を読み込み中
many-authors = 著者
many-genres = ジャンル
many-tags = タグ
many-series = シリーズ
many-number = シリーズ番号
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = 順に番号を付ける
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = 開始番号
many-publisher = 出版社
many-published = 出版日
many-language = 言語
many-section = 3Dライブラリのセクション
# The modes of a list field.
many-mode-replace = 置き換える
many-mode-add = 追加
many-mode-remove = 取り除く
# The placeholders of the fields.
many-mixed = 複数の値
many-add-author = 著者を追加
many-add-genre = ジャンルを追加
many-add-tag = タグを追加
many-not-set = 未設定
many-automatic = 自動
# The second line of Automatic in the section menu.
many-automatic-line = ジャンルとタグから
# The line under a changed field: "Was Mixed values · Undo".
many-was = 変更前
many-undo = 元に戻す
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] 各本のほかの著者は残ります。
    [genres] 各本のほかのジャンルは残ります。
   *[tags] 各本のほかのタグは残ります。
}
many-was-remove = この値を持つ本からは取り除かれます。
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from }～{ $last }、ライブラリの順序：{ $order }
many-changes = { $count ->
    [0] 変更はありません。
   *[other] { $count }件の変更があります。
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
   *[other] これらの本のうち{ $count }冊はお使いの{ $kind }にあります。もう一度送信するまで、デバイス上の本の詳細は古いままです。
}
many-save = { $books }を保存
# The status while the app saves.
many-saving = 詳細を保存中
many-nothing-changed = 何も変更されていません。
many-saved = { $count ->
   *[other] { $shown }冊
}を保存しました。

### The alert of Cancel with changes.

many-discard-title = { $count ->
   *[other] { $count }件の変更を破棄しますか？
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields }は{ $number ->
   *[other] 元の値に戻ります。
}
many-keep-editing = 編集を続ける
many-discard = 変更を破棄

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }、複数の値
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = 最初の番号（空欄の場合は1）
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = { $field }の変更を元に戻す
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }、{ $more }
