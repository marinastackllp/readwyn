## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = 더 나은 표지 찾기…
covers-search-error = 표지 검색이 끝나기 전에 중단되었습니다. 다시 시작하십시오.
# The status while the app starts the search.
covers-starting = 표지 검색 시작 중
# The status while the app replaces the covers.
covers-replacing = 표지 바꾸는 중

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = 표지{ "\u00A0" }없음
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , 현재{ "\u00A0" }{ $size }
covers-smaller = 현재 표지보다 작습니다.

### The notice of a run.

covers-running-headline = 더 나은 표지 찾는 중 · { $total ->
   *[other] 책 { $shown }권
} 중 { $done }권
# The book that the run looks up now.
covers-running-now = · 현재: { $title }
covers-running-note = Open Library는 1초에 요청을 1개만 허용하므로 시간이 걸립니다. 검토할 때까지 표지는 바뀌지 않습니다.
covers-stop = 중단
covers-found-headline = { $books ->
   *[other] 책 { $books_shown }권
}에서 더 나은 표지 { $covers ->
   *[other] { $covers_shown }장
}을 찾았습니다
covers-review = 표지 검토
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
   *[other] 직접 선택한 표지 { $shown }장은 유지됩니다.
}
covers-kept-no-taller = { $count ->
   *[other] 책 { $shown }권은 더 큰 표지가 없습니다.
}
covers-kept-not-found = { $count ->
   *[other] 책 { $shown }권
}을 아는 출처가 없습니다.
covers-kept-failed = { $count ->
   *[other] 책 { $shown }권
}에 대해 출처가 응답하지 않았습니다.
covers-until-review = 검토할 때까지 표지는 바뀌지 않습니다.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
   *[other] 이 책 { $shown }권에 대한 더 나은 표지가 없습니다.
}

### The review sheet.

covers-review-title = 새 표지 검토
covers-review-subtitle = { $books ->
   *[other] 책 { $books_shown }권
}의 더 나은 표지 { $covers ->
   *[other] { $covers_shown }장
} · 바꿀 표지를 체크하십시오. 바꾸기 전에는 표지가 변경되지 않습니다.
# Why the cover of a book stays.
covers-reason-chosen = 직접 선택한 표지입니다. 세부 정보 편집에서 변경하십시오.
covers-reason-no-taller = 더 큰 표지가 있는 출처가 없습니다.
covers-reason-not-found = 이 책을 아는 출처가 없습니다.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = 출처가 응답하지 않았습니다. { $reason }
covers-ticked = { $count ->
   *[other] 표지 { $shown }장
} 중 { $ticked }장 체크됨
covers-replace = 표지 바꾸기
covers-replace-count = { $count ->
   *[other] 표지 { $shown }장
} 바꾸기
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
   *[other] 표지 { $shown }장
}을 바꿨습니다.
covers-changed-since = { $count ->
   *[other] 표지 { $shown }장은 검색 후 변경되어 그대로 유지됩니다.
}
