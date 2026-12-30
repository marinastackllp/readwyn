edit-title = 编辑详细信息
edit-fetch-metadata = 获取详细信息
edit-fetching-metadata = 正在获取详细信息
edit-cancel = 取消
edit-saving = 正在保存详细信息

edit-label-title = 书名
edit-authors = 作者
edit-genres = 类型
edit-tags = 标签
edit-label-series = 系列
edit-label-number = 系列序号
edit-label-publisher = 出版社
edit-label-published = 出版日期
edit-label-language = 语言
edit-label-pages = 页数
edit-label-voice = 语音
edit-label-section = 3D 书库分区
edit-label-description = 简介
edit-identifiers = 标识符
edit-identifiers-none = 无标识符
edit-add-identifier = 添加标识符
edit-placeholder-title = 书名
edit-placeholder-none = 未设置
edit-placeholder-count-words = 先统计字数
edit-placeholder-description = 无简介
edit-placeholder-author = 添加作者
edit-placeholder-genre = 添加类型
edit-placeholder-tag = 添加标签
edit-add-name-hint = 按 Return 键会添加该名称。按 Tab 键也会添加它，并转到下一项。
edit-remove-name = 移除 { $name }
edit-not-set = 未设置
edit-automatic = 自动
edit-section-automatic = 自动（{ $section }）
edit-automatic-line = 根据类型和标签
edit-pages-from-word-count = { $pages }（根据字数估算）
edit-note-word-count = 根据字数估算

edit-more-details = 更多详细信息
edit-more-details-changes = 更多详细信息 · { $count ->
   *[other] { $count } 处更改
}
edit-more-details-changes-spoken = 更多详细信息，{ $count ->
   *[other] { $count } 处更改
}

edit-was = 原为
edit-added = 已添加 { $names }
edit-undo = 撤销

edit-voice-note = 朗读这本书，并朗读查询过的词。
edit-system-voice = 系统语音
edit-voice-name = { $language }（{ $region }）
edit-region-au = 澳大利亚
edit-region-gb = 英国
edit-region-us = 美国
edit-region-ca = 加拿大
edit-region-in = 印度
edit-region-ie = 爱尔兰
edit-region-nz = 新西兰
edit-region-za = 南非
edit-region-fr = 法国
edit-region-be = 比利时
edit-region-ch = 瑞士
edit-region-es = 西班牙
edit-region-mx = 墨西哥
edit-region-br = 巴西
edit-voice-automatic-from = 自动 · { $source }
edit-voice-from-setting = 根据故事发生地
edit-voice-from-spelling = 根据拼写习惯
edit-voice-from-isbn = 根据 ISBN
edit-voice-from-publisher = 根据出版社
edit-voice-from-language-tag = 根据语言标签
edit-voice-from-settings = 自动 · 根据设置
edit-voice-automatic-none = { $system ->
    [mac] 自动 · 这台 Mac 上还没有{ $language }语音
   *[other] 自动 · 这台电脑上还没有{ $language }语音
}
edit-voice-chosen = 由你选择
edit-voice-chosen-lookup = 由你选择 · 仅用于查询过的词
edit-voice-automatic = 自动 · { $voice }
edit-voice-line-settings = 设置中的{ $language }语音
edit-voice-line-accent = 与这本书最接近的口音
edit-voice-line-none = { $system ->
    [mac] 这台 Mac 上还没有{ $language }语音
   *[other] 这台电脑上还没有{ $language }语音
}
edit-voice-system-line = 仅用于查询过的词 · { $accent }

edit-change-cover = 更改封面
edit-choose-image = 选择图像…
edit-choose-prompt = 选择
edit-paste-image = 粘贴图像
edit-clipboard-no-image = 剪贴板中没有图像。
edit-cover-from-file = 使用图书文件中的封面
edit-fetch-cover = 获取封面
edit-cover-from-open-library = 从 Open Library
edit-cover-from-google = 从 Google Books
edit-fetching-cover = 正在获取封面
edit-remove-cover = 移除封面
edit-no-cover = 无封面
edit-new-cover = 新封面
edit-new-cover-from = 新封面 · { $source }
edit-spine = 书脊
edit-change-spine = 更改书脊
edit-spine-from-file = 使用图书文件中的书脊
edit-remove-spine = 移除书脊
edit-no-spine = 无书脊图像
edit-new-spine = 新书脊
edit-spine-chosen = 所选图像
edit-spine-book-file = 来自图书文件
edit-spine-from-cover = 根据封面生成

edit-fetch-nothing-new = { $sources } 没有提供新内容。
edit-fetch-nothing-new-line = 各字段保留原有的值。
edit-fetched = 已从 { $sources } 获取。{ $count ->
   *[other] 已更改 { $count } 个字段
}。
edit-fetched-line = 请检查这些字段，撤销你不想要的更改，然后保存。获取详细信息时从不更改标签。

edit-summary = { $count ->
    [0] 没有更改
   *[other] { $count } 处更改
}
edit-summary-device = { $count ->
   *[other] { $count } 处更改
} · 在你再次发送这本书之前，你的 { $kind } 会保留旧的详细信息
edit-save = { $count ->
    [0] 保存
   *[other] 保存 { $count } 处更改
}
edit-changes = { $count ->
    [0] 没有更改。
   *[other] { $count } 处更改。
}
edit-device-keeps = 在你再次发送这本书之前，你的 { $kind } 会保留旧的详细信息。
edit-saved = { $count ->
    [0] 没有任何更改。
   *[other] 已保存 { $count } 处更改。
}

edit-discard-title = { $count ->
   *[other] 要放弃 { $count } 处更改吗？
}
edit-field-title = 书名
edit-field-authors = 作者
edit-field-series = 系列
edit-field-number = 系列序号
edit-field-publisher = 出版社
edit-field-published = 出版日期
edit-field-language = 语言
edit-field-pages = 页数
edit-field-voice = 语音
edit-field-genres = 类型
edit-field-tags = 标签
edit-field-section = 3D 书库分区
edit-field-description = 简介
edit-field-cover = 封面
edit-field-spine = 书脊
edit-field-isbn = ISBN
edit-field-identifier = { $scheme } 标识符
edit-identifier-spoken = 标识符，{ $scheme }
edit-fields-others = { $first }、{ $second }和另外 { $others ->
   *[other] { $others } 个字段
}
edit-discard-text = { $fields }{ $number ->
   *[other] 将恢复原样。
}
edit-keep-editing = 继续编辑
edit-discard = 放弃更改

edit-label-with-note = { $label }（{ $note }）
edit-choice-spoken = { $label }：{ $value }
edit-voice-spoken = { $voice }，{ $note }
edit-undo-spoken = 撤销对{ $field }的更改
edit-was-spoken = 原为 { $old }
edit-added-spoken = 已添加 { $names }
edit-name-added-spoken = 已将 { $name } 添加到{ $field }中
edit-name-removed-spoken = 已从{ $field }中移除 { $name }
edit-fetched-spoken = { $title }{ $line }
edit-name-place-spoken = { $kind ->
    [authors] 第 { $index } 位作者，共 { $count } 位
    [genres] 第 { $index } 个类型，共 { $count } 个
   *[tags] 第 { $index } 个标签，共 { $count } 个
}
edit-note-number-default = 留空则为 1
edit-saved-with-number = { $saved }系列序号为 { $number }。
edit-dialog-spoken = 编辑 { $title } 的详细信息，{ $authors } 著
edit-dialog-spoken-no-author = 编辑 { $title } 的详细信息
edit-reader-closed-spoken = 阅读器已关闭。“编辑详细信息”会在图书页面上方打开。
edit-dialog-keys = 在字段中按 Return 键可保存。描述之后的“更多详细信息”会显示其他字段。在“保存”之后，按 Tab 键可依次转到“获取详细信息”和封面。
edit-not-saved = 详细信息未能保存。{ $reason }
edit-cover-not-loaded = 无法加载封面。{ $reason }
edit-spine-not-loaded = 无法加载书脊。{ $reason }
