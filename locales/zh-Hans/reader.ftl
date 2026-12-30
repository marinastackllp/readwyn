reader-image-no-description = 没有描述的图像

reader-page-document = 页面
reader-scroll-document = 滚动视图

reader-math-part = { $words } { $role }

reader-track = 书中位置

reader-page-line = 第 { $page } 页，共 { $total } 页
reader-page-line-counting = 第 { $page } 页，共 … 页
reader-spoken-place = { $pages }，{ $percent }
reader-spoken-page-of = 第 { $page } 页，共 { $total } 页
reader-spoken-page-counting = 第 { $page } 页
reader-spoken-pages-of = 第 { $first } 至 { $last } 页，共 { $total } 页
reader-spoken-pages-counting = 第 { $first } 至 { $last } 页
reader-spoken-place-in-view = { $view }：{ $place }
reader-spoken-place-in-view-counting = { $view }：{ $place }。此视图的页数将重新统计。
reader-pages-view = 分页视图
reader-spoken-place-caret = { $place }。这一行在第 { $page } 页。
reader-page-no-text = 此页没有文字
reader-page-images-no-text = { $count ->
   *[other] { $count } 张图像，此页没有文字
}

reader-add-target-books = { $count ->
   *[other] { $count } 本书
}
reader-add-to-library = 添加到 { $library }
reader-file-place-not-saved = 你的阅读位置未保存
reader-file-place-not-saved-until-add = 在你添加这本书之前，你的阅读位置不会保存
reader-file-no-highlights = 添加这本书以保留高亮
reader-file-no-bookmark-tip = 将这本书添加到书库以保留书签
reader-file-no-bookmarks = 将这本书添加到书库以保留书签。
reader-opened-from-own = 已从 { $library } 打开。
reader-opened-from-named = 已从你的 { $library } 打开。
reader-opened-from = 已从你的 { $library } 书库打开。
reader-opened-at-device-place = 已打开到你在 { $device } 上的阅读位置。
reader-other-files = { $count ->
    [1] { -brand-name } 一次只能打开一本书。另一个文件未打开。请单独打开它。
   *[other] { -brand-name } 一次只能打开一本书。另外 { $count } 个文件未打开。请单独打开每个文件。
}

reader-pages-left-chapter = { $count ->
   *[other] 本章还剩 { $shown } 页
}
reader-pages-left-chapter-last = 本章最后一页
reader-pages-left-book = { $count ->
   *[other] 全书还剩 { $shown } 页
}
reader-private-nothing-saved = 没有保存任何内容
reader-private-saved-page = 你保存的阅读位置仍在第 { $page } 页
reader-private-saved-place = 你保存的阅读位置保持不变
reader-back-to-place = 返回{ $place }

reader-bookmark-page = 第 { $page } 页
reader-bookmark-page-here = 第 { $page } 页 · 本页
reader-bookmark-here = 本页
reader-bookmark-tip-private = 私密阅读时没有书签
reader-bookmark-tip-remove = 移除书签 · { $shortcut }
reader-bookmark-tip-add = 添加书签 · { $shortcut }
reader-full-screen = 全屏
reader-full-screen-tip = 全屏 · { $shortcut }
reader-full-screen-exit = 退出全屏
reader-full-screen-exit-tip = 退出全屏 · { $shortcut }
reader-full-screen-spoken = 全屏。工具栏和页脚已隐藏。按 { $shortcut } 可退出全屏。
reader-full-screen-left = 已退出全屏。
reader-bookmark-marks-page = 标记第 { $page } 页
reader-bookmarks-empty-private = 私密阅读不保存书签。
reader-bookmarks-empty-place = 按 { $shortcut } 标记此位置。
reader-bookmarks-empty-page = 按 { $shortcut } 标记此页。

reader-contents-page-here = { $page } · 当前位置
reader-contents-here = 当前位置

reader-find-no-matches = 无匹配项
reader-find-position = { $current } / { $count }
reader-find-matches = { $count ->
   *[other] { $shown } 个匹配项
}
reader-find-count = { $count ->
   *[other] { $shown } 个匹配项 · 不区分大小写，也匹配词中的部分
}
reader-find-place-page = 第 { $page } 页

reader-lookup-download = 下载 { $name }
reader-lookup-stop = 停止
reader-lookup-try-again = 重试
reader-lookup-not-ready = 没有可用的词典
reader-lookup-downloading = 正在下载 { $name }
reader-lookup-ready = { $name } 已就绪
reader-lookup-stop-spoken = 停止下载 { $name }
reader-lookup-getting-ready-spoken = 正在准备 { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows 没有自带的词典。
   *[other] Linux 没有自带的词典。
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows 没有自带的词典。{ $offer }
   *[other] Linux 没有自带的词典。{ $offer }
}
reader-lookup-offer = { $name } 可离线使用。
reader-lookup-offer-language = { $name } 可离线使用，语言为{ $language }。
reader-lookup-offer-size = { $name } 可离线使用：只需下载一次，约 { $size }。
reader-lookup-offer-language-size = { $name } 可离线使用，语言为{ $language }：只需下载一次，约 { $size }。
reader-lookup-speaking-voice = 正在朗读，{ $voice }
reader-lookup-speaking = 正在朗读

reader-footnote-title-label = 注释 { $label }
reader-footnote-title = 注释
reader-open-away = 《{ $title }》不可离线使用。它的书库恢复连接后即可打开。
reader-open-away-no-title = 这本书不可离线使用。它的书库恢复连接后即可打开。
reader-key-selected = { $words }，已选择
reader-end-of-book = 已到书末
reader-start-of-book = 已到书的开头
reader-caret-cell = 第 { $row } 行，第 { $column } 列
reader-caret-cell-header = 第 { $row } 行，第 { $column } 列，{ $header }
reader-caret-highlight = { $colour }高亮
reader-caret-cell-highlight = { $cell }。{ $highlight }
reader-look-up-label = 查询“{ $text }”
reader-find-label = 在书中查找“{ $text }”

reader-text-size = { $size } pt
reader-spacing-normal = 正常
reader-spacing-custom = 自定义
reader-font-failed = 无法添加“{ $name }”。{ $reason }

reader-private = 私密阅读 · 没有保存任何内容
reader-private-spoken = 私密阅读：没有保存任何内容
reader-back-library = 书库
reader-back-library-tip = 返回书库
reader-back-book-tip = 返回图书页面
reader-back-book-spoken = 返回 { $title }
reader-back-book-spoken-tip = 关闭这本书，并返回你打开它的位置
reader-aa = Aa
reader-contents = 目录
reader-find = 查找
reader-find-tip = 在这本书中查找 { $shortcut }
reader-text = 文字
reader-text-tip = 文字和布局
reader-contents-holds = 章节和书签
reader-text-holds = 大小、页面颜色、样式、字体、间距和布局
reader-keys-spoken = 上方向键和下方向键可朗读一行。按 Page Down 可翻页。按 Tab 键可转到下一个链接或注释，按 Return 键可打开它。按住 Shift 并按方向键可选择文字，按 { $word } 可选择一个词。按 { $start } 可转到书的开头，按 { $end } 可转到书的末尾。按 { $page } 可按页码前往某一页。按 { $menu } 可打开文字的菜单。按 { $toolbar } 可转到工具栏。{ $tab ->
    [highlights] 按 { $highlights } 可打开这本书的高亮。按 F1 可再次听到这些按键。
   *[none] 按 F1 可再次听到这些按键。
}
reader-previous-page = 上一页
reader-next-page = 下一页
reader-loading = 正在加载…

reader-contents-close = 关闭
reader-contents-close-spoken = 关闭目录面板
reader-contents-tab = 目录
reader-bookmarks-tab = 书签
reader-contents-no-match = 没有此名称的章节
reader-contents-filter-spoken = { $count ->
   *[other] { $count } 章，首个：{ $first }。下方向键可转到。
}
reader-contents-panel = 目录
reader-contents-tabs = 目录和书签
reader-contents-panel-spoken = 面板顶部有“目录”和“书签”标签页。
reader-contents-row-page = { $title }，第 { $page } 页
reader-contents-row-page-here = { $title }，第 { $page } 页，当前位置
reader-contents-row-here = { $title }，当前位置
reader-contents-parts = { $title } 的各部分
reader-bookmarks-none = 还没有书签
reader-bookmark-remove-tip = 移除书签
reader-bookmark-row-spoken = { $title }，{ $page }，{ $date }
reader-bookmark-row-spoken-no-page = { $title }，{ $date }
reader-bookmark-row-remove-hint = 按 Tab 键或 { $menu } 可转到“移除”。
reader-bookmark-row-described = { $passage }。{ $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = 已移除书签
reader-bookmark-remove-spoken = 移除书签：{ $title }，{ $page }
reader-bookmark-remove-spoken-no-page = 移除书签：{ $title }
reader-bookmark-added = 已添加书签
reader-bookmark-added-page = 已在第 { $page } 页添加书签
reader-bookmark-added-spread = 已在第 { $page } 页开头添加书签，位于第 { $page } 至 { $last } 页的跨页上
reader-bookmarks-none-spoken = 还没有书签。{ $line }
reader-highlights-tab = 高亮
reader-highlights-tab-tip = 高亮 { $shortcut }
reader-contents-panel-highlights = 目录、书签和高亮
reader-contents-tabs-highlights = 目录、书签和高亮
reader-contents-panel-highlights-spoken = 面板顶部有“目录”、“书签”和“高亮”标签页。
reader-highlights-list = 这本书的高亮
reader-highlight-row-spoken = { $colour }高亮，{ $chapter }，第 { $page } 页：{ $text }
reader-highlight-row-spoken-about = { $colour }高亮，{ $chapter }，大约第 { $page } 页：{ $text }
reader-highlight-row-spoken-no-page = { $colour }高亮，{ $chapter }：{ $text }
reader-highlight-row-spoken-note = { $row }。笔记：{ $note }
reader-highlight-row-spoken-note-ended = { $row } 笔记：{ $note }
reader-highlight-row-keys = 上方向键和下方向键可在高亮之间移动。按 Return 键可在高亮所在的页面上显示它，以及它的颜色、笔记、“复制”和“删除”。
reader-highlight-row-keys-private = 上方向键和下方向键可在高亮之间移动。按 Return 键可在高亮所在的页面上显示它。
reader-highlights-none = 还没有高亮
reader-highlights-empty-line = 请在页面上选择文字，然后选择颜色。
reader-highlights-empty-private = 私密阅读不创建高亮。
reader-highlights-none-spoken = 还没有高亮。{ $line }
reader-highlights-not-in-copy = { $count ->
   *[other] 此副本中没有你的 { $count } 条高亮
}
reader-highlights-not-loaded = 无法加载高亮
reader-highlights-not-loaded-spoken = 无法加载高亮。{ $reason }
reader-highlights-try-again = 重试
reader-highlights-export = 导出
reader-highlights-open-in-notebook = 在笔记本中打开

reader-find-previous-tip = 上一个匹配项 { $shortcut }
reader-find-next-tip = 下一个匹配项 { $shortcut }
reader-find-done = 完成
reader-back-tip = 返回你之前阅读的位置 { $shortcut }
reader-back-spoken-tip = 返回你之前阅读的位置
reader-stay-here = 留在此处
reader-stay-spoken-tip = 将此页设为你的阅读位置，下次从这里打开这本书
reader-back-kept = 你的阅读位置仍在 { $place }。按 Esc 键，然后按 Tab 键，可转到页脚中的“返回 { $place }”和“留在此处”。
reader-back-offered = 你刚才在 { $place }。按 { $shortcut } 可返回那里。
reader-stayed = 此处现在是你的阅读位置
reader-find-spoken-match = 第 { $current } 个匹配项，共 { $count } 个：{ $context }
reader-find-spoken-position = 第 { $current } 个匹配项，共 { $count } 个
reader-find-spoken-match-keys = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个：{ $context }。按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}
reader-find-spoken-position-keys = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个。按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}
reader-find-spoken-match-keys-ended = { $total ->
   *[other] 第 { $current } 个匹配项，共 { $count } 个：{ $context } 按 Return 键可在页面上显示它。如有多个匹配项，再按 Return 键或按 { $next } 可转到下一个匹配项。
}

reader-go-to-page-pages-tip = 前往页面… { $shortcut } · 按当前文字大小计算的页数
reader-go-to-page-title = 前往页面
reader-go-to-page-field = 页码
reader-go-to-page-go = 前往

reader-listen = 收听
reader-listen-tip = 收听 · 选择一个词，从那里开始
reader-listen-stop-tip = 停止收听
reader-listen-back-to-voice = 返回朗读处
reader-listen-back-to-voice-tip = 显示正在朗读的句子
reader-listen-here = 从此处收听
reader-listen-here-tip = 从本页顶部开始收听
reader-listen-no-voices = 还没有{ $language }语音。
reader-listen-close = 关闭
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 语音…
reader-listen-offer-later = 暂不
reader-listen-offer-try-again = 重试
reader-listen-offer-download = 下载
reader-listen-pause-tip = 暂停 · 空格键
reader-listen-play-tip = 播放 · 空格键
reader-listen-ended = 已到书末
reader-listen-started = 正在使用 { $voice } 收听。播放栏位于页面下方：按 Tab 键时，它在页码之后。
reader-listen-started-no-voice = 正在收听。播放栏位于页面下方：按 Tab 键时，它在页码之后。
reader-listen-chapter = 章节：{ $title }
reader-listen-previous = 上一句
reader-listen-next = 下一句
reader-listen-speed = 速度
reader-listen-voices = 语音…
reader-listen-player = 正在收听
reader-listen-player-chapter-left = 正在收听，{ $chapter }，{ $left }
reader-listen-player-chapter = 正在收听，{ $chapter }
reader-listen-player-left = 正在收听，{ $left }
reader-listen-speed-spoken = 速度，{ $speed }
reader-listen-voice-spoken = 语音，{ $voice }
reader-listen-voice-menu = 语音
reader-listen-voice-menu-book = 你在此处选择的语音将成为这本书的语音。
reader-listen-voice-automatic-tip = “自动”选择了 { $voice }：这本书没有自己的语音。按 Return 键可将 { $voice } 设为这本书的语音。
reader-listen-spoken-tip = 朗读这本书：如果它有录制的朗读，就播放朗读，否则使用语音朗读。

reader-lookup-phrases = 短语
reader-lookup-derivatives = 派生词
reader-lookup-origin = 词源
reader-lookup-spoken-part = { $name }：
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }：{ $text }
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
reader-lookup-spoken-example = 例如：{ $example }
reader-lookup-spoken-parent = 来自条目 { $headword }：
reader-lookup-spoken-phrase = { $term }：{ $text }
reader-lookup-spoken-section = { $heading }：{ $text }
reader-lookup-saved = 已在我的生词中
reader-lookup-save = 保存到我的生词
reader-lookup-unsave-tip = 从我的生词中移除
reader-lookup-looked-up = 查询的词{ " " }
reader-lookup-no-entry = { $system ->
    [mac] 这台 Mac 上的词典中没有条目。
   *[other] 这台电脑上的词典中没有条目。
}
reader-lookup-turn-on-more = 请在词典 › 设置中开启更多词典。
reader-lookup-settings-path = 设置 › 阅读 › 查询
reader-lookup-listen-tip = 从这里收听
reader-menu-highlight = 高亮
reader-menu-add-note = 添加笔记
reader-menu-edit-note = 编辑笔记
reader-menu-copy = 复制
reader-menu-delete-highlight = 删除高亮
reader-menu-spoken = { $target }：“{ $text }”
reader-menu-spoken-long = { $target }，从“{ $start }”到“{ $end }”
reader-menu-spoken-note = { $menu }，附有笔记“{ $note }”
reader-menu-spoken-no-note-first = { $target }，无笔记：“{ $text }”
reader-menu-spoken-long-no-note-first = { $target }，无笔记，从“{ $start }”到“{ $end }”
reader-menu-target-selection = 所选内容
reader-menu-target-highlight = 高亮
reader-menu-target-highlight-colour = { $colour }高亮
reader-menu-add-note-colour-spoken = 添加笔记或更改颜色
reader-menu-edit-note-colour-spoken = 编辑笔记或更改颜色
reader-menu-look-up-spoken = 查询“{ $word }”一词
reader-menu-no-text = 此处没有文字。请按住 Shift 并按方向键选择文字，然后按菜单键。
reader-note-placeholder = 写笔记。
reader-find-placeholder = 在书中搜索
reader-contents-placeholder = 查找章节

reader-highlight-colour = 颜色
reader-highlight-popover = 高亮
reader-highlight-popover-spoken = 按 Esc 键可返回页面；高亮会保留。
reader-highlight-delete = 删除高亮
reader-highlight-copy = 复制
reader-highlight-add-note = 添加笔记
reader-highlight-edit-note = 编辑笔记
reader-highlight-edit-note-tip = 编辑笔记
reader-note-new-line = { $shortcut } 换行
reader-note-editor-spoken = 按 { $shortcut } 可换行。高亮的颜色在笔记之前：请按两次 { $back }。
reader-note-cancel = 取消
reader-note-save = 保存笔记
reader-note-cancel-spoken-tip = 保留笔记原样。新选的颜色已保存。
reader-note-save-spoken-tip = 保存笔记。新选的颜色已保存。
reader-note-saved = 已保存笔记
reader-highlight-saved-no-note = 已保存高亮，未添加笔记
reader-highlight-colour-saved = 高亮已改为{ $colour }
reader-highlight-made = 已创建{ $colour }高亮：“{ $text }”
reader-highlight-made-no-text = 已创建{ $colour }高亮
reader-highlight-not-saved = 高亮未能保存。{ $reason }
reader-highlight-colour-not-saved = 高亮的颜色未能保存。{ $reason }
reader-highlight-not-deleted = 高亮未能删除。{ $reason }
reader-highlight-not-restored = 高亮未能恢复。{ $reason }
reader-note-not-saved = 笔记未能保存。{ $reason }
reader-setting-not-saved = 设置未能保存。{ $reason }
reader-font-not-removed = 未能移除字体。{ $reason }
reader-bookmark-not-saved = 书签未能保存。{ $reason }
reader-bookmark-not-removed = 未能移除书签。{ $reason }
reader-word-not-saved = 生词未能保存。{ $reason }
reader-word-not-removed = 未能移除生词。{ $reason }
reader-place-not-saved = 你的阅读位置未能保存。{ $reason }
reader-chapter-not-loaded = 无法加载章节。{ $reason }
reader-word-not-looked-up = 未能在词典中查找生词。{ $reason }
reader-search-stopped = 查找已停止。{ $reason }
reader-listen-not-started = 收听未开始。{ $reason }
reader-listen-not-stopped = 未能停止收听。{ $reason }
reader-listen-not-moved = 收听未能转到其他位置。{ $reason }
reader-listen-voice-not-changed = 语音未更改。{ $reason }
reader-listen-not-followed = 页面未能跟随语音。{ $reason }
reader-selection-add-note = 添加笔记
reader-selection-private = 私密阅读时没有高亮
reader-selection-copy-tip = 复制 { $shortcut }
reader-selection-find = 在书中查找
reader-selection-look-up = 查询 · 或按住一个词
reader-selection-listen = 从这里收听
reader-footnote-go-to-note = 前往注释
reader-picture-title = 图像
reader-picture-opens = 在整个窗口中打开图像
reader-picture-back = 返回页面
reader-picture-back-tip = 返回页面 · Esc
reader-picture-fit = 恢复适合大小 · { $shortcut }
reader-picture-keys = 按 Esc 键可返回页面。按 { $larger } 可放大图像，方向键可移动图像。
reader-notes-heading = 注释
reader-text-font = 字体
reader-text-spacing = 间距
reader-text-layout = 布局
reader-text-add-font-prompt = 添加
reader-text-remove-font = 移除字体
reader-text-add-font = 添加字体…
reader-text-font-missing = 这台电脑上没有
reader-text-smaller = 更小的文字
reader-text-larger = 更大的文字
reader-text-page-colour = 页面颜色
reader-text-choice-place-spoken = 第 { $index } 个，共 { $count } 个
reader-text-page-app-tip = 跟随应用的浅色或深色外观
reader-text-customize-row = 自定义
reader-text-customize-title = 自定义
reader-text-customize-spoken = 自定义，字体：{ $font }，显示方式：{ $view }
reader-text-customize-tip = 打开字体、间距和布局。
reader-text-page = 页面
reader-text-style = 样式
reader-text-fonts-note = Atkinson 专为低视力读者设计。Lexend 让阅读更轻松。
reader-text-font-low-vision-spoken = 专为低视力读者设计，第 { $index } 个，共 { $count } 个
reader-text-font-easier-reading-spoken = 让阅读更轻松，第 { $index } 个，共 { $count } 个
reader-text-page-app-spoken = 跟随应用的主题（浅色或深色），第 { $index } 个，共 { $count } 个
reader-text-line = 行距
reader-text-letters = 字距
reader-text-words = 词距
reader-text-line-spoken = 行距
reader-text-letters-spoken = 字距
reader-text-words-spoken = 词距
reader-text-view = 显示方式
reader-text-margins = 页边距
reader-text-page-turn = 翻页效果
reader-text-turn-spoken = 翻页效果，{ $turn }
reader-text-row-spoken = { $row }，{ $summary }
reader-text-less-motion-fades = “减少动态效果”已开启：页面以淡入淡出切换。
reader-text-back = 文字
reader-text-back-spoken = 返回“文字和布局”
reader-text-reset-to-style = 重置为{ $style }
reader-text-applies = { $system ->
    [mac] 适用于这台 Mac 上的每本书。
   *[other] 适用于这台电脑上的每本书。
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] 自定义：字体、间距和布局。适用于这台 Mac 上的每本书。
   *[other] 自定义：字体、间距和布局。适用于这台电脑上的每本书。
}
reader-opening = 正在打开图书
reader-file-not-in-library = 不在你的书库中
reader-file-not-in-library-tip = 图书加入书库之前，不会保存任何内容
reader-add-menu-heading = 添加到
reader-notice-dismiss = 关闭

reader-toc-section = 第 { $number } 节
