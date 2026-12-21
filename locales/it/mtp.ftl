## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = Il { $device } è occupato e non risponde. Attendi un momento, poi riprova.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Un altro programma sta usando il { $device }: Acquisizione Immagine, Foto o Android File Transfer. Chiudi quel programma. Se il { $device } resta occupato, scollegalo e ricollegalo, poi riprova.
mtp-held-linux = Un altro programma sta usando il { $device }: l’ha aperto il file manager del tuo desktop. Smonta il { $device } nel file manager, poi riprova.
mtp-held-windows = Un altro programma sta usando il { $device }. Chiudi gli altri programmi che mostrano il { $device }, poi riprova.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Questo utente non può aprire il { $device }. Installa il pacchetto di { -brand-name }, che aggiunge la regola che ti permette di aprirlo, poi scollega il { $device } e ricollegalo.
mtp-refused = Il { $device } ha rifiutato la modifica di { $file }. Scollega il { $device }, ricollegalo, poi riprova.
mtp-full = Lo spazio di archiviazione del { $device } è pieno. Rimuovi alcuni libri dal { $device }, poi riprova.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = Il { $device } non ha risposto come previsto. Scollega il { $device }, ricollegalo, poi riprova.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } è cambiato sul { $device } dopo che { -brand-name } l’ha letto. { -brand-name } non l’ha modificato. Sincronizza di nuovo per leggere il nuovo file.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } non è più sul { $device }. { -brand-name } non l’ha scritto. Sincronizza di nuovo.
