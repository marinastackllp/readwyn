## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = 純文字
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - 螢光標記.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = 未命名
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = ，出自《{ $title }》

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = 筆記本
# The tabs of the head.
notebook-tab-highlights = 螢光標記
notebook-tab-words = 我的字詞
# The placeholders of the search fields.
notebook-search-highlights = 搜尋螢光標記和筆記
notebook-search-words = 搜尋我的字詞
notebook-export = 匯出
notebook-exported = 已匯出。
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = 已匯出「{ $file }」。
notebook-show-in-folder = { $system ->
    [mac] 在 Finder 中顯示
    [windows] 在檔案總管中顯示
   *[other] 在資料夾中顯示
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = 已將「{ $file }」儲存到 { $folder }。
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = 正在 { $folder } 中打開檔案選擇器⋯
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = 檔案未儲存。請選擇其他資料夾，然後再試一次。
notebook-copy-all-highlights = 全部拷貝
notebook-open-book = 打開書籍
# The status while the app opens the book.
notebook-opening-book = 正在打開書籍
notebook-not-offline = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
   *[other] { $highlights } 個螢光標記
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights } 個螢光標記
} · { $notes ->
   *[other] { $notes } 則筆記
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = 全部 { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
notebook-from-a-kobo = Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] 這些螢光標記來自 { $from }。這台 Mac 上的副本是另一個版本，沒有這些螢光標記的文字，因此它們沒有頁碼，也沒有前後文。它們會保留在筆記本和該裝置上。
   *[other] 這些螢光標記來自 { $from }。這台電腦上的副本是另一個版本，沒有這些螢光標記的文字，因此它們沒有頁碼，也沒有前後文。它們會保留在筆記本和該裝置上。
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = 這些螢光標記來自 Tolino。notes.txt 檔案沒有提供它們在書中的位置，而它們的標記文字在書中並非剛好出現一次，所以它們沒有頁碼，也沒有上下文。它們會保留在筆記本中。
# The count of the results of a search.
notebook-matches = { $count ->
   *[other] { $count } 個符合項目
}
notebook-no-hits = 沒有螢光標記或筆記包含「{ $query }」。
notebook-no-highlights-yet = 還沒有螢光標記。請在閱讀器中標記文字，或同步裝置。
notebook-loading = 正在載入⋯
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour }螢光標記
notebook-highlight-spoken-page = { $colour }螢光標記，{ $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }。筆記：{ $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = 第 { $page } 頁
notebook-page-estimated-spoken = 大約第 { $page } 頁
notebook-percent-spoken = 大約在 { $percent }% 處
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上下方向鍵可在螢光標記之間移動，Return 可前往它的動作。
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }⋯
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }：「{ $highlight }」
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }⋯
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
   *[other] 匯出 { $count } 個螢光標記
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = 顏色：{ $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = 顏色
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tab 可前往在筆記本中打開、匯出和全部拷貝按鈕。

### My Words.

# The count of words of a book.
notebook-words = { $count ->
   *[other] { $count } 個字詞
}
# The line of "All books".
notebook-all-words = { $count ->
   *[other] { $count } 個字詞
} · 所有書庫
notebook-all-books = 所有書籍
notebook-words-loading = 正在載入⋯
notebook-no-words-yet = 還沒有字詞
notebook-no-words-help = 請在閱讀器中按住字詞來查詢，然後將它儲存到我的字詞。
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = 請在閱讀器中按住字詞來查詢，然後將它儲存到我的字詞。在 Kobo 或 Kindle 上儲存的字詞會透過同步匯入：請在同步頁面上檢閱裝置 → { -brand-name }。
notebook-go-to-sync = 前往同步
notebook-no-words-hold = 沒有字詞包含「{ $query }」。
notebook-words-order = 最新的在前 · 按一下字詞以查看完整項目
notebook-copy-all-words = 全部拷貝
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = 出自《{ $title }》
notebook-no-entry = { $system ->
    [mac] 這台 Mac 上的辭典中沒有此項目。
   *[other] 這台電腦上的辭典中沒有此項目。
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = 沒有已就緒的辭典。請在設定 › 閱讀 › 查詢中下載辭典。
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] 移除
    [1] 移除
   *[other] 移除 { $count } 個字詞
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] 移除 { $word }
    [1] 移除 { $word }
   *[other] 移除 { $count } 個字詞：{ $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab 可前往{ $remove }按鈕。
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
   *[other] 已從我的字詞中移除 { $count } 個字詞：{ $word }。
}
