## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = 尋找更好的封面⋯
covers-search-error = 封面搜尋在完成前停止了。請重新開始。
# The status while the app starts the search.
covers-starting = 正在開始搜尋封面
# The status while the app replaces the covers.
covers-replacing = 正在取代封面

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = 無封面
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = ，目前：{ $size }
covers-smaller = 比目前的封面小。

### The notice of a run.

covers-running-headline = 正在尋找更好的封面 · 第 { $done } 本，共 { $total ->
   *[other] { $shown } 本書
}
# The book that the run looks up now.
covers-running-now = · 目前：{ $title }
covers-running-note = Open Library 要求每秒只送出一個請求，因此需要一些時間。在你檢閱之前，封面不會變更。
covers-stop = 停止
covers-found-headline = 已為 { $books ->
   *[other] { $books_shown } 本書
}找到 { $covers ->
   *[other] { $covers_shown } 張更好的封面
}
covers-review = 檢閱封面
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
   *[other] 你選擇的 { $shown } 張封面維持不變。
}
covers-kept-no-taller = { $count ->
   *[other] { $shown } 本書沒有更高的封面。
}
covers-kept-not-found = 有 { $count ->
   *[other] { $shown } 本書
}沒有任何來源收錄。
covers-kept-failed = 查詢 { $count ->
   *[other] { $shown } 本書
}時，來源沒有回應。
covers-until-review = 在你檢閱之前，封面不會變更。
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
   *[other] 這 { $shown } 本書沒有更好的封面。
}

### The review sheet.

covers-review-title = 檢閱新封面
covers-review-subtitle = 為 { $books ->
   *[other] { $books_shown } 本書
}找到 { $covers ->
   *[other] { $covers_shown } 張更好的封面
} · 請勾選要取代的封面。在你取代之前，封面不會變更。
# Why the cover of a book stays.
covers-reason-chosen = 這是你選擇的封面。請在編輯詳細資訊中變更。
covers-reason-no-taller = 沒有任何來源提供更高的封面。
covers-reason-not-found = 沒有任何來源收錄這本書。
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = 來源沒有回應。{ $reason }
covers-ticked = 已勾選 { $ticked } 張，共 { $count ->
   *[other] { $shown } 張封面
}
covers-replace = 取代封面
covers-replace-count = 取代 { $count ->
   *[other] { $shown } 張封面
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = 已取代 { $count ->
   *[other] { $shown } 張封面
}。
covers-changed-since = { $count ->
   *[other] { $shown } 張封面在搜尋後已變更，因此維持不變。
}
