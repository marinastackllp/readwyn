notebook-format-markdown = Markdown
notebook-format-plain-text = 纯文本
notebook-export-file = { $title } - 高亮.{ $extension }
notebook-untitled = 无标题
notebook-word-in-book = ，出自《{ $title }》

notebook-title = 笔记本
notebook-tab-highlights = 高亮
notebook-tab-words = 我的生词
notebook-search-highlights = 搜索高亮和笔记
notebook-search-words = 搜索我的生词
notebook-export = 导出
notebook-exported = 已导出。
notebook-exported-file = 已导出“{ $file }”。
notebook-show-in-folder = { $system ->
    [mac] 在访达中显示
    [windows] 在文件资源管理器中显示
   *[other] 在文件夹中显示
}
notebook-exported-spoken = 已将“{ $file }”保存到 { $folder }。
notebook-export-chooser-opens = 正在 { $folder } 中打开文件选择器…
notebook-could-not-save = 文件未保存。请选择其他文件夹，然后重试。
notebook-copy-all-highlights = 全部复制
notebook-open-book = 打开图书
notebook-opening-book = 正在打开图书
notebook-not-offline = 这本书不可离线使用。它的书库恢复连接后即可打开。

notebook-book-line = { $highlights ->
   *[other] { $highlights } 条高亮
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights } 条高亮
} · { $notes ->
   *[other] { $notes } 条笔记
}
notebook-chip-all = 全部 { $count }
notebook-source-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
notebook-from-a-kobo = { $maker }
notebook-unplaced = { $system ->
    [mac] 这些高亮来自 { $from }。这台 Mac 上的副本是另一个版本，没有这些高亮的文字，因此它们没有页码，也没有上下文。它们会保留在笔记本中和设备上。
   *[other] 这些高亮来自 { $from }。这台电脑上的副本是另一个版本，没有这些高亮的文字，因此它们没有页码，也没有上下文。它们会保留在笔记本中和设备上。
}
notebook-unplaced-tolino = 这些高亮来自 Tolino。notes.txt 文件没有提供它们在书中的位置，而且它们的标记文本在书中并非恰好出现一次，因此它们没有页码，也没有上下文。它们仍保留在笔记本中。
notebook-matches = { $count ->
   *[other] { $count } 个匹配项
}
notebook-no-hits = 没有包含“{ $query }”的高亮或笔记。
notebook-no-highlights-yet = 还没有高亮。请在阅读器中高亮文字，或同步设备。
notebook-loading = 正在加载…
notebook-highlights-not-loaded = 无法加载高亮
notebook-try-again = 重试
notebook-highlight-spoken = { $colour }高亮
notebook-highlight-spoken-page = { $colour }高亮，{ $page }
notebook-highlight-spoken-note = { $highlight }。笔记：{ $note }
notebook-page-spoken = 第 { $page } 页
notebook-page-estimated-spoken = 大约第 { $page } 页
notebook-percent-spoken = 大约在 { $percent }% 处
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上方向键和下方向键可在高亮之间移动，按 Return 键可转到它的操作。
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }：“{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
   *[other] 导出 { $count } 条高亮
}
notebook-highlight-colour = 颜色：{ $colour }
notebook-colour-menu = 颜色
notebook-book-first-row = { $highlight }按 Shift+Tab 可转到“在笔记本中打开”、“导出”和“全部复制”。

notebook-words = { $count ->
   *[other] { $count } 个词
}
notebook-all-words = { $count ->
   *[other] { $count } 个词
} · 所有书库
notebook-all-books = 所有图书
notebook-words-loading = 正在加载…
notebook-words-not-loaded = 无法加载词
notebook-no-words-yet = 还没有词
notebook-no-words-help = 在阅读器中按住一个词即可查询，然后将它保存到我的生词。
notebook-no-words-help-sync = 在阅读器中按住一个词即可查询，然后将它保存到我的生词。在 Kobo 或 Kindle 上保存的词会随同步传入：请在同步页面上审阅“设备 → { -brand-name }”。
notebook-go-to-sync = 前往同步
notebook-no-words-hold = 没有包含“{ $query }”的词。
notebook-words-order = 最新的在前 · 点击一个词以查看完整条目
notebook-copy-all-words = 全部复制
notebook-term-in-book = 出自《{ $title }》
notebook-no-entry = { $system ->
    [mac] 这台 Mac 上的词典中没有条目。
   *[other] 这台电脑上的词典中没有条目。
}
notebook-no-dictionary = 没有可用的词典。请在设置 › 阅读 › 查询中下载词典。
notebook-remove-words = { $count ->
    [0] 移除
    [1] 移除
   *[other] 移除 { $count } 个词
}
notebook-remove-words-name = { $count ->
    [0] 移除 { $word }
    [1] 移除 { $word }
   *[other] 移除 { $count } 个词（{ $word }）
}
notebook-word-remove-keys = 按 Tab 键可转到“{ $remove }”。
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
   *[other] 已从我的生词中移除 { $count } 个词（{ $word }）。
}
notebook-not-exported = 高亮未导出。{ $reason }
notebook-word-not-spoken = 未能朗读该词。{ $reason }
notebook-words-not-loaded-reason = 无法加载词。{ $reason }
