omnibus-books = { $count ->
   *[other] 책 { $shown }권
}
omnibus-pages = { $count ->
   *[other] { $shown }페이지
}
omnibus-more-actions = 기타 동작
omnibus-cancel = 취소

omnibus-merge-menu = 책 한 권으로 병합…
omnibus-merge-line = { $books }으로 만드는 새 책
omnibus-merge-needs-epub = 각 책에 EPUB이 필요함
omnibus-merge-needs-two = 책을 두 권 이상 선택하십시오
omnibus-reading-books = 책 읽는 중
omnibus-merge-title = 책 한 권으로 병합
omnibus-heading-many-authors = { $books } · { $first }, { $second } 외 { $others ->
   *[other] { $others }명
}
omnibus-books-in-order = 책 순서
omnibus-move-up = 위로 이동
omnibus-move-down = 아래로 이동
omnibus-title = 제목
omnibus-authors = 저자
omnibus-add-author = 저자 추가
omnibus-series = 시리즈
omnibus-series-none = 없음
omnibus-number = 시리즈 번호
omnibus-change-cover = 표지 변경
omnibus-no-cover = 표지 없음
omnibus-cover-of = { $title } 표지
omnibus-cover-pages = 각 책을 표지로 시작
omnibus-cover-pages-line = 각 책이 자체 표지 페이지로 시작합니다.
omnibus-remove-books = 병합한 책 제거
omnibus-remove-books-on = 켬: 책 { $count }권이 하이라이트, 진행률 및 독서 기록과 함께 서재에서 제거됩니다.
omnibus-remove-books-off = 끔: 책 { $count }권이 하이라이트, 진행률 및 독서 기록과 함께 서재에 남습니다.
omnibus-summary = 새 책은 EPUB 하나가 되며, 각 책마다 목차 항목이 하나씩 생깁니다.
omnibus-summary-pages = 새 책은 EPUB 하나가 되며, 각 책마다 목차 항목이 하나씩 생깁니다. 약 { $pages }입니다.
omnibus-merge = { $books } 병합
omnibus-title-needed = 새 책의 제목을 입력하십시오.
omnibus-number-invalid = 시리즈 번호가 숫자가 아닙니다. 2 또는 2.5와 같은 숫자를 입력하십시오.
omnibus-merging = 책 병합 중
omnibus-merged = { $books }을 “{ $title }”(으)로 병합했습니다.

omnibus-reading-contents = 목차 읽는 중
omnibus-no-entry-to-split = 이 책에는 분할 기준이 될 목차 항목이 없습니다.
omnibus-split-title = 여러 책으로 분할
omnibus-split-help = 새 책이 시작되는 항목을 모두 체크하십시오. 각 책은 다음에 체크한 항목 바로 앞까지 이어집니다. 새 책에는 이 책의 저자가 지정되며 표지는 없습니다.
omnibus-part-title = 새 책 제목
omnibus-part-checked-spoken = 체크되었습니다. Tab 키를 누르면 새 책 제목으로 이동합니다.
omnibus-split-count = { $number }번 책 · 약 { $pages }
omnibus-before-entry = { $entry }은(는) 처음 체크한 항목보다 앞에 있으므로 어느 새 책에도 들어가지 않습니다.
omnibus-before-text = 처음 체크한 항목 앞의 텍스트는 어느 새 책에도 들어가지 않습니다.
omnibus-before-entries = 처음 체크한 항목 앞의 항목은 어느 새 책에도 들어가지 않습니다.
omnibus-remove-source = 원본 책 제거
omnibus-remove-source-on = 켬: { $title }이(가) 하이라이트, 진행률 및 독서 기록과 함께 서재에서 제거됩니다.
omnibus-remove-source-off = 끔: { $title }이(가) 하이라이트, 진행률 및 독서 기록과 함께 서재에 남습니다.
omnibus-new-books = { $count ->
   *[other] 새 책 { $shown }권을 만듭니다.
}
omnibus-note-source-goes = 원본 책은 서재에서 제거됩니다.
omnibus-note-source-stays = 원본 책은 변경되지 않습니다.
omnibus-split = { $books }으로 분할
omnibus-check-an-entry = 새 책을 시작할 항목을 체크하십시오.
omnibus-part-title-needed = “{ $entry }” 책의 제목을 입력하십시오.
omnibus-splitting = 책 분할 중
omnibus-made = “{ $title }”에서 { $books }을 만들었습니다.
omnibus-contents-not-loaded = 책의 목차를 불러오지 못했습니다. { $reason }
omnibus-not-merged = 책을 병합하지 못했습니다. { $reason }
omnibus-not-split = 책을 분할하지 못했습니다. { $reason }
