## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name }サーバー
# The first line of the menu, with a green dot.
agent-running = { -brand-name }サーバーは実行中
agent-open-app = { -brand-name }を開く
agent-pair-device = デバイスをペアリング…
agent-connected-devices = 接続済みのデバイス…
agent-turn-off = { -brand-name }サーバーをオフにする
agent-hide-icon = このアイコンを表示しない
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name }が接続をリクエストしています。
agent-pair-body = ペアリング番号は{ $number }です。{ $check }{ $level }のアクセスレベルが与えられます。設定で変更できます。
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name }が{ $access }をリクエストしています。
agent-access-body = 「許可」を選ぶと、{ $level }のアクセスレベルが与えられます。設定で変更できます。
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] メニューバーのアイコンは非表示です
    [windows] 通知領域のアイコンは非表示です
   *[other] システムトレイのアイコンは非表示です
}
agent-hidden-body = もう一度表示するには、設定 › ほかのデバイスを開いてください。
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name }サーバーはオフになりませんでした
agent-not-off-body = ライブラリは引き続き共有されています。{ $reason }
# The buttons of the notification of a request.
agent-allow = 許可
agent-deny = 拒否
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
