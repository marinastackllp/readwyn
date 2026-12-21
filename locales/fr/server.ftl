## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Invité
server-level-read = Lecture
server-level-admin = Admin
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Lire des livres. Rien n’est enregistré ; chaque livre s’ouvre en privé.
server-level-read-summary = Également : conserver la progression, les surlignages, les notes et Mes mots, garder des livres hors ligne et synchroniser une liseuse Kobo.
server-level-admin-summary = Tout, y compris ajouter et retirer des livres, modifier les informations, les bibliothèques et ces réglages.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Lire des livres, et conserver la progression, les surlignages, les notes et Mes mots, garder des livres hors ligne et synchroniser une liseuse Kobo.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Uniquement pour un appareil qui vous appartient. Il peut supprimer des livres et des bibliothèques pour tous les appareils.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = l’accès { $level }
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Demander { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Demander { $access } à { $name }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Lire tous les livres en privé. Rien n’est enregistré.
server-your-access-read = Lire, conserver votre position, surligner, garder des livres hors ligne et synchroniser une liseuse Kobo.
server-your-access-admin = Tout, y compris ajouter et retirer des livres, modifier les informations, les bibliothèques et les réglages du serveur.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } ne peut pas lire la clé enregistrée de ce serveur : les autres appareils ne peuvent donc pas se connecter. Une version plus récente de { -brand-name } l’a peut-être enregistrée, ou la clé est endommagée. { -brand-name } laisse la clé telle quelle.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } peut maintenant lire la clé enregistrée de ce serveur : il n’en crée donc pas de nouvelle.
server-devices-connected = { $count ->
    [0] Aucun appareil connecté
    [one] { $count } appareil connecté
    [many] { $count } appareils connectés
   *[other] { $count } appareils connectés
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] { $count } demande à se connecter
    [many] { $count } demandent à se connecter
   *[other] { $count } demandent à se connecter
}
server-access-requests = { $count ->
    [one] { $count } demande plus d’accès
    [many] { $count } demandent plus d’accès
   *[other] { $count } demandent plus d’accès
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] { $count } appareil demande à se connecter
    [many] { $count } appareils demandent à se connecter
   *[other] { $count } appareils demandent à se connecter
}
server-access-requests-spoken = { $count ->
    [one] { $count } appareil demande plus d’accès
    [many] { $count } appareils demandent plus d’accès
   *[other] { $count } appareils demandent plus d’accès
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Ce Mac uniquement
   *[other] Cet ordinateur uniquement
}
server-listen-all = Tous les réseaux
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] Tout appareil de vos réseaux peut joindre ce Mac. Seuls les appareils associés peuvent ouvrir les bibliothèques.
   *[other] Tout appareil de vos réseaux peut joindre cet ordinateur. Seuls les appareils associés peuvent ouvrir les bibliothèques.
}
server-listen-warning-network = { $system ->
    [mac] Tout appareil de votre réseau { $network } peut joindre ce Mac. Seuls les appareils associés peuvent ouvrir les bibliothèques.
   *[other] Tout appareil de votre réseau { $network } peut joindre cet ordinateur. Seuls les appareils associés peuvent ouvrir les bibliothèques.
}
server-listen-warning-address = { $system ->
    [mac] Tout appareil du réseau de { $address } peut joindre ce Mac. Seuls les appareils associés peuvent ouvrir les bibliothèques.
   *[other] Tout appareil du réseau de { $address } peut joindre cet ordinateur. Seuls les appareils associés peuvent ouvrir les bibliothèques.
}

### Pairing.

server-too-many-wrong-codes = Trop de codes incorrects. Créez un nouveau code.
# The check of a pairing number before Allow.
server-same-number = N’autorisez que si { $name } affiche le même numéro.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } a fermé la connexion sans rien lui envoyer.
# The heading of the code entry.
server-pair-title-headless = Saisissez le code que donne { $name }
server-pair-title = Saisissez le code qu’affiche { $name }
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Sur { $name }, exécutez
server-pair-hint = Sur { $name } : Réglages › Autres appareils › Associer un appareil…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Aucun livre conservé sur ce Mac
       *[other] Aucun livre conservé sur cet ordinateur
    }
    [one] { $system ->
        [mac] { $count } livre conservé sur ce Mac · { $size }
       *[other] { $count } livre conservé sur cet ordinateur · { $size }
    }
    [many] { $system ->
        [mac] { $count } livres conservés sur ce Mac · { $size }
       *[other] { $count } livres conservés sur cet ordinateur · { $size }
    }
   *[other] { $system ->
        [mac] { $count } livres conservés sur ce Mac · { $size }
       *[other] { $count } livres conservés sur cet ordinateur · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } Ko
server-size-mb = { $value } Mo
server-size-gb = { $value } Go
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
    [one] La progression dans { $count } livre
    [many] La progression dans { $count } livres
   *[other] La progression dans { $count } livres
}
server-pending-highlights = { $count ->
    [one] { $count } surlignage
    [many] { $count } surlignages
   *[other] { $count } surlignages
}
server-pending-bookmarks = { $count ->
    [one] { $count } signet
    [many] { $count } signets
   *[other] { $count } signets
}
server-pending-words = { $count ->
    [one] { $count } mot enregistré
    [many] { $count } mots enregistrés
   *[other] { $count } mots enregistrés
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } et { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } parviendra à { $name } à son retour.
server-pending-many = { $list } parviendront à { $name } à son retour.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } n’a pas accepté vos modifications hors ligne de « { $title } ». Le livre affiche maintenant la version de { $name }.
    [one] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et d’un autre livre. Ces livres affichent maintenant la version de { $name }.
    [many] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et de { $more } autres livres. Ces livres affichent maintenant la version de { $name }.
   *[other] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et de { $more } autres livres. Ces livres affichent maintenant la version de { $name }.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } n’a pas accepté vos modifications hors ligne d’un livre. Ce livre affiche maintenant la version de { $name }.
    [many] { $name } n’a pas accepté vos modifications hors ligne de { $count } livres. Ces livres affichent maintenant la version de { $name }.
   *[other] { $name } n’a pas accepté vos modifications hors ligne de { $count } livres. Ces livres affichent maintenant la version de { $name }.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
# The toast of a book that is not available offline.
server-not-offline = « { $title } » n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
# The same toast for a book without a known title.
server-not-offline-untitled = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
# The button of a request to the other Mac while the request waits.
server-waiting-for = En attente de l’appareil { $name }…
# The error of Try Again.
server-cant-reach = Impossible de joindre { $name }. Vérifiez que { $name } est allumé, puis réessayez.
# The status while the app connects again.
server-connecting = Connexion en cours

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Un autre processus détient les bibliothèques de ce Mac.
   *[other] Un autre processus détient les bibliothèques de cet ordinateur.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = Le serveur { -brand-name } ne peut pas utiliser le port { $port }. Fermez le programme qui l’utilise, ou choisissez un autre port.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = Le catalogue ne peut pas utiliser le port { $port }. Fermez le programme qui l’utilise, ou choisissez un autre port.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Un dossier dont { -brand-name } a besoin est accessible à un autre utilisateur de cet ordinateur. Redémarrez cet ordinateur.
server-turn-on-to-connect = Activez le serveur { -brand-name } pour permettre aux autres appareils de se connecter.
server-not-the-command-host = Ce processus n’est pas l’hôte de commandes de readwyn-cli. Relancez readwyn-cli, puis réessayez.
server-command-host-no-network = L’hôte de commandes de readwyn-cli détient maintenant les bibliothèques : il n’ouvre aucun port réseau. Ouvrez { -brand-name } pour activer le serveur { -brand-name }.
server-port-range = Le port doit être compris entre 1 et 65535.
server-not-an-ip = { $ip } n’est pas une adresse IP. Saisissez une adresse comme 192.168.1.20.
server-upload-interrupted = Le transfert a été interrompu. Recommencez-le.
server-too-many-uploads = Transferts en cours sur ce Mac : { $count }. Attendez qu’ils soient ajoutés, puis envoyez-en d’autres.
server-answer-not-sent = Le serveur { -brand-name } n’a pas pu envoyer sa réponse. Réessayez.
server-almost-out-of-space = Il ne reste presque plus d’espace sur { $name }.
server-removed-this-mac = { $name } a retiré ce Mac.
server-stopped-sharing = { $name } a cessé de partager ses bibliothèques. Activez le serveur { -brand-name } sur { $name }, puis réessayez.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Seule l’app sur { $name } peut faire cela.
server-app-has-every-level = L’app de ce Mac a tous les niveaux.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Ce Mac a le niveau { $level } sur { $name }. Cette action demande le niveau { $needed }. Demandez le niveau { $needed } à { $name }.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Ce Mac a le niveau { $level } sur { $name }. Un appel à ce niveau ne peut pas dépasser { $size } Mio. Envoyez moins de données à la fois.
server-call-too-many-values = Cet appel contient trop de valeurs pour { $name }. Un appel peut contenir au plus { $count } valeurs. Envoyez moins de données à la fois.
server-other-version = Ce Mac a une autre version de { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } a une version plus ancienne de { -brand-name } et ne peut pas faire cela. Mettez à jour { -brand-name } sur { $name }.
server-device-name-too-long = Le nom de cet appareil est trop long. Donnez-lui un nom plus court.
server-device-id-not-valid = L’ID de cet appareil n’est pas valide. Associez de nouveau cet appareil.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Un autre utilisateur macOS ne peut pas utiliser ces bibliothèques.
    [windows] Un autre utilisateur Windows ne peut pas utiliser ces bibliothèques.
   *[other] Un autre utilisateur de cet ordinateur ne peut pas utiliser ces bibliothèques.
}
server-must-pair-first = Ce Mac doit d’abord être associé.
server-code-not-right-headless = Le code est incorrect. Exécutez de nouveau ryn-server code sur { $name }.
server-code-not-right = Le code est incorrect. Vérifiez-le sur { $name }.
server-no-code-headless = { $name } n’a pas de code d’association. Exécutez d’abord ryn-server code sur l’autre appareil.
server-no-code = { $name } n’affiche aucun code d’association. Choisissez d’abord « Associer un appareil… » sur l’autre appareil.
server-blocked-headless = Trop de codes incorrects depuis ce Mac. Exécutez de nouveau ryn-server code sur { $name }.
server-blocked = Trop de codes incorrects depuis ce Mac. Créez un nouveau code sur { $name }.
server-key-did-not-match = La clé de ce Mac ne correspond pas au code. Créez un nouveau code, puis refaites l’association.
server-key-not-valid = La clé de ce Mac n’est pas valide. Associez de nouveau ce Mac.
server-too-many-requests = { $name } a trop de demandes d’association. Utilisez plutôt un code pour l’association.
server-request-waits = Une autre demande de ce Mac est en attente sur { $name }. Répondez-y d’abord sur l’autre appareil.
server-request-not-open = La demande n’est plus ouverte. Faites une nouvelle demande.
server-request-changed = La demande a changé.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Le Mac n’est pas associé. Associez-le d’abord.
   *[other] L’ordinateur n’est pas associé. Associez-le d’abord.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Ce Mac a déjà { $access }.
server-sync-not-previewed = Ce Mac n’a pas affiché l’aperçu de cette synchronisation. Ouvrez de nouveau la synchronisation.
server-only-files-it-sends = Ce Mac ne peut utiliser que les fichiers qu’il envoie. Il ne peut pas utiliser un fichier qui se trouve sur { $name }.
server-device-of-another-mac = Un appareil fonctionne avec l’ordinateur auquel il est connecté. Ce Mac ne peut pas utiliser un appareil connecté à { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Cette copie de l’appareil est inconnue.
server-file-does-not-exist = Ce fichier n’est plus dans les bibliothèques. Synchronisez à nouveau, puis réessayez.
server-not-a-file-of-libraries = Ce fichier n’est pas un fichier des bibliothèques : le serveur { -brand-name } ne l’envoie donc pas.
server-not-a-plain-file-name = « { $name } » n’est pas un simple nom de fichier. Utilisez un nom sans dossier.
server-upload-folder-not-valid = Le dossier de transfert de cette demande n’est pas valide. Réessayez.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Donnez un nom à l’app de lecture.
server-reader-app-removed = Cette app de lecture a été retirée.
server-catalogue-not-found = Cette page n’est pas dans le catalogue. Revenez au début du catalogue.
server-catalogue-could-not-answer = Le catalogue n’a pas pu répondre à cette demande. Réessayez.
server-catalogue-no-page = Cette page n’est pas dans le catalogue. Revenez au début du catalogue.
server-catalogue-sign-in = Ce catalogue demande le nom d’utilisateur et le mot de passe d’une app de lecture. Créez-les dans { -brand-name } › Réglages › Autres appareils › Apps de lecture.
server-catalogue-too-many = Trop de connexions. Réessayez plus tard.
server-catalogue-bad-request = Le catalogue ne connaît pas cette demande. Revenez au début du catalogue.
server-catalogue-moved = Le catalogue a été déplacé. Connectez-vous de nouveau.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] Ce Mac ne répond pas au catalogue sous ce nom. Utilisez son adresse, ou ajoutez le nom dans { -brand-name } › Réglages › Autres appareils › Apps de lecture › Autres noms.
   *[other] Cet ordinateur ne répond pas au catalogue sous ce nom. Utilisez son adresse, ou ajoutez le nom dans { -brand-name } › Réglages › Autres appareils › Apps de lecture › Autres noms.
}
server-catalogue-name-bad = « { $name } » n’est pas un nom d’ordinateur. Un nom contient des lettres, des chiffres et des traits d’union, avec des points entre ses parties, par exemple mac.home.
server-catalogue-names-too-many = La liste peut contenir au plus { $count } noms.
server-catalogue-off = Le catalogue est désactivé.
server-catalogue-read-only = Le catalogue est en lecture seule.
server-catalogue-other-site = Le catalogue répond aux apps de lecture, pas aux pages d’un site web.
server-catalogue-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
server-catalogue-recent = Ajoutés récemment
server-catalogue-recent-summary = Les derniers livres ajoutés.
server-catalogue-reading = Lectures en cours
server-catalogue-all = Tous les livres
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, par titre.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Recherche : { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Rechercher dans « { $library } » sur { $name }
server-catalogue-by-author = Par auteur
server-catalogue-by-author-summary = Les livres de chaque auteur.
server-catalogue-by-series = Par série
server-catalogue-by-series-summary = Les livres de chaque série, dans leur ordre.
server-catalogue-by-shelf = Par étagère
server-catalogue-by-shelf-summary = Les livres de chaque étagère.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, tome { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (original)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Affichage des bibliothèques sur ce Mac.
   *[other] Affichage des bibliothèques sur cet ordinateur.
}
