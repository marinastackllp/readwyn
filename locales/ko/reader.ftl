## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = 설명이 없는 이미지

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = 페이지
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = 스크롤 보기

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = 책에서의 위치

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = { $page }/{ $total }페이지
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = { $page }/…페이지
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = { $total }페이지 중 { $page }페이지
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = { $page }페이지
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = { $total }페이지 중 { $first }페이지부터 { $last }페이지까지
reader-spoken-pages-counting = { $first }페이지부터 { $last }페이지까지
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. 이 보기의 페이지 수를 다시 셉니다.
reader-pages-view = 페이지 보기
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. 이 줄은 { $page }페이지에 있습니다.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = 이 페이지에 텍스트 없음
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
   *[other] 이미지 { $count }장, 이 페이지에 텍스트 없음
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
   *[other] 책 { $count }권
}
# The button of the bar of the file.
reader-add-to-library = { $library }에 추가
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = 읽던 위치가 저장되지 않음
reader-file-place-not-saved-until-add = 이 책을 추가하기 전에는 읽던 위치가 저장되지 않음
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = 하이라이트를 보관하려면 책을 추가하십시오
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = 책갈피를 보관하려면 책을 서재에 추가하십시오
# The empty list of bookmarks.
reader-file-no-bookmarks = 책갈피를 보관하려면 책을 서재에 추가하십시오.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = { $library }에서 열었습니다.
reader-opened-from-named = { $library }에서 열었습니다.
reader-opened-from = { $library } 서재에서 열었습니다.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = { $device }의 읽던 위치에서 열었습니다.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [1] { -brand-name }은 한 번에 책 한 권만 엽니다. 나머지 파일은 열리지 않았습니다. 이 파일은 따로 여십시오.
   *[other] { -brand-name }은 한 번에 책 한 권만 엽니다. 나머지 파일 { $count }개는 열리지 않았습니다. 파일을 하나씩 따로 여십시오.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
   *[other] 챕터 { $shown }페이지 남음
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = 챕터 마지막 페이지
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
   *[other] 책 { $shown }페이지 남음
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = 아무것도 저장되지 않음
reader-private-saved-page = 저장된 위치는 { $page }페이지로 유지됨
reader-private-saved-place = 저장된 위치는 그대로 유지됨
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = { $place }로 돌아가기

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = { $page }페이지
reader-bookmark-page-here = { $page }페이지 · 이 페이지
reader-bookmark-here = 이 페이지
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = 비공개 읽기 중에는 책갈피 없음
reader-bookmark-tip-remove = 책갈피 제거 · { $shortcut }
reader-bookmark-tip-add = 책갈피 추가 · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = 전체 화면
reader-full-screen-tip = 전체 화면 · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = 전체 화면 종료
reader-full-screen-exit-tip = 전체 화면 종료 · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = 전체 화면입니다. 막대가 숨겨졌습니다. { $shortcut } 키를 누르면 전체 화면을 종료합니다.
# What a screen reader hears when full screen ends.
reader-full-screen-left = 전체 화면을 종료했습니다.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = { $page }페이지에 책갈피를 추가합니다
# The line of the empty list.
reader-bookmarks-empty-private = 비공개 읽기는 책갈피를 저장하지 않습니다.
reader-bookmarks-empty-place = 이 위치에 책갈피를 추가하려면 { $shortcut } 키를 누르십시오.
reader-bookmarks-empty-page = 이 페이지에 책갈피를 추가하려면 { $shortcut } 키를 누르십시오.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · 현재 위치
reader-contents-here = 현재 위치

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = 일치 항목 없음
reader-find-position = { $current }/{ $count }
reader-find-matches = { $count ->
   *[other] 일치 항목 { $shown }개
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
   *[other] 일치 항목 { $shown }개 · 대소문자 구분 없음, 단어 내부도 포함
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = { $page }페이지

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = { $name } 다운로드
reader-lookup-stop = 중단
reader-lookup-try-again = 다시 시도
# The titles of the popover.
reader-lookup-not-ready = 준비된 사전 없음
reader-lookup-downloading = { $name } 다운로드 중
reader-lookup-ready = { $name } 준비됨
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = { $name } 다운로드 중단
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = { $name } 준비 중
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows에는 자체 사전이 없습니다.
   *[other] Linux에는 자체 사전이 없습니다.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows에는 자체 사전이 없습니다. { $offer }
   *[other] Linux에는 자체 사전이 없습니다. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name }은(는) 오프라인에서 작동합니다.
reader-lookup-offer-language = { $name }은(는) 오프라인에서 작동하는 { $language } 사전입니다.
reader-lookup-offer-size = { $name }은(는) 오프라인에서 작동합니다. 약 { $size }를 한 번만 다운로드합니다.
reader-lookup-offer-language-size = { $name }은(는) 오프라인에서 작동하는 { $language } 사전입니다. 약 { $size }를 한 번만 다운로드합니다.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = 읽어 주는 중, { $voice }
reader-lookup-speaking = 읽어 주는 중

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = 주석 { $label }
reader-footnote-title = 주석
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title }은(는) 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
reader-open-away-no-title = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, 선택됨
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = 책의 끝
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = 책의 처음
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = { $row }행, { $column }열
reader-caret-cell-header = { $row }행, { $column }열, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour } 하이라이트
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = “{ $text }” 찾아보기
reader-find-label = 책에서 “{ $text }” 찾기

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = 보통
reader-spacing-custom = 사용자 지정
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = “{ $name }”을(를) 추가할 수 없습니다. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = 비공개 읽기 · 아무것도 저장되지 않음
reader-private-spoken = 비공개 읽기: 아무것도 저장되지 않음
# The back button of a file outside a library, and its tooltip.
reader-back-library = 서재
reader-back-library-tip = 서재로 돌아가기
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = 책으로 돌아가기
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = { $title }(으)로 돌아가기
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = 이 책을 닫고 책을 열었던 곳으로 돌아갑니다
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = 가가
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = 목차
reader-find = 찾기
reader-find-tip = 이 책에서 찾기 { $shortcut }
reader-text = 텍스트
reader-text-tip = 텍스트 및 레이아웃
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = 챕터 및 책갈피
reader-text-holds = 크기, 페이지 색상, 스타일, 서체, 간격 및 레이아웃
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = 위쪽 및 아래쪽 화살표 키로 한 줄씩 읽습니다. Page Down 키를 누르면 페이지를 넘깁니다. Tab 키를 누르면 다음 링크 또는 주석으로 이동하고, Return 키를 누르면 그곳으로 이동합니다. Shift 키와 화살표 키로 텍스트를 선택하고, { $word } 키로 단어를 선택합니다. { $start } 키를 누르면 책의 처음으로 이동하고, { $end } 키를 누르면 책의 끝으로 이동합니다. { $page } 키를 누르면 번호로 페이지를 찾아 이동합니다. { $menu } 키를 누르면 텍스트 메뉴를 엽니다. { $toolbar } 키를 누르면 도구 막대로 이동합니다. { $tab ->
    [highlights] { $highlights } 키를 누르면 이 책의 하이라이트를 엽니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
   *[none] F1 키를 누르면 이 키를 다시 알려 줍니다.
}
# The turn buttons beside the pages.
reader-previous-page = 이전 페이지
reader-next-page = 다음 페이지
# The text of a page that the app still lays out.
reader-loading = 불러오는 중…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = 닫기
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = 목차 패널 닫기
# The tabs of the panel.
reader-contents-tab = 목차
reader-bookmarks-tab = 책갈피
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = 이 이름의 챕터 없음
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [1] 챕터 1개: { $first }. 아래쪽 화살표 키를 누르면 이 챕터로 이동합니다.
   *[other] 챕터 { $count }개, 첫 번째 챕터: { $first }. 아래쪽 화살표 키를 누르면 이 챕터들로 이동합니다.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = 목차
reader-contents-tabs = 목차 및 책갈피
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = 목차 탭과 책갈피 탭은 패널 맨 위에 있습니다.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, { $page }페이지
reader-contents-row-page-here = { $title }, { $page }페이지, 현재 위치
reader-contents-row-here = { $title }, 현재 위치
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = { $title }의 하위 항목
# The title of the empty list of bookmarks.
reader-bookmarks-none = 아직 책갈피 없음
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = 책갈피 제거
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab 키 또는 { $menu } 키를 누르면 제거 버튼으로 이동합니다.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = 책갈피 제거됨
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = 책갈피 제거: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = 책갈피 제거: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = 책갈피 추가됨
reader-bookmark-added-page = { $page }페이지에 책갈피 추가됨
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = { $page }페이지부터 { $last }페이지까지의 펼침면에서 { $page }페이지 시작 부분에 책갈피 추가됨
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = 아직 책갈피 없음. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = 하이라이트
reader-highlights-tab-tip = 하이라이트 { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = 목차, 책갈피 및 하이라이트
reader-contents-tabs-highlights = 목차, 책갈피 및 하이라이트
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = 목차, 책갈피 및 하이라이트 탭은 패널 맨 위에 있습니다.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = 이 책의 하이라이트
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour } 하이라이트, { $chapter }, { $page }페이지: { $text }
reader-highlight-row-spoken-about = { $colour } 하이라이트, { $chapter }, 약 { $page }페이지: { $text }
reader-highlight-row-spoken-no-page = { $colour } 하이라이트, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. 메모: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } 메모: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동합니다. Return 키를 누르면 하이라이트가 있는 페이지에서 색상, 메모, 복사 및 삭제와 함께 하이라이트를 표시합니다.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동합니다. Return 키를 누르면 하이라이트가 있는 페이지에서 하이라이트를 표시합니다.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = 아직 하이라이트 없음
reader-highlights-empty-line = 페이지에서 단어를 선택한 다음 색상을 선택하십시오.
reader-highlights-empty-private = 비공개 읽기는 하이라이트를 만들지 않습니다.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = 아직 하이라이트 없음. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = 하이라이트를 불러오지 못했습니다
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = 하이라이트를 불러오지 못했습니다. { $reason }
reader-highlights-try-again = 다시 시도
# The buttons at the foot of the tab Highlights.
reader-highlights-export = 내보내기
reader-highlights-open-in-notebook = 노트에서 열기

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = 이전 일치 항목 { $shortcut }
reader-find-next-tip = 다음 일치 항목 { $shortcut }
reader-find-done = 완료
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = 읽던 위치로 돌아가기 { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = 읽던 위치로 돌아갑니다
reader-stay-here = 여기에 머무르기
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = 다음에 책이 열릴 읽던 위치를 이 페이지로 지정합니다
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = 읽던 위치는 { $place }에 그대로 있습니다. 하단의 { $place }로 돌아가기 버튼과 여기에 머무르기 버튼으로 이동하려면 Escape 키를 누른 다음 Tab 키를 누르십시오.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = { $place }에 있었습니다. 그 위치로 돌아가려면 { $shortcut } 키를 누르십시오.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = 이제 이 위치가 읽던 위치입니다
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = 일치 항목 { $count }개 중 { $current }번째: { $context }
reader-find-spoken-position = 일치 항목 { $count }개 중 { $current }번째
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째: { $context }. Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째: { $context }. Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}
reader-find-spoken-position-keys = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째. Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째. Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째: { $context } Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째: { $context } Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = 페이지로 이동… { $shortcut } · 현재 텍스트 크기 기준 페이지
# The title of the popover for a screen reader.
reader-go-to-page-title = 페이지로 이동
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = 페이지
reader-go-to-page-go = 이동

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = 듣기
reader-listen-tip = 듣기 · 단어를 선택하면 거기부터 시작
reader-listen-stop-tip = 듣기 중단
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = 음성 위치로 돌아가기
reader-listen-back-to-voice-tip = 읽고 있는 문장 보기
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = 여기부터 듣기
reader-listen-here-tip = 이 페이지 맨 위부터 듣기
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = 아직 { $language } 음성이 없습니다.
reader-listen-close = 닫기
# The buttons of the offer of a voice.
reader-listen-offer-stop = 중단
reader-listen-offer-voices = 음성…
reader-listen-offer-later = 지금 안 함
reader-listen-offer-try-again = 다시 시도
reader-listen-offer-download = 다운로드
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = 일시 정지 · Space
reader-listen-play-tip = 재생 · Space
# The line of the player bar at the end of the book.
reader-listen-ended = 책의 끝
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = { $voice }(으)로 듣는 중입니다. 재생 막대는 페이지 아래에 있으며, Tab 키를 누르면 페이지 번호 다음에 재생 막대로 이동합니다.
reader-listen-started-no-voice = 듣는 중입니다. 재생 막대는 페이지 아래에 있으며, Tab 키를 누르면 페이지 번호 다음에 재생 막대로 이동합니다.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = 챕터: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = 이전 문장
reader-listen-next = 다음 문장
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = 속도
reader-listen-voices = 음성…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = 듣는 중
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = 듣는 중, { $chapter }, { $left }
reader-listen-player-chapter = 듣는 중, { $chapter }
reader-listen-player-left = 듣는 중, { $left }
reader-listen-speed-spoken = 속도, { $speed }
reader-listen-voice-spoken = 음성, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = 음성
reader-listen-voice-menu-book = 여기에서 선택한 음성이 이 책의 음성이 됩니다.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = 이 책에는 고유한 음성이 없어 자동으로 { $voice }을(를) 선택했습니다. Return 키를 누르면 { $voice }이(가) 이 책의 음성이 됩니다.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = 녹음된 내레이션이 있으면 내레이션으로, 없으면 음성으로 책을 읽어 줍니다.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = 관용구
reader-lookup-derivatives = 파생어
reader-lookup-origin = 어원
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }:
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = 예: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = { $headword } 항목에서:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = 내 단어장에 있음
reader-lookup-save = 내 단어장에 저장
reader-lookup-unsave-tip = 내 단어장에서 제거
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = 찾아본 단어{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] 이 Mac의 사전에 항목이 없습니다.
   *[other] 이 컴퓨터의 사전에 항목이 없습니다.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = 사전 › 설정에서 더 많은 사전을 켜십시오.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = 설정 › 읽기 › 찾아보기
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = 여기부터 듣기
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = 하이라이트
reader-menu-add-note = 메모 추가
reader-menu-edit-note = 메모 편집
reader-menu-copy = 복사
reader-menu-delete-highlight = 하이라이트 삭제
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target }, “{ $start }”부터 “{ $end }”까지
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, 메모 “{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, 메모 없음: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, 메모 없음, “{ $start }”부터 “{ $end }”까지
reader-menu-target-selection = 선택 영역
reader-menu-target-highlight = 하이라이트
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour } 하이라이트
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = 메모 추가 또는 색상 변경
reader-menu-edit-note-colour-spoken = 메모 편집 또는 색상 변경
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = “{ $word }” 단어 찾아보기
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = 여기에 텍스트가 없습니다. Shift 키와 화살표 키로 텍스트를 선택한 다음 메뉴 키를 누르십시오.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = 메모 입력
reader-find-placeholder = 책에서 검색
reader-contents-placeholder = 챕터 찾기

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = 색상
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = 하이라이트
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape 키를 누르면 페이지로 돌아갑니다. 하이라이트는 유지됩니다.
reader-highlight-delete = 하이라이트 삭제
reader-highlight-copy = 복사
reader-highlight-add-note = 메모 추가
reader-highlight-edit-note = 메모 편집
reader-highlight-edit-note-tip = 메모 편집
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } 키로 줄 바꾸기
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } 키로 줄을 바꿉니다. 하이라이트 색상은 메모 앞에 있습니다. { $back } 키를 두 번 누르십시오.
reader-note-cancel = 취소
reader-note-save = 메모 저장
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = 메모를 이전 상태로 둡니다. 새 색상은 이미 저장되었습니다.
reader-note-save-spoken-tip = 메모를 저장합니다. 새 색상은 이미 저장되었습니다.
# The live status after "Save note" closed the editor.
reader-note-saved = 메모 저장됨
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = 메모 없이 하이라이트 저장됨
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = 하이라이트가 이제 { $colour }입니다
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = { $colour } 하이라이트 생성됨: “{ $text }”
reader-highlight-made-no-text = { $colour } 하이라이트 생성됨
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = 하이라이트를 저장하지 못했습니다. { $reason }
# The popover of a selection.
reader-selection-add-note = 메모 추가
reader-selection-private = 비공개 읽기 중에는 하이라이트 없음
reader-selection-copy-tip = 복사 { $shortcut }
reader-selection-find = 책에서 찾기
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = 찾아보기 · 또는 단어 길게 누르기
reader-selection-listen = 여기부터 듣기
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = 주석으로 이동
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = 주석
# The rows of the second level of the panel.
reader-text-font = 서체
reader-text-spacing = 간격
reader-text-layout = 레이아웃
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = 추가
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = 서체 제거
reader-text-add-font = 서체 추가…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = 이 컴퓨터에 없음
# The tooltips of the size stepper.
reader-text-smaller = 텍스트 작게
reader-text-larger = 텍스트 크게
# The name of the page colours for a screen reader.
reader-text-page-colour = 페이지 색상
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $count }개 중 { $index }번째
# The tooltip of the page colour "App".
reader-text-page-app-tip = 앱의 라이트 또는 다크 모양을 따름
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = 사용자 지정
reader-text-customize-title = 사용자 지정
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = 사용자 지정, 서체 { $font }, 보기 { $view }
reader-text-customize-tip = 서체, 간격 및 레이아웃을 엽니다.
# The labels of the groups of the first level.
reader-text-page = 페이지
reader-text-style = 스타일
# The note under the fonts.
reader-text-fonts-note = Atkinson은 저시력 사용자를 위해 만들어졌습니다. Lexend는 더 쉽게 읽을 수 있도록 만들어졌습니다.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = 저시력 사용자를 위해 만들어짐, { $count }개 중 { $index }번째
reader-text-font-easier-reading-spoken = 더 쉽게 읽을 수 있도록 만들어짐, { $count }개 중 { $index }번째
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = 앱의 라이트 또는 다크 테마를 따름, { $count }개 중 { $index }번째
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = 줄
reader-text-letters = 문자
reader-text-words = 단어
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = 줄 간격
reader-text-letters-spoken = 문자 간격
reader-text-words-spoken = 단어 간격
reader-text-view = 보기
reader-text-margins = 여백
reader-text-page-turn = 페이지 넘기기
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = 페이지 넘기기, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = “동작 줄임”이 켜져 있어 페이지가 페이드됩니다.
# The way back of the second level, and the button that resets the settings.
reader-text-back = 텍스트
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = 텍스트 및 레이아웃으로 돌아가기
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = { $style } 스타일로 재설정
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] 이 Mac의 모든 책에 적용됩니다.
   *[other] 이 컴퓨터의 모든 책에 적용됩니다.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] 사용자 지정: 서체, 간격 및 레이아웃. 이 Mac의 모든 책에 적용됩니다.
   *[other] 사용자 지정: 서체, 간격 및 레이아웃. 이 컴퓨터의 모든 책에 적용됩니다.
}
# The status of the library window while it opens a book.
reader-opening = 책 여는 중
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = 서재에 없음
reader-file-not-in-library-tip = 책을 서재에 추가하기 전에는 아무것도 저장되지 않음
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = 추가할 서재
# The button that closes a notice of the reader.
reader-notice-dismiss = 닫기

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = 섹션 { $number }
