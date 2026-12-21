## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = { -brand-name }을 편하게 사용하기
intro-choices-lead = 도움이 되는 항목을 켜십시오. 각 변경 사항이 바로 표시됩니다.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = 앱과 책의 텍스트가 커집니다.
intro-easy-books = 책이 읽기 쉬운 서체와 넓은 간격으로 열립니다.
intro-stronger-contrast = 테두리와 선이 더 진해지고, 페이지가 고대비로 표시됩니다.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = 테두리와 선이 더 굵어지고, 페이지의 명암이 뚜렷해집니다.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = 페이지 말아 넘기기와 슬라이드가 없고, 3D 서재에서는 페이드를 사용합니다.
intro-shapes = 독서 상태와 오류에 모양 또는 단어가 함께 표시됩니다.
intro-same-choices = 설정 › 손쉬운 사용에도 같은 항목이 있습니다.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = 소개 건너뛰기
intro-next = 다음
intro-back = 뒤로
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = 뒤로 · ←
intro-next-tip = 다음 · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = 읽기 시작 · →
intro-go-to-library-tip = 내 서재로 이동 · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name } 소개, { $place }
# The place of a slide: "3 of 6".
intro-place = { $total }개 중 { $place }번째
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = 읽기 시작
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = 내 서재로 이동
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = 건너뛰기
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = 소개 건너뛰기

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = 책 찾기
intro-slide-search-sentence = “검색”에 입력하여 책을 찾거나, 화살표 키로 책 사이를 이동하십시오.
intro-slide-book-menu = 책 페이지
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = 책 페이지에서 “읽기”는 책을 열고, “…” 버튼은 책을 전자책 리더기로 보냅니다.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = 읽기
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = 화살표 키는 페이지를 넘기고, “가가”는 글자를 크게 합니다.
intro-slide-go-back = 돌아가기
intro-slide-go-back-sentence = 책 제목이 표시된 뒤로 버튼은 책에서 나가고, “서재”는 모든 책을 표시합니다.
intro-slide-sync-review = 전자책 리더기
intro-slide-sync-review-sentence = 전자책 리더기를 연결한 다음, { -brand-name }이 동기화하기 전에 각 변경 사항을 확인하십시오.
intro-slide-start = 시작
intro-slide-start-sentence = “책 추가”로 시작하거나, “calibre에서 가져오기”로 calibre 서재를 복사하십시오.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = 읽기
intro-picture-send = 기기로 보내기
intro-picture-private = 비공개로 읽기
intro-picture-edit = 세부 정보 편집…
intro-picture-size = 크기
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = 서재
intro-picture-notebook = 노트
intro-picture-review = 변경 사항 검토
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = 추가 · 하이라이트
intro-picture-reading-place = 읽던 위치: 34%
intro-picture-update-progress = 업데이트 · 진행률 18% → 22%
intro-picture-welcome = { -brand-name }에 오신 것을 환영합니다
intro-picture-add-books = 책 추가
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB, MOBI, AZW3, PDF 및 OEB 파일과 CBZ, CB7 및 CBT 만화.
intro-picture-import = calibre에서 가져오기
intro-picture-import-line = calibre 서재를 한 번만 복사합니다.
