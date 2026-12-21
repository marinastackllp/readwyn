## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name } 서버에는 { -brand-name }.app이 필요합니다: macOS는 앱 번들에서 서버를 시작합니다.
client-server-did-not-start = { -brand-name } 서버가 시작되지 않았습니다. 다시 시도하십시오.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name }에서 이 버전의 { -brand-name }이 읽을 수 없는 응답을 보냈습니다. 두 기기 모두에서 { -brand-name }을 업데이트하십시오.
client-server-did-not-stop = { -brand-name } 서버가 중단되지 않았습니다. 활성 상태 보기에서 서버를 종료하십시오.
client-server-switch-in-the-app = { -brand-name } 서버는 { -brand-name }에서 켜거나 끄십시오: readwyn-cli는 서재를 보관하지 않습니다.
client-choose-this-mac-for-server = { $system ->
    [mac] { -brand-name } 서버를 켜려면 “표시할 서재가 있는 기기”에서 “이 Mac”을 선택하십시오.
   *[other] { -brand-name } 서버를 켜려면 “표시할 서재가 있는 기기”에서 “이 컴퓨터”를 선택하십시오.
}
client-libraries-held = { $system ->
    [mac] 다른 프로세스가 이 Mac의 서재를 점유하고 있습니다.
   *[other] 다른 프로세스가 이 컴퓨터의 서재를 점유하고 있습니다.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] 상대 Mac의 주소를 입력하십시오.
   *[other] 상대 컴퓨터의 주소를 입력하십시오.
}
client-cant-reach = { $name }에 접속할 수 없습니다. { $name }이(가) 켜져 있는지 확인한 다음 다시 시도하십시오.
client-cant-reach-address = { $address }에 접속할 수 없습니다. 두 기기가 같은 네트워크에 있는지, 그리고 상대 기기에서 { -brand-name } 서버가 켜져 있는지 확인하십시오.
client-not-readwyn = { $address }에 있는 기기가 { -brand-name } 서버처럼 응답하지 않았습니다. 주소를 확인한 다음 다시 시도하십시오.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: 다른 사용자의 소켓입니다
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = 상대 기기가 응답을 멈췄습니다
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = 상대 기기로 보내기를 기다리는 변경 사항이 더 새로운 버전의 { -brand-name }에서 만들어졌습니다. 이 변경 사항과 그 이후의 변경 사항을 보내려면 { -brand-name }을 업데이트하십시오.
client-other-mac-unreachable = { $system ->
    [mac] 상대 Mac에 접속할 수 없습니다. 상대 Mac이 켜져 있는지 확인한 다음 다시 시도하십시오.
   *[other] 상대 컴퓨터에 접속할 수 없습니다. 상대 컴퓨터가 켜져 있는지 확인한 다음 다시 시도하십시오.
}
client-connect-first = { $system ->
    [mac] 먼저 상대 Mac에 연결하십시오.
   *[other] 먼저 상대 컴퓨터에 연결하십시오.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] 서재가 있는 Mac이 아니라 이 Mac이 이 요청에 응답합니다. 다시 시도하십시오.
   *[other] 서재가 있는 컴퓨터가 아니라 이 컴퓨터가 이 요청에 응답합니다. 다시 시도하십시오.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] { $name }에서 이 Mac을 허용하기를 기다리는 중입니다.
   *[other] { $name }에서 이 컴퓨터를 허용하기를 기다리는 중입니다.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] { $name }을(를) 찾았습니다. 상대 기기가 먼저 이 Mac을 알아야 합니다.
   *[other] { $name }을(를) 찾았습니다. 상대 기기가 먼저 이 컴퓨터를 알아야 합니다.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name }에서 { $access }을(를) 허용하지 않았습니다.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name }에서 이 Mac을 허용하지 않았습니다.
   *[other] { $name }에서 이 컴퓨터를 허용하지 않았습니다.
}
client-removed-this-mac = { $system ->
    [mac] { $name }에서 이 Mac을 제거했습니다. 다시 페어링하십시오.
   *[other] { $name }에서 이 컴퓨터를 제거했습니다. 다시 페어링하십시오.
}
client-not-the-paired = { $system ->
    [mac] 이 기기는 이 Mac과 페어링한 { $name }이(가) 아닙니다.
   *[other] 이 기기는 이 컴퓨터와 페어링한 { $name }이(가) 아닙니다.
}
client-not-the-asked = { $system ->
    [mac] 이 기기는 이 Mac이 페어링을 요청한 { $name }이(가) 아닙니다. 주소를 확인한 다음 다시 페어링하십시오.
   *[other] 이 기기는 이 컴퓨터가 페어링을 요청한 { $name }이(가) 아닙니다. 주소를 확인한 다음 다시 페어링하십시오.
}
client-code-not-right = 코드가 올바르지 않습니다. { $name }에서 코드를 확인하십시오.
client-mac-paired = Mac이 페어링되었습니다.
client-forget-only-another-key = { $system ->
    [mac] 이 Mac은 다른 키를 표시한 기기만 지울 수 있습니다.
   *[other] 이 컴퓨터는 다른 키를 표시한 기기만 지울 수 있습니다.
}
client-no-access-request-here = { $system ->
    [mac] 이 Mac의 서재에는 접근 권한 요청이 필요하지 않습니다: 이 Mac에는 모든 수준의 권한이 있습니다.
   *[other] 이 컴퓨터의 서재에는 접근 권한 요청이 필요하지 않습니다: 이 컴퓨터에는 모든 수준의 권한이 있습니다.
}
client-guest-needs-read = { $system ->
    [mac] 이 Mac은 { $name }에서 게스트 수준입니다. 이 작업에는 읽기 수준이 필요합니다.
   *[other] 이 컴퓨터는 { $name }에서 게스트 수준입니다. 이 작업에는 읽기 수준이 필요합니다.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] 이 Mac의 책은 항상 사용할 수 있습니다.
   *[other] 이 컴퓨터의 책은 항상 사용할 수 있습니다.
}
client-not-offline = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
client-book-not-open = 책이 열려 있지 않습니다. 책을 다시 여십시오.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] 상대 Mac에 접속할 수 없는 동안에는 하이라이트를 복원할 수 없습니다. 상대 Mac에 다시 접속되면 다시 시도하십시오.
   *[other] 상대 컴퓨터에 접속할 수 없는 동안에는 하이라이트를 복원할 수 없습니다. 상대 컴퓨터에 다시 접속되면 다시 시도하십시오.
}
client-choose-calibre-folder = calibre 서재 폴더를 선택하십시오.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder }이(가) 비어 있습니다
client-no-device = 연결된 기기가 없습니다.
client-preview-out-of-date = 이 미리 보기는 최신 상태가 아닙니다. 동기화를 다시 여십시오.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = 기기의 사본이 업로드되지 않았습니다.
client-device-changed = 동기화 중에 기기가 변경되었습니다. 동기화를 다시 여십시오.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = 기기의 파일 또는 폴더가 다른 위치를 가리키는 링크입니다. { -brand-name }은 링크를 통해 기록하지 않습니다. 링크를 제거한 다음 다시 시도하십시오.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] 상대 Mac에 전자책 리더기의 사본이 더 이상 없습니다. 다시 시도하십시오.
   *[other] 상대 컴퓨터에 전자책 리더기의 사본이 더 이상 없습니다. 다시 시도하십시오.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = 상대 기기가 접근 권한을 허용할 웹 페이지를 알려 주지 않았습니다.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] 기기에 있는 파일의 이름이 너무 길어 상대 Mac의 사본에 담을 수 없으므로, { -brand-name }은 파일을 그대로 둡니다. 책 전체를 동기화하려면 기기를 서재가 있는 Mac에 연결하십시오.
   *[other] 기기에 있는 파일의 이름이 너무 길어 상대 컴퓨터의 사본에 담을 수 없으므로, { -brand-name }은 파일을 그대로 둡니다. 책 전체를 동기화하려면 기기를 서재가 있는 컴퓨터에 연결하십시오.
}
