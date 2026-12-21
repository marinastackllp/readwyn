## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = Le serveur { -brand-name } nécessite { -brand-name }.app : macOS le démarre depuis le paquet d’app.
client-server-did-not-start = Le serveur { -brand-name } n’a pas démarré. Réessayez.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } a envoyé une réponse que cette version de { -brand-name } ne peut pas lire. Mettez à jour { -brand-name } sur les deux appareils.
client-server-did-not-stop = Le serveur { -brand-name } ne s’est pas arrêté. Quittez-le dans le Moniteur d’activité.
client-server-switch-in-the-app = Activez ou désactivez le serveur { -brand-name } dans { -brand-name } : readwyn-cli ne détient pas les bibliothèques.
client-choose-this-mac-for-server = { $system ->
    [mac] Choisissez « Ce Mac » dans « Afficher les bibliothèques de » pour activer le serveur { -brand-name }.
   *[other] Choisissez « Cet ordinateur » dans « Afficher les bibliothèques de » pour activer le serveur { -brand-name }.
}
client-libraries-held = { $system ->
    [mac] Un autre processus utilise déjà les bibliothèques de ce Mac.
   *[other] Un autre processus utilise déjà les bibliothèques de cet ordinateur.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Saisissez l’adresse de l’autre Mac.
   *[other] Saisissez l’adresse de l’autre ordinateur.
}
client-cant-reach = Impossible de joindre { $name }. Vérifiez que { $name } est allumé, puis réessayez.
client-cant-reach-address = Impossible de joindre { $address }. Vérifiez que les deux appareils sont sur le même réseau et que le serveur { -brand-name } y est activé.
client-not-readwyn = L’appareil à l’adresse { $address } n’a pas répondu comme le fait un serveur { -brand-name }. Vérifiez l’adresse, puis réessayez.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path } : le socket appartient à un autre utilisateur
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = l’autre appareil ne répond plus
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Une modification en attente de l’autre appareil vient d’une version plus récente de { -brand-name }. Mettez à jour { -brand-name } pour l’envoyer, ainsi que les modifications qui la suivent.
client-other-mac-unreachable = { $system ->
    [mac] L’autre Mac est injoignable. Vérifiez qu’il est allumé, puis réessayez.
   *[other] L’autre ordinateur est injoignable. Vérifiez qu’il est allumé, puis réessayez.
}
client-connect-first = { $system ->
    [mac] Connectez-vous d’abord à l’autre Mac.
   *[other] Connectez-vous d’abord à l’autre ordinateur.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] C’est ce Mac qui répond à cette demande, et non le Mac qui a les bibliothèques. Réessayez.
   *[other] C’est cet ordinateur qui répond à cette demande, et non l’ordinateur qui a les bibliothèques. Réessayez.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] En attente : { $name } doit autoriser ce Mac.
   *[other] En attente : { $name } doit autoriser cet ordinateur.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] L’appareil { $name } a été trouvé. Il doit d’abord connaître ce Mac.
   *[other] L’appareil { $name } a été trouvé. Il doit d’abord connaître cet ordinateur.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } n’a pas autorisé { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } n’a pas autorisé ce Mac.
   *[other] { $name } n’a pas autorisé cet ordinateur.
}
client-removed-this-mac = { $system ->
    [mac] { $name } a retiré ce Mac. Refaites l’association.
   *[other] { $name } a retiré cet ordinateur. Refaites l’association.
}
client-not-the-paired = { $system ->
    [mac] Ceci n’est pas l’appareil { $name } auquel ce Mac est associé.
   *[other] Ceci n’est pas l’appareil { $name } auquel cet ordinateur est associé.
}
client-not-the-asked = { $system ->
    [mac] Ceci n’est pas l’appareil { $name } auquel ce Mac a demandé l’association. Vérifiez l’adresse, puis refaites l’association.
   *[other] Ceci n’est pas l’appareil { $name } auquel cet ordinateur a demandé l’association. Vérifiez l’adresse, puis refaites l’association.
}
client-code-not-right = Le code est incorrect. Vérifiez-le sur { $name }.
client-mac-paired = Le Mac est associé.
client-forget-only-another-key = { $system ->
    [mac] Ce Mac ne peut oublier qu’un appareil qui a présenté une autre clé.
   *[other] Cet ordinateur ne peut oublier qu’un appareil qui a présenté une autre clé.
}
client-no-access-request-here = { $system ->
    [mac] Les bibliothèques de ce Mac ne nécessitent aucune demande d’accès : ce Mac a tous les niveaux.
   *[other] Les bibliothèques de cet ordinateur ne nécessitent aucune demande d’accès : cet ordinateur a tous les niveaux.
}
client-guest-needs-read = { $system ->
    [mac] Ce Mac a le niveau Invité sur { $name }. Cette action demande le niveau Lecture.
   *[other] Cet ordinateur a le niveau Invité sur { $name }. Cette action demande le niveau Lecture.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] Les livres de ce Mac sont toujours disponibles.
   *[other] Les livres de cet ordinateur sont toujours disponibles.
}
client-not-offline = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
client-book-not-open = Le livre n’est pas ouvert. Ouvrez-le de nouveau.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] Le surlignage ne peut pas être rétabli tant que l’autre Mac est injoignable. Réessayez quand il sera de nouveau joignable.
   *[other] Le surlignage ne peut pas être rétabli tant que l’autre ordinateur est injoignable. Réessayez quand il sera de nouveau joignable.
}
client-choose-calibre-folder = Choisissez le dossier de la bibliothèque calibre.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } est vide
client-no-device = Aucun appareil n’est connecté.
client-preview-out-of-date = Cet aperçu n’est plus à jour. Ouvrez de nouveau la synchronisation.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = La copie de l’appareil n’a pas été transférée.
client-device-changed = L’appareil a changé pendant la synchronisation. Ouvrez de nouveau la synchronisation.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Un fichier ou un dossier de l’appareil est un lien vers un autre emplacement. { -brand-name } n’écrit pas à travers un lien. Supprimez le lien, puis réessayez.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] L’autre Mac n’a plus la copie de la liseuse. Réessayez.
   *[other] L’autre ordinateur n’a plus la copie de la liseuse. Réessayez.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = L’autre appareil n’a pas indiqué de page web pour autoriser l’accès.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] Le nom de son fichier sur l’appareil est trop long pour une copie sur l’autre Mac : { -brand-name } laisse donc le fichier tel quel. Pour synchroniser tout le livre, branchez l’appareil sur le Mac de la bibliothèque.
   *[other] Le nom de son fichier sur l’appareil est trop long pour une copie sur l’autre ordinateur : { -brand-name } laisse donc le fichier tel quel. Pour synchroniser tout le livre, branchez l’appareil sur l’ordinateur de la bibliothèque.
}
