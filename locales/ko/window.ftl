window-place-library = 서재
window-place-notebook = 노트
window-place-stats = 통계
window-place-health = 정리
window-place-sync = 동기화
window-place-settings = 설정
window-place-library-spoken = { $count ->
   *[other] 서재, 책 { $shown }권
}
window-place-notebook-spoken = { $count ->
   *[other] 노트, 하이라이트 { $shown }개
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
   *[other] 단어 { $shown }개
}
window-place-notebook-description = 내 단어장 및 책에 대한 메모
window-place-year-review-description = 한 해를 카드 한 장씩 보여 주는 짧은 이야기입니다. 모든 연도는 통계에 있습니다.
window-place-year-review-description-books = { $count ->
   *[other] 다 읽은 책 { $count }권. 한 해를 카드 한 장씩 보여 주는 짧은 이야기입니다. 모든 연도는 통계에 있습니다.
}
window-year-review-line = { $count ->
   *[other] 책 { $count }권 · 한 해 보기
}
window-year-review-line-see = 한 해 보기
window-sync-description = { $device }: 기기 추출, 이 기기의 옵션 및 변경 사항 검토.
window-place-health-spoken = { $count ->
   *[other] 정리, 발견 사항 { $shown }개
}
window-show-sidebar = 사이드바 보기
window-sidebar = 사이드바
window-title = { -brand-name }
window-search-placeholder = 제목, 저자, 시리즈 검색
window-search-spoken = 제목, 저자, 시리즈 검색
window-shelf-name-placeholder = 새 책장
window-find-author-placeholder = 저자 찾기
window-find-tag-placeholder = 태그 찾기
window-review-placeholder = 이 책에 대한 감상
window-search-description = F1 키를 누르면 윈도우의 키를 알려 줍니다.

window-no-library = 서재 없음
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, { $device }의 서재, 접근 권한: { $level }
window-switcher-switch-or-create = 다른 것으로 전환하거나 새로 만듭니다
window-switcher-description-remote = 서재 선택. 내 접근 권한: { $access }
window-libraries-here = { $system ->
    [mac] 이 Mac의 서재
   *[other] 이 컴퓨터의 서재
}
window-create-library = 서재 생성…
window-import-calibre = calibre에서 가져오기…
window-use-libraries-here = { $system ->
    [mac] 이 Mac의 서재 사용
   *[other] 이 컴퓨터의 서재 사용
}
window-use-libraries-other = 다른 컴퓨터의 서재 사용…
window-manage-libraries = 서재 관리…
window-no-device = 기기 없음
window-pair-deny = 거부
window-pair-allow = 허용
window-device-access = 접근 권한 부여…
window-device-open-sync = 동기화 열기
window-device-review = 변경 사항 검토
window-device-more = 이 기기에 대한 기타 동작
window-device-more-spoken = { $device }에 대한 기타 동작
window-device-menu-sync = 동기화
window-eject-device = { $name } 추출
window-importing-calibre = calibre에서 가져오는 중
window-quit-importing-title = calibre에서 가져오기를 중단하고 종료하겠습니까?
window-quit-importing-device-title = { $device }에서 가져오기를 중단하고 종료하겠습니까?
window-quit-importing-text = { $count ->
   *[other] 현재 책을 마친 후 가져오기가 중단됩니다. 도착한 책 { $count }권은 “{ $library }”에 그대로 남습니다.
}
window-quit-imports-title = 모든 가져오기를 중단하고 종료하겠습니까?
window-quit-imports-text = 각 가져오기는 현재 책을 마친 후 중단됩니다. 도착한 책은 각 라이브러리에 그대로 남습니다.
window-quit-importing-keep = 계속 가져오기
window-quit-importing-quit = 중단 후 종료
window-quit-stopping-import = 가져오기를 중단하는 중…
window-quit-merge-title = 병합을 중단하고 종료하겠습니까?
window-quit-split-title = 분할을 중단하고 종료하겠습니까?
window-quit-add-title = 책 추가를 중단하고 종료하겠습니까?
window-quit-fetch-title = 책 세부 정보 받아오기를 중단하고 종료하겠습니까?
window-quit-covers-title = 표지 검색을 중단하고 종료하겠습니까?
window-quit-count-title = 단어 수 세기를 중단하고 종료하겠습니까?
window-quit-convert-title = 책 변환을 중단하고 종료하겠습니까?
window-quit-check-title = 책 파일 확인을 중단하고 종료하겠습니까?
window-quit-sync-title = 동기화를 중단하고 종료하겠습니까?
window-quit-send-title = 기기로 보내기를 중단하고 종료하겠습니까?
window-quit-remove-title = 기기에서 책 제거를 중단하고 종료하겠습니까?
window-quit-eject-title = 기기 추출을 중단하고 종료하겠습니까?
window-quit-restore-title = 백업 복원을 중단하고 종료하겠습니까?
window-quit-goodreads-title = Goodreads에서 가져오기를 중단하고 종료하겠습니까?
window-quit-offline-title = 책 다운로드를 중단하고 종료하겠습니까?
window-quit-tasks-title = 이 작업들을 중단하고 종료하겠습니까?
window-quit-whole-text = 완료되지 않으면 책은 그대로 유지됩니다.
window-quit-parts-text = 지금까지 완료된 내용은 그대로 남습니다.
window-quit-search-text = 검색에서 지금까지 찾은 내용은 책에 적용되지 않습니다. 나중에 다시 검색할 수 있습니다.
window-quit-device-text = { -brand-name }이 기기에 쓰는 작업을 먼저 마칩니다. 이 작업은 최대 1분이 걸립니다. { -brand-name }이 종료될 때까지 기기를 연결해 두십시오.
window-quit-tasks-device-text = 지금까지 완료된 내용은 그대로 남습니다. 기기가 연결되어 있으면 { -brand-name }이 종료될 때까지 연결해 두십시오.
window-quit-tasks-keep = 작업 계속하기
window-quit-tasks-quit = 중단 후 종료
window-quit-stopping-tasks = 작업을 중단하는 중…
window-quit-lost-notes-title = { $count ->
   *[other] 메모가 저장되지 않았습니다.
}
window-quit-lost-notes-text = { $count ->
   *[other] { -brand-name }이 메모를 서재에도 이 컴퓨터에도 저장할 수 없습니다. 지금 종료하면 메모가 사라집니다.
}
window-quit-lost-reviews-title = { $count ->
   *[other] 리뷰가 저장되지 않았습니다.
}
window-quit-lost-reviews-text = { $count ->
   *[other] { -brand-name }이 리뷰를 서재에도 이 컴퓨터에도 저장할 수 없습니다. 지금 종료하면 리뷰가 사라집니다.
}
window-quit-lost-both-title = 메모와 리뷰가 저장되지 않았습니다.
window-quit-lost-both-text = { -brand-name }이 메모와 리뷰를 서재에도 이 컴퓨터에도 저장할 수 없습니다. 지금 종료하면 메모와 리뷰가 사라집니다.
window-quit-lost-quit = 그래도 종료
window-quit-lost-cancel = 취소
window-quit-saving-title = 변경 사항을 아직 저장하는 중
window-quit-saving-text = 지금 종료하면 저장되지 않은 변경 사항이 사라집니다.
window-quit-saving-keep = 계속 기다리기
window-quit-saving-quit = 그래도 종료
window-waiting-to-send = 보내기 대기 중

window-guest-private = 비공개 읽기
window-guest-badge = 게스트
window-guest-connected-line = 연결됨: { $name }
window-guest-unreachable-line = 접속할 수 없음: { $name }
window-guest-open = 모든 책을 열고 읽을 수 있음
window-guest-nothing-saved = 아무것도 저장되지 않음: 진행률, 하이라이트 및 평점 없음

window-toast-error = 오류
window-toast-dismiss = 닫기
window-toast-undo = 실행 취소
window-toast-held-spoken = { $text } 알림에 실행 취소가 있습니다.
window-toast-more-failures = { $more ->
   *[other] { $shown } 이 외에 문제가 { $more }개 더 있습니다.
}
window-chooser-opens = 파일 선택 윈도우를 여는 중…
window-chooser-failed = { $system ->
    [mac] 파일 선택 윈도우를 열지 못했습니다. { -brand-name }을 다시 시작한 다음 다시 시도하십시오.
    [windows] { -brand-name }이 파일 선택 윈도우에서 파일이나 폴더를 받지 못했습니다. 이 컴퓨터의 디스크에 있는 항목을 선택한 다음 다시 시도하십시오.
   *[other] 파일 선택 윈도우를 열지 못했습니다. xdg-desktop-portal-gtk를 설치한 다음 다시 시도하십시오.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, { $name }의 서재
window-switcher-description-remote-read = 서재 선택. 읽기 수준에서는 책의 독서 상태를 지정하고, 읽던 위치를 보관하고, 하이라이트하고, 책을 오프라인으로 보관하고, 전자책 리더기를 동기화할 수 있습니다.
window-connection-description = 설정의 다른 기기를 엽니다: 연결, 접근 권한 및 연결 해제.
window-device-status-spoken = { $device }, { $line }. { $action } 버튼은 사이드바에 있습니다. 검색에서 { $back } 키를 세 번 누르십시오.
window-pair-request-spoken = { $name }이(가) 연결을 요청합니다. 페어링 번호는 { $number }입니다. 허용 및 거부 버튼은 사이드바에 있으며, 검색에서 { $back } 키를 누르면 이동합니다. 설정의 다른 기기에서도 접근 권한을 선택할 수 있습니다.
window-remote-status-spoken = { $name }의 서재를 표시하는 중입니다.
window-library-opened-spoken = 이제 윈도우에 { $place }이(가) 표시됩니다.
window-keys-spoken = Tab 키를 누르면 사이드바에서 검색과 책으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. 사이드바에는 서재, 하이라이트와 내 단어장이 있는 노트, 통계 및 전자책 리더기의 검토와 기기 추출이 있는 동기화가 있습니다. 화살표 키로 책 사이를 이동하고, Return 키를 누르면 책 페이지를 엽니다. { $menu } 키를 누르면 책의 메뉴를 엽니다. { $search } 키를 누르면 검색으로 이동합니다. { $add } 키를 누르면 책을 추가합니다. { $settings } 키를 누르면 음성, 전자책 리더기 및 다른 기기가 있는 설정을 엽니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
window-keys-notebook-spoken = 탭에서 왼쪽 및 오른쪽 화살표 키를 누르면 하이라이트 또는 내 단어장이 표시됩니다. Tab 키를 누르면 검색, 책 및 목록으로 이동합니다. 목록에서는 위쪽 및 아래쪽 화살표 키로 항목 사이를 이동합니다. 하이라이트에서 Return 키를 누르면 하이라이트의 동작으로 이동합니다. 단어에서 Return 키를 누르면 전체 항목이 표시되고, Tab 키를 누르면 제거 버튼으로 이동합니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
window-keys-book-spoken = Tab 키를 누르면 책의 동작을 거쳐 탭으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. 탭에서 왼쪽 및 오른쪽 화살표 키를 누르면 개요, 하이라이트, 리뷰 및 세부 정보가 표시됩니다. 개요에는 책이 속한 책장이 있습니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
window-keys-filter-spoken = Tab 키를 누르면 다음 체크 상자 또는 섹션으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. Space 키를 누르면 체크 상자를 체크하거나 칩을 선택합니다. 칩 섹션에서는 왼쪽 및 오른쪽 화살표 키로 칩 사이를 이동합니다. Escape 키를 누르면 필터를 닫습니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
window-keys-place-spoken = Tab 키를 누르면 이 페이지를 거쳐 사이드바로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. Escape 키를 누르면 서재로 돌아갑니다. { $search } 키를 누르면 검색으로 이동합니다. { $settings } 키를 누르면 설정을 엽니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
window-start-failed-title = { -brand-name }을 시작할 수 없습니다
window-start-failed-text = { $reason } { -brand-name }을 종료한 다음 다시 여십시오.
window-start-failed-quit = 종료
window-start-failed-no-window = 시스템이 { -brand-name }의 윈도우를 열지 않았습니다.
