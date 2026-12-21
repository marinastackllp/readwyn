## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = 讓 { -brand-name } 更容易使用
intro-choices-lead = 開啟對你有幫助的選項。每項變更都會立即顯示。
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = 放大應用程式和書籍中的文字。
intro-easy-books = 書籍以清晰的字體和更多間距打開。
intro-stronger-contrast = 更強的邊緣和線條，以及高對比的頁面。
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = 更粗的邊緣和線條，以及高對比的頁面。
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = 沒有捲頁和滑動效果，3D 書庫改用淡出。
intro-shapes = 閱讀狀態和錯誤會顯示形狀或文字。
intro-same-choices = 設定 › 輔助使用中有相同的選項。
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = 略過導覽
intro-next = 下一步
intro-back = 返回
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = 返回 · ←
intro-next-tip = 下一步 · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = 開始閱讀 · →
intro-go-to-library-tip = 前往我的書庫 · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name } 導覽，{ $place }
# The place of a slide: "3 of 6".
intro-place = 第 { $place } 頁，共 { $total } 頁
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = 開始閱讀
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = 前往我的書庫
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = 略過
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = 略過導覽

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = 尋找書籍
intro-slide-search-sentence = 在「搜尋」中輸入文字來尋找書籍，或用方向鍵瀏覽你的書籍。
intro-slide-book-menu = 書籍頁面
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = 在書籍頁面上，「閱讀」會打開書籍，「⋯」按鈕會將書籍傳送到你的電子書閱讀器。
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = 閱讀
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = 方向鍵可以翻頁，「Aa」可以讓字變大。
intro-slide-go-back = 返回
intro-slide-go-back-sentence = 帶有書名的返回按鈕會離開書籍，「書庫」會顯示你所有的書籍。
intro-slide-sync-review = 你的電子書閱讀器
intro-slide-sync-review-sentence = 連接你的電子書閱讀器，然後在 { -brand-name } 同步之前檢查每項變更。
intro-slide-start = 開始
intro-slide-start-sentence = 從「加入書籍」開始，或用「從 calibre 匯入」複製你的 calibre 書庫。

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = 閱讀
intro-picture-send = 傳送到裝置
intro-picture-private = 私密閱讀
intro-picture-edit = 編輯詳細資訊⋯
intro-picture-size = 大小
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = 書庫
intro-picture-notebook = 筆記本
intro-picture-review = 檢閱變更
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = 加入 · 螢光標記
intro-picture-reading-place = 閱讀位置：34%
intro-picture-update-progress = 更新 · 進度 18% → 22%
intro-picture-welcome = 歡迎使用 { -brand-name }
intro-picture-add-books = 加入書籍
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB、MOBI、AZW3、PDF 和 OEB 檔案，以及 CBZ、CB7 和 CBT 漫畫。
intro-picture-import = 從 calibre 匯入
intro-picture-import-line = 複製你的 calibre 書庫，只需一次。
