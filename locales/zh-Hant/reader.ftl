## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = 沒有描述的影像

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = 頁面
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = 捲動檢視

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = 書中的閱讀位置

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = 第 { $page } 頁，共 { $total } 頁
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = 第 { $page } 頁，共 ⋯ 頁
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }，{ $percent }
reader-spoken-page-of = 第 { $page } 頁，共 { $total } 頁
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = 第 { $page } 頁
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = 第 { $first } 頁到第 { $last } 頁，共 { $total } 頁
reader-spoken-pages-counting = 第 { $first } 頁到第 { $last } 頁
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }：{ $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }：{ $place }。正在重新計算此檢視的頁數。
reader-pages-view = 分頁檢視
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }。此行位於第 { $page } 頁。
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = 此頁沒有文字
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
   *[other] 此頁有 { $count } 張影像，沒有文字
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
   *[other] { $count } 本書
}
# The button of the bar of the file.
reader-add-to-library = 加入 { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = 不會儲存你的閱讀位置
reader-file-place-not-saved-until-add = 加入這本書之前，不會儲存你的閱讀位置
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = 加入這本書以保留螢光標記
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = 將這本書加入書庫以保留書籤
# The empty list of bookmarks.
reader-file-no-bookmarks = 將這本書加入書庫以保留書籤。
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = 已從 { $library } 打開。
reader-opened-from-named = 已從你的 { $library } 打開。
reader-opened-from = 已從你的 { $library } 書庫打開。
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = 已在你於 { $device } 上的閱讀位置打開。
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [1] { -brand-name } 一次只能打開一本書。另一個檔案沒有打開。請單獨打開它。
   *[other] { -brand-name } 一次只能打開一本書。其他 { $count } 個檔案沒有打開。請分別打開每個檔案。
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
   *[other] 本章還剩 { $shown } 頁
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = 本章最後一頁
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
   *[other] 本書還剩 { $shown } 頁
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = 不會儲存任何內容
reader-private-saved-page = 你儲存的閱讀位置仍在第 { $page } 頁
reader-private-saved-place = 你儲存的閱讀位置維持不變
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = 返回 { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = 第 { $page } 頁
reader-bookmark-page-here = 第 { $page } 頁 · 此頁
reader-bookmark-here = 此頁
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = 私密閱讀時沒有書籤
reader-bookmark-tip-remove = 移除書籤 · { $shortcut }
reader-bookmark-tip-add = 加入書籤 · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = 全螢幕
reader-full-screen-tip = 全螢幕 · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = 結束全螢幕
reader-full-screen-exit-tip = 結束全螢幕 · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = 全螢幕。工具列和頁尾已隱藏。{ $shortcut } 可結束全螢幕。
# What a screen reader hears when full screen ends.
reader-full-screen-left = 已結束全螢幕。
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = 為第 { $page } 頁加上書籤
# The line of the empty list.
reader-bookmarks-empty-private = 私密閱讀不會儲存書籤。
reader-bookmarks-empty-place = 按 { $shortcut } 為此位置加上書籤。
reader-bookmarks-empty-page = 按 { $shortcut } 為此頁加上書籤。

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · 你在這裡
reader-contents-here = 你在這裡

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = 沒有符合項目
reader-find-position = { $current } / { $count }
reader-find-matches = { $count ->
   *[other] { $shown } 個符合項目
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
   *[other] { $shown } 個符合項目 · 不分大小寫，也比對字詞的一部分
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = 第 { $page } 頁

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = 下載 { $name }
reader-lookup-stop = 停止
reader-lookup-try-again = 重試
# The titles of the popover.
reader-lookup-not-ready = 還沒有可用的辭典
reader-lookup-downloading = 正在下載 { $name }
reader-lookup-ready = { $name } 已可使用
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = 停止下載 { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = 正在準備 { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows 沒有內建辭典。
   *[other] Linux 沒有內建辭典。
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows 沒有內建辭典。{ $offer }
   *[other] Linux 沒有內建辭典。{ $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } 可離線使用。
reader-lookup-offer-language = { $name } 可離線使用，語言為 { $language }。
reader-lookup-offer-size = { $name } 可離線使用：只需下載一次，約 { $size }。
reader-lookup-offer-language-size = { $name } 可離線使用，語言為 { $language }：只需下載一次，約 { $size }。
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = 正在朗讀，{ $voice }
reader-lookup-speaking = 正在朗讀

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = 註釋 { $label }
reader-footnote-title = 註釋
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } 無法離線使用。它的書庫恢復連線後，即可打開這本書。
reader-open-away-no-title = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }，已選取
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = 已到書的結尾
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = 已到書的開頭
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = 第 { $row } 列，第 { $column } 欄
reader-caret-cell-header = 第 { $row } 列，第 { $column } 欄，{ $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour }螢光標記
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }。{ $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = 查詢「{ $text }」
reader-find-label = 在書中尋找「{ $text }」

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = 標準
reader-spacing-custom = 自訂
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = 無法加入「{ $name }」。{ $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = 私密閱讀 · 不會儲存任何內容
reader-private-spoken = 私密閱讀：不會儲存任何內容
# The back button of a file outside a library, and its tooltip.
reader-back-library = 書庫
reader-back-library-tip = 返回書庫
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = 返回書籍頁面
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = 返回 { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = 關閉這本書，返回你打開它的地方
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = 目錄
reader-find = 尋找
reader-find-tip = 在這本書中尋找 { $shortcut }
reader-text = 文字
reader-text-tip = 文字和版面配置
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = 章節和書籤
reader-text-holds = 大小、頁面顏色、樣式、字體、間距和版面配置
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = 上下方向鍵可逐行閱讀。Page Down 可翻頁。Tab 可前往下一個連結或註釋，Return 可前往它指向的位置。按住 Shift 再按方向鍵可選取文字，{ $word } 可選取一個字詞。{ $start } 可前往書的開頭，{ $end } 可前往書的結尾。{ $page } 可依頁碼前往頁面。{ $menu } 可打開文字的選單。{ $toolbar } 可前往工具列。{ $tab ->
    [highlights] { $highlights } 可打開這本書的螢光標記。按 F1 可再次聽到這些按鍵。
   *[none] 按 F1 可再次聽到這些按鍵。
}
# The turn buttons beside the pages.
reader-previous-page = 上一頁
reader-next-page = 下一頁
# The text of a page that the app still lays out.
reader-loading = 正在載入⋯

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = 關閉
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = 關閉目錄面板
# The tabs of the panel.
reader-contents-tab = 目錄
reader-bookmarks-tab = 書籤
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = 沒有符合此名稱的章節
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
   *[other] { $count } 章，第一個：{ $first }。下方向鍵可前往。
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = 目錄
reader-contents-tabs = 目錄和書籤
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = 目錄和書籤標籤頁位於面板頂端。
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }，第 { $page } 頁
reader-contents-row-page-here = { $title }，第 { $page } 頁，你在這裡
reader-contents-row-here = { $title }，你在這裡
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = { $title } 的各個部分
# The title of the empty list of bookmarks.
reader-bookmarks-none = 還沒有書籤
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = 移除書籤
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }，{ $page }，{ $date }
reader-bookmark-row-spoken-no-page = { $title }，{ $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab 或 { $menu } 可前往移除按鈕。
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }。{ $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = 已移除書籤
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = 移除書籤：{ $title }，{ $page }
reader-bookmark-remove-spoken-no-page = 移除書籤：{ $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = 已加入書籤
reader-bookmark-added-page = 已在第 { $page } 頁加入書籤
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = 已在第 { $page } 頁的開頭加入書籤，位於第 { $page } 頁到第 { $last } 頁的跨頁
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = 還沒有書籤。{ $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = 螢光標記
reader-highlights-tab-tip = 螢光標記 { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = 目錄、書籤和螢光標記
reader-contents-tabs-highlights = 目錄、書籤和螢光標記
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = 目錄、書籤和螢光標記標籤頁位於面板頂端。
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = 這本書的螢光標記
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour }螢光標記，{ $chapter }，第 { $page } 頁：{ $text }
reader-highlight-row-spoken-about = { $colour }螢光標記，{ $chapter }，大約第 { $page } 頁：{ $text }
reader-highlight-row-spoken-no-page = { $colour }螢光標記，{ $chapter }：{ $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }。筆記：{ $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } 筆記：{ $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = 上下方向鍵可在螢光標記之間移動。Return 會在螢光標記所在的頁面上顯示它，並提供它的顏色、筆記，以及拷貝和刪除按鈕。
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = 上下方向鍵可在螢光標記之間移動。Return 會在螢光標記所在的頁面上顯示它。
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = 還沒有螢光標記
reader-highlights-empty-line = 請在頁面上選取文字，然後選擇顏色。
reader-highlights-empty-private = 私密閱讀不會建立螢光標記。
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = 還沒有螢光標記。{ $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = 無法載入螢光標記
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = 無法載入螢光標記。{ $reason }
reader-highlights-try-again = 重試
# The buttons at the foot of the tab Highlights.
reader-highlights-export = 匯出
reader-highlights-open-in-notebook = 在筆記本中打開

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = 上一個符合項目 { $shortcut }
reader-find-next-tip = 下一個符合項目 { $shortcut }
reader-find-done = 完成
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = 返回你剛才閱讀的位置 { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = 返回你剛才閱讀的位置
reader-stay-here = 留在這裡
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = 將此頁設為你的閱讀位置，下次會從這裡打開這本書
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = 你的閱讀位置仍在 { $place }。按 Escape，再按 Tab，即可前往頁尾的返回 { $place } 按鈕和留在這裡按鈕。
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = 你剛才在 { $place }。按 { $shortcut } 即可返回。
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = 你的閱讀位置現在在這裡
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = 第 { $current } 個符合項目，共 { $count } 個：{ $context }
reader-find-spoken-position = 第 { $current } 個符合項目，共 { $count } 個
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個：{ $context }。Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}
reader-find-spoken-position-keys = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個。Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個：{ $context } Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = 前往頁面⋯ { $shortcut } · 依目前文字大小計算的頁數
# The title of the popover for a screen reader.
reader-go-to-page-title = 前往頁面
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = 頁碼
reader-go-to-page-go = 前往

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = 聆聽
reader-listen-tip = 聆聽 · 選取一個字詞，從那裡開始
reader-listen-stop-tip = 停止聆聽
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = 返回朗讀處
reader-listen-back-to-voice-tip = 顯示正在朗讀的句子
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = 從這裡聆聽
reader-listen-here-tip = 從此頁頂端開始聆聽
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = 還沒有{ $language }語音。
reader-listen-close = 關閉
# The buttons of the offer of a voice.
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 語音⋯
reader-listen-offer-later = 現在不要
reader-listen-offer-try-again = 重試
reader-listen-offer-download = 下載
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = 暫停 · 空白鍵
reader-listen-play-tip = 播放 · 空白鍵
# The line of the player bar at the end of the book.
reader-listen-ended = 本書結束
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = 正在以 { $voice } 聆聽。播放器列位於頁面下方：Tab 會在頁碼之後到達它。
reader-listen-started-no-voice = 正在聆聽。播放器列位於頁面下方：Tab 會在頁碼之後到達它。
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = 章節：{ $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = 上一句
reader-listen-next = 下一句
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = 速度
reader-listen-voices = 語音⋯
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = 正在聆聽
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = 正在聆聽，{ $chapter }，{ $left }
reader-listen-player-chapter = 正在聆聽，{ $chapter }
reader-listen-player-left = 正在聆聽，{ $left }
reader-listen-speed-spoken = 速度，{ $speed }
reader-listen-voice-spoken = 語音，{ $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = 語音
reader-listen-voice-menu-book = 你在這裡選擇的語音會成為這本書的語音。
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = 自動選擇了 { $voice }：這本書沒有自己的語音。Return 會將 { $voice } 設為這本書的語音。
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = 朗讀這本書：如果書中有錄製的朗讀，就播放它，否則使用語音朗讀。

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = 片語
reader-lookup-derivatives = 衍生詞
reader-lookup-origin = 詞源
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }：
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = 釋義 { $number }：{ $text }
reader-lookup-spoken-sense-label = 釋義 { $number }，{ $label }：{ $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = 例如：{ $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = 來自項目 { $headword }：
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }：{ $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }：{ $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = 已在我的字詞中
reader-lookup-save = 儲存到我的字詞
reader-lookup-unsave-tip = 從我的字詞中移除
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = 你查詢的是{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] 這台 Mac 上的辭典中沒有此項目。
   *[other] 這台電腦上的辭典中沒有此項目。
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = 請在辭典 › 設定中開啟更多辭典。
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = 設定 › 閱讀 › 查詢
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = 從這裡開始聆聽
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = 螢光標記
reader-menu-add-note = 加入筆記
reader-menu-edit-note = 編輯筆記
reader-menu-copy = 拷貝
reader-menu-delete-highlight = 刪除螢光標記
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }：「{ $text }」
reader-menu-spoken-long = { $target }，從「{ $start }」到「{ $end }」
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }，筆記為「{ $note }」
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }，沒有筆記：「{ $text }」
reader-menu-spoken-long-no-note-first = { $target }，沒有筆記，從「{ $start }」到「{ $end }」
reader-menu-target-selection = 選取範圍
reader-menu-target-highlight = 螢光標記
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour }螢光標記
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = 加入筆記或變更顏色
reader-menu-edit-note-colour-spoken = 編輯筆記或變更顏色
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = 查詢字詞「{ $word }」
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = 這裡沒有文字。請按住 Shift 再按方向鍵選取文字，然後按選單鍵。
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = 寫下筆記。
reader-find-placeholder = 在書中搜尋
reader-contents-placeholder = 尋找章節

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = 顏色
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = 螢光標記
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape 可返回頁面；螢光標記會保留。
reader-highlight-delete = 刪除螢光標記
reader-highlight-copy = 拷貝
reader-highlight-add-note = 加入筆記
reader-highlight-edit-note = 編輯筆記
reader-highlight-edit-note-tip = 編輯筆記
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } 換行
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } 換行。螢光標記的顏色位於筆記之前：請按兩次 { $back }。
reader-note-cancel = 取消
reader-note-save = 儲存筆記
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = 讓筆記維持原樣。新的顏色已經保留。
reader-note-save-spoken-tip = 保留筆記。新的顏色已經保留。
# The live status after "Save note" closed the editor.
reader-note-saved = 已儲存筆記
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = 已儲存螢光標記，沒有筆記
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = 螢光標記現在是{ $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = 已建立{ $colour }螢光標記：「{ $text }」
reader-highlight-made-no-text = 已建立{ $colour }螢光標記
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = 未能儲存螢光標記。{ $reason }
# The popover of a selection.
reader-selection-add-note = 加入筆記
reader-selection-private = 私密閱讀時沒有螢光標記
reader-selection-copy-tip = 拷貝 { $shortcut }
reader-selection-find = 在書中尋找
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = 查詢 · 或按住字詞
reader-selection-listen = 從這裡開始聆聽
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = 前往註釋
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = 註釋
# The rows of the second level of the panel.
reader-text-font = 字體
reader-text-spacing = 間距
reader-text-layout = 版面配置
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = 加入
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = 移除字體
reader-text-add-font = 加入字體⋯
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = 不在這台電腦上
# The tooltips of the size stepper.
reader-text-smaller = 較小的文字
reader-text-larger = 較大的文字
# The name of the page colours for a screen reader.
reader-text-page-colour = 頁面顏色
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = 第 { $index } 項，共 { $count } 項
# The tooltip of the page colour "App".
reader-text-page-app-tip = 跟隨應用程式的淺色或深色外觀
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = 自訂
reader-text-customize-title = 自訂
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = 自訂，字體 { $font }，顯示方式 { $view }
reader-text-customize-tip = 打開字體、間距和版面配置。
# The labels of the groups of the first level.
reader-text-page = 頁面
reader-text-style = 樣式
# The note under the fonts.
reader-text-fonts-note = Atkinson 專為低視能者設計。Lexend 專為更易閱讀而設計。
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = 專為低視能者設計，第 { $index } 項，共 { $count } 項
reader-text-font-easier-reading-spoken = 專為更易閱讀而設計，第 { $index } 項，共 { $count } 項
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = 跟隨應用程式的主題（淺色或深色），第 { $index } 項，共 { $count } 項
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = 行距
reader-text-letters = 字距
reader-text-words = 詞距
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = 行距
reader-text-letters-spoken = 字距
reader-text-words-spoken = 詞距
reader-text-view = 顯示方式
reader-text-margins = 邊界
reader-text-page-turn = 翻頁效果
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = 翻頁效果，{ $turn }
reader-text-row-spoken = { $row }，{ $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = 較少動態效果已開啟：頁面會淡出。
# The way back of the second level, and the button that resets the settings.
reader-text-back = 文字
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = 返回文字和版面配置
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = 重設為{ $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] 套用到這台 Mac 上的每本書。
   *[other] 套用到這台電腦上的每本書。
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] 自訂：字體、間距和版面配置。套用到這台 Mac 上的每本書。
   *[other] 自訂：字體、間距和版面配置。套用到這台電腦上的每本書。
}
# The status of the library window while it opens a book.
reader-opening = 正在打開書籍
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = 不在你的書庫中
reader-file-not-in-library-tip = 這本書加入書庫之前，不會儲存任何內容
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = 加入到
# The button that closes a notice of the reader.
reader-notice-dismiss = 關閉

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = 第 { $number } 節
