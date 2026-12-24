kobo-still-adding-files = { $count ->
    [one] votre { $maker } ajoute encore le livre { $files } ; éjectez-le, laissez-le terminer, puis rebranchez-le
    [many] votre { $maker } ajoute encore { $count } livres ({ $files }) ; éjectez-le, laissez-le terminer, puis rebranchez-le
   *[other] votre { $maker } ajoute encore { $count } livres ({ $files }) ; éjectez-le, laissez-le terminer, puis rebranchez-le
}
kobo-still-adding-highlights-files = { $count ->
    [one] votre { $maker } ajoute encore le livre { $files } ; les surlignages seront écrits à la prochaine synchronisation
    [many] votre { $maker } ajoute encore { $count } livres ({ $files }) ; les surlignages seront écrits à la prochaine synchronisation
   *[other] votre { $maker } ajoute encore { $count } livres ({ $files }) ; les surlignages seront écrits à la prochaine synchronisation
}
kobo-card-not-mounted = la carte n’est pas montée
kobo-book-not-on-device = le fichier du livre n’est pas sur l’appareil
kobo-not-opened = votre { $maker } n’a pas encore ouvert le livre, donc ses chapitres ne sont pas dans sa base de données
kobo-not-a-folder-open = { $path } n’est pas un dossier ; { -brand-name } n’ouvre pas cette base de données de l’appareil
kobo-not-a-file-open = { $path } n’est pas un fichier ; { -brand-name } n’ouvre pas cette base de données de l’appareil
kobo-not-a-file-write = { $path } n’est pas un fichier ; { -brand-name } n’écrit pas sur cet appareil
kobo-too-large-write = { $path } dépasse { $size } Mo ; { -brand-name } n’écrit pas sur cet appareil
kobo-database-unreadable = { -brand-name } ne peut pas lire la base de données de l’appareil
kobo-database-unusable = la base de données de l’appareil n’a aucune table de livres que { -brand-name } puisse lire ; { -brand-name } ne l’ouvre pas
kobo-linked-file-open = { $path } porte un autre nom sur l’appareil ; { -brand-name } n’ouvre pas cette base de données de l’appareil
kobo-damaged-write = la base de données de l’appareil est endommagée ; { -brand-name } n’écrit pas sur cet appareil
kobo-damaged-backup = la base de données de cette sauvegarde est endommagée ; { -brand-name } ne la copie pas sur votre { $maker }
kobo-layout-no-version = La base de données de cette liseuse { $maker } n’a pas de version de base de données : { -brand-name } n’y écrit donc rien.
kobo-layout-too-old = Le micrologiciel de cette liseuse { $maker } est antérieur à la version 3.19 (version de base de données { $version }) : { -brand-name } n’écrit donc rien dans sa base de données. Mettez à jour votre { $maker }.
kobo-layout-too-new = { -brand-name } ne connaît pas la base de données de cette liseuse { $maker } (version de base de données { $version }) : il n’y écrit donc rien. Mettez à jour { -brand-name }.
kobo-layout-table = { -brand-name } ne connaît pas la table { $table } de la base de données de cette liseuse { $maker } (version de base de données { $version }) : il n’y écrit donc rien. Mettez à jour { -brand-name }.
kobo-lacks-time = Cette liseuse { $maker } ne conserve aucun temps de lecture : sa base de données vient du micrologiciel 3.19, qui n’avait pas cette colonne.
kobo-lacks-time-old-firmware = Les versions du micrologiciel Kobo antérieures à 4.0 ne conservent aucun temps de lecture.
kobo-lacks-colours = Ce micrologiciel { $maker } ne conserve aucune couleur de surlignage. Les surlignages sont importés en jaune, et une couleur définie dans { -brand-name } reste.
kobo-lacks-words = Les versions du micrologiciel Kobo antérieures à 4.3 n’ont pas Mes mots.
kobo-lacks-collections = La base de données de cette liseuse { $maker } n’a aucune collection.
kobo-system-collection = Votre { $maker } réserve la collection « { $name } » à son propre usage : { -brand-name } ne l’écrit donc pas.
