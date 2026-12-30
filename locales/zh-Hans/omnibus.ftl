omnibus-books = { $count ->
   *[other] { $shown } 本书
}
omnibus-pages = { $count ->
   *[other] { $shown } 页
}
omnibus-more-actions = 更多操作
omnibus-cancel = 取消

omnibus-merge-menu = 合并为一本书…
omnibus-merge-line = 由这 { $books }生成一本新书
omnibus-merge-needs-epub = 每本书都需要 EPUB
omnibus-merge-needs-two = 选择至少两本书
omnibus-reading-books = 正在读取图书
omnibus-merge-title = 合并为一本书
omnibus-heading-many-authors = { $books } · { $first }、{ $second } 和另外 { $others ->
   *[other] { $others } 位作者
}
omnibus-books-in-order = 图书（按顺序）
omnibus-move-up = 上移
omnibus-move-down = 下移
omnibus-title = 书名
omnibus-authors = 作者
omnibus-add-author = 添加作者
omnibus-series = 系列
omnibus-series-none = 无
omnibus-number = 系列序号
omnibus-change-cover = 更改封面
omnibus-no-cover = 无封面
omnibus-cover-of = 《{ $title }》的封面
omnibus-cover-pages = 每本书以其封面开头
omnibus-cover-pages-line = 每本书都从自己的封面页开始。
omnibus-remove-books = 移除被合并的图书
omnibus-remove-books-on = 开：这 { $count } 本书及其高亮、进度和阅读记录将被移除。
omnibus-remove-books-off = 关：这 { $count } 本书及其高亮、进度和阅读记录将保留。
omnibus-summary = 新书将获得一个 EPUB 文件，目录中每本书各有一个条目。
omnibus-summary-pages = 新书将获得一个 EPUB 文件，目录中每本书各有一个条目。约 { $pages }。
omnibus-merge = 合并 { $books }
omnibus-title-needed = 请为新书输入书名。
omnibus-number-invalid = 系列序号不是数字。请输入数字，例如 2 或 2.5。
omnibus-merging = 正在合并图书
omnibus-merged = 已将 { $books }合并为《{ $title }》。

omnibus-reading-contents = 正在读取目录
omnibus-no-entry-to-split = 这本书没有可用于拆分的目录条目。
omnibus-split-title = 拆分为多本书
omnibus-split-help = 勾选每个作为新书开头的条目。每本书一直延续到下一个勾选的条目。每本新书都使用这本书的作者，且没有封面。
omnibus-part-title = 新书的书名
omnibus-part-checked-spoken = 已勾选。按 Tab 键可转到新书的书名。
omnibus-split-count = 第 { $number } 本 · 约 { $pages }
omnibus-before-entry = { $entry } 位于第一个勾选的条目之前：它不在任何新书中。
omnibus-before-text = 第一个勾选的条目之前的文字不在任何新书中。
omnibus-before-entries = 第一个勾选的条目之前的条目不在任何新书中。
omnibus-remove-source = 移除原书
omnibus-remove-source-on = 开：《{ $title }》及其高亮、进度和阅读记录将被移除。
omnibus-remove-source-off = 关：《{ $title }》及其高亮、进度和阅读记录将保留。
omnibus-new-books = { $count ->
   *[other] { $shown } 本新书。
}
omnibus-note-source-goes = 原书将被移除。
omnibus-note-source-stays = 原书保持不变。
omnibus-split = 拆分为 { $books }
omnibus-check-an-entry = 请勾选一个条目以开始新书。
omnibus-part-title-needed = 请为从“{ $entry }”开始的书输入书名。
omnibus-splitting = 正在拆分图书
omnibus-made = 已从《{ $title }》生成 { $books }。
omnibus-contents-not-loaded = 无法加载图书的目录。{ $reason }
omnibus-not-merged = 图书未合并。{ $reason }
omnibus-not-split = 图书未拆分。{ $reason }
