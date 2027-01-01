server-level-guest = Invité
server-level-read = Lecture
server-level-admin = Admin
server-level-guest-summary = Lire des livres. Rien n’est enregistré ; chaque livre s’ouvre en privé.
server-level-read-summary = Également : conserver la progression, les surlignages, les notes et Mes mots, garder des livres hors ligne et synchroniser une liseuse.
server-level-admin-summary = Tout, y compris ajouter et retirer des livres, modifier les informations, les bibliothèques et ces réglages.
server-level-read-summary-spoken = Lire des livres, et conserver la progression, les surlignages, les notes et Mes mots, garder des livres hors ligne et synchroniser une liseuse.
server-level-admin-caution = Uniquement pour un appareil qui vous appartient. Il peut supprimer des livres et des bibliothèques pour tous les appareils.
server-access = l’accès { $level }
server-ask-for = Demander { $access }…
server-ask-name-for = Demander { $access } à { $name }…
server-your-access-guest = Lire tous les livres en privé. Rien n’est enregistré.
server-your-access-read = Lire, conserver votre position, surligner, garder des livres hors ligne et synchroniser une liseuse.
server-your-access-admin = Tout, y compris ajouter et retirer des livres, modifier les informations, les bibliothèques et les réglages du serveur.

server-key-unreadable = { -brand-name } ne peut pas lire la clé enregistrée de ce serveur : les autres appareils ne peuvent donc pas se connecter. Une version plus récente de { -brand-name } l’a peut-être enregistrée, ou la clé est endommagée. { -brand-name } laisse la clé telle quelle.
server-key-not-stored = { -brand-name } ne peut pas lire ou enregistrer la clé de ce serveur : les autres appareils ne peuvent donc pas se connecter. { $reason }
server-key-reset-reads = { -brand-name } peut maintenant lire la clé enregistrée de ce serveur : il n’en crée donc pas de nouvelle.
server-devices-connected = { $count ->
    [0] Aucun appareil connecté
    [one] { $count } appareil connecté
    [many] { $count } appareils connectés
   *[other] { $count } appareils connectés
}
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
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Ce Mac uniquement
   *[other] Cet ordinateur uniquement
}
server-listen-all = Tous les réseaux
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

server-too-many-wrong-codes = Trop de codes incorrects. Créez un nouveau code.
server-same-number = N’autorisez que si { $name } affiche le même numéro.
server-sent-nothing = { -brand-name } a fermé la connexion sans rien lui envoyer.
server-pair-title-headless = Saisissez le code que donne { $name }
server-pair-title = Saisissez le code qu’affiche { $name }
server-pair-hint-headless = Sur { $name }, exécutez
server-pair-hint = Sur { $name } : Réglages › Autres appareils › Associer un appareil…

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
server-size-kb = { $value } Ko
server-size-mb = { $value } Mo
server-size-gb = { $value } Go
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
server-list-and = { $rest } et { $last }
server-pending-one = { $list } parviendra à { $name } à son retour.
server-pending-many = { $list } parviendront à { $name } à son retour.
server-offline-refused = { $more ->
    [0] { $name } n’a pas accepté vos modifications hors ligne de « { $title } ». Le livre affiche maintenant la version de { $name }.
    [one] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et d’un autre livre. Ces livres affichent maintenant la version de { $name }.
    [many] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et de { $more } autres livres. Ces livres affichent maintenant la version de { $name }.
   *[other] { $name } n’a pas accepté vos modifications hors ligne de « { $title } » et de { $more } autres livres. Ces livres affichent maintenant la version de { $name }.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } n’a pas accepté vos modifications hors ligne d’un livre. Ce livre affiche maintenant la version de { $name }.
    [many] { $name } n’a pas accepté vos modifications hors ligne de { $count } livres. Ces livres affichent maintenant la version de { $name }.
   *[other] { $name } n’a pas accepté vos modifications hors ligne de { $count } livres. Ces livres affichent maintenant la version de { $name }.
}
server-note-refused = { $name } n’a pas accepté la note que vous avez écrite hors ligne dans « { $title } ». Elle reste ici jusqu’à ce que vous la copiiez ou la fermiez.
server-notes-refused = { $count ->
    [one] { $name } n’a pas accepté { $count } note que vous avez écrite hors ligne. Elle reste ici jusqu’à ce que vous la copiiez ou la fermiez.
    [many] { $name } n’a pas accepté { $count } de notes que vous avez écrites hors ligne. Elles restent ici jusqu’à ce que vous les copiiez ou les fermiez.
   *[other] { $name } n’a pas accepté { $count } notes que vous avez écrites hors ligne. Elles restent ici jusqu’à ce que vous les copiiez ou les fermiez.
}
server-note-refused-copy = Copier

server-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
server-not-offline = « { $title } » n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
server-not-offline-untitled = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
server-waiting-for = En attente de l’appareil { $name }…
server-cant-reach = Impossible de joindre { $name }. Vérifiez que { $name } est allumé, puis réessayez.
server-connecting = Connexion en cours

server-fallback-name = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Une autre copie de { -brand-name } utilise les bibliothèques de ce Mac.
   *[other] Une autre copie de { -brand-name } utilise les bibliothèques de cet ordinateur.
}
server-cannot-listen = Le serveur { -brand-name } ne peut pas utiliser le port { $port }. Fermez le programme qui l’utilise, ou choisissez un autre port.
server-catalogue-cannot-listen = Le catalogue ne peut pas utiliser le port { $port }. Fermez le programme qui l’utilise, ou choisissez un autre port.
server-socket-folder-not-private = Un dossier dont { -brand-name } a besoin est accessible à un autre utilisateur de cet ordinateur. Redémarrez cet ordinateur.
server-turn-on-to-connect = Activez le serveur { -brand-name } pour permettre aux autres appareils de se connecter.
server-sharing-paused = { $system ->
    [mac] Le partage est en pause : ce Mac est sur un réseau où vous n’avez pas activé le partage. Pour associer un appareil, cliquez d’abord sur « Partager sur ce réseau » dans Réglages › Autres appareils.
   *[other] Le partage est en pause : cet ordinateur est sur un réseau où vous n’avez pas activé le partage. Pour associer un appareil, cliquez d’abord sur « Partager sur ce réseau » dans Réglages › Autres appareils.
}
server-not-the-command-host = Ce processus n’est pas l’hôte de commandes de readwyn-cli. Relancez readwyn-cli, puis réessayez.
server-command-host-no-network = L’hôte de commandes de readwyn-cli détient maintenant les bibliothèques : il n’ouvre aucun port réseau. Ouvrez { -brand-name } pour activer le serveur { -brand-name }.
server-port-range = Le port doit être compris entre 1 et 65535.
server-not-an-ip = { $ip } n’est pas une adresse IP. Saisissez une adresse comme 192.168.1.20.
server-upload-interrupted = Le transfert a été interrompu. Recommencez-le.
server-too-many-uploads = Transferts en cours sur cet appareil : { $count }. Attendez qu’ils soient ajoutés, puis envoyez-en d’autres.
server-answer-not-sent = Le serveur { -brand-name } n’a pas pu envoyer sa réponse. Réessayez.
server-almost-out-of-space = Il ne reste presque plus d’espace sur { $name }.
server-removed-this-mac = { $name } a retiré cet appareil.
server-stopped-sharing = { $name } a cessé de partager ses bibliothèques. Activez le serveur { -brand-name } sur { $name }, puis réessayez.
server-only-the-app = Seule l’app sur { $name } peut faire cela.
server-app-has-every-level = L’app de cet appareil a tous les niveaux.
server-level-too-low = Cet appareil a le niveau { $level } sur { $name }. Cette action demande le niveau { $needed }. Demandez le niveau { $needed } à { $name }.
server-call-too-large = Cet appareil a le niveau { $level } sur { $name }. Un appel à ce niveau ne peut pas dépasser { $size } Mio. Envoyez moins de données à la fois.
server-call-too-many-values = Cet appel contient trop de valeurs pour { $name }. Un appel peut contenir au plus { $count } valeurs. Envoyez moins de données à la fois.
server-other-version = Cet appareil a une autre version de { -brand-name }.
server-call-unknown = { $name } a une version plus ancienne de { -brand-name } et ne peut pas faire cela. Mettez à jour { -brand-name } sur { $name }.
server-device-name-too-long = Le nom de cet appareil est trop long. Donnez-lui un nom plus court.
server-device-id-not-valid = L’ID de cet appareil n’est pas valide. Associez de nouveau cet appareil.
server-other-macos-user = { $system ->
    [mac] Un autre utilisateur macOS ne peut pas utiliser ces bibliothèques.
    [windows] Un autre utilisateur Windows ne peut pas utiliser ces bibliothèques.
   *[other] Un autre utilisateur de cet ordinateur ne peut pas utiliser ces bibliothèques.
}
server-must-pair-first = Cet appareil doit d’abord être associé.
server-code-not-right-headless = Le code est incorrect. Exécutez de nouveau ryn-server code sur { $name }.
server-code-not-right = Le code est incorrect. Vérifiez-le sur { $name }.
server-no-code-headless = { $name } n’a pas de code d’association. Exécutez d’abord ryn-server code sur l’autre appareil.
server-no-code = { $name } n’affiche aucun code d’association. Choisissez d’abord « Associer un appareil… » sur l’autre appareil.
server-blocked-headless = Trop de codes incorrects depuis cet appareil. Exécutez de nouveau ryn-server code sur { $name }.
server-blocked = Trop de codes incorrects depuis cet appareil. Créez un nouveau code sur { $name }.
server-key-did-not-match = La clé de cet appareil ne correspond pas au code. Créez un nouveau code, puis refaites l’association.
server-key-not-valid = La clé de cet appareil n’est pas valide. Associez de nouveau cet appareil.
server-too-many-requests = { $name } a trop de demandes d’association. Utilisez plutôt un code pour l’association.
server-request-waits = Une autre demande de cet appareil est en attente sur { $name }. Répondez-y d’abord sur l’autre appareil.
server-request-not-open = La demande n’est plus ouverte. Faites une nouvelle demande.
server-request-changed = La demande a changé.
server-mac-not-paired = L’appareil n’est pas associé. Associez-le d’abord.
server-has-access-already = Cet appareil a déjà { $access }.
server-sync-not-previewed = Cet appareil n’a pas affiché l’aperçu de cette synchronisation. Ouvrez de nouveau la synchronisation.
server-only-files-it-sends = Cet appareil ne peut utiliser que les fichiers qu’il envoie. Il ne peut pas utiliser un fichier qui se trouve sur { $name }.
server-device-of-another-mac = Un appareil fonctionne avec l’ordinateur auquel il est connecté. Cet ordinateur ne peut pas utiliser un appareil connecté à { $name }.
server-device-copy-unknown = Cette copie de l’appareil est inconnue.
server-file-does-not-exist = Ce fichier n’est plus dans les bibliothèques. Synchronisez à nouveau, puis réessayez.
server-not-a-file-of-libraries = Ce fichier n’est pas un fichier des bibliothèques : le serveur { -brand-name } ne l’envoie donc pas.
server-not-a-plain-file-name = « { $name } » n’est pas un simple nom de fichier. Utilisez un nom sans dossier.
server-file-name-too-long = Le nom de fichier « { $name } » est trop long. Donnez un nom plus court au fichier, puis réessayez.
server-upload-folder-not-valid = Le dossier de transfert de cette demande n’est pas valide. Réessayez.

server-reader-app-needs-name = Donnez un nom à l’app de lecture.
server-reader-app-removed = Cette app de lecture a été retirée.
server-catalogue-not-found = Cette page n’est pas dans le catalogue. Revenez au début du catalogue.
server-catalogue-could-not-answer = Le catalogue n’a pas pu répondre à cette demande. Réessayez.
server-catalogue-no-page = Cette page n’est pas dans le catalogue. Revenez au début du catalogue.
server-catalogue-sign-in = Ce catalogue demande le nom d’utilisateur et le mot de passe d’une app de lecture. Créez-les dans { -brand-name } › Réglages › Autres appareils › Apps de lecture.
server-catalogue-too-many = Trop de connexions. Réessayez plus tard.
server-catalogue-bad-request = Le catalogue ne connaît pas cette demande. Revenez au début du catalogue.
server-catalogue-moved = Le catalogue a été déplacé. Connectez-vous de nouveau.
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
server-catalogue-all-summary = { $books }, par titre.
server-catalogue-search = Recherche : { $words }
server-catalogue-search-library = Rechercher dans « { $library } » sur { $name }
server-catalogue-by-author = Par auteur
server-catalogue-by-author-summary = Les livres de chaque auteur.
server-catalogue-by-series = Par série
server-catalogue-by-series-summary = Les livres de chaque série, dans leur ordre.
server-catalogue-by-shelf = Par étagère
server-catalogue-by-shelf-summary = Les livres de chaque étagère.
server-catalogue-series-book = { $series }, tome { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (original)
server-showing-this-device-libraries = { $system ->
    [mac] Affichage des bibliothèques sur ce Mac.
   *[other] Affichage des bibliothèques sur cet ordinateur.
}
server-code-not-made = Le code n’a pas été créé. { $reason }
server-connection-not-changed = La connexion n’a pas été modifiée. { $reason }
server-not-connected = { -brand-name } ne s’est pas connecté. { $reason }
server-not-loaded = { -brand-name } n’a pas pu vérifier la connexion. { $reason }
server-request-not-answered = La demande n’a pas reçu de réponse. { $reason }
server-request-not-sent = La demande n’a pas été envoyée. { $reason }
