client-server-needs-app = Le serveur { -brand-name } nécessite { -brand-name }.app : macOS le démarre depuis le paquet d’app.
client-server-did-not-start = Le serveur { -brand-name } n’a pas démarré. Réessayez.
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
client-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}

client-enter-address = { $system ->
    [mac] Saisissez l’adresse de l’autre Mac.
   *[other] Saisissez l’adresse de l’autre ordinateur.
}
client-cant-reach = Impossible de joindre { $name }. Vérifiez que { $name } est allumé, puis réessayez.
client-cant-reach-address = Impossible de joindre { $address }. Vérifiez que les deux appareils sont sur le même réseau et que le serveur { -brand-name } y est activé.
client-not-readwyn = L’appareil à l’adresse { $address } n’a pas répondu comme le fait un serveur { -brand-name }. Vérifiez l’adresse, puis réessayez.
client-socket-of-another-user = { $path } : le socket appartient à un autre utilisateur
client-stopped-answering = l’autre appareil ne répond plus
client-queue-newer = Une modification en attente de l’autre appareil vient d’une version plus récente de { -brand-name }. Mettez à jour { -brand-name } pour l’envoyer, ainsi que les modifications qui la suivent.
client-other-mac-unreachable = { $system ->
    [mac] L’autre Mac est injoignable. Vérifiez qu’il est allumé, puis réessayez.
   *[other] L’autre ordinateur est injoignable. Vérifiez qu’il est allumé, puis réessayez.
}
client-connect-first = { $system ->
    [mac] Connectez-vous d’abord à l’autre Mac.
   *[other] Connectez-vous d’abord à l’autre ordinateur.
}
client-not-here = { $system ->
    [mac] C’est ce Mac qui répond à cette demande, et non le Mac qui a les bibliothèques. Réessayez.
   *[other] C’est cet ordinateur qui répond à cette demande, et non l’ordinateur qui a les bibliothèques. Réessayez.
}

client-waiting-to-allow = { $system ->
    [mac] En attente : { $name } doit autoriser ce Mac.
   *[other] En attente : { $name } doit autoriser cet ordinateur.
}
client-needs-to-know = { $system ->
    [mac] L’appareil { $name } a été trouvé. Il doit d’abord connaître ce Mac.
   *[other] L’appareil { $name } a été trouvé. Il doit d’abord connaître cet ordinateur.
}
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

client-books-always-available = { $system ->
    [mac] Les livres de ce Mac sont toujours disponibles.
   *[other] Les livres de cet ordinateur sont toujours disponibles.
}
client-not-offline = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
client-book-not-open = Le livre n’est pas ouvert. Ouvrez-le de nouveau.
client-highlight-cannot-come-back = { $system ->
    [mac] Le surlignage ne peut pas être rétabli tant que l’autre Mac est injoignable. Réessayez quand il sera de nouveau joignable.
   *[other] Le surlignage ne peut pas être rétabli tant que l’autre ordinateur est injoignable. Réessayez quand il sera de nouveau joignable.
}
client-choose-calibre-folder = Choisissez le dossier de la bibliothèque calibre.
client-folder-empty = { $folder } est vide
client-file-too-large = Le fichier « { $name } » est trop volumineux pour être envoyé à l’autre appareil : la limite est de { $size } Go.
client-no-device = Aucun appareil n’est connecté.
client-preview-out-of-date = Cet aperçu n’est plus à jour. Ouvrez de nouveau la synchronisation.
client-copy-not-uploaded = La copie de l’appareil n’a pas été transférée.
client-device-changed = L’appareil a changé pendant la synchronisation. Ouvrez de nouveau la synchronisation.
client-device-link = Un fichier ou un dossier de l’appareil est un lien vers un autre emplacement. { -brand-name } n’écrit pas à travers un lien. Supprimez le lien, puis réessayez.
client-device-copy-gone = { $system ->
    [mac] L’autre Mac n’a plus la copie de la liseuse. Réessayez.
   *[other] L’autre ordinateur n’a plus la copie de la liseuse. Réessayez.
}
client-connect-page-not-web = L’autre appareil n’a pas indiqué de page web pour autoriser l’accès.
client-device-name-too-long = { $system ->
    [mac] Le nom de son fichier sur l’appareil est trop long pour une copie sur l’autre Mac : { -brand-name } laisse donc le fichier tel quel. Pour synchroniser tout le livre, branchez l’appareil sur le Mac de la bibliothèque.
   *[other] Le nom de son fichier sur l’appareil est trop long pour une copie sur l’autre ordinateur : { -brand-name } laisse donc le fichier tel quel. Pour synchroniser tout le livre, branchez l’appareil sur l’ordinateur de la bibliothèque.
}
