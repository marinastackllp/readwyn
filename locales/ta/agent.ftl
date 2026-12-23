## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name } சர்வர்
# The first line of the menu, with a green dot.
agent-running = { -brand-name } சர்வர் இயங்குகிறது
agent-open-app = { -brand-name }-ஐத் திற
agent-pair-device = சாதனத்தை ஜோடிசேர்…
agent-connected-devices = இணைக்கப்பட்ட சாதனங்கள்…
agent-turn-off = { -brand-name } சர்வரை முடக்கு
agent-hide-icon = இந்த ஐகானைக் காட்ட வேண்டாம்
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } இணைக்கக் கோருகிறது.
agent-pair-body = ஜோடிசேர்ப்பு எண் { $number }. { $check } இதற்கு { $level } உரிமை கிடைக்கும். நீங்கள் அதை அமைப்புகளில் மாற்றலாம்.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } { $access } பெறக் கோருகிறது.
agent-access-body = அனுமதித்தால், இதற்கு { $level } உரிமை கிடைக்கும். நீங்கள் அதை அமைப்புகளில் மாற்றலாம்.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] மெனு பார் ஐகான் மறைக்கப்பட்டது
    [windows] அறிவிப்புப் பகுதி ஐகான் மறைக்கப்பட்டது
   *[other] சிஸ்டம் ட்ரே ஐகான் மறைக்கப்பட்டது
}
agent-hidden-body = அதை மீண்டும் காட்ட, அமைப்புகள் › பிற சாதனங்கள் என்பதைத் திறக்கவும்.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name } சர்வர் முடக்கப்படவில்லை
agent-not-off-body = அது உங்கள் நூலகங்களை இன்னும் பகிர்கிறது. { $reason }
# The buttons of the notification of a request.
agent-allow = அனுமதி
agent-deny = மறு
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
