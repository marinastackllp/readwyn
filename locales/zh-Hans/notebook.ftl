## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = 纯文本
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - 高亮.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = 无标题
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = ，出自《{ $title }》

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = 笔记本
# The tabs of the head.
notebook-tab-highlights = 高亮
notebook-tab-words = 我的生词
# The placeholders of the search fields.
notebook-search-highlights = 搜索高亮和笔记
notebook-search-words = 搜索我的生词
notebook-export = 导出
notebook-exported = 已导出。
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = 已导出“{ $file }”。
notebook-show-in-folder = { $system ->
    [mac] 在访达中显示
    [windows] 在文件资源管理器中显示
   *[other] 在文件夹中显示
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = 已将“{ $file }”保存到 { $folder }。
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = 正在 { $folder } 中打开文件选择器…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = 文件未保存。请选择其他文件夹，然后重试。
notebook-copy-all-highlights = 全部复制
notebook-open-book = 打开图书
# The status while the app opens the book.
notebook-opening-book = 正在打开图书
notebook-not-offline = 这本书不可离线使用。它的书库恢复连接后即可打开。

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
   *[other] { $highlights } 条高亮
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights } 条高亮
} · { $notes ->
   *[other] { $notes } 条笔记
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = 全部 { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
notebook-from-a-kobo = Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] 这些高亮来自 { $from }。这台 Mac 上的副本是另一个版本，没有这些高亮的文字，因此它们没有页码，也没有上下文。它们会保留在笔记本中和设备上。
   *[other] 这些高亮来自 { $from }。这台电脑上的副本是另一个版本，没有这些高亮的文字，因此它们没有页码，也没有上下文。它们会保留在笔记本中和设备上。
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = 这些高亮来自 Tolino。notes.txt 文件没有提供它们在书中的位置，而且它们的标记文本在书中并非恰好出现一次，因此它们没有页码，也没有上下文。它们仍保留在笔记本中。
# The count of the results of a search.
notebook-matches = { $count ->
   *[other] { $count } 个匹配项
}
notebook-no-hits = 没有包含“{ $query }”的高亮或笔记。
notebook-no-highlights-yet = 还没有高亮。请在阅读器中高亮文字，或同步设备。
notebook-loading = 正在加载…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour }高亮
notebook-highlight-spoken-page = { $colour }高亮，{ $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }。笔记：{ $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = 第 { $page } 页
notebook-page-estimated-spoken = 大约第 { $page } 页
notebook-percent-spoken = 大约在 { $percent }% 处
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上方向键和下方向键可在高亮之间移动，按 Return 键可转到它的操作。
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }：“{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
   *[other] 导出 { $count } 条高亮
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = 颜色：{ $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = 颜色
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight }按 Shift+Tab 可转到“在笔记本中打开”、“导出”和“全部复制”。

### My Words.

# The count of words of a book.
notebook-words = { $count ->
   *[other] { $count } 个词
}
# The line of "All books".
notebook-all-words = { $count ->
   *[other] { $count } 个词
} · 所有书库
notebook-all-books = 所有图书
notebook-words-loading = 正在加载…
notebook-no-words-yet = 还没有词
notebook-no-words-help = 在阅读器中按住一个词即可查询，然后将它保存到我的生词。
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = 在阅读器中按住一个词即可查询，然后将它保存到我的生词。在 Kobo 或 Kindle 上保存的词会随同步传入：请在同步页面上审阅“设备 → { -brand-name }”。
notebook-go-to-sync = 前往同步
notebook-no-words-hold = 没有包含“{ $query }”的词。
notebook-words-order = 最新的在前 · 点击一个词以查看完整条目
notebook-copy-all-words = 全部复制
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = 出自《{ $title }》
notebook-no-entry = { $system ->
    [mac] 这台 Mac 上的词典中没有条目。
   *[other] 这台电脑上的词典中没有条目。
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = 没有可用的词典。请在设置 › 阅读 › 查询中下载词典。
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] 移除
    [1] 移除
   *[other] 移除 { $count } 个词
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] 移除 { $word }
    [1] 移除 { $word }
   *[other] 移除 { $count } 个词（{ $word }）
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = 按 Tab 键可转到“{ $remove }”。
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
   *[other] 已从我的生词中移除 { $count } 个词（{ $word }）。
}
