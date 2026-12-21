## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = 查找更好的封面…
covers-search-error = 封面查找未完成就停止了。请重新开始查找。
# The status while the app starts the search.
covers-starting = 正在开始查找封面
# The status while the app replaces the covers.
covers-replacing = 正在替换封面

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = 无封面
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = ，当前：{ $size }
covers-smaller = 比当前封面小。

### The notice of a run.

covers-running-headline = 正在查找更好的封面 · 已完成 { $done }，共 { $total ->
   *[other] { $shown } 本书
}
# The book that the run looks up now.
covers-running-now = · 当前：{ $title }
covers-running-note = Open Library 每秒只接受一个请求，因此需要一段时间。在你审阅之前，不会更改任何封面。
covers-stop = 停止
covers-found-headline = 已为 { $books ->
   *[other] { $books_shown } 本书
}找到 { $covers ->
   *[other] { $covers_shown } 张更好的封面
}
covers-review = 审阅封面
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
   *[other] 你选择的 { $shown } 张封面保持不变。
}
covers-kept-no-taller = { $count ->
   *[other] { $shown } 本书没有更高的封面。
}
covers-kept-not-found = 没有来源收录 { $count ->
   *[other] { $shown } 本书
}。
covers-kept-failed = { $count ->
   *[other] { $shown } 本书
}的来源没有响应。
covers-until-review = 在你审阅之前，不会更改任何封面。
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
   *[other] 这 { $shown } 本书没有更好的封面。
}

### The review sheet.

covers-review-title = 审阅新封面
covers-review-subtitle = { $books ->
   *[other] { $books_shown } 本书
}的 { $covers ->
   *[other] { $covers_shown } 张更好的封面
} · 勾选要替换的封面。在你替换之前，不会更改任何封面。
# Why the cover of a book stays.
covers-reason-chosen = 这是你选择的封面。请在“编辑详细信息”中更改。
covers-reason-no-taller = 没有来源提供更高的封面。
covers-reason-not-found = 没有来源收录这本书。
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = 来源没有响应。{ $reason }
covers-ticked = 已勾选 { $ticked } 张，共 { $count ->
   *[other] { $shown } 张封面
}
covers-replace = 替换封面
covers-replace-count = 替换 { $count ->
   *[other] { $shown } 张封面
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = 已替换 { $count ->
   *[other] { $shown } 张封面
}。
covers-changed-since = { $count ->
   *[other] 查找后有 { $shown } 张封面已更改，将保持不变。
}
