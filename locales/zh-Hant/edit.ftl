## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = 編輯詳細資訊
edit-fetch-metadata = 取得詳細資訊
# The status while the app fetches.
edit-fetching-metadata = 正在取得詳細資訊
edit-cancel = 取消
# The status while the app saves.
edit-saving = 正在儲存詳細資訊

### The labels and the placeholders of the fields.

edit-label-title = 書名
edit-authors = 作者
edit-genres = 類型
edit-tags = 標籤
edit-label-series = 系列
edit-label-number = 系列序號
edit-label-publisher = 出版社
edit-label-published = 出版日期
edit-label-language = 語言
edit-label-pages = 頁數
edit-label-voice = 語音
edit-label-section = 3D 書庫中的分區
edit-label-description = 簡介
edit-identifiers = 識別碼
edit-identifiers-none = 無識別碼
edit-add-identifier = 加入識別碼
edit-placeholder-title = 書名
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = 未設定
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = 先計算字數
edit-placeholder-description = 沒有簡介
edit-placeholder-author = 加入作者
edit-placeholder-genre = 加入類型
edit-placeholder-tag = 加入標籤
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = 按 Return 鍵會加入名稱。按 Tab 鍵也會加入，並前往下一個欄位。
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = 移除 { $name }
edit-not-set = 未設定
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = 自動
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = 自動（{ $section }）
# The second line of Automatic in the section menu.
edit-automatic-line = 依據類型和標籤
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } 頁（依據字數）
# The note under the page count.
edit-note-word-count = 依據字數

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = 更多詳細資訊
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = 更多詳細資訊 · { $count ->
   *[other] { $count } 項變更
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = 更多詳細資訊，{ $count ->
   *[other] { $count } 項變更
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = 原為
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = 已加入 { $names }
edit-undo = 還原

### The voice.

edit-voice-note = 朗讀這本書和查詢過的字詞。
edit-system-voice = 系統語音
# A voice with its region: "English (Australia)".
edit-voice-name = { $language }（{ $region }）
# The regions of the voices.
edit-region-au = 澳洲
edit-region-gb = 英國
edit-region-us = 美國
edit-region-ca = 加拿大
edit-region-in = 印度
edit-region-ie = 愛爾蘭
edit-region-nz = 紐西蘭
edit-region-za = 南非
edit-region-fr = 法國
edit-region-be = 比利時
edit-region-ch = 瑞士
edit-region-es = 西班牙
edit-region-mx = 墨西哥
edit-region-br = 巴西
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = 自動 · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = 依據故事背景
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = 依據拼字
edit-voice-from-isbn = 依據 ISBN
edit-voice-from-publisher = 依據出版社
edit-voice-from-language-tag = 依據語言標籤
edit-voice-from-settings = 自動 · 依據設定
edit-voice-automatic-none = { $system ->
    [mac] 自動 · 這台 Mac 上還沒有{ $language }語音
   *[other] 自動 · 這台電腦上還沒有{ $language }語音
}
edit-voice-chosen = 由你選擇
edit-voice-chosen-lookup = 由你選擇 · 僅用於查詢過的字詞
# The items of the Voice menu.
edit-voice-automatic = 自動 · { $voice }
edit-voice-line-settings = 設定中的{ $language }語音
edit-voice-line-accent = 最接近這本書的口音
edit-voice-line-none = { $system ->
    [mac] 這台 Mac 上還沒有{ $language }語音
   *[other] 這台電腦上還沒有{ $language }語音
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = 僅用於查詢過的字詞 · { $accent }

### The cover and the spine.

edit-change-cover = 變更封面
edit-choose-image = 選擇影像⋯
# The button of the file dialog.
edit-choose-prompt = 選擇
edit-paste-image = 貼上影像
edit-clipboard-no-image = 剪貼簿中沒有影像。
edit-cover-from-file = 使用書籍檔案中的封面
edit-fetch-cover = 取得封面
edit-cover-from-open-library = 從 Open Library
edit-cover-from-google = 從 Google Books
# The status while the app fetches a cover.
edit-fetching-cover = 正在取得封面
edit-remove-cover = 移除封面
edit-no-cover = 沒有封面
edit-new-cover = 新封面
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = 新封面 · { $source }
edit-spine = 書脊
edit-change-spine = 變更書脊
edit-spine-from-file = 使用書籍檔案中的書脊
edit-remove-spine = 移除書脊
edit-no-spine = 沒有書脊影像
edit-new-spine = 新書脊
edit-spine-chosen = 選擇的影像
edit-spine-book-file = 來自書籍檔案
edit-spine-from-cover = 由封面製成

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = { $sources } 沒有新的資料。
edit-fetch-nothing-new-line = 各欄位保留原本的值。
edit-fetched = 已從 { $sources } 取得。{ $count ->
   *[other] 已變更 { $count } 個欄位
}。
edit-fetched-line = 請檢查這些欄位，還原你不要的變更，然後儲存。取得中繼資料絕不會變更標籤。

### The foot of the sheet.

edit-summary = { $count ->
    [0] 沒有變更
   *[other] { $count } 項變更
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
   *[other] { $count } 項變更
} · 在你再次傳送這本書之前，你的 { $kind } 會保留舊的詳細資訊
edit-save = { $count ->
    [0] 儲存
   *[other] 儲存 { $count } 項變更
}
edit-changes = { $count ->
    [0] 沒有變更。
   *[other] { $count } 項變更。
}
edit-device-keeps = 在你再次傳送這本書之前，你的 { $kind } 會保留舊的詳細資訊。
edit-saved = { $count ->
    [0] 沒有任何變更。
   *[other] 已儲存 { $count } 項變更。
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
   *[other] 要捨棄 { $count } 項變更嗎？
}
# The fields in the text of the alert.
edit-field-title = 書名
edit-field-authors = 作者
edit-field-series = 系列
edit-field-number = 系列序號
edit-field-publisher = 出版社
edit-field-published = 出版日期
edit-field-language = 語言
edit-field-pages = 頁數
edit-field-voice = 語音
edit-field-genres = 類型
edit-field-tags = 標籤
edit-field-section = 3D 書庫中的分區
edit-field-description = 簡介
edit-field-cover = 封面
edit-field-spine = 書脊
edit-field-isbn = ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = { $scheme } ID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = 識別碼，{ $scheme }
edit-fields-others = { $first }、{ $second }和{ $others ->
   *[other] 其他 { $others } 個欄位
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields }{ $number ->
   *[other] 將恢復原狀。
}
edit-keep-editing = 繼續編輯
edit-discard = 捨棄變更

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label }（{ $note }）
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }：{ $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }，{ $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = 還原{ $field }的變更
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = 原為 { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = 已加入 { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = 已將 { $name } 加入{ $field }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = 已從{ $field }移除 { $name }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title }{ $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] 第 { $index } 位作者，共 { $count } 位
    [genres] 第 { $index } 個類型，共 { $count } 個
   *[tags] 第 { $index } 個標籤，共 { $count } 個
}
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 留空則為 1
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved }系列序號為 { $number }。
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = 編輯 { $title } 的詳細資訊，{ $authors } 著
edit-dialog-spoken-no-author = 編輯 { $title } 的詳細資訊
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = 閱讀器已關閉。編輯詳細資訊會在書籍頁面上方打開。
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = 在欄位中按 Return 鍵會儲存。描述之後的更多詳細資訊按鈕會顯示其他欄位。在儲存按鈕之後，按 Tab 鍵會依序前往取得詳細資訊按鈕和封面。
