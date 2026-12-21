## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = 서재
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = 서재로 돌아가기
comic-back-to-book = 책으로 돌아가기
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = { $title }(으)로 돌아가기
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = 다시 맞추기 · { $shortcut }
comic-fit-page = 페이지 맞추기
comic-fit-width = 너비 맞추기
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = 오른쪽에서 왼쪽으로
comic-right-to-left-spoken = 이 만화는 오른쪽에서 왼쪽으로 읽습니다
# The pill of private reading, and its text for a screen reader.
comic-private = 비공개 읽기 · 아무것도 저장되지 않음
comic-private-spoken = 비공개 읽기: 아무것도 저장되지 않음

### The pages.

comic-page-cant-be-shown = 이 페이지를 표시할 수 없습니다
# The buttons at the sides of the page, for a screen reader.
comic-next-page = 다음 페이지
comic-previous-page = 이전 페이지
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = { $page }/{ $total }페이지
comic-pages = { $first }~{ $last }/{ $total }페이지
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = { $page }페이지
comic-page-spread-spoken = { $page }페이지, 양면 펼침면
comic-place-spread-spoken = { $place }, 양면 펼침면
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. 이 페이지는 이미지입니다.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = 오른쪽 화살표 키, Page Down 키 또는 Space 키를 누르면 다음 페이지로 넘어가고, 왼쪽 화살표 키 또는 Page Up 키를 누르면 이전 페이지로 돌아갑니다. 위쪽 및 아래쪽 화살표 키로 확대한 페이지를 움직입니다. { $bookmark } 키를 누르면 페이지에 책갈피를 추가합니다. { $toolbar } 키를 누르면 도구 막대로 이동하고, 도구 막대에서 Escape 키를 누르면 페이지로 돌아옵니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = 이 만화는 오른쪽에서 왼쪽으로 읽습니다. 왼쪽 화살표 키, Page Down 키 또는 Space 키를 누르면 다음 페이지로 넘어가고, 오른쪽 화살표 키 또는 Page Up 키를 누르면 이전 페이지로 돌아갑니다. 위쪽 및 아래쪽 화살표 키로 확대한 페이지를 움직입니다. { $bookmark } 키를 누르면 페이지에 책갈피를 추가합니다. { $toolbar } 키를 누르면 도구 막대로 이동하고, 도구 막대에서 Escape 키를 누르면 페이지로 돌아옵니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = 책의 끝
comic-start-of-book = 책의 처음
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = { $time } 남음
comic-time-minutes = { $minutes }분
comic-time-hours = { $hours }시간
comic-time-hours-minutes = { $hours }시간 { $minutes }분

### The bookmarks.

# The button of the top bar.
comic-bookmarks = 책갈피
# The head of the panel.
comic-bookmarks-title = 책갈피
# The tooltip of the close button of the panel.
comic-bookmarks-close = 닫기
# A row of the list: "Page 12".
comic-bookmark-page = { $page }페이지
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = 이 페이지
# The tooltip of the remove button of a row.
comic-bookmark-remove = 책갈피 제거
# The line of the empty list.
comic-bookmarks-private = 비공개 읽기는 책갈피를 저장하지 않습니다.
comic-bookmarks-press = 이 페이지에 책갈피를 추가하려면 { $shortcut } 키를 누르십시오.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = 만화에서의 위치
