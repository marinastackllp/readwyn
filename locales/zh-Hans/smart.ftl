## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = 状态
smart-field-pages = 页数
smart-field-language = 语言
smart-field-author = 作者
smart-field-genre = 类型
smart-field-rating = 评分
smart-field-last-read = 上次阅读
smart-field-date-added = 添加日期
smart-field-tag = 标签
smart-field-shelf = 书架
smart-field-series = 系列
smart-field-format = 格式
# The conditions follow the field: "Rating is over 3".
smart-condition-is = 是
smart-condition-is-not = 不是
smart-condition-contains = 包含
smart-condition-is-under = 小于
smart-condition-is-over = 大于
smart-condition-in-last-days = 在最近
smart-condition-not-in-last-days = 不在最近
smart-condition-not-rated = 未评分
smart-condition-never = 从未

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = 新建智能书架
smart-title-edit = 编辑智能书架
# The line under the title.
smart-sheet-line = 图书会自动加入和离开此书架。
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = 编辑书架
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = 此书架上的图书由你手动添加。
smart-name = 名称
smart-name-placeholder = 为此书架命名
smart-name-taken = 已有同名书架。请选择其他名称。
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = 图书符合以下
smart-matching-after = 规则
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = 符合以下{ $matching ->
    [all] 所有
    [any] 任一
   *[other] { $matching }
}规则的图书
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = 规则 { $number }，字段：{ $value }
smart-rule-condition-spoken = 规则 { $number }，条件：{ $value }
smart-rule-value-spoken = 规则 { $number }，值：{ $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = 打开选项菜单
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = 规则 { $number }，值
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = 移除规则 { $number }
smart-add-rule = 添加规则
# A rule that this version cannot read.
smart-rule-unknown = 此规则由更新版本的 { -brand-name } 创建。它在这里不匹配任何图书。
# The menu of the values of a rule without a value.
smart-value-none = 暂无
# The status "none" in the values of a Status rule.
smart-no-status = 无状态
# The placeholders of the value of a rule.
smart-placeholder-days = 数量
smart-placeholder-pages = 页数
smart-placeholder-status = 选择状态
smart-placeholder-language = 选择语言
smart-placeholder-genre = 选择类型
smart-placeholder-rating = 选择评分
smart-placeholder-shelf = 选择书架
smart-placeholder-format = 选择格式
smart-placeholder-author = 姓名
smart-placeholder-tag = 标签
smart-placeholder-series = 系列
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
   *[other] { $stars } 星
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
   *[other] { $stars } 星
}
smart-save = 保存
smart-create = 创建书架
smart-cancel = 取消
smart-delete = 删除书架…

### The panel of the books that match.

smart-panel-no-rules = 还没有规则
smart-panel-no-rules-line = 添加规则以查看哪些图书匹配。
smart-panel-none-complete = 还没有完整的规则
smart-panel-none-complete-line = 完成一条规则以查看哪些图书匹配。
smart-panel-counting = 正在统计…
smart-panel-failed = 现在无法统计图书数量。
smart-panel-failed-line = 请稍后重试。
smart-panel-no-match = 没有匹配的图书
smart-panel-match = { $count ->
   *[other] { $shown } 本书匹配
}
smart-panel-not-complete = { $count ->
   *[other] { $count } 条规则不完整，暂不计入。
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = 读完其中一本，它就会离开此书架。
# Why no book matches.
smart-no-match = 图书一旦匹配，就会加入此书架。
smart-no-match-unknown = { $system ->
    [mac] 此书架需要符合所有规则，而这台 Mac 无法读取其中一条。请更新 { -brand-name }，或更改该规则。
   *[other] 此书架需要符合所有规则，而这台电脑无法读取其中一条。请更新 { -brand-name }，或更改该规则。
}

### The alert of "Delete shelf…".

smart-delete-title = 要删除“{ $name }”吗？
smart-delete-message = { $count ->
    [0] 你的图书仍保留在书库中。
   *[other] 这 { $shown } 本书仍保留在你的书库中。
}{ $system ->
    [mac] 只有此书架会从所有 Mac 上删除。
   *[other] 只有此书架会从所有电脑上删除。
}此操作无法撤销。
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] 你的图书仍保留在书库中，并
   *[other] 这 { $shown } 本书仍保留在你的书库中，并
}{ $system ->
    [mac] 在所有 Mac 上从此书架中移除
   *[other] 在所有电脑上从此书架中移除
}。此操作无法撤销。
smart-delete-confirm = 删除书架
