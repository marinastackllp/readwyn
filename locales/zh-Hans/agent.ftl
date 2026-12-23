## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name } 服务器
# The first line of the menu, with a green dot.
agent-running = { -brand-name } 服务器正在运行
agent-open-app = 打开 { -brand-name }
agent-pair-device = 配对设备…
agent-connected-devices = 已连接的设备…
agent-turn-off = 关闭 { -brand-name } 服务器
agent-hide-icon = 不显示此图标
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } 请求连接。
agent-pair-body = 配对编号 { $number }。{ $check }它将获得{ $level }权限级别。你可以在设置中更改。
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } 请求{ $access }。
agent-access-body = 选择“允许”将授予它{ $level }权限级别。你可以在设置中更改。
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] 菜单栏图标已隐藏
    [windows] 通知区域图标已隐藏
   *[other] 系统托盘图标已隐藏
}
agent-hidden-body = 如需再次显示，请打开设置 › 其他设备。
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name } 服务器未能关闭
agent-not-off-body = 它仍在共享你的书库。{ $reason }
# The buttons of the notification of a request.
agent-allow = 允许
agent-deny = 拒绝
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
