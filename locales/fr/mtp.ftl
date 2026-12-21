## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = Votre { $device } est occupé et ne répond pas. Patientez un instant, puis réessayez.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Un autre programme utilise votre { $device } : Transfert d’images, Photos ou Android File Transfer. Quittez ce programme. Si votre { $device } reste occupé, débranchez-le et rebranchez-le, puis réessayez.
mtp-held-linux = Un autre programme utilise votre { $device } : le gestionnaire de fichiers de votre bureau l’a ouvert. Démontez votre { $device } dans le gestionnaire de fichiers, puis réessayez.
mtp-held-windows = Un autre programme utilise votre { $device }. Fermez les autres programmes qui affichent votre { $device }, puis réessayez.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Cet utilisateur ne peut pas ouvrir votre { $device }. Installez le paquet { -brand-name }, qui ajoute la règle qui vous permet de l’ouvrir, puis débranchez votre { $device } et rebranchez-le.
mtp-refused = Votre { $device } a refusé la modification de { $file }. Débranchez votre { $device }, rebranchez-le, puis réessayez.
mtp-full = Le stockage de votre { $device } est plein. Retirez des livres de votre { $device }, puis réessayez.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = Votre { $device } n’a pas répondu comme prévu. Débranchez votre { $device }, rebranchez-le, puis réessayez.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } a changé sur votre { $device } après sa lecture par { -brand-name }. { -brand-name } ne l’a pas modifié. Synchronisez de nouveau pour lire le nouveau fichier.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } n’est plus sur votre { $device }. { -brand-name } ne l’a pas écrit. Synchronisez à nouveau.
