## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = 게스트
server-level-read = 읽기
server-level-admin = 관리자
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = 책을 읽을 수 있습니다. 아무것도 저장되지 않으며, 모든 책이 비공개로 열립니다.
server-level-read-summary = 진행률, 하이라이트, 메모 및 내 단어장도 보관하고, 책을 오프라인으로 보관하고, Kobo를 동기화할 수 있습니다.
server-level-admin-summary = 책 추가 및 제거, 세부 정보, 서재 및 이 설정의 편집을 포함한 모든 작업을 할 수 있습니다.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = 책을 읽고, 진행률, 하이라이트, 메모 및 내 단어장을 보관하고, 책을 오프라인으로 보관하고, Kobo를 동기화할 수 있습니다.
# The warning under the level Admin in the level menu.
server-level-admin-caution = 직접 소유한 기기에만 사용하십시오. 이 기기는 모든 기기에서 책과 서재를 삭제할 수 있습니다.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level } 접근 권한
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = { $access } 요청…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = { $name }에 { $access } 요청…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = 모든 책을 비공개로 읽을 수 있습니다. 아무것도 저장되지 않습니다.
server-your-access-read = 책을 읽고, 읽던 위치를 보관하고, 하이라이트하고, 책을 오프라인으로 보관하고, Kobo를 동기화할 수 있습니다.
server-your-access-admin = 책 추가 및 제거, 세부 정보, 서재 및 서버 설정의 편집을 포함한 모든 작업을 할 수 있습니다.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name }이 이 서버에 저장된 키를 읽을 수 없어 다른 기기가 연결할 수 없습니다. 더 새로운 버전의 { -brand-name }이 저장했거나 키가 손상되었을 수 있습니다. { -brand-name }은 키를 그대로 둡니다.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name }이 이제 이 서버에 저장된 키를 읽을 수 있으므로 새 키를 만들지 않습니다.
server-devices-connected = { $count ->
    [0] 연결된 기기 없음
   *[other] 기기 { $count }대 연결됨
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
   *[other] 연결 요청 { $count }개
}
server-access-requests = { $count ->
   *[other] 추가 접근 권한 요청 { $count }개
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
   *[other] 기기 { $count }대가 연결을 요청합니다
}
server-access-requests-spoken = { $count ->
   *[other] 기기 { $count }대가 추가 접근 권한을 요청합니다
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] 이 Mac만
   *[other] 이 컴퓨터만
}
server-listen-all = 모든 네트워크
# The warning under "Network" while other computers can reach the server.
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

### Pairing.

server-too-many-wrong-codes = 잘못된 코드를 너무 많이 입력했습니다. 새 코드를 생성하십시오.
# The check of a pairing number before Allow.
server-same-number = { $name }에 같은 번호가 표시되는 경우에만 허용하십시오.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name }이 연결을 닫았으며 아무것도 보내지 않았습니다.
# The heading of the code entry.
server-pair-title-headless = { $name }이(가) 알려 주는 코드 입력
server-pair-title = { $name }에 표시된 코드 입력
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = { $name }에서 실행:
server-pair-hint = { $name }에서: 설정 › 다른 기기 › 기기 페어링…

### The books and the changes on this computer.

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
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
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
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } 및 { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $name }이(가) 다시 연결되면 { $list }이(가) 전송됩니다.
server-pending-many = { $name }이(가) 다시 연결되면 { $list }이(가) 전송됩니다.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name }이(가) { $title }에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 이 책에는 { $name }에 있는 내용이 표시됩니다.
   *[other] { $name }이(가) { $title } 외 { $more }권에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 이 책들에는 { $name }에 있는 내용이 표시됩니다.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
   *[other] { $name }이(가) 책 { $count }권에 대한 오프라인 변경 사항을 받아들이지 않았습니다. 해당 책에는 { $name }에 있는 내용이 표시됩니다.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
# The toast of a book that is not available offline.
server-not-offline = { $title }은(는) 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
# The same toast for a book without a known title.
server-not-offline-untitled = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
# The button of a request to the other Mac while the request waits.
server-waiting-for = { $name } 기다리는 중…
# The error of Try Again.
server-cant-reach = { $name }에 접속할 수 없습니다. { $name }이(가) 켜져 있는지 확인한 다음 다시 시도하십시오.
# The status while the app connects again.
server-connecting = 연결 중

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = 이더넷
server-libraries-held = { $system ->
    [mac] 다른 프로세스가 이 Mac의 서재를 점유하고 있습니다.
   *[other] 다른 프로세스가 이 컴퓨터의 서재를 점유하고 있습니다.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name } 서버가 포트 { $port }을(를) 사용할 수 없습니다. 이 포트를 사용하는 프로그램을 닫거나 다른 포트를 선택하십시오.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = 카탈로그가 포트 { $port }을(를) 사용할 수 없습니다. 이 포트를 사용하는 프로그램을 닫거나 다른 포트를 선택하십시오.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = { -brand-name }에 필요한 폴더가 이 컴퓨터의 다른 사용자에게 열려 있습니다. 이 컴퓨터를 다시 시작하십시오.
server-turn-on-to-connect = 다른 기기가 연결할 수 있도록 { -brand-name } 서버를 켜십시오.
server-not-the-command-host = 이 프로세스는 readwyn-cli의 명령 호스트가 아닙니다. readwyn-cli를 다시 시작한 다음 다시 시도하십시오.
server-command-host-no-network = 지금은 readwyn-cli의 명령 호스트가 서재를 보관하고 있어 네트워크 포트를 열지 않습니다. { -brand-name } 서버를 켜려면 { -brand-name }을 여십시오.
server-port-range = 포트는 1에서 65535 사이여야 합니다.
server-not-an-ip = { $ip }은(는) IP 주소가 아닙니다. 192.168.1.20과 같은 주소를 입력하십시오.
server-upload-interrupted = 업로드가 중단되었습니다. 다시 시작하십시오.
server-too-many-uploads = 이 Mac에서 업로드 { $count }개가 진행 중입니다. 추가가 끝날 때까지 기다린 다음 더 보내십시오.
server-answer-not-sent = { -brand-name } 서버가 응답을 보내지 못했습니다. 다시 시도하십시오.
server-almost-out-of-space = { $name }에 공간이 거의 없습니다.
server-removed-this-mac = { $name }에서 이 Mac을 제거했습니다.
server-stopped-sharing = { $name }이(가) 서재 공유를 중단했습니다. { $name }에서 { -brand-name } 서버를 켠 다음 다시 시도하십시오.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = { $name }의 앱만 이 작업을 할 수 있습니다.
server-app-has-every-level = 이 Mac의 앱에는 모든 수준의 권한이 있습니다.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = 이 Mac은 { $name }에서 { $level } 수준입니다. 이 작업에는 { $needed } 수준이 필요합니다. { $name }에 { $needed } 수준을 요청하십시오.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = 이 Mac은 { $name }에서 { $level } 수준입니다. 이 수준에서 한 번의 요청은 최대 { $size } MiB입니다. 한 번에 더 적게 보내십시오.
server-call-too-many-values = { $name }에 보내는 이 요청에 값이 너무 많습니다. 한 번의 요청에는 값이 최대 { $count }개까지 들어갈 수 있습니다. 한 번에 더 적게 보내십시오.
server-other-version = 이 Mac에는 다른 버전의 { -brand-name }이 있습니다.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name }의 { -brand-name }은 이전 버전이어서 이 작업을 할 수 없습니다. { $name }에서 { -brand-name }을 업데이트하십시오.
server-device-name-too-long = 이 기기의 이름이 너무 깁니다. 더 짧은 이름을 지정하십시오.
server-device-id-not-valid = 이 기기의 ID가 잘못되었습니다. 이 기기를 다시 페어링하십시오.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] 다른 macOS 사용자는 이 서재를 사용할 수 없습니다.
    [windows] 다른 Windows 사용자는 이 서재를 사용할 수 없습니다.
   *[other] 이 컴퓨터의 다른 사용자는 이 서재를 사용할 수 없습니다.
}
server-must-pair-first = 이 Mac을 먼저 페어링해야 합니다.
server-code-not-right-headless = 코드가 올바르지 않습니다. { $name }에서 ryn-server code를 다시 실행하십시오.
server-code-not-right = 코드가 올바르지 않습니다. { $name }에서 코드를 확인하십시오.
server-no-code-headless = { $name }에 페어링 코드가 없습니다. 먼저 그곳에서 ryn-server code를 실행하십시오.
server-no-code = { $name }에 페어링 코드가 표시되지 않습니다. 먼저 그곳에서 “기기 페어링”을 선택하십시오.
server-blocked-headless = 이 Mac에서 잘못된 코드를 너무 많이 입력했습니다. { $name }에서 ryn-server code를 다시 실행하십시오.
server-blocked = 이 Mac에서 잘못된 코드를 너무 많이 입력했습니다. { $name }에서 새 코드를 생성하십시오.
server-key-did-not-match = 이 Mac의 키가 코드와 일치하지 않습니다. 새 코드를 만든 다음 다시 페어링하십시오.
server-key-not-valid = 이 Mac의 키가 잘못되었습니다. 이 Mac을 다시 페어링하십시오.
server-too-many-requests = { $name }에 페어링 요청이 너무 많습니다. 대신 코드로 페어링하십시오.
server-request-waits = 이 Mac의 다른 요청이 { $name }에서 대기 중입니다. 먼저 그곳에서 응답하십시오.
server-request-not-open = 이 요청은 더 이상 열려 있지 않습니다. 다시 요청하십시오.
server-request-changed = 요청이 변경되었습니다.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] 해당 Mac은 페어링되지 않았습니다. 먼저 페어링하십시오.
   *[other] 해당 컴퓨터는 페어링되지 않았습니다. 먼저 페어링하십시오.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = 이 Mac에는 이미 { $access }이(가) 있습니다.
server-sync-not-previewed = 이 Mac에서 이 동기화를 미리 보지 않았습니다. 동기화를 다시 여십시오.
server-only-files-it-sends = 이 Mac은 직접 보내는 파일만 사용할 수 있습니다. { $name }의 파일은 사용할 수 없습니다.
server-device-of-another-mac = 기기는 연결된 컴퓨터에서만 작동합니다. 이 Mac은 { $name }의 기기를 사용할 수 없습니다.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = 이 기기 사본을 알 수 없습니다.
server-file-does-not-exist = 이 파일은 더 이상 서재에 없습니다. 다시 동기화한 다음 다시 시도하십시오.
server-not-a-file-of-libraries = 이 파일은 서재의 파일이 아니므로 { -brand-name } 서버가 보내지 않습니다.
server-not-a-plain-file-name = “{ $name }”은(는) 일반 파일 이름이 아닙니다. 폴더가 없는 이름을 사용하십시오.
server-upload-folder-not-valid = 이 요청의 업로드 폴더가 잘못되었습니다. 다시 시도하십시오.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = 리더 앱의 이름을 지정하십시오.
server-reader-app-removed = 이 리더 앱은 제거되었습니다.
server-catalogue-not-found = 이 페이지는 카탈로그에 없습니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-could-not-answer = 카탈로그가 이 요청에 응답하지 못했습니다. 다시 시도하십시오.
server-catalogue-no-page = 이 페이지는 카탈로그에 없습니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-sign-in = 이 카탈로그에는 리더 앱의 사용자 이름과 암호가 필요합니다. { -brand-name } › 설정 › 다른 기기 › 리더 앱에서 만들 수 있습니다.
server-catalogue-too-many = 연결이 너무 많습니다. 나중에 다시 시도하십시오.
server-catalogue-bad-request = 카탈로그가 이 요청을 알지 못합니다. 카탈로그의 처음으로 돌아가십시오.
server-catalogue-moved = 카탈로그가 이동했습니다. 다시 연결하십시오.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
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
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, 제목순.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = 검색: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = { $name }의 { $library } 검색
server-catalogue-by-author = 저자별
server-catalogue-by-author-summary = 각 저자의 책입니다.
server-catalogue-by-series = 시리즈별
server-catalogue-by-series-summary = 시리즈 순서대로 정렬된 각 시리즈의 책입니다.
server-catalogue-by-shelf = 책장별
server-catalogue-by-shelf-summary = 각 책장의 책입니다.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, { $number }번 책
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format }(원본)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] 이 Mac의 서재를 표시하는 중입니다.
   *[other] 이 컴퓨터의 서재를 표시하는 중입니다.
}
