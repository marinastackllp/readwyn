## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = 일반 텍스트
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - 하이라이트.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = 제목 없음
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , { $title }에서

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = 노트
# The tabs of the head.
notebook-tab-highlights = 하이라이트
notebook-tab-words = 내 단어장
# The placeholders of the search fields.
notebook-search-highlights = 하이라이트 및 메모 검색
notebook-search-words = 내 단어장 검색
notebook-export = 내보내기
notebook-exported = 내보냈습니다.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = “{ $file }”을(를) 내보냈습니다.
notebook-show-in-folder = { $system ->
    [mac] Finder에서 보기
    [windows] 파일 탐색기에서 보기
   *[other] 폴더에서 보기
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = “{ $file }”을(를) { $folder }에 저장했습니다.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = { $folder }에서 파일 선택 윈도우를 여는 중…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = 파일을 저장하지 못했습니다. 다른 폴더를 선택한 다음 다시 시도하십시오.
notebook-copy-all-highlights = 모두 복사
notebook-open-book = 책 열기
# The status while the app opens the book.
notebook-opening-book = 책 여는 중
notebook-not-offline = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
   *[other] 하이라이트 { $highlights }개
}
notebook-book-line-with-notes = { $highlights ->
   *[other] 하이라이트 { $highlights }개
} · { $notes ->
   *[other] 메모 { $notes }개
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = 전체 { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
notebook-from-a-kobo = Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] 이 하이라이트는 { $from }에서 온 것입니다. 이 Mac에 있는 사본은 다른 판이어서 해당 텍스트가 없으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트와 기기에 그대로 남아 있습니다.
   *[other] 이 하이라이트는 { $from }에서 온 것입니다. 이 컴퓨터에 있는 사본은 다른 판이어서 해당 텍스트가 없으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트와 기기에 그대로 남아 있습니다.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = 이 하이라이트는 Tolino에서 온 것입니다. notes.txt 파일에는 책 속 위치가 없고, 표시된 텍스트도 책에서 한 곳으로 특정되지 않으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트에 그대로 남아 있습니다.
# The count of the results of a search.
notebook-matches = { $count ->
   *[other] 일치 항목 { $count }개
}
notebook-no-hits = “{ $query }”을(를) 포함한 하이라이트 또는 메모가 없습니다.
notebook-no-highlights-yet = 아직 하이라이트가 없습니다. 리더에서 하이라이트하거나 기기를 동기화하십시오.
notebook-loading = 불러오는 중…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour } 하이라이트
notebook-highlight-spoken-page = { $colour } 하이라이트, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. 메모: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = { $page }페이지
notebook-page-estimated-spoken = 약 { $page }페이지
notebook-percent-spoken = 약 { $percent }% 위치
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동하고, Return 키를 누르면 동작으로 이동합니다.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: “{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
   *[other] 하이라이트 { $count }개 내보내기
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = 색상: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = 색상
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tab 키를 누르면 노트에서 열기, 내보내기 및 모두 복사로 이동합니다.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
   *[other] 단어 { $count }개
}
# The line of "All books".
notebook-all-words = { $count ->
   *[other] 단어 { $count }개
} · 모든 서재
notebook-all-books = 모든 책
notebook-words-loading = 불러오는 중…
notebook-no-words-yet = 아직 단어가 없습니다
notebook-no-words-help = 리더에서 단어를 길게 눌러 찾아본 다음 내 단어장에 저장하십시오.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = 리더에서 단어를 길게 눌러 찾아본 다음 내 단어장에 저장하십시오. Kobo 또는 Kindle에 저장한 단어는 동기화할 때 들어옵니다. 동기화 페이지에서 기기 → { -brand-name } 방향을 검토하십시오.
notebook-go-to-sync = 동기화로 이동
notebook-no-words-hold = “{ $query }”을(를) 포함한 단어가 없습니다.
notebook-words-order = 최신순 · 단어를 클릭하면 전체 항목을 볼 수 있습니다
notebook-copy-all-words = 모두 복사
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = { $title }에서
notebook-no-entry = { $system ->
    [mac] 이 Mac의 사전에 항목이 없습니다.
   *[other] 이 컴퓨터의 사전에 항목이 없습니다.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = 준비된 사전이 없습니다. 설정 › 읽기 › 찾아보기에서 사전을 다운로드하십시오.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] 제거
    [1] 제거
   *[other] 단어 { $count }개 제거
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] { $word } 제거
    [1] { $word } 제거
   *[other] { $word } 단어 { $count }개 제거
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab 키를 누르면 { $remove }로 이동합니다.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [1] 내 단어장에서 { $word }을(를) 제거했습니다.
   *[other] 내 단어장에서 { $word } 단어 { $count }개를 제거했습니다.
}
