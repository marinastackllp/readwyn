many-books = { $count ->
   *[other] { $shown } 本书
}

many-selected = 已选择 { $books }
many-bar-spoken = 所选 { $books }的操作
many-merge-hint = { $system ->
    [mac] ⌘-点击更多图书，然后选择 … › 合并为一本书…
   *[other] Ctrl+点击更多图书，然后选择 … › 合并为一本书…
}
many-bar-edit = 编辑详细信息…
many-bar-shelf = 添加到书架
many-bar-status = 状态
many-bar-remove = 移除…
many-bar-clear = 取消选择
many-key-esc = Esc
many-selection-cleared = 已取消选择
many-status-heading = { $books }的状态
many-status-set = 已将 { $books }的状态设为{ $status }
many-no-status = 无状态
many-no-status-line = 这些图书将不在任何状态标签页中显示。进度会保留。
many-reread-line = 进度为 100% 的图书将从 0% 开始新一次阅读
many-shelves-heading = 将 { $books }添加到书架
many-shelf-share = 这 { $count } 本书中的 { $on } 本
many-shelf-add = 添加
many-shelves-after = 书架之后：新书架（用于输入新书架名称的字段），然后是添加。在最后一个书架上，下方向键可转到该字段。
many-shelf-first-share = 这 { $count } 本书中的 { $on } 本。书架之后：新书架（用于输入新书架名称的字段），然后是添加。在最后一个书架上，下方向键可转到该字段。
many-shelf-added = 已将 { $books }添加到 { $shelf }
many-cancel = 取消

many-remove-title = 要从 { $library } 中移除 { $books }吗？
many-the-library = 书库
many-quoted-title = 《{ $title }》
many-remove-others = { $named }和另外 { $others ->
   *[other] { $others } 本书
}
many-remove-go = { $subject }及其文件将被移除。
many-remove-go-highlights = { $subject }及其文件和 { $highlights ->
   *[other] { $highlights } 条高亮
}将被移除。
many-remove-go-reviews = { $subject }及其文件和{ $reviews ->
   *[other] 你的书评
}将被移除。
many-remove-go-highlights-reviews = { $subject }及其文件、{ $highlights ->
   *[other] { $highlights } 条高亮
}和{ $reviews ->
   *[other] 你的书评
}将被移除。
many-remove-copies-stay = 你的 { $kind } 上的副本会保留。
many-remove-cant-undo = 移除后出现的提示会在几秒钟内提供“撤销”。之后你将无法恢复它们。释放书库的空间时，它们的数据会从磁盘上清除。
many-remove-button = 移除 { $books }
many-removed = 已移除 { $count ->
   *[other] { $shown } 本书
}。

many-title = 编辑 { $books }的详细信息
many-more = 还有 { $count } 本
many-authors-others = { $first }、{ $second } 和另外 { $others ->
   *[other] { $others } 位作者
}
many-reading = 正在读取详细信息
many-authors = 作者
many-genres = 类型
many-tags = 标签
many-series = 系列
many-number = 系列序号
many-number-in-order = 按顺序编号
many-number-from = 起始序号
many-publisher = 出版社
many-published = 出版日期
many-language = 语言
many-section = 3D 书库分区
many-mode-replace = 替换为
many-mode-add = 添加
many-mode-remove = 移除
many-mixed = 多个值
many-add-author = 添加作者
many-add-genre = 添加类型
many-add-tag = 添加标签
many-not-set = 未设置
many-automatic = 自动
many-automatic-line = 根据类型和标签
many-was = 原为
many-undo = 撤销
many-was-add = { $field ->
    [authors] 每本书都会保留它的其他作者。
    [genres] 每本书都会保留它的其他类型。
   *[tags] 每本书都会保留它的其他标签。
}
many-was-remove = 已有此项的每本书都会移除此项。
many-was-number = { $from } 到 { $last }，按书库的顺序：{ $order }
many-changes = { $count ->
    [0] 没有更改。
   *[other] { $count } 处更改。
}
many-on-device = { $count ->
   *[other] 这些图书中有 { $count } 本在你的 { $kind } 上。在你再次发送之前，设备上的图书会保留旧的详细信息。
}
many-save = 保存 { $books }
many-saving = 正在保存详细信息
many-nothing-changed = 没有任何更改。
many-saved = 已保存 { $count ->
   *[other] { $shown } 本书
}。

many-discard-title = { $count ->
   *[other] 要放弃 { $count } 处更改吗？
}
many-field-authors = 作者
many-field-series = 系列
many-field-number = 系列序号
many-field-publisher = 出版社
many-field-published = 出版日期
many-field-language = 语言
many-field-genres = 类型
many-field-tags = 标签
many-field-section = 3D 书库分区
many-fields-others = { $first }、{ $second }和另外 { $others ->
   *[other] { $others } 个字段
}
many-discard-text = { $fields }{ $number ->
   *[other] 将恢复原样。
}
many-keep-editing = 继续编辑
many-discard = 放弃更改

many-field-mixed-spoken = { $label }，多个值
many-from-spoken = 起始序号（留空则为 1）
many-undo-spoken = 撤销对{ $field }的更改
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }，{ $more }
many-status-not-saved = 图书的状态未能保存。{ $reason }
many-shelf-on-not-saved = 图书未能添加到 { $shelf }。{ $reason }
many-shelf-off-not-saved = 图书未能从 { $shelf } 中移除。{ $reason }
many-details-not-loaded = 无法加载这些图书的详细信息。{ $reason }
many-not-removed = 未能移除图书。{ $reason }
