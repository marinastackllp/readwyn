server-level-guest = 게스트
server-level-read = 읽기
server-level-admin = 관리자
server-level-guest-summary = 책을 읽을 수 있습니다. 아무것도 저장되지 않으며, 모든 책이 비공개로 열립니다.
server-level-read-summary = 진행률, 하이라이트, 메모 및 내 단어장도 보관하고, 책을 오프라인으로 보관하고, 전자책 리더기를 동기화할 수 있습니다.
server-level-admin-summary = 책 추가 및 제거, 세부 정보, 서재 및 이 설정의 편집을 포함한 모든 작업을 할 수 있습니다.
server-level-read-summary-spoken = 책을 읽고, 진행률, 하이라이트, 메모 및 내 단어장을 보관하고, 책을 오프라인으로 보관하고, 전자책 리더기를 동기화할 수 있습니다.
server-level-admin-caution = 직접 소유한 기기에만 사용하십시오. 이 기기는 모든 기기에서 책과 서재를 삭제할 수 있습니다.
server-access = { $level } 접근 권한
server-ask-for = { $access } 요청…
server-ask-name-for = { $name }에 { $access } 요청…
server-your-access-guest = 모든 책을 비공개로 읽을 수 있습니다. 아무것도 저장되지 않습니다.
server-your-access-read = 책을 읽고, 읽던 위치를 보관하고, 하이라이트하고, 책을 오프라인으로 보관하고, 전자책 리더기를 동기화할 수 있습니다.
server-your-access-admin = 책 추가 및 제거, 세부 정보, 서재 및 서버 설정의 편집을 포함한 모든 작업을 할 수 있습니다.

server-key-unreadable = { -brand-name }이 이 서버에 저장된 키를 읽을 수 없어 다른 기기가 연결할 수 없습니다. 더 새로운 버전의 { -brand-name }이 저장했거나 키가 손상되었을 수 있습니다. { -brand-name }은 키를 그대로 둡니다.
server-key-not-stored = { -brand-name }이 이 서버의 키를 읽거나 저장할 수 없어 다른 기기가 연결할 수 없습니다. { $reason }
server-key-reset-reads = { -brand-name }이 이제 이 서버에 저장된 키를 읽을 수 있으므로 새 키를 만들지 않습니다.
server-devices-connected = { $count ->
    [0] 연결된 기기 없음
   *[other] 기기 { $count }대 연결됨
}
server-requests = { $count ->
   *[other] 연결 요청 { $count }개
}
server-access-requests = { $count ->
   *[other] 추가 접근 권한 요청 { $count }개
}
server-requests-spoken = { $count ->
   *[other] 기기 { $count }대가 연결을 요청합니다
}
server-access-requests-spoken = { $count ->
   *[other] 기기 { $count }대가 추가 접근 권한을 요청합니다
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] 이 Mac만
   *[other] 이 컴퓨터만
}
server-listen-all = 모든 네트워크
server-listen-warning-all = { $system ->
    [mac] 네트워크에 있는 모든 기기가 이 Mac에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
   *[other] 네트워크에 있는 모든 기기가 이 컴퓨터에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
}
server-listen-warning-network = { $system ->
    [mac] { $network }에 있는 모든 기기가 이 Mac에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
   *[other] { $network }에 있는 모든 기기가 이 컴퓨터에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
}
server-listen-warning-address = { $system ->
    [mac] { $address }의 네트워크에 있는 모든 기기가 이 Mac에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
   *[other] { $address }의 네트워크에 있는 모든 기기가 이 컴퓨터에 접속할 수 있습니다. 페어링된 기기만 서재를 열 수 있습니다.
}

server-too-many-wrong-codes = 잘못된 코드를 너무 많이 입력했습니다. 새 코드를 생성하십시오.
server-same-number = { $name }에 같은 번호가 표시되는 경우에만 허용하십시오.
server-sent-nothing = { -brand-name }이 연결을 닫았으며 아무것도 보내지 않았습니다.
server-pair-title-headless = { $name }이(가) 알려 주는 코드 입력
server-pair-title = { $name }에 표시된 코드 입력
server-pair-hint-headless = { $name }에서 실행:
server-pair-hint = { $name }에서: 설정 › 다른 기기 › 기기 페어링…

server-offline-books = { $count ->
    [0] { $system ->
        [mac] 이 Mac에 보관된 책 없음
       *[other] 이 컴퓨터에 보관된 책 없음
    }
   *[other] { $system ->
        [mac] 이 Mac에 보관된 책 { $count }권 · { $size }
       *[other] 이 컴퓨터에 보관된 책 { $count }권 · { $size }
    }
}
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
server-pending-books = { $count ->
   *[other] 책 { $count }권의 진행률
}
server-pending-highlights = { $count ->
   *[other] 하이라이트 { $count }개
}
server-pending-bookmarks = { $count ->
   *[other] 책갈피 { $count }개
}
server-pending-words = { $count ->
   *[other] 저장한 단어 { $count }개
}
server-list-and = { $rest } 및 { $last }
server-pending-one = { $name }이(가) 다시 연결되면 { $list }이(가) 전송됩니다.
server-pending-many = { $name }이(가) 다시 연결되면 { $list }이(가) 전송됩니다.
server-offline-refused = { $more ->
    [0] { $name }이(가) { $title }에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 이 책에는 { $name }에 있는 내용이 표시됩니다.
   *[other] { $name }이(가) { $title } 외 { $more }권에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 이 책들에는 { $name }에 있는 내용이 표시됩니다.
}
server-offline-refused-untitled = { $count ->
   *[other] { $name }이(가) 책 { $count }권에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 해당 책에는 { $name }에 있는 내용이 표시됩니다.
}
server-note-refused = { $name }이(가) { $title }에 오프라인으로 작성한 메모를 받아들이지 않았습니다. 메모는 복사하거나 닫을 때까지 여기에 남아 있습니다.
server-notes-refused = { $count ->
   *[other] { $name }이(가) 오프라인으로 작성한 메모 { $count }개를 받아들이지 않았습니다. 메모는 복사하거나 닫을 때까지 여기에 남아 있습니다.
}
server-note-refused-copy = 복사하기

server-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
server-not-offline = { $title }은(는) 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
server-not-offline-untitled = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
server-waiting-for = { $name } 기다리는 중…
server-cant-reach = { $name }에 접속할 수 없습니다. { $name }이(가) 켜져 있는지 확인한 다음 다시 시도하십시오.
server-connecting = 연결 중

server-fallback-name = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
server-network-wifi = Wi-Fi
server-network-ethernet = 이더넷
server-libraries-held = { $system ->
    [mac] 실행 중인 다른 { -brand-name }이 이 Mac의 서재를 사용하고 있습니다.
   *[other] 실행 중인 다른 { -brand-name }이 이 컴퓨터의 서재를 사용하고 있습니다.
}
server-cannot-listen = { -brand-name } 서버가 포트 { $port }을(를) 사용할 수 없습니다. 이 포트를 사용하는 프로그램을 닫거나 다른 포트를 선택하십시오.
server-catalogue-cannot-listen = 카탈로그가 포트 { $port }을(를) 사용할 수 없습니다. 이 포트를 사용하는 프로그램을 닫거나 다른 포트를 선택하십시오.
server-socket-folder-not-private = { -brand-name }에 필요한 폴더가 이 컴퓨터의 다른 사용자에게 열려 있습니다. 이 컴퓨터를 다시 시작하십시오.
server-turn-on-to-connect = 다른 기기가 연결할 수 있도록 { -brand-name } 서버를 켜십시오.
server-sharing-paused = { $system ->
    [mac] 공유가 일시 정지되었습니다: 이 Mac이 공유하도록 설정하지 않은 네트워크에 있습니다. 기기를 페어링하려면 먼저 설정 › 다른 기기에서 “이 네트워크에서 공유”를 클릭하십시오.
   *[other] 공유가 일시 정지되었습니다: 이 컴퓨터가 공유하도록 설정하지 않은 네트워크에 있습니다. 기기를 페어링하려면 먼저 설정 › 다른 기기에서 “이 네트워크에서 공유”를 클릭하십시오.
}
server-not-the-command-host = 이 프로세스는 readwyn-cli의 명령 호스트가 아닙니다. readwyn-cli를 다시 시작한 다음 다시 시도하십시오.
server-command-host-no-network = 지금은 readwyn-cli의 명령 호스트가 서재를 보관하고 있어 네트워크 포트를 열지 않습니다. { -brand-name } 서버를 켜려면 { -brand-name }을 여십시오.
server-port-range = 포트는 1에서 65535 사이여야 합니다.
server-not-an-ip = { $ip }은(는) IP 주소가 아닙니다. 192.168.1.20과 같은 주소를 입력하십시오.
server-upload-interrupted = 업로드가 중단되었습니다. 다시 시작하십시오.
server-too-many-uploads = 이 기기에서 업로드 { $count }개가 진행 중입니다. 추가가 끝날 때까지 기다린 다음 더 보내십시오.
server-answer-not-sent = { -brand-name } 서버가 응답을 보내지 못했습니다. 다시 시도하십시오.
server-almost-out-of-space = { $name }에 공간이 거의 없습니다.
server-removed-this-mac = { $name }에서 이 기기를 제거했습니다.
server-stopped-sharing = { $name }이(가) 서재 공유를 중단했습니다. { $name }에서 { -brand-name } 서버를 켠 다음 다시 시도하십시오.
server-only-the-app = { $name }의 앱만 이 작업을 할 수 있습니다.
server-app-has-every-level = 이 기기의 앱에는 모든 수준의 권한이 있습니다.
server-level-too-low = 이 기기는 { $name }에서 { $level } 수준입니다. 이 작업에는 { $needed } 수준이 필요합니다. { $name }에 { $needed } 수준을 요청하십시오.
server-call-too-large = 이 기기는 { $name }에서 { $level } 수준입니다. 이 수준에서 한 번의 요청은 최대 { $size } MiB입니다. 한 번에 더 적게 보내십시오.
server-call-too-many-values = { $name }에 보내는 이 요청에 값이 너무 많습니다. 한 번의 요청에는 값이 최대 { $count }개까지 들어갈 수 있습니다. 한 번에 더 적게 보내십시오.
server-other-version = 이 기기에는 다른 버전의 { -brand-name }이 있습니다.
server-call-unknown = { $name }의 { -brand-name }은 이전 버전이어서 이 작업을 할 수 없습니다. { $name }에서 { -brand-name }을 업데이트하십시오.
server-device-name-too-long = 이 기기의 이름이 너무 깁니다. 더 짧은 이름을 지정하십시오.
server-device-id-not-valid = 이 기기의 ID가 잘못되었습니다. 이 기기를 다시 페어링하십시오.
server-other-macos-user = { $system ->
    [mac] 다른 macOS 사용자는 이 서재를 사용할 수 없습니다.
    [windows] 다른 Windows 사용자는 이 서재를 사용할 수 없습니다.
   *[other] 이 컴퓨터의 다른 사용자는 이 서재를 사용할 수 없습니다.
}
server-must-pair-first = 이 기기를 먼저 페어링해야 합니다.
server-code-not-right-headless = 코드가 올바르지 않습니다. { $name }에서 ryn-server code를 다시 실행하십시오.
server-code-not-right = 코드가 올바르지 않습니다. { $name }에서 코드를 확인하십시오.
server-no-code-headless = { $name }에 페어링 코드가 없습니다. 먼저 그곳에서 ryn-server code를 실행하십시오.
server-no-code = { $name }에 페어링 코드가 표시되지 않습니다. 먼저 그곳에서 “기기 페어링”을 선택하십시오.
server-blocked-headless = 이 기기에서 잘못된 코드를 너무 많이 입력했습니다. { $name }에서 ryn-server code를 다시 실행하십시오.
server-blocked = 이 기기에서 잘못된 코드를 너무 많이 입력했습니다. { $name }에서 새 코드를 생성하십시오.
server-key-did-not-match = 이 기기의 키가 코드와 일치하지 않습니다. 새 코드를 만든 다음 다시 페어링하십시오.
server-key-not-valid = 이 기기의 키가 잘못되었습니다. 이 기기를 다시 페어링하십시오.
server-too-many-requests = { $name }에 페어링 요청이 너무 많습니다. 대신 코드로 페어링하십시오.
server-request-waits = 이 기기의 다른 요청이 { $name }에서 대기 중입니다. 먼저 그곳에서 응답하십시오.
server-request-not-open = 이 요청은 더 이상 열려 있지 않습니다. 다시 요청하십시오.
server-request-changed = 요청이 변경되었습니다.
server-mac-not-paired = 해당 기기는 페어링되지 않았습니다. 먼저 페어링하십시오.
server-has-access-already = 이 기기에는 이미 { $access }이(가) 있습니다.
server-sync-not-previewed = 이 기기에서 이 동기화를 미리 보지 않았습니다. 동기화를 다시 여십시오.
server-only-files-it-sends = 이 기기는 직접 보내는 파일만 사용할 수 있습니다. { $name }의 파일은 사용할 수 없습니다.
server-device-of-another-mac = 기기는 연결된 컴퓨터에서만 작동합니다. 이 컴퓨터는 { $name }의 기기를 사용할 수 없습니다.
server-device-copy-unknown = 이 기기 사본을 알 수 없습니다.
server-file-does-not-exist = 이 파일은 더 이상 서재에 없습니다. 다시 동기화한 다음 다시 시도하십시오.
server-not-a-file-of-libraries = 이 파일은 서재의 파일이 아니므로 { -brand-name } 서버가 보내지 않습니다.
server-not-a-plain-file-name = “{ $name }”은(는) 일반 파일 이름이 아닙니다. 폴더가 없는 이름을 사용하십시오.
server-file-name-too-long = 파일 이름 “{ $name }”이(가) 너무 깁니다. 파일에 더 짧은 이름을 지정한 다음 다시 시도하십시오.
server-upload-folder-not-valid = 이 요청의 업로드 폴더가 잘못되었습니다. 다시 시도하십시오.

server-reader-app-needs-name = 리더 앱의 이름을 지정하십시오.
server-reader-app-removed = 이 리더 앱은 제거되었습니다.
server-catalogue-not-found = 이 페이지는 카탈로그에 없습니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-could-not-answer = 카탈로그가 이 요청에 응답하지 못했습니다. 다시 시도하십시오.
server-catalogue-no-page = 이 페이지는 카탈로그에 없습니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-sign-in = 이 카탈로그에는 리더 앱의 사용자 이름과 암호가 필요합니다. { -brand-name } › 설정 › 다른 기기 › 리더 앱에서 만들 수 있습니다.
server-catalogue-too-many = 연결이 너무 많습니다. 나중에 다시 시도하십시오.
server-catalogue-bad-request = 카탈로그가 이 요청을 알지 못합니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-moved = 카탈로그가 이동했습니다. 다시 연결하십시오.
server-catalogue-other-name = { $system ->
    [mac] 이 Mac은 이 이름으로 카탈로그에 응답하지 않습니다. 주소를 사용하거나 { -brand-name } › 설정 › 다른 기기 › 리더 앱 › 다른 이름에서 이름을 추가하십시오.
   *[other] 이 컴퓨터는 이 이름으로 카탈로그에 응답하지 않습니다. 주소를 사용하거나 { -brand-name } › 설정 › 다른 기기 › 리더 앱 › 다른 이름에서 이름을 추가하십시오.
}
server-catalogue-name-bad = “{ $name }”은(는) 컴퓨터 이름이 아닙니다. 이름은 문자, 숫자 및 하이픈으로 이루어지며, 각 부분 사이에 점이 있습니다(예: mac.home).
server-catalogue-names-too-many = 목록에는 이름을 최대 { $count }개까지 넣을 수 있습니다.
server-catalogue-off = 카탈로그가 꺼져 있습니다.
server-catalogue-read-only = 카탈로그가 읽기 전용입니다.
server-catalogue-other-site = 카탈로그는 웹사이트의 페이지가 아니라 리더 앱에 응답합니다.
server-catalogue-books = { $count ->
   *[other] 책 { $shown }권
}
server-catalogue-recent = 최근 추가됨
server-catalogue-recent-summary = 가장 최근에 추가된 책입니다.
server-catalogue-reading = 지금 읽는 중
server-catalogue-all = 모든 책
server-catalogue-all-summary = { $books }, 제목순.
server-catalogue-search = 검색: { $words }
server-catalogue-search-library = { $name }의 { $library } 검색
server-catalogue-by-author = 저자별
server-catalogue-by-author-summary = 각 저자의 책입니다.
server-catalogue-by-series = 시리즈별
server-catalogue-by-series-summary = 시리즈 순서대로 정렬된 각 시리즈의 책입니다.
server-catalogue-by-shelf = 책장별
server-catalogue-by-shelf-summary = 각 책장의 책입니다.
server-catalogue-series-book = { $series }, { $number }번 책
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format }(원본)
server-showing-this-device-libraries = { $system ->
    [mac] 이 Mac의 서재를 표시하는 중입니다.
   *[other] 이 컴퓨터의 서재를 표시하는 중입니다.
}
server-code-not-made = 코드를 만들지 못했습니다. { $reason }
server-connection-not-changed = 연결을 변경하지 못했습니다. { $reason }
server-not-connected = { -brand-name }이 연결하지 못했습니다. { $reason }
server-not-loaded = { -brand-name }이 연결을 확인하지 못했습니다. { $reason }
server-request-not-answered = 요청에 응답하지 못했습니다. { $reason }
server-request-not-sent = 요청을 보내지 못했습니다. { $reason }
