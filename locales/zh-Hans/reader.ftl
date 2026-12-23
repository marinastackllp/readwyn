## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = 没有描述的图像

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = 页面
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = 滚动视图

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = 书中位置

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = 第 { $page } 页，共 { $total } 页
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = 第 { $page } 页，共 … 页
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }，{ $percent }
reader-spoken-page-of = 第 { $page } 页，共 { $total } 页
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = 第 { $page } 页
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = 第 { $first } 至 { $last } 页，共 { $total } 页
reader-spoken-pages-counting = 第 { $first } 至 { $last } 页
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }：{ $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }：{ $place }。此视图的页数将重新统计。
reader-pages-view = 分页视图
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }。这一行在第 { $page } 页。
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = 此页没有文字
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
   *[other] { $count } 张图像，此页没有文字
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
   *[other] { $count } 本书
}
# The button of the bar of the file.
reader-add-to-library = 添加到 { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = 你的阅读位置未保存
reader-file-place-not-saved-until-add = 在你添加这本书之前，你的阅读位置不会保存
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = 添加这本书以保留高亮
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = 将这本书添加到书库以保留书签
# The empty list of bookmarks.
reader-file-no-bookmarks = 将这本书添加到书库以保留书签。
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = 已从 { $library } 打开。
reader-opened-from-named = 已从你的 { $library } 打开。
reader-opened-from = 已从你的 { $library } 书库打开。
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = 已打开到你在 { $device } 上的阅读位置。
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [1] { -brand-name } 一次只能打开一本书。另一个文件未打开。请单独打开它。
   *[other] { -brand-name } 一次只能打开一本书。另外 { $count } 个文件未打开。请单独打开每个文件。
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
   *[other] 本章还剩 { $shown } 页
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = 本章最后一页
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
   *[other] 全书还剩 { $shown } 页
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = 没有保存任何内容
reader-private-saved-page = 你保存的阅读位置仍在第 { $page } 页
reader-private-saved-place = 你保存的阅读位置保持不变
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = 返回{ $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = 第 { $page } 页
reader-bookmark-page-here = 第 { $page } 页 · 本页
reader-bookmark-here = 本页
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = 私密阅读时没有书签
reader-bookmark-tip-remove = 移除书签 · { $shortcut }
reader-bookmark-tip-add = 添加书签 · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = 全屏
reader-full-screen-tip = 全屏 · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = 退出全屏
reader-full-screen-exit-tip = 退出全屏 · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = 全屏。工具栏和页脚已隐藏。按 { $shortcut } 可退出全屏。
# What a screen reader hears when full screen ends.
reader-full-screen-left = 已退出全屏。
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = 标记第 { $page } 页
# The line of the empty list.
reader-bookmarks-empty-private = 私密阅读不保存书签。
reader-bookmarks-empty-place = 按 { $shortcut } 标记此位置。
reader-bookmarks-empty-page = 按 { $shortcut } 标记此页。

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · 当前位置
reader-contents-here = 当前位置

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = 无匹配项
reader-find-position = { $current } / { $count }
reader-find-matches = { $count ->
   *[other] { $shown } 个匹配项
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
   *[other] { $shown } 个匹配项 · 不区分大小写，也匹配词中的部分
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = 第 { $page } 页

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = 下载 { $name }
reader-lookup-stop = 停止
reader-lookup-try-again = 重试
# The titles of the popover.
reader-lookup-not-ready = 没有可用的词典
reader-lookup-downloading = 正在下载 { $name }
reader-lookup-ready = { $name } 已就绪
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = 停止下载 { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = 正在准备 { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows 没有自带的词典。
   *[other] Linux 没有自带的词典。
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows 没有自带的词典。{ $offer }
   *[other] Linux 没有自带的词典。{ $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } 可离线使用。
reader-lookup-offer-language = { $name } 可离线使用，语言为{ $language }。
reader-lookup-offer-size = { $name } 可离线使用：只需下载一次，约 { $size }。
reader-lookup-offer-language-size = { $name } 可离线使用，语言为{ $language }：只需下载一次，约 { $size }。
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = 正在朗读，{ $voice }
reader-lookup-speaking = 正在朗读

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = 注释 { $label }
reader-footnote-title = 注释
# The notice of a book that is on a server and not on this computer.
reader-open-away = 《{ $title }》不可离线使用。它的书库恢复连接后即可打开。
reader-open-away-no-title = 这本书不可离线使用。它的书库恢复连接后即可打开。
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }，已选择
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = 已到书末
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = 已到书的开头
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = 第 { $row } 行，第 { $column } 列
reader-caret-cell-header = 第 { $row } 行，第 { $column } 列，{ $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour }高亮
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }。{ $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = 查询“{ $text }”
reader-find-label = 在书中查找“{ $text }”

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = 正常
reader-spacing-custom = 自定义
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = 无法添加“{ $name }”。{ $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = 私密阅读 · 没有保存任何内容
reader-private-spoken = 私密阅读：没有保存任何内容
# The back button of a file outside a library, and its tooltip.
reader-back-library = 书库
reader-back-library-tip = 返回书库
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = 返回图书页面
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = 返回 { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = 关闭这本书，并返回你打开它的位置
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = 目录
reader-find = 查找
reader-find-tip = 在这本书中查找 { $shortcut }
reader-text = 文字
reader-text-tip = 文字和布局
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = 章节和书签
reader-text-holds = 大小、页面颜色、样式、字体、间距和布局
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = 上方向键和下方向键可朗读一行。按 Page Down 可翻页。按 Tab 键可转到下一个链接或注释，按 Return 键可打开它。按住 Shift 并按方向键可选择文字，按 { $word } 可选择一个词。按 { $start } 可转到书的开头，按 { $end } 可转到书的末尾。按 { $page } 可按页码前往某一页。按 { $menu } 可打开文字的菜单。按 { $toolbar } 可转到工具栏。{ $tab ->
    [highlights] 按 { $highlights } 可打开这本书的高亮。按 F1 可再次听到这些按键。
   *[none] 按 F1 可再次听到这些按键。
}
# The turn buttons beside the pages.
reader-previous-page = 上一页
reader-next-page = 下一页
# The text of a page that the app still lays out.
reader-loading = 正在加载…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = 关闭
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = 关闭目录面板
# The tabs of the panel.
reader-contents-tab = 目录
reader-bookmarks-tab = 书签
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = 没有此名称的章节
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
   *[other] { $count } 章，首个：{ $first }。下方向键可转到。
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = 目录
reader-contents-tabs = 目录和书签
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = 面板顶部有“目录”和“书签”标签页。
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }，第 { $page } 页
reader-contents-row-page-here = { $title }，第 { $page } 页，当前位置
reader-contents-row-here = { $title }，当前位置
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = { $title } 的各部分
# The title of the empty list of bookmarks.
reader-bookmarks-none = 还没有书签
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = 移除书签
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }，{ $page }，{ $date }
reader-bookmark-row-spoken-no-page = { $title }，{ $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = 按 Tab 键或 { $menu } 可转到“移除”。
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }。{ $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = 已移除书签
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = 移除书签：{ $title }，{ $page }
reader-bookmark-remove-spoken-no-page = 移除书签：{ $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = 已添加书签
reader-bookmark-added-page = 已在第 { $page } 页添加书签
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = 已在第 { $page } 页开头添加书签，位于第 { $page } 至 { $last } 页的跨页上
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = 还没有书签。{ $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = 高亮
reader-highlights-tab-tip = 高亮 { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = 目录、书签和高亮
reader-contents-tabs-highlights = 目录、书签和高亮
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = 面板顶部有“目录”、“书签”和“高亮”标签页。
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = 这本书的高亮
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour }高亮，{ $chapter }，第 { $page } 页：{ $text }
reader-highlight-row-spoken-about = { $colour }高亮，{ $chapter }，大约第 { $page } 页：{ $text }
reader-highlight-row-spoken-no-page = { $colour }高亮，{ $chapter }：{ $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }。笔记：{ $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } 笔记：{ $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = 上方向键和下方向键可在高亮之间移动。按 Return 键可在高亮所在的页面上显示它，以及它的颜色、笔记、“复制”和“删除”。
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = 上方向键和下方向键可在高亮之间移动。按 Return 键可在高亮所在的页面上显示它。
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = 还没有高亮
reader-highlights-empty-line = 请在页面上选择文字，然后选择颜色。
reader-highlights-empty-private = 私密阅读不创建高亮。
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = 还没有高亮。{ $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = 无法加载高亮
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = 无法加载高亮。{ $reason }
reader-highlights-try-again = 重试
# The buttons at the foot of the tab Highlights.
reader-highlights-export = 导出
reader-highlights-open-in-notebook = 在笔记本中打开

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = 上一个匹配项 { $shortcut }
reader-find-next-tip = 下一个匹配项 { $shortcut }
reader-find-done = 完成
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = 返回你之前阅读的位置 { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = 返回你之前阅读的位置
reader-stay-here = 留在此处
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = 将此页设为你的阅读位置，下次从这里打开这本书
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = 你的阅读位置仍在 { $place }。按 Esc 键，然后按 Tab 键，可转到页脚中的“返回 { $place }”和“留在此处”。
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = 你刚才在 { $place }。按 { $shortcut } 可返回那里。
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = 此处现在是你的阅读位置
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = 第 { $current } 个匹配项，共 { $count } 个：{ $context }
reader-find-spoken-position = 第 { $current } 个匹配项，共 { $count } 个
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个：{ $context }。按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}
reader-find-spoken-position-keys = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个。按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个：{ $context } 按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = 前往页面… { $shortcut } · 按当前文字大小计算的页数
# The title of the popover for a screen reader.
reader-go-to-page-title = 前往页面
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = 页码
reader-go-to-page-go = 前往

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = 收听
reader-listen-tip = 收听 · 选择一个词，从那里开始
reader-listen-stop-tip = 停止收听
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = 返回朗读处
reader-listen-back-to-voice-tip = 显示正在朗读的句子
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = 从此处收听
reader-listen-here-tip = 从本页顶部开始收听
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = 还没有{ $language }语音。
reader-listen-close = 关闭
# The buttons of the offer of a voice.
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 语音…
reader-listen-offer-later = 暂不
reader-listen-offer-try-again = 重试
reader-listen-offer-download = 下载
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = 暂停 · 空格键
reader-listen-play-tip = 播放 · 空格键
# The line of the player bar at the end of the book.
reader-listen-ended = 已到书末
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = 正在使用 { $voice } 收听。播放栏位于页面下方：按 Tab 键时，它在页码之后。
reader-listen-started-no-voice = 正在收听。播放栏位于页面下方：按 Tab 键时，它在页码之后。
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = 章节：{ $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = 上一句
reader-listen-next = 下一句
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = 速度
reader-listen-voices = 语音…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = 正在收听
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = 正在收听，{ $chapter }，{ $left }
reader-listen-player-chapter = 正在收听，{ $chapter }
reader-listen-player-left = 正在收听，{ $left }
reader-listen-speed-spoken = 速度，{ $speed }
reader-listen-voice-spoken = 语音，{ $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = 语音
reader-listen-voice-menu-book = 你在此处选择的语音将成为这本书的语音。
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = “自动”选择了 { $voice }：这本书没有自己的语音。按 Return 键可将 { $voice } 设为这本书的语音。
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = 朗读这本书：如果它有录制的朗读，就播放朗读，否则使用语音朗读。

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = 短语
reader-lookup-derivatives = 派生词
reader-lookup-origin = 词源
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }：
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }：{ $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = 例如：{ $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = 来自条目 { $headword }：
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }：{ $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }：{ $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = 已在我的生词中
reader-lookup-save = 保存到我的生词
reader-lookup-unsave-tip = 从我的生词中移除
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = 查询的词{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] 这台 Mac 上的词典中没有条目。
   *[other] 这台电脑上的词典中没有条目。
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = 请在词典 › 设置中开启更多词典。
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = 设置 › 阅读 › 查询
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = 从这里收听
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = 高亮
reader-menu-add-note = 添加笔记
reader-menu-edit-note = 编辑笔记
reader-menu-copy = 复制
reader-menu-delete-highlight = 删除高亮
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }：“{ $text }”
reader-menu-spoken-long = { $target }，从“{ $start }”到“{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }，附有笔记“{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }，无笔记：“{ $text }”
reader-menu-spoken-long-no-note-first = { $target }，无笔记，从“{ $start }”到“{ $end }”
reader-menu-target-selection = 所选内容
reader-menu-target-highlight = 高亮
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour }高亮
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = 添加笔记或更改颜色
reader-menu-edit-note-colour-spoken = 编辑笔记或更改颜色
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = 查询“{ $word }”一词
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = 此处没有文字。请按住 Shift 并按方向键选择文字，然后按菜单键。
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = 写笔记。
reader-find-placeholder = 在书中搜索
reader-contents-placeholder = 查找章节

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = 颜色
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = 高亮
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = 按 Esc 键可返回页面；高亮会保留。
reader-highlight-delete = 删除高亮
reader-highlight-copy = 复制
reader-highlight-add-note = 添加笔记
reader-highlight-edit-note = 编辑笔记
reader-highlight-edit-note-tip = 编辑笔记
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } 换行
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = 按 { $shortcut } 可换行。高亮的颜色在笔记之前：请按两次 { $back }。
reader-note-cancel = 取消
reader-note-save = 保存笔记
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = 保留笔记原样。新选的颜色已保存。
reader-note-save-spoken-tip = 保存笔记。新选的颜色已保存。
# The live status after "Save note" closed the editor.
reader-note-saved = 已保存笔记
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = 已保存高亮，未添加笔记
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = 高亮已改为{ $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = 已创建{ $colour }高亮：“{ $text }”
reader-highlight-made-no-text = 已创建{ $colour }高亮
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = 高亮未能保存。{ $reason }
# The popover of a selection.
reader-selection-add-note = 添加笔记
reader-selection-private = 私密阅读时没有高亮
reader-selection-copy-tip = 复制 { $shortcut }
reader-selection-find = 在书中查找
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = 查询 · 或按住一个词
reader-selection-listen = 从这里收听
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = 前往注释
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = 注释
# The rows of the second level of the panel.
reader-text-font = 字体
reader-text-spacing = 间距
reader-text-layout = 布局
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = 添加
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = 移除字体
reader-text-add-font = 添加字体…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = 这台电脑上没有
# The tooltips of the size stepper.
reader-text-smaller = 更小的文字
reader-text-larger = 更大的文字
# The name of the page colours for a screen reader.
reader-text-page-colour = 页面颜色
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = 第 { $index } 个，共 { $count } 个
# The tooltip of the page colour "App".
reader-text-page-app-tip = 跟随应用的浅色或深色外观
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = 自定义
reader-text-customize-title = 自定义
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = 自定义，字体：{ $font }，显示方式：{ $view }
reader-text-customize-tip = 打开字体、间距和布局。
# The labels of the groups of the first level.
reader-text-page = 页面
reader-text-style = 样式
# The note under the fonts.
reader-text-fonts-note = Atkinson 专为低视力读者设计。Lexend 让阅读更轻松。
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = 专为低视力读者设计，第 { $index } 个，共 { $count } 个
reader-text-font-easier-reading-spoken = 让阅读更轻松，第 { $index } 个，共 { $count } 个
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = 跟随应用的主题（浅色或深色），第 { $index } 个，共 { $count } 个
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = 行距
reader-text-letters = 字距
reader-text-words = 词距
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = 行距
reader-text-letters-spoken = 字距
reader-text-words-spoken = 词距
reader-text-view = 显示方式
reader-text-margins = 页边距
reader-text-page-turn = 翻页效果
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = 翻页效果，{ $turn }
reader-text-row-spoken = { $row }，{ $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = “减少动态效果”已开启：页面以淡入淡出切换。
# The way back of the second level, and the button that resets the settings.
reader-text-back = 文字
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = 返回“文字和布局”
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = 重置为{ $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] 适用于这台 Mac 上的每本书。
   *[other] 适用于这台电脑上的每本书。
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] 自定义：字体、间距和布局。适用于这台 Mac 上的每本书。
   *[other] 自定义：字体、间距和布局。适用于这台电脑上的每本书。
}
# The status of the library window while it opens a book.
reader-opening = 正在打开图书
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = 不在你的书库中
reader-file-not-in-library-tip = 图书加入书库之前，不会保存任何内容
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = 添加到
# The button that closes a notice of the reader.
reader-notice-dismiss = 关闭

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = 第 { $number } 节
