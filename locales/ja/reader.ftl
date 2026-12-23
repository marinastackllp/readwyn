## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = 説明のない画像

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = ページ
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = スクロール表示

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words }、{ $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = 本の中の位置

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = { $page }/{ $total }ページ
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = { $page }/…ページ
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }、{ $percent }
reader-spoken-page-of = { $total }ページ中{ $page }ページ目
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = { $page }ページ
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = { $total }ページ中{ $first }ページ目から{ $last }ページ目
reader-spoken-pages-counting = { $first }ページから{ $last }ページ
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }：{ $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }：{ $place }。この表示のページ数をカウントし直しています。
reader-pages-view = ページ表示
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }。この行は{ $page }ページにあります。
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = このページにはテキストがありません
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
   *[other] このページには{ $count }枚の画像があり、テキストはありません
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
   *[other] { $count }冊
}
# The button of the bar of the file.
reader-add-to-library = { $library }に追加
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = 読んだ位置は保存されません
reader-file-place-not-saved-until-add = この本を追加するまで、読んだ位置は保存されません
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = ハイライトを保存するには本を追加してください
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = ブックマークを保存するには本をライブラリに追加してください
# The empty list of bookmarks.
reader-file-no-bookmarks = ブックマークを保存するには本をライブラリに追加してください。
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = { $library }から開きました。
reader-opened-from-named = { $library }から開きました。
reader-opened-from = { $library }ライブラリから開きました。
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = { $device }で読んだ位置から開きました。
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [1] { -brand-name }で一度に開ける本は1冊だけです。ほかのファイルは開きませんでした。そのファイルを個別に開いてください。
   *[other] { -brand-name }で一度に開ける本は1冊だけです。ほかの{ $count }個のファイルは開きませんでした。それぞれ個別に開いてください。
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
   *[other] 章の残り{ $shown }ページ
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = 章の最後のページ
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
   *[other] 本の残り{ $shown }ページ
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = 何も保存されません
reader-private-saved-page = 保存された読んだ位置は{ $page }ページのままです
reader-private-saved-place = 保存された読んだ位置は変わりません
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = { $place }に戻る

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = { $page }ページ
reader-bookmark-page-here = { $page }ページ · このページ
reader-bookmark-here = このページ
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = プライベート読書ではブックマークを使用できません
reader-bookmark-tip-remove = ブックマークを取り除く · { $shortcut }
reader-bookmark-tip-add = ブックマークを追加 · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = フルスクリーン
reader-full-screen-tip = フルスクリーン · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = フルスクリーンを終了
reader-full-screen-exit-tip = フルスクリーンを終了 · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = フルスクリーン。バーは非表示です。{ $shortcut }キーでフルスクリーンを終了します。
# What a screen reader hears when full screen ends.
reader-full-screen-left = フルスクリーンを終了しました。
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = { $page }ページにブックマークを追加します
# The line of the empty list.
reader-bookmarks-empty-private = プライベート読書ではブックマークは保存されません。
reader-bookmarks-empty-place = { $shortcut }を押すと、この位置にブックマークを追加できます。
reader-bookmarks-empty-page = { $shortcut }を押すと、このページにブックマークを追加できます。

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · 現在の位置
reader-contents-here = 現在の位置

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = 一致なし
reader-find-position = { $current }/{ $count }件
reader-find-matches = { $count ->
   *[other] { $shown }件一致
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
   *[other] { $shown }件一致 · 大文字と小文字を区別せず、単語の途中も含む
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = { $page }ページ

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = { $name }をダウンロード
reader-lookup-stop = 停止
reader-lookup-try-again = 再試行
# The titles of the popover.
reader-lookup-not-ready = 使用できる辞書がありません
reader-lookup-downloading = { $name }をダウンロード中
reader-lookup-ready = { $name }の準備ができました
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = { $name }のダウンロードを停止
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = { $name }を準備中
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windowsには辞書が付属していません。
   *[other] Linuxには辞書が付属していません。
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windowsには辞書が付属していません。{ $offer }
   *[other] Linuxには辞書が付属していません。{ $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name }はオフラインで使用できます。
reader-lookup-offer-language = { $name }は{ $language }の辞書で、オフラインで使用できます。
reader-lookup-offer-size = { $name }はオフラインで使用できます。ダウンロードは1回だけで、約{ $size }です。
reader-lookup-offer-language-size = { $name }は{ $language }の辞書で、オフラインで使用できます。ダウンロードは1回だけで、約{ $size }です。
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = 読み上げ中：{ $voice }
reader-lookup-speaking = 読み上げ中

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = 注{ $label }
reader-footnote-title = 注
# The notice of a book that is on a server and not on this computer.
reader-open-away = 「{ $title }」はオフラインで利用できません。ライブラリが利用できるようになると開きます。
reader-open-away-no-title = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }、選択済み
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = 本の終わり
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = 本の始め
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = { $row }行目、{ $column }列目
reader-caret-cell-header = { $row }行目、{ $column }列目、{ $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour }のハイライト
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }。{ $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = 「{ $text }」を調べる
reader-find-label = 本の中で「{ $text }」を検索

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = 標準
reader-spacing-custom = カスタム
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = 「{ $name }」を追加できませんでした。{ $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = プライベート読書 · 何も保存されません
reader-private-spoken = プライベート読書：何も保存されません
# The back button of a file outside a library, and its tooltip.
reader-back-library = ライブラリ
reader-back-library-tip = ライブラリに戻る
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = 本に戻る
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = { $title }に戻る
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = この本を閉じて、本を開いた場所に戻ります
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = 目次
reader-find = 検索
reader-find-tip = この本の中を検索 { $shortcut }
reader-text = テキスト
reader-text-tip = テキストとレイアウト
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = 章とブックマーク
reader-text-holds = サイズ、ページの色、スタイル、フォント、間隔、レイアウト
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = 上下の矢印キーで1行ずつ読みます。Page Downでページをめくります。Tabキーで次のリンクや注に移動し、Returnキーでその先に移動します。Shiftキーと矢印キーでテキストを選択し、{ $word }で単語を選択します。{ $start }で本の始めに、{ $end }で本の終わりに移動します。{ $page }で番号を指定してページに移動します。{ $menu }でテキストのメニューを開きます。{ $toolbar }でツールバーに移動します。{ $tab ->
    [highlights] { $highlights }で本のハイライトを開きます。F1キーで、これらのキーをもう一度読み上げます。
   *[none] F1キーで、これらのキーをもう一度読み上げます。
}
# The turn buttons beside the pages.
reader-previous-page = 前のページ
reader-next-page = 次のページ
# The text of a page that the app still lays out.
reader-loading = 読み込み中…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = 閉じる
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = 目次パネルを閉じる
# The tabs of the panel.
reader-contents-tab = 目次
reader-bookmarks-tab = ブックマーク
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = この名前の章はありません
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [1] 1件の章：{ $first }。下矢印キーで移動します。
   *[other] { $count }件の章、最初は{ $first }。下矢印キーで移動します。
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = 目次
reader-contents-tabs = 目次とブックマーク
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = パネルの上部に「目次」と「ブックマーク」のタブがあります。
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }、{ $page }ページ
reader-contents-row-page-here = { $title }、{ $page }ページ、現在の位置
reader-contents-row-here = { $title }、現在の位置
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = { $title }の下位の項目
# The title of the empty list of bookmarks.
reader-bookmarks-none = ブックマークはまだありません
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = ブックマークを取り除く
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }、{ $page }、{ $date }
reader-bookmark-row-spoken-no-page = { $title }、{ $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tabキーか{ $menu }で「取り除く」に移動します。
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }。{ $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = ブックマークを取り除きました
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = ブックマークを取り除く：{ $title }、{ $page }
reader-bookmark-remove-spoken-no-page = ブックマークを取り除く：{ $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = ブックマークを追加しました
reader-bookmark-added-page = { $page }ページにブックマークを追加しました
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = { $page }ページから{ $last }ページの見開きの、{ $page }ページの先頭にブックマークを追加しました
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = ブックマークはまだありません。{ $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = ハイライト
reader-highlights-tab-tip = ハイライト { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = 目次、ブックマーク、ハイライト
reader-contents-tabs-highlights = 目次、ブックマーク、ハイライト
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = パネルの上部に「目次」、「ブックマーク」、「ハイライト」のタブがあります。
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = この本のハイライト
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour }のハイライト、{ $chapter }、{ $page }ページ：{ $text }
reader-highlight-row-spoken-about = { $colour }のハイライト、{ $chapter }、約{ $page }ページ：{ $text }
reader-highlight-row-spoken-no-page = { $colour }のハイライト、{ $chapter }：{ $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }。メモ：{ $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } メモ：{ $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = 上下の矢印キーでハイライトからハイライトへ移動します。Returnキーでハイライトをそのページに表示し、色、メモ、「コピー」、「ハイライトを削除」を使えます。
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = 上下の矢印キーでハイライトからハイライトへ移動します。Returnキーでハイライトをそのページに表示します。
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = ハイライトはまだありません
reader-highlights-empty-line = ページで単語を選択してから、色を選択してください。
reader-highlights-empty-private = プライベート読書ではハイライトは作成されません。
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = ハイライトはまだありません。{ $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = ハイライトを読み込めませんでした
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = ハイライトを読み込めませんでした。{ $reason }
reader-highlights-try-again = 再試行
# The buttons at the foot of the tab Highlights.
reader-highlights-export = エクスポート
reader-highlights-open-in-notebook = ノートで開く

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = 前の検索結果 { $shortcut }
reader-find-next-tip = 次の検索結果 { $shortcut }
reader-find-done = 完了
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = 読んでいた位置に戻る { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = 読んでいた位置に戻ります
reader-stay-here = ここにとどまる
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = このページを読んだ位置にして、次回はここから本を開きます
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = 読んだ位置は{ $place }のままです。Escキー、Tabキーの順に押すと、フッターの「{ $place }に戻る」と「ここにとどまる」に移動します。
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = { $place }を読んでいました。{ $shortcut }を押すと、そこに戻ります。
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = 読んだ位置をここに変更しました
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = { $count }件中{ $current }件目：{ $context }
reader-find-spoken-position = { $count }件中{ $current }件目
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [1] { $count }件中{ $current }件目：{ $context }。Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目：{ $context }。Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}
reader-find-spoken-position-keys = { $total ->
    [1] { $count }件中{ $current }件目。Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目。Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [1] { $count }件中{ $current }件目：{ $context } Returnキーでページに表示します。
   *[other] { $count }件中{ $current }件目：{ $context } Returnキーでページに表示し、もう一度Returnキーか{ $next }で次の検索結果に移動します。
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = ページへ移動… { $shortcut } · この文字サイズでのページ
# The title of the popover for a screen reader.
reader-go-to-page-title = ページへ移動
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = ページ
reader-go-to-page-go = 移動

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = 聴く
reader-listen-tip = 聴く · 単語を選択するとそこから開始
reader-listen-stop-tip = 再生を停止
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = 読み上げ位置に戻る
reader-listen-back-to-voice-tip = 読み上げている文を表示
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = ここから聴く
reader-listen-here-tip = このページの先頭から聴く
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = { $language }の音声はまだありません。
reader-listen-close = 閉じる
# The buttons of the offer of a voice.
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 音声…
reader-listen-offer-later = 今はしない
reader-listen-offer-try-again = 再試行
reader-listen-offer-download = ダウンロード
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = 一時停止 · Space
reader-listen-play-tip = 再生 · Space
# The line of the player bar at the end of the book.
reader-listen-ended = 本の終わり
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = { $voice }で聴いています。プレーヤーバーはページの下にあり、ページ番号の次にTabキーで移動できます。
reader-listen-started-no-voice = 聴いています。プレーヤーバーはページの下にあり、ページ番号の次にTabキーで移動できます。
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = 章：{ $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = 前の文
reader-listen-next = 次の文
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = 速度
reader-listen-voices = 音声…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = 聴いています
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = 聴いています、{ $chapter }、{ $left }
reader-listen-player-chapter = 聴いています、{ $chapter }
reader-listen-player-left = 聴いています、{ $left }
reader-listen-speed-spoken = 速度、{ $speed }
reader-listen-voice-spoken = 音声、{ $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = 音声
reader-listen-voice-menu-book = ここで選択した音声が、この本の音声になります。
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = 自動で{ $voice }が選ばれました：この本には本ごとの音声が設定されていません。Returnキーで{ $voice }をこの本の音声にします。
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = 本を読み上げます：録音されたナレーションがあればそれを、なければ音声を使います。

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = 成句
reader-lookup-derivatives = 派生語
reader-lookup-origin = 語源
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }：
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }、{ $text }
reader-lookup-spoken-sense-label = { $number }、{ $label }：{ $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = 例：{ $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = 項目{ $headword }から：
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }：{ $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }：{ $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = 単語帳に保存済み
reader-lookup-save = 単語帳に保存
reader-lookup-unsave-tip = 単語帳から取り除く
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = 調べた単語{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] このMacの辞書には該当する項目がありません。
   *[other] このコンピューターの辞書には該当する項目がありません。
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = 辞書 › 設定で、ほかの辞書もオンにしてください。
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = 設定 › 読書 › 単語の検索
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = ここから聴く
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = ハイライト
reader-menu-add-note = メモを追加
reader-menu-edit-note = メモを編集
reader-menu-copy = コピー
reader-menu-delete-highlight = ハイライトを削除
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }：「{ $text }」
reader-menu-spoken-long = { $target }、「{ $start }」から「{ $end }」まで
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }、メモ：「{ $note }」
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }、メモなし：「{ $text }」
reader-menu-spoken-long-no-note-first = { $target }、メモなし、「{ $start }」から「{ $end }」まで
reader-menu-target-selection = 選択範囲
reader-menu-target-highlight = ハイライト
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour }のハイライト
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = メモを追加、または色を変更
reader-menu-edit-note-colour-spoken = メモを編集、または色を変更
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = 単語「{ $word }」を調べる
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = ここにはテキストがありません。Shiftキーと矢印キーでテキストを選択してから、メニューキーを押してください。
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = メモを入力
reader-find-placeholder = 本の中を検索
reader-contents-placeholder = 章を検索

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = 色
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = ハイライト
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escキーでページに戻ります。ハイライトはそのまま残ります。
reader-highlight-delete = ハイライトを削除
reader-highlight-copy = コピー
reader-highlight-add-note = メモを追加
reader-highlight-edit-note = メモを編集
reader-highlight-edit-note-tip = メモを編集
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut }で改行
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut }で改行します。ハイライトの色はメモの前にあります：{ $back }を2回押してください。
reader-note-cancel = キャンセル
reader-note-save = メモを保存
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = メモを元のままにします。新しい色はすでに保存されています。
reader-note-save-spoken-tip = メモを保存します。新しい色はすでに保存されています。
# The live status after "Save note" closed the editor.
reader-note-saved = メモを保存しました
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = メモなしでハイライトを保存しました
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = ハイライトの色を{ $colour }にしました
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = { $colour }のハイライトを作成しました：「{ $text }」
reader-highlight-made-no-text = { $colour }のハイライトを作成しました
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = ハイライトは保存されませんでした。{ $reason }
# The popover of a selection.
reader-selection-add-note = メモを追加
reader-selection-private = プライベート読書ではハイライトできません
reader-selection-copy-tip = コピー { $shortcut }
reader-selection-find = 本の中を検索
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = 調べる · または単語を長押し
reader-selection-listen = ここから聴く
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = 本文の注へ移動
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = 注
# The rows of the second level of the panel.
reader-text-font = フォント
reader-text-spacing = 間隔
reader-text-layout = レイアウト
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = 追加
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = フォントを削除
reader-text-add-font = フォントを追加…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = 未インストール
# The tooltips of the size stepper.
reader-text-smaller = 文字を小さく
reader-text-larger = 文字を大きく
# The name of the page colours for a screen reader.
reader-text-page-colour = ページの色
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $count }件中{ $index }件目
# The tooltip of the page colour "App".
reader-text-page-app-tip = アプリのライトまたはダークの外観に合わせます
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = カスタマイズ
reader-text-customize-title = カスタマイズ
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = カスタマイズ、フォント{ $font }、表示{ $view }
reader-text-customize-tip = フォント、間隔、レイアウトを開きます。
# The labels of the groups of the first level.
reader-text-page = ページ
reader-text-style = スタイル
# The note under the fonts.
reader-text-fonts-note = Atkinsonはロービジョンの人向けに設計されています。Lexendは読みやすさを高めるために設計されています。
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = ロービジョン向けの設計、{ $count }件中{ $index }件目
reader-text-font-easier-reading-spoken = 読みやすさを高める設計、{ $count }件中{ $index }件目
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = アプリのテーマ（ライトまたはダーク）に合わせる、{ $count }件中{ $index }件目
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = 行
reader-text-letters = 文字
reader-text-words = 単語
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = 行間
reader-text-letters-spoken = 文字間隔
reader-text-words-spoken = 単語間隔
reader-text-view = 表示
reader-text-margins = 余白
reader-text-page-turn = ページめくり
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = ページめくり、{ $turn }
reader-text-row-spoken = { $row }、{ $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = 「動きを減らす」がオンのため、ページはフェードでめくられます。
# The way back of the second level, and the button that resets the settings.
reader-text-back = テキスト
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = テキストとレイアウトに戻る
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = { $style }にリセット
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] このMacのすべての本に適用されます。
   *[other] このコンピューターのすべての本に適用されます。
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] カスタマイズ：フォント、間隔、レイアウト。このMacのすべての本に適用されます。
   *[other] カスタマイズ：フォント、間隔、レイアウト。このコンピューターのすべての本に適用されます。
}
# The status of the library window while it opens a book.
reader-opening = 本を開いています
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = ライブラリにありません
reader-file-not-in-library-tip = 本をライブラリに追加するまで、何も保存されません
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = 追加先
# The button that closes a notice of the reader.
reader-notice-dismiss = 閉じる

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = セクション{ $number }
