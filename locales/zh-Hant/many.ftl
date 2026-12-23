## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
   *[other] { $shown } 本書
}

### The selection bar.

many-selected = 已選取 { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = 針對已選取 { $books }的動作
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] 按住 ⌘ 並按一下其他書籍，然後選擇 ⋯ › 合併為一本書⋯
   *[other] 按住 Ctrl 並按一下其他書籍，然後選擇 ⋯ › 合併為一本書⋯
}
many-bar-edit = 編輯詳細資訊⋯
many-bar-shelf = 加入書架
many-bar-status = 狀態
many-bar-remove = 移除⋯
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = 取消選取
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = 已取消選取
many-status-heading = { $books }的狀態
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = 已將 { $books }的狀態設為{ $status }
many-no-status = 無狀態
many-no-status-line = 這些書籍不會再出現在任何狀態標籤頁中。進度會保留。
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = 進度 100% 的書籍會從 0% 開始新一輪閱讀
many-shelves-heading = 將 { $books }加入書架
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $count } 本中的 { $on } 本
many-shelf-add = 加入
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = 書架之後是新書架、用於輸入新書架名稱的欄位，然後是加入按鈕。在最後一個書架上，下方向鍵可前往該欄位。
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $count } 本中的 { $on } 本。書架之後是新書架、用於輸入新書架名稱的欄位，然後是加入按鈕。在最後一個書架上，下方向鍵可前往該欄位。
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = 已將 { $books }加入 { $shelf }
many-cancel = 取消

### The alert of "Remove…".

many-remove-title = 要從 { $library } 移除 { $books }嗎？
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = 書庫
# A title of a book in the text of the alert.
many-quoted-title = 《{ $title }》
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
many-remove-others = { $named }和其他 { $others ->
   *[other] { $others } 本書
}
many-remove-go = { $subject }會連同檔案一起移除。
many-remove-go-highlights = { $subject }會連同檔案和 { $highlights ->
   *[other] { $highlights } 個螢光標記
}一起移除。
many-remove-go-reviews = { $subject }會連同檔案和{ $reviews ->
   *[other] 你的書評
}一起移除。
many-remove-go-highlights-reviews = { $subject }會連同檔案、{ $highlights ->
   *[other] { $highlights } 個螢光標記
}和{ $reviews ->
   *[other] 你的書評
}一起移除。
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = 你的 { $kind } 上的副本會保留。
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = 移除後出現的提示訊息會在幾秒內提供「還原」。之後你就無法將它們找回。釋放書庫的空間時，它們的資料會從磁碟上移除。
many-remove-button = 移除 { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = 已移除 { $count ->
   *[other] { $shown } 本書
}。

### The sheet "Edit details of many books".

many-title = 編輯 { $books }的詳細資訊
# The books after the first covers: "and 7 more".
many-more = 還有 { $count } 本
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }、{ $second } 和其他 { $others ->
   *[other] { $others } 位作者
}
# The status while the app reads the details.
many-reading = 正在讀取詳細資訊
many-authors = 作者
many-genres = 類型
many-tags = 標籤
many-series = 系列
many-number = 系列序號
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = 依序編號
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = 起始序號
many-publisher = 出版社
many-published = 出版日期
many-language = 語言
many-section = 3D 書庫中的分區
# The modes of a list field.
many-mode-replace = 取代為
many-mode-add = 加入
many-mode-remove = 移除
# The placeholders of the fields.
many-mixed = 多個值
many-add-author = 加入作者
many-add-genre = 加入類型
many-add-tag = 加入標籤
many-not-set = 未設定
many-automatic = 自動
# The second line of Automatic in the section menu.
many-automatic-line = 依據類型和標籤
# The line under a changed field: "Was Mixed values · Undo".
many-was = 原為
many-undo = 還原
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] 每本書會保留其他作者。
    [genres] 每本書會保留其他類型。
   *[tags] 每本書會保留其他標籤。
}
many-was-remove = 含有此項的每本書都會移除它。
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } 到 { $last }，依書庫的順序：{ $order }
many-changes = { $count ->
    [0] 沒有變更。
   *[other] { $count } 項變更。
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
   *[other] 這些書籍中有 { $count } 本在你的 { $kind } 上。在你重新傳送之前，裝置上的書籍會保留舊的詳細資訊。
}
many-save = 儲存 { $books }
# The status while the app saves.
many-saving = 正在儲存詳細資訊
many-nothing-changed = 沒有任何變更。
many-saved = 已儲存 { $count ->
   *[other] { $shown } 本書
}。

### The alert of Cancel with changes.

many-discard-title = { $count ->
   *[other] 要捨棄 { $count } 項變更嗎？
}
# The fields in the text of the alert.
many-field-authors = 作者
many-field-series = 系列
many-field-number = 系列序號
many-field-publisher = 出版社
many-field-published = 出版日期
many-field-language = 語言
many-field-genres = 類型
many-field-tags = 標籤
many-field-section = 3D 書庫中的分區
many-fields-others = { $first }、{ $second }和其他 { $others ->
   *[other] { $others } 個欄位
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields }{ $number ->
   *[other] 將恢復原狀。
}
many-keep-editing = 繼續編輯
many-discard = 捨棄變更

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }，多個值
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = 起始序號（留空則為 1）
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = 還原{ $field }的變更
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }，{ $more }
