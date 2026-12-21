## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = より良い表紙を検索…
covers-search-error = 表紙の検索が途中で停止しました。もう一度開始してください。
# The status while the app starts the search.
covers-starting = 表紙の検索を開始中
# The status while the app replaces the covers.
covers-replacing = 表紙を置き換え中

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = 表紙なし
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = 、現在は{ $size }
covers-smaller = 現在の表紙より小さい表紙です。

### The notice of a run.

covers-running-headline = より良い表紙を検索中 · { $total ->
   *[other] { $shown }冊
}中{ $done }冊
# The book that the run looks up now.
covers-running-now = · 現在：{ $title }
covers-running-note = Open Libraryへのリクエストは1秒に1件までのため、時間がかかります。確認するまで表紙は変わりません。
covers-stop = 停止
covers-found-headline = { $books ->
   *[other] { $books_shown }冊
}の本で、より良い表紙が{ $covers ->
   *[other] { $covers_shown }枚
}見つかりました
covers-review = 表紙を確認
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
   *[other] 自分で選択した{ $shown }枚の表紙は変わりません。
}
covers-kept-no-taller = { $count ->
   *[other] { $shown }冊の本には、これより大きい表紙がありません。
}
covers-kept-not-found = { $count ->
   *[other] { $shown }冊の本
}は、どの提供元にも情報がありません。
covers-kept-failed = { $count ->
   *[other] { $shown }冊の本
}について、提供元から応答がありませんでした。
covers-until-review = 確認するまで表紙は変わりません。
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [1] この本には、より良い表紙がありません。
   *[other] これらの{ $shown }冊の本には、より良い表紙がありません。
}

### The review sheet.

covers-review-title = 新しい表紙を確認
covers-review-subtitle = { $books ->
   *[other] { $books_shown }冊
}の本に、より良い表紙が{ $covers ->
   *[other] { $covers_shown }枚
} · 置き換える表紙にチェックを入れてください。置き換えるまで表紙は変わりません。
# Why the cover of a book stays.
covers-reason-chosen = この表紙は自分で選択したものです。変更するには「詳細を編集」を使用してください。
covers-reason-no-taller = どの提供元にも、これより大きい表紙がありません。
covers-reason-not-found = どの提供元にもこの本の情報がありません。
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = 提供元から応答がありませんでした。{ $reason }
covers-ticked = { $count ->
   *[other] { $shown }枚
}中{ $ticked }枚にチェックあり
covers-replace = 表紙を置き換える
covers-replace-count = { $count ->
   *[other] { $shown }枚の表紙を置き換える
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
   *[other] { $shown }枚の表紙を置き換えました
}。
covers-changed-since = { $count ->
   *[other] { $shown }枚の表紙は検索の後に変更されたため、そのままです。
}
