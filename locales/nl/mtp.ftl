## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = De { $device } is bezet en reageert niet. Wacht even en probeer het opnieuw.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Een ander programma gebruikt de { $device }: Digitale-fotolader, Foto’s of Android File Transfer. Stop dat programma. Als de { $device } bezet blijft, koppel hem dan los, sluit hem weer aan en probeer het opnieuw.
mtp-held-linux = Een ander programma gebruikt de { $device }: de bestandsbeheerder van je bureaublad heeft hem geopend. Ontkoppel de { $device } in de bestandsbeheerder en probeer het opnieuw.
mtp-held-windows = Een ander programma gebruikt de { $device }. Sluit de andere programma’s die de { $device } tonen en probeer het opnieuw.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Deze gebruiker kan de { $device } niet openen. Installeer het { -brand-name }-pakket, dat de regel toevoegt waarmee je hem kunt openen. Koppel de { $device } daarna los en sluit hem opnieuw aan.
mtp-refused = De { $device } heeft de wijziging van { $file } geweigerd. Koppel de { $device } los, sluit hem opnieuw aan en probeer het opnieuw.
mtp-full = De opslag van de { $device } is vol. Haal boeken weg van de { $device } en probeer het opnieuw.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = De { $device } reageerde niet zoals verwacht. Koppel de { $device } los, sluit hem opnieuw aan en probeer het opnieuw.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } is op de { $device } gewijzigd nadat { -brand-name } het had gelezen. { -brand-name } heeft het niet gewijzigd. Synchroniseer opnieuw om het nieuwe bestand te lezen.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } staat niet meer op de { $device }. { -brand-name } heeft het niet geschreven. Synchroniseer opnieuw.
