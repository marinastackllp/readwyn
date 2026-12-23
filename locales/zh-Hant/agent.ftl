## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name } 伺服器
# The first line of the menu, with a green dot.
agent-running = { -brand-name } 伺服器正在執行
agent-open-app = 打開 { -brand-name }
agent-pair-device = 配對裝置⋯
agent-connected-devices = 已連線的裝置⋯
agent-turn-off = 關閉 { -brand-name } 伺服器
agent-hide-icon = 不要顯示此圖示
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } 要求連線。
agent-pair-body = 配對編號 { $number }。{ $check }它將取得{ $level }權限等級。你可以在設定中變更。
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } 要求取得{ $access }。
agent-access-body = 允許後，它將取得{ $level }權限等級。你可以在設定中變更。
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] 選單列圖示已隱藏
    [windows] 通知區域圖示已隱藏
   *[other] 系統匣圖示已隱藏
}
agent-hidden-body = 若要再次顯示，請打開設定 › 其他裝置。
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name } 伺服器未能關閉
agent-not-off-body = 它仍在分享你的書庫。{ $reason }
# The buttons of the notification of a request.
agent-allow = 允許
agent-deny = 拒絕
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
