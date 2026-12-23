## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = 相同文件
health-match-same-edition = 相同版本
health-match-same-text = 相同文字
health-match-other-edition = 同一本书，不同版本
# The groups of the checks.
health-group-details = 详细信息
health-group-series = 系列
health-group-names = 名称
health-group-files = 文件
# The names of the checks.
health-check-missing-details = 缺少详细信息
health-check-small-cover = 封面过小
health-check-invalid-isbn = 无效 ISBN
health-check-series-gap = 系列缺号
health-check-series-same-number = 序号重复
health-check-series-order = 系列顺序
health-check-series-in-title = 书名中含系列
# The letter case: a text in capitals or in lower case.
health-check-case = 大小写
health-check-author-spellings = 同一作者，两种拼写
health-check-did-not-convert = 未能转换
health-check-partly-converted = 部分转换
health-check-broken-epub = 损坏的 EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = 这些图书在计入的字段中没有值。
health-about-small-cover = 封面高度不足 870 像素。
health-about-invalid-isbn = ISBN 的长度错误，或校验位错误。
health-about-series-gap = 书库中有该系列缺失序号之前和之后的图书。
health-about-series-same-number = 系列中有两本书的序号相同。
health-about-series-order = 系列序号的顺序与出版日期的顺序不同。
health-about-series-in-title = 这本书没有系列，但书名中含有系列信息。
health-about-case = 书名或作者全部为大写字母或全部为小写字母。
health-about-author-spellings = 两个作者名称在规范化后相同。
health-about-did-not-convert = 某个文件未能转换。转换器的后续版本会重试。
health-about-partly-converted = 文件只转换了一部分：转换器略去了超出限制的文本。转换器的后续版本会重试。
health-about-broken-epub = EPUB 的清单与文件不一致，或目录中的链接没有指向任何内容。
health-about-drm = EPUB 中有一个加密文件，且它不是经过混淆的字体。
# The fields that "Missing details" counts.
health-field-cover = 封面
health-field-description = 简介
health-field-isbn = ISBN
health-field-publisher = 出版社
health-field-published = 出版日期
health-field-language = 语言
health-field-genre = 类型
health-field-pages = 页数
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = 封面
health-missing-description = 简介
health-missing-isbn = ISBN
health-missing-publisher = 出版社
health-missing-published = 出版日期
health-missing-language = 语言
health-missing-genre = 类型
health-missing-pages = 页数
# The fields that a fix changes.
health-fix-title = 书名
health-fix-authors = 作者
health-fix-series = 系列

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = 修正大小写…
health-panel-use-one-name = 使用同一名称…
health-panel-move-to-series = 移到系列…
health-panel-from-the-kept-book = 来自保留的图书
health-panel-from-the-other-book = 来自另一本书
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · 保留的图书已有此文件
health-panel-comes-from-another-book = · 来自其他某本书
health-panel-comes-from-other-book = · 来自另一本书

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = 格式
health-rules-size = 大小
health-rules-added = 添加日期
health-rules-status = 状态
health-rules-highlights = 高亮
health-rules-shelves = 书架
health-rules-no-books-look-like-same = 没有图书看起来是同一本书。
health-rules-these-books-look-like-same = 这些图书看起来是同一本书。请将它们合并为一本，或标记为不是重复项。
health-rules-nothing-to-fix = 没有需要修正的内容。
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = 在目前已读取的文件中没有发现问题。
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = 已标记为不是重复项。
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = 隐藏已忽略项
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Open Library 和 Google Books 上都没有更高的封面。在封面更改之前，这本书不再列于“封面过小”中。
health-rules-fetch-metadata = 获取详细信息
health-rules-fetch-a-cover = 获取封面
health-rules-edit-details = 编辑详细信息
health-rules-fix-case = 修正大小写…
health-rules-move-to-series = 移到系列…
health-rules-fix-case-2 = 修正大小写
health-rules-each-title-author-capitals-lower = 每个全部为大写字母或全部为小写字母的书名和作者，都将改为标题式大小写。勾选要更改的内容。在你保存之前，不会更改任何内容。
health-rules-use-one-name = 使用同一名称
health-rules-these-are-two-spellings-one = 这是同一位作者的两种拼写。请选择每本书都使用的名称。
health-rules-move-to-series-2 = 移到系列
health-rules-series-information-moves-from-title = 系列信息将从书名移到系列中。勾选要更改的内容。在你保存之前，不会更改任何内容。
health-rules-save = 保存
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = 阅读记录
health-rules-identifiers = 标识符
health-rules-reading-data = 阅读数据
health-rules-data-status = 状态
health-rules-data-progress = 进度
health-rules-data-rating = 评分
health-rules-data-review = 书评
health-rules-data-bookmarks = 书签
health-rules-data-time-read = 阅读时长
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = 请选择如何处理此文件。
health-rules-choose-what-do-each-these = 请逐一选择如何处理这些文件。
health-rules-done = 完成
health-rules-add-to-that-book = 添加到那本书
health-rules-add-as-new-book = 添加为新图书
health-rules-skip = 跳过

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = 获取缺少的详细信息…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = 来自 Open Library 和 Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }”正在查找更好的封面。一次只能运行一项查找：请等待其结束。
   *[details] “{ $library }”正在获取缺少的详细信息。一次只能运行一项查找：请等待其结束。
}
health-fetch-search-details-stopped-error = 详细信息查找未完成就停止了。请重新开始查找。
health-fetch-starting-search-covers = 正在开始查找封面
health-fetch-starting-search-details = 正在开始查找详细信息
health-fetch-open-library-asks-one-request = Open Library 每秒只接受一个请求，因此需要一段时间。在你审阅详细信息之前，不会更改任何内容。
health-fetch-nothing-changes-until-you-review = 在你审阅之前，不会更改任何内容。
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = 书库中没有任何内容发生更改。
health-fetch-page-count = 页数
health-fetch-genres = 类型
health-fetch-published-date = 出版日期
health-fetch-no-source-knows-book = 没有来源收录这本书。
health-fetch-no-source-has-missing-fields = 没有来源提供缺少的字段。
health-fetch-save-details = 保存详细信息

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = 正在保存
health-screen-merging = 正在合并
health-screen-fetching-a-cover = 正在获取封面
health-screen-adding-books = 正在添加图书
health-screen-duplicates = 重复项
health-screen-checks = 检查
health-screen-library-health = 整理
health-screen-loading = 正在加载…
health-screen-fields-that-count = 计入的字段
health-screen-ignore-for-this-book = 对这本书忽略
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = 再次显示
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = 撤销
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · 两本书都有。请选择要保留的文件。
health-screen-files = 文件
health-screen-the-kept-book-gets = 保留的图书将获得
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = 其他图书没有阅读数据：只有它们的文件。
health-screen-status-progress-rating-review-kept = 保留的图书的状态、进度、评分和书评保持不变。
health-screen-compaction-frees-files-removed-book = 在设置 › 书库中点击“释放空间”后，已移除图书的文件才会从磁盘上删除。
health-screen-cancel = 取消
health-screen-merge = 合并
health-screen-nothing-to-change = 没有需要更改的内容。
health-screen-skip-all = 全部跳过
health-screen-not-duplicates = 不是重复项
health-screen-merge-2 = 合并副本…
health-screen-keep-this-book = 保留这本书

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = 正在保存详细信息
health-fetch-review-details = 审阅详细信息
health-fetch-stop = 停止
health-fetch-review-the-missing-details = 审阅缺少的详细信息

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = 已合并《{ $title }》的副本。
health-rules-saved-changes = { $count ->
   *[other] 已保存 { $count } 处更改。
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
   *[other] 已添加 { $books } 本书。
}
health-rules-added-files = { $files ->
   *[other] 已将 { $files } 个文件添加到其图书。
}
health-rules-added-books-and-files = 已添加 { $books ->
   *[other] { $books } 本书
}，已将 { $files ->
   *[other] { $files } 个文件添加到其图书
}。
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = 在读 · { $percent }%
health-rules-duplicates-first = 这些图书看起来是同一本书。请将它们合并为一本，或标记为不是重复项。仅显示 { $total } 组中的前 { $shown } 组。
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
   *[other] { $shown } 本书在计入的字段中没有值。
}
health-rules-findings = { $count ->
   *[other] { $shown } 个问题。
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = 已忽略 { $shown } 个。
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = 显示 { $shown } 个已忽略项
health-rules-no-taller-covers = { $count ->
   *[other] { $shown } 本书没有更高的封面。
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = 仅显示前 { $shown } 个。
health-rules-save-changes = { $count ->
   *[other] 保存 { $count } 处更改
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = 合并 { $count } 个副本
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }。请选择要保留的图书。它将获得{ $others ->
    [1] 另一本书的文件和阅读数据，另一本书将被移除
   *[other] 其他图书的文件和阅读数据，其他图书将被移除
}。
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
   *[other] { $count } 次阅读
}
health-rules-highlights-count = { $count ->
   *[other] { $count } 条高亮和笔记
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · 添加于 { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
   *[other] { $count } 本书看起来与你已有的图书相同
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
   *[other] 其他 { $count } 本书已加入书库。{ $each }
}
health-rules-review-summary = 要添加 { $adds } 个 · 要跳过 { $skips } 个
health-rules-add-files = { $count ->
   *[other] 添加 { $count } 个文件
}
health-rules-match-format = · { $format } · 看起来与你已有的图书相同：
health-rules-match-authors = { $authors } 著
health-rules-match-line = { $formats } · 添加于 { $date }
health-rules-add-note = 那本书已有 { $format }，因此无法将此文件添加到其中。

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = 正在获取缺少的详细信息 · 已完成 { $done }，共 { $count ->
   *[other] { $total } 本书
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = 已为 { $looked ->
   *[other] { $looked_shown } 本书
}中的 { $books } 本找到 { $fields ->
   *[other] { $fields_shown } 项缺少的详细信息
}
health-fetch-kept-not-found = 没有来源收录 { $count ->
   *[other] { $shown } 本书
}。
health-fetch-kept-no-values = 没有来源提供 { $count ->
   *[other] { $shown } 本书
}缺少的字段。
health-fetch-kept-failed = { $count ->
   *[other] { $shown } 本书
}的来源没有响应。
health-fetch-none = { $count ->
   *[other] 没有来源提供这 { $shown } 本书缺少的详细信息。
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
   *[other] 对于这 { $shown } 本书，来源没有响应。
}
health-fetch-review-subtitle = { $books ->
   *[other] { $books_shown } 本书
}的 { $fields ->
   *[other] { $fields_shown } 项缺少的详细信息
} · 仅限图书没有值的字段。在你保存之前，不会更改任何内容。
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = 低于 { $height } 像素：“整理”会将其列在“封面过小”下。
health-fetch-ticked = 已勾选 { $ticked } 项，共 { $count ->
   *[other] { $all } 项详细信息
}
health-fetch-save-count = { $count ->
   *[other] 保存 { $shown } 项详细信息
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
   *[other] 已保存 { $shown } 项详细信息。
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
   *[other] { $saved }获取后有 { $shown } 个字段已有值，将保留该值。
}
# The note while the panel reads the files of the library.
health-panel-reading-files = 正在读取书库中的文件：还剩 { $left } 个。
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
   *[other] 有 { $shown } 个文件尚未读取。在 { $name } 上打开此面板之前，检查会将其排除。
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
   *[other] 有 { $shown } 个文件尚未读取。检查会将其排除。
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
   *[other] { $count } 本书
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = 来自《{ $title }》
