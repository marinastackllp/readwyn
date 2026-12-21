## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = プレーンテキスト
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - ハイライト.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = 無題
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = （「{ $title }」より）

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = ノート
# The tabs of the head.
notebook-tab-highlights = ハイライト
notebook-tab-words = 単語帳
# The placeholders of the search fields.
notebook-search-highlights = ハイライトとメモを検索
notebook-search-words = 単語帳を検索
notebook-export = エクスポート
notebook-exported = エクスポートしました。
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = 「{ $file }」をエクスポートしました。
notebook-show-in-folder = { $system ->
    [mac] Finderで表示
    [windows] エクスプローラーで表示
   *[other] フォルダーで表示
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = 「{ $file }」を{ $folder }に保存しました。
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = { $folder }でファイル選択ダイアログを開いています…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = ファイルは保存されませんでした。別のフォルダーを選択してから、もう一度お試しください。
notebook-copy-all-highlights = すべてコピー
notebook-open-book = 本を開く
# The status while the app opens the book.
notebook-opening-book = 本を開いています
notebook-not-offline = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
   *[other] { $highlights }件のハイライト
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights }件のハイライト
} · { $notes ->
   *[other] { $notes }件のメモ
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = すべて { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
notebook-from-a-kobo = Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] これらのハイライトは{ $from }から取り込まれました。このMacにあるコピーは別の版で、ハイライトのテキストを含まないため、ページも前後の文脈もありません。ハイライトはノートとデバイスに残ります。
   *[other] これらのハイライトは{ $from }から取り込まれました。このコンピューターにあるコピーは別の版で、ハイライトのテキストを含まないため、ページも前後の文脈もありません。ハイライトはノートとデバイスに残ります。
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = これらのハイライトはTolinoから取り込まれました。ファイルnotes.txtには本の中の位置がなく、マークされたテキストも本の中で1か所に特定できないため、ページも前後の文脈もありません。ハイライトはノートに残ります。
# The count of the results of a search.
notebook-matches = { $count ->
   *[other] { $count }件一致
}
notebook-no-hits = 「{ $query }」を含むハイライトやメモはありません。
notebook-no-highlights-yet = ハイライトはまだありません。リーダーでハイライトするか、デバイスを同期してください。
notebook-loading = 読み込み中…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour }のハイライト
notebook-highlight-spoken-page = { $colour }のハイライト、{ $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }。メモ：{ $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = { $page }ページ
notebook-page-estimated-spoken = 約{ $page }ページ
notebook-percent-spoken = 約{ $percent }%の位置
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上下の矢印キーでハイライトからハイライトへ移動し、Returnキーでそのハイライトの操作に移動します。
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }：「{ $highlight }」
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
   *[other] { $count }件のハイライトをエクスポート
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = 色：{ $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = 色
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tabキーで「ノートで開く」、「エクスポート」、「すべてコピー」に移動します。

### My Words.

# The count of words of a book.
notebook-words = { $count ->
   *[other] { $count }語
}
# The line of "All books".
notebook-all-words = { $count ->
   *[other] { $count }語
} · すべてのライブラリ
notebook-all-books = すべての本
notebook-words-loading = 読み込み中…
notebook-no-words-yet = 単語はまだありません
notebook-no-words-help = リーダーで単語を長押しして調べてから、単語帳に保存してください。
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = リーダーで単語を長押しして調べてから、単語帳に保存してください。KoboやKindleで保存した単語は同期で取り込まれます：「同期」ページでデバイス → { -brand-name }を確認してください。
notebook-go-to-sync = 同期へ移動
notebook-no-words-hold = 「{ $query }」を含む単語はありません。
notebook-words-order = 新しい順 · 単語をクリックすると項目全体を表示します
notebook-copy-all-words = すべてコピー
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = 「{ $title }」より
notebook-no-entry = { $system ->
    [mac] このMacの辞書には該当する項目がありません。
   *[other] このコンピューターの辞書には該当する項目がありません。
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = 準備できている辞書がありません。設定 › 読書 › 単語の検索でダウンロードしてください。
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] 取り除く
    [1] 取り除く
   *[other] { $count }語を取り除く
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] 取り除く：{ $word }
    [1] 取り除く：{ $word }
   *[other] { $count }語を取り除く：{ $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tabキーで「{ $remove }」に移動します。
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [1] 単語帳から{ $word }を取り除きました。
   *[other] 単語帳から{ $word }を取り除きました（{ $count }語）。
}
