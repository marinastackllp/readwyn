## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = 让 { -brand-name } 更适合你
intro-choices-lead = 开启对你有帮助的选项。每处更改都会立即显示。
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = 应用和图书中的文字更大。
intro-easy-books = 图书以清晰的字体和更宽松的间距打开。
intro-stronger-contrast = 更强的边缘和线条，以及高对比度的页面。
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = 加粗的边缘和线条，以及高对比度的页面。
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = 没有卷曲翻页，没有滑动，3D 书库中使用淡入淡出。
intro-shapes = 阅读状态和错误会显示形状或文字。
intro-same-choices = 设置 › 辅助功能中有相同的选项。
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = 跳过介绍
intro-next = 下一步
intro-back = 上一步
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = 上一步 · ←
intro-next-tip = 下一步 · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = 开始阅读 · →
intro-go-to-library-tip = 前往我的书库 · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name } 介绍，{ $place }
# The place of a slide: "3 of 6".
intro-place = 第 { $place } 张，共 { $total } 张
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = 开始阅读
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = 前往我的书库
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = 跳过
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = 跳过介绍

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = 查找图书
intro-slide-search-sentence = 在“搜索”中输入文字以查找图书，或使用方向键浏览你的图书。
intro-slide-book-menu = 图书页面
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = 在图书页面上，“阅读”会打开这本书，“⋯”按钮会将它发送到你的电子阅读器。
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = 阅读
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = 方向键用于翻页，“Aa”可以让文字变大。
intro-slide-go-back = 返回
intro-slide-go-back-sentence = 带有书名的返回按钮会离开这本书，“书库”会显示你的所有图书。
intro-slide-sync-review = 你的电子阅读器
intro-slide-sync-review-sentence = 插入你的电子阅读器，然后在 { -brand-name } 同步之前检查每处更改。
intro-slide-start = 开始
intro-slide-start-sentence = 从“添加图书”开始，或用“从 calibre 导入”复制你的 calibre 书库。

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = 阅读
intro-picture-send = 发送到设备
intro-picture-private = 私密阅读
intro-picture-edit = 编辑详细信息…
intro-picture-size = 大小
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = 书库
intro-picture-notebook = 笔记本
intro-picture-review = 审阅更改
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = 添加 · 高亮
intro-picture-reading-place = 阅读位置：34%
intro-picture-update-progress = 更新 · 进度 18% → 22%
intro-picture-welcome = 欢迎使用 { -brand-name }
intro-picture-add-books = 添加图书
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB、MOBI、AZW3、PDF 和 OEB 文件，以及 CBZ、CB7 和 CBT 漫画。
intro-picture-import = 从 calibre 导入
intro-picture-import-line = 一次性复制你的 calibre 书库。
