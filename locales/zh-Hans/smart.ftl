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
smart-condition-is = 是
smart-condition-is-not = 不是
smart-condition-contains = 包含
smart-condition-is-under = 小于
smart-condition-is-over = 大于
smart-condition-in-last-days = 在最近
smart-condition-not-in-last-days = 不在最近
smart-condition-not-rated = 未评分
smart-condition-never = 从未

smart-title-new = 新建智能书架
smart-title-edit = 编辑智能书架
smart-sheet-line = 图书会自动加入和离开此书架。
smart-title-shelf = 编辑书架
smart-sheet-line-hand = 此书架上的图书由你手动添加。
smart-name = 名称
smart-name-placeholder = 为此书架命名
smart-name-taken = 已有同名书架。请选择其他名称。
smart-matching-before = 图书符合以下
smart-matching-after = 规则
smart-match-all = 所有
smart-match-any = 任一
smart-matching-spoken = 符合以下{ $matching ->
    [all] 所有
    [any] 任一
   *[other] { $matching }
}规则的图书
smart-rule-field-spoken = 规则 { $number }，字段：{ $value }
smart-rule-condition-spoken = 规则 { $number }，条件：{ $value }
smart-rule-value-spoken = 规则 { $number }，值：{ $value }
smart-choice-description = 打开选项菜单
smart-rule-value-field-spoken = 规则 { $number }，值
smart-remove-rule-spoken = 移除规则 { $number }
smart-add-rule = 添加规则
smart-rule-unknown = 此规则由更新版本的 { -brand-name } 创建。它在这里不匹配任何图书。
smart-rule-days-unit = { $count ->
   *[other] 天
}
smart-value-none = 暂无
smart-no-status = 无状态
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
smart-rating-stars = { $count ->
   *[other] { $stars } 星
}
smart-rating-stars-half = { $whole ->
   *[other] { $stars } 星
}
smart-save = 保存
smart-create = 创建书架
smart-cancel = 取消
smart-delete = 删除书架…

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
smart-panel-finishing-leaves = 读完其中一本，它就会离开此书架。
smart-no-match = 图书一旦匹配，就会加入此书架。
smart-no-match-unknown = { $system ->
    [mac] 此书架需要符合所有规则，而这台 Mac 无法读取其中一条。请更新 { -brand-name }，或更改该规则。
   *[other] 此书架需要符合所有规则，而这台电脑无法读取其中一条。请更新 { -brand-name }，或更改该规则。
}

smart-delete-title = 要删除“{ $name }”吗？
smart-delete-message = { $count ->
    [0] 你的图书仍保留在书库中。
   *[other] 这 { $shown } 本书仍保留在你的书库中。
}{ $system ->
    [mac] 只有此书架会从所有 Mac 上删除。
   *[other] 只有此书架会从所有电脑上删除。
}此操作无法撤销。
smart-delete-hand-message = { $count ->
    [0] 你的图书仍保留在书库中，并
   *[other] 这 { $shown } 本书仍保留在你的书库中，并
}{ $system ->
    [mac] 在所有 Mac 上从此书架中移除
   *[other] 在所有电脑上从此书架中移除
}。此操作无法撤销。
smart-delete-confirm = 删除书架
smart-not-saved = 书架未能保存。{ $reason }
smart-not-deleted = 书架未能删除。{ $reason }
