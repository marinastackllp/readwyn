## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = 编辑详细信息
edit-fetch-metadata = 获取详细信息
# The status while the app fetches.
edit-fetching-metadata = 正在获取详细信息
edit-cancel = 取消
# The status while the app saves.
edit-saving = 正在保存详细信息

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = 未设置
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = 先统计字数
edit-placeholder-description = 无简介
edit-placeholder-author = 添加作者
edit-placeholder-genre = 添加类型
edit-placeholder-tag = 添加标签
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = 按 Return 键会添加该名称。按 Tab 键也会添加它，并转到下一项。
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = 移除 { $name }
edit-not-set = 未设置
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = 自动
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = 自动（{ $section }）
# The second line of Automatic in the section menu.
edit-automatic-line = 根据类型和标签
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages }（根据字数估算）
# The note under the page count.
edit-note-word-count = 根据字数估算

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = 更多详细信息
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = 更多详细信息 · { $count ->
   *[other] { $count } 处更改
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = 更多详细信息，{ $count ->
   *[other] { $count } 处更改
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = 原为
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = 已添加 { $names }
edit-undo = 撤销

### The voice.

edit-voice-note = 朗读这本书，并朗读查询过的词。
edit-system-voice = 系统语音
# A voice with its region: "English (Australia)".
edit-voice-name = { $language }（{ $region }）
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = 自动 · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = 根据故事发生地
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = 自动 · { $voice }
edit-voice-line-settings = 设置中的{ $language }语音
edit-voice-line-accent = 与这本书最接近的口音
edit-voice-line-none = { $system ->
    [mac] 这台 Mac 上还没有{ $language }语音
   *[other] 这台电脑上还没有{ $language }语音
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = 仅用于查询过的词 · { $accent }

### The cover and the spine.

edit-change-cover = 更改封面
edit-choose-image = 选择图像…
# The button of the file dialog.
edit-choose-prompt = 选择
edit-paste-image = 粘贴图像
edit-clipboard-no-image = 剪贴板中没有图像。
edit-cover-from-file = 使用图书文件中的封面
edit-fetch-cover = 获取封面
edit-cover-from-open-library = 从 Open Library
edit-cover-from-google = 从 Google Books
# The status while the app fetches a cover.
edit-fetching-cover = 正在获取封面
edit-remove-cover = 移除封面
edit-no-cover = 无封面
edit-new-cover = 新封面
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = { $sources } 没有提供新内容。
edit-fetch-nothing-new-line = 各字段保留原有的值。
edit-fetched = 已从 { $sources } 获取。{ $count ->
   *[other] 已更改 { $count } 个字段
}。
edit-fetched-line = 请检查这些字段，撤销你不想要的更改，然后保存。获取详细信息时从不更改标签。

### The foot of the sheet.

edit-summary = { $count ->
    [0] 没有更改
   *[other] { $count } 处更改
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
   *[other] 要放弃 { $count } 处更改吗？
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = { $scheme } 标识符
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = 标识符，{ $scheme }
edit-fields-others = { $first }、{ $second }和另外 { $others ->
   *[other] { $others } 个字段
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields }{ $number ->
   *[other] 将恢复原样。
}
edit-keep-editing = 继续编辑
edit-discard = 放弃更改

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label }（{ $note }）
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }：{ $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }，{ $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = 撤销对{ $field }的更改
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = 原为 { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = 已添加 { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = 已将 { $name } 添加到{ $field }中
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = 已从{ $field }中移除 { $name }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title }{ $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] 第 { $index } 位作者，共 { $count } 位
    [genres] 第 { $index } 个类型，共 { $count } 个
   *[tags] 第 { $index } 个标签，共 { $count } 个
}
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 留空则为 1
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved }系列序号为 { $number }。
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = 编辑 { $title } 的详细信息，{ $authors } 著
edit-dialog-spoken-no-author = 编辑 { $title } 的详细信息
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = 阅读器已关闭。“编辑详细信息”会在图书页面上方打开。
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = 在字段中按 Return 键可保存。描述之后的“更多详细信息”会显示其他字段。在“保存”之后，按 Tab 键可依次转到“获取详细信息”和封面。
