health-match-same-file = 相同文件
health-match-same-edition = 相同版本
health-match-same-text = 相同文字
health-match-other-edition = 同一本书，不同版本
health-group-details = 详细信息
health-group-series = 系列
health-group-names = 名称
health-group-files = 文件
health-check-missing-details = 缺少详细信息
health-check-small-cover = 封面过小
health-check-invalid-isbn = 无效 ISBN
health-check-series-gap = 系列缺号
health-check-series-same-number = 序号重复
health-check-series-order = 系列顺序
health-check-series-in-title = 书名中含系列
health-check-case = 大小写
health-check-author-spellings = 同一作者，两种拼写
health-check-did-not-convert = 未能转换
health-check-partly-converted = 部分转换
health-check-broken-epub = 损坏的 EPUB
health-check-drm = DRM
health-about-missing-details = 这些图书在计入的字段中没有值。
health-about-small-cover = 封面高度不足 870 像素。
health-about-invalid-isbn = ISBN 的长度错误、校验位错误，或是没有任何书使用的号码。
health-about-series-gap = 书库中有该系列缺失序号之前和之后的图书。
health-about-series-same-number = 系列中有两本书的序号相同。
health-about-series-order = 系列序号的顺序与出版日期的顺序不同。
health-about-series-in-title = 这本书没有系列，但书名中含有系列信息。
health-about-case = 书名或作者全部为大写字母或全部为小写字母。
health-about-author-spellings = 两个作者名称在规范化后相同。
health-about-did-not-convert = 某个文件未能转换。转换器的后续版本会重试。
health-about-converted-in-part = 文件只转换了一部分：转换器略去了图书的一部分。转换器的后续版本会重试。
health-about-broken-epub = EPUB 的清单与文件不一致，或目录中的链接没有指向任何内容。
health-about-drm = EPUB 中有一个加密文件，且它不是经过混淆的字体。
health-field-cover = 封面
health-field-description = 简介
health-field-isbn = ISBN
health-field-publisher = 出版社
health-field-published = 出版日期
health-field-language = 语言
health-field-genre = 类型
health-field-pages = 页数
health-missing-cover = 封面
health-missing-description = 简介
health-missing-isbn = ISBN
health-missing-publisher = 出版社
health-missing-published = 出版日期
health-missing-language = 语言
health-missing-genre = 类型
health-missing-pages = 页数
health-fix-title = 书名
health-fix-authors = 作者
health-fix-series = 系列

health-panel-fix-case = 修正大小写…
health-panel-use-one-name = 使用同一名称…
health-panel-move-to-series = 移到系列…
health-panel-from-the-kept-book = 来自保留的图书
health-panel-from-the-other-book = 来自另一本书
health-panel-kept-book-has = · 保留的图书已有此文件
health-panel-comes-from-another-book = · 来自其他某本书
health-panel-comes-from-other-book = · 来自另一本书

health-rules-formats = 格式
health-rules-size = 大小
health-rules-added = 添加日期
health-rules-status = 状态
health-rules-highlights = 高亮
health-rules-shelves = 书架
health-rules-no-books-look-like-same = 没有图书看起来是同一本书。
health-rules-these-books-look-like-same = 这些图书看起来是同一本书。请将它们合并为一本，或标记为不是重复项。
health-rules-nothing-to-fix = 没有需要修正的内容。
health-rules-nothing-found-so-far = 在目前已读取的文件中没有发现问题。
health-rules-marked-not-duplicates = 已标记为不是重复项。
health-rules-hide-ignored = 隐藏已忽略项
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

health-fetch-fetch-missing-details = 获取缺少的详细信息…
health-fetch-selection-line = 来自 Open Library 和 Google Books
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }”正在查找更好的封面。一次只能运行一项查找：请等待其结束。
   *[details] “{ $library }”正在获取缺少的详细信息。一次只能运行一项查找：请等待其结束。
}
health-fetch-replace-title = { $kind ->
    [covers] 要替换你尚未审阅的封面吗？
   *[details] 要替换你尚未审阅的详细信息吗？
}
health-fetch-replace-text = { $kind ->
    [covers] { $count ->
       *[other] 上次查找找到的 { $shown } 张更好的封面尚未加入书库。如果重新查找，将无法再审阅这些封面。
    }
   *[details] { $count ->
       *[other] 上次查找找到的 { $shown } 项缺少的详细信息尚未加入书库。如果重新查找，将无法再审阅这些详细信息。
    }
}
health-fetch-replace-search = 重新查找
health-fetch-replace-cancel = 取消
health-fetch-search-details-stopped-error = 详细信息查找未完成就停止了。请重新开始查找。
health-fetch-starting-search-covers = 正在开始查找封面
health-fetch-starting-search-details = 正在开始查找详细信息
health-fetch-open-library-asks-one-request = Open Library 每秒只接受一个请求，因此需要一段时间。在你审阅详细信息之前，不会更改任何内容。
health-fetch-nothing-changes-until-you-review = 在你审阅之前，不会更改任何内容。
health-fetch-none-nothing-changed = 书库中没有任何内容发生更改。
health-fetch-page-count = 页数
health-fetch-genres = 类型
health-fetch-published-date = 出版日期
health-fetch-no-source-knows-book = 没有来源收录这本书。
health-fetch-no-source-has-missing-fields = 没有来源提供缺少的字段。
health-fetch-save-details = 保存详细信息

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
health-screen-show-again = 再次显示
health-screen-undo = 撤销
health-screen-both-books-have-one-choose = · 两本书都有。请选择要保留的文件。
health-screen-files = 文件
health-screen-the-kept-book-gets = 保留的图书将获得
health-screen-no-reading-data-other-books = 其他图书没有阅读数据：只有它们的文件。
health-screen-status-progress-rating-review-kept = 保留的图书的状态、进度、评分和书评保持不变。
health-rules-status-rating-review-kept = 保留的图书的状态、评分和书评保持不变。
health-screen-progress = 进度
health-rules-choose-progress = 保留的图书的进度为 { $percent }，另一本书读得更多。请选择要保留的进度。
health-rules-progress-of-a-book = 进度：{ $percent }
health-screen-compaction-frees-files-removed-book = 在设置 › 书库中点击“释放空间”后，已移除图书的文件才会从磁盘上删除。
health-screen-cancel = 取消
health-screen-merge = 合并
health-screen-nothing-to-change = 没有需要更改的内容。
health-screen-skip-all = 全部跳过
health-screen-not-duplicates = 不是重复项
health-screen-merge-2 = 合并副本…
health-screen-keep-this-book = 保留这本书

health-fetch-saving-the-details = 正在保存详细信息
health-fetch-review-details = 审阅详细信息
health-fetch-stop = 停止
health-fetch-review-the-missing-details = 审阅缺少的详细信息

health-rules-merged = 已合并《{ $title }》的副本。
health-rules-saved-changes = { $count ->
   *[other] 已保存 { $count } 处更改。
}
health-rules-added-books = { $books ->
   *[other] 已添加 { $books } 本书。
}
health-rules-added-files = { $files ->
   *[other] 已将 { $files } 个文件添加到其图书。
}
health-rules-added-files-to = { $files ->
   *[other] 已将 { $files } 个文件添加到 { $library } 中的对应图书。
}
health-rules-added-books-and-files = 已添加 { $books ->
   *[other] { $books } 本书
}，已将 { $files ->
   *[other] { $files } 个文件添加到其图书
}。
health-rules-reading-percent = 在读 · { $percent }%
health-rules-duplicates-first = 这些图书看起来是同一本书。请将它们合并为一本，或标记为不是重复项。仅显示 { $total } 组中的前 { $shown } 组。
health-rules-books-no-value = { $count ->
   *[other] { $shown } 本书在计入的字段中没有值。
}
health-rules-findings = { $count ->
   *[other] { $shown } 个问题。
}
health-rules-ignored = 已忽略 { $shown } 个。
health-rules-show-ignored = 显示 { $shown } 个已忽略项
health-rules-no-taller-covers = { $count ->
   *[other] { $shown } 本书没有更高的封面。
}
health-rules-first-show = 仅显示前 { $shown } 个。
health-rules-save-changes = { $count ->
   *[other] 保存 { $count } 处更改
}
health-rules-merge-title = 合并 { $count } 个副本
health-rules-merge-line = { $title } · { $strength }。请选择要保留的图书。它将获得{ $others ->
    [1] 另一本书的文件和阅读数据，另一本书将被移除
   *[other] 其他图书的文件和阅读数据，其他图书将被移除
}。
health-rules-reads-count = { $count ->
   *[other] { $count } 次阅读
}
health-rules-highlights-count = { $count ->
   *[other] { $count } 条高亮和笔记
}
health-rules-file-added = { $size } · 添加于 { $date }
health-rules-review-title = { $count ->
   *[other] { $count } 本书看起来与你已有的图书相同
}
health-rules-others-in = { $count ->
   *[other] 其他 { $count } 本书已加入书库。{ $each }
}
health-rules-review-library = { $count ->
   *[other] 文件的目标书库是 { $library }。
}
health-rules-review-summary = 要添加 { $adds } 个 · 要跳过 { $skips } 个
health-rules-add-files = { $count ->
   *[other] 添加 { $count } 个文件
}
health-rules-match-format = · { $format } · 看起来与你已有的图书相同：
health-rules-match-authors = { $authors } 著
health-rules-match-line = { $formats } · 添加于 { $date }
health-rules-add-note = 那本书已有 { $format }，因此无法将此文件添加到其中。

health-fetch-running = 正在获取缺少的详细信息 · 已完成 { $done }，共 { $count ->
   *[other] { $total } 本书
}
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
health-fetch-none-failed = { $count ->
   *[other] 对于这 { $shown } 本书，来源没有响应。
}
health-fetch-review-subtitle = { $books ->
   *[other] { $books_shown } 本书
}的 { $fields ->
   *[other] { $fields_shown } 项缺少的详细信息
} · 仅限图书没有值的字段。在你保存之前，不会更改任何内容。
health-fetch-small-cover = 低于 { $height } 像素：“整理”会将其列在“封面过小”下。
health-fetch-ticked = 已勾选 { $ticked } 项，共 { $count ->
   *[other] { $all } 项详细信息
}
health-fetch-save-count = { $count ->
   *[other] 保存 { $shown } 项详细信息
}
health-fetch-saved = { $count ->
   *[other] 已保存 { $shown } 项详细信息。
}
health-fetch-saved-left-out = { $count ->
   *[other] { $saved }有 { $shown } 项详细信息未保存：字段已有值。
}
health-fetch-covers-gone = { $count ->
   *[other] 有 { $shown } 张封面未能保存。请重新获取。
}
health-panel-reading-files = 正在读取书库中的文件：还剩 { $left } 个。
health-panel-files-not-read = { $count ->
   *[other] 有 { $shown } 个文件尚未读取。在 { $name } 上打开此面板之前，检查会将其排除。
}
health-panel-files-not-read-headless = { $count ->
   *[other] 有 { $shown } 个文件尚未读取。检查会将其排除。
}
health-panel-books = { $count ->
   *[other] { $count } 本书
}
health-panel-from-book = 来自《{ $title }》
health-not-merged = 图书未能合并。{ $reason }
health-cover-not-fetched = 未能获取封面。{ $reason }
health-fetch-not-loaded = 无法加载找到的详细信息。{ $reason }
health-files-not-checked = 未能检查图书的文件。{ $reason }
health-finding-not-changed = 列表未更改。{ $reason }
health-mark-not-changed = { -brand-name } 无法保存这些图书是否为重复项。{ $reason }
health-not-loaded = 无法加载“整理”。{ $reason }
health-preview-not-loaded = 无法加载更改的预览。{ $reason }
health-search-not-started = 查找未开始。{ $reason }
health-fetch-details-stopped = 详细信息查找已停止。{ $reason }
