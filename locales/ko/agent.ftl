## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name } 서버
# The first line of the menu, with a green dot.
agent-running = { -brand-name } 서버 실행 중
agent-open-app = { -brand-name } 열기
agent-pair-device = 기기 페어링…
agent-connected-devices = 연결된 기기…
agent-turn-off = { -brand-name } 서버 끄기
agent-hide-icon = 이 아이콘 표시 안 함
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name }이(가) 연결을 요청합니다.
agent-pair-body = 페어링 번호 { $number }. { $check } { $level } 권한 수준이 부여됩니다. 설정에서 변경할 수 있습니다.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name }이(가) { $access }을(를) 요청합니다.
agent-access-body = 허용하면 { $level } 권한 수준이 부여됩니다. 설정에서 변경할 수 있습니다.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] 메뉴 막대 아이콘이 숨겨졌습니다
    [windows] 알림 영역 아이콘이 숨겨졌습니다
   *[other] 시스템 트레이 아이콘이 숨겨졌습니다
}
agent-hidden-body = 다시 표시하려면 설정 › 다른 기기를 여십시오.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name } 서버를 끄지 못했습니다
agent-not-off-body = 서버가 서재를 계속 공유하고 있습니다. { $reason }
# The buttons of the notification of a request.
agent-allow = 허용
agent-deny = 거부
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
