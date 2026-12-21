## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = Der { $device } ist beschäftigt und antwortet nicht. Warte einen Moment und versuche es dann erneut.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Ein anderes Programm verwendet den { $device }: Digitale Bilder, Fotos oder Android File Transfer. Beende dieses Programm. Wenn der { $device } beschäftigt bleibt, trenne ihn, schließe ihn wieder an und versuche es dann erneut.
mtp-held-linux = Ein anderes Programm verwendet das Gerät ({ $device }): Der Dateimanager deines Desktops hat es geöffnet. Hänge das Gerät ({ $device }) im Dateimanager aus und versuche es dann erneut.
mtp-held-windows = Ein anderes Programm verwendet den { $device }. Schließe die anderen Programme, die den { $device } anzeigen, und versuche es dann erneut.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Dieser Benutzer kann den { $device } nicht öffnen. Installiere das { -brand-name }-Paket, das die Regel hinzufügt, mit der du ihn öffnen kannst. Trenne dann den { $device } und schließe ihn wieder an.
mtp-refused = Das Gerät ({ $device }) hat die Änderung an { $file } abgelehnt. Trenne das Gerät ({ $device }), schließe es wieder an und versuche es dann erneut.
mtp-full = Der Speicher des Geräts ({ $device }) ist voll. Entferne Bücher vom Gerät ({ $device }) und versuche es dann erneut.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = Das Gerät ({ $device }) hat nicht wie erwartet geantwortet. Trenne das Gerät ({ $device }), schließe es wieder an und versuche es dann erneut.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } wurde auf dem { $device } geändert, nachdem { -brand-name } die Datei gelesen hat. { -brand-name } hat sie nicht verändert. Synchronisiere erneut, um die neue Datei zu lesen.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } ist nicht mehr auf dem Gerät ({ $device }). { -brand-name } hat die Datei nicht geschrieben. Synchronisiere erneut.
