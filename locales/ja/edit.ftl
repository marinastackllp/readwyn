## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = 詳細を編集
edit-fetch-metadata = 詳細を取得
# The status while the app fetches.
edit-fetching-metadata = 詳細を取得中
edit-cancel = キャンセル
# The status while the app saves.
edit-saving = 詳細を保存中

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = 未設定
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = 先に語数をカウント
edit-placeholder-description = 説明なし
edit-placeholder-author = 著者を追加
edit-placeholder-genre = ジャンルを追加
edit-placeholder-tag = タグを追加
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Returnキーで名前を追加します。Tabキーでも追加して、次へ移動します。
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = { $name }を取り除く
edit-not-set = 未設定
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = 自動
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = 自動（{ $section }）
# The second line of Automatic in the section menu.
edit-automatic-line = ジャンルとタグから
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages }（語数から算出）
# The note under the page count.
edit-note-word-count = 語数から算出

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = その他の詳細
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = その他の詳細 · { $count ->
   *[other] { $count }件の変更
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = その他の詳細、{ $count ->
   *[other] { $count }件の変更
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = 変更前
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = 追加：{ $names }
edit-undo = 元に戻す

### The voice.

edit-voice-note = 本と調べた単語を読み上げます。
edit-system-voice = システムの音声
# A voice with its region: "English (Australia)".
edit-voice-name = { $language }（{ $region }）
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = 自動 · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = 物語の舞台から
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = 自動 · { $voice }
edit-voice-line-settings = 設定の{ $language }の音声
edit-voice-line-accent = 本に最も近いアクセント
edit-voice-line-none = { $system ->
    [mac] このMacには{ $language }の音声がまだありません
   *[other] このコンピューターには{ $language }の音声がまだありません
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = 調べた単語のみ · { $accent }

### The cover and the spine.

edit-change-cover = 表紙を変更
edit-choose-image = 画像を選択…
# The button of the file dialog.
edit-choose-prompt = 選択
edit-paste-image = 画像をペースト
edit-clipboard-no-image = クリップボードに画像がありません。
edit-cover-from-file = 本のファイルの表紙を使用
edit-fetch-cover = 表紙を取得
edit-cover-from-open-library = Open Libraryから
edit-cover-from-google = Google Booksから
# The status while the app fetches a cover.
edit-fetching-cover = 表紙を取得中
edit-remove-cover = 表紙を取り除く
edit-no-cover = 表紙なし
edit-new-cover = 新しい表紙
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = { $sources }から新しい情報はありませんでした。
edit-fetch-nothing-new-line = フィールドの値は変わりません。
edit-fetched = { $sources }から取得しました。{ $count ->
   *[other] { $count }個のフィールドが変わりました
}。
edit-fetched-line = 内容を確認し、不要な変更を元に戻してから保存してください。取得でタグが変わることはありません。

### The foot of the sheet.

edit-summary = { $count ->
    [0] 変更なし
   *[other] { $count }件の変更
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
   *[other] { $count }件の変更を破棄しますか？
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = { $scheme }のID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = 識別子、{ $scheme }
edit-fields-others = { $first }、{ $second }、{ $others ->
   *[other] ほか{ $others }個のフィールド
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields }{ $number ->
   *[other] は元の値に戻ります。
}
edit-keep-editing = 編集を続ける
edit-discard = 変更を破棄

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label }（{ $note }）
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }：{ $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }、{ $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = { $field }の変更を元に戻す
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = 変更前：{ $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = 追加：{ $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = { $field }に{ $name }を追加しました
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $field }から{ $name }を取り除きました
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title }{ $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] 著者、{ $count }人中{ $index }人目
    [genres] ジャンル、{ $count }個中{ $index }個目
   *[tags] タグ、{ $count }個中{ $index }個目
}
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 空欄の場合は1
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved }シリーズ番号は{ $number }です。
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = 詳細を編集、{ $title }、{ $authors }著
edit-dialog-spoken-no-author = 詳細を編集、{ $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = リーダーを閉じました。本のページの上に「詳細を編集」が開きます。
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = フィールドでReturnキーを押すと保存します。説明の後にある「その他の詳細」で、ほかのフィールドを表示します。「保存」の後は、Tabキーで「詳細を取得」と表紙へ移動します。
