## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] votre Kobo ajoute encore le livre { $files } ; éjectez-le, laissez-le terminer, puis rebranchez-le
    [many] votre Kobo ajoute encore { $count } livres ({ $files }) ; éjectez-le, laissez-le terminer, puis rebranchez-le
   *[other] votre Kobo ajoute encore { $count } livres ({ $files }) ; éjectez-le, laissez-le terminer, puis rebranchez-le
}
kobo-still-adding-highlights-files = { $count ->
    [one] votre Kobo ajoute encore le livre { $files } ; les surlignages seront écrits à la prochaine synchronisation
    [many] votre Kobo ajoute encore { $count } livres ({ $files }) ; les surlignages seront écrits à la prochaine synchronisation
   *[other] votre Kobo ajoute encore { $count } livres ({ $files }) ; les surlignages seront écrits à la prochaine synchronisation
}
kobo-card-not-mounted = la carte n’est pas montée
kobo-book-not-on-device = le fichier du livre n’est pas sur l’appareil
kobo-not-opened = votre Kobo n’a pas encore ouvert le livre, donc ses chapitres ne sont pas dans sa base de données
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } n’est pas un dossier ; { -brand-name } n’ouvre pas cette base de données de l’appareil
kobo-not-a-file-open = { $path } n’est pas un fichier ; { -brand-name } n’ouvre pas cette base de données de l’appareil
kobo-not-a-file-write = { $path } n’est pas un fichier ; { -brand-name } n’écrit pas sur cet appareil
kobo-too-large-write = { $path } dépasse { $size } Mo ; { -brand-name } n’écrit pas sur cet appareil
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } ne peut pas lire la base de données de l’appareil
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = la base de données de l’appareil n’a aucune table de livres que { -brand-name } puisse lire ; { -brand-name } ne l’ouvre pas
kobo-linked-file-open = { $path } porte un autre nom sur l’appareil ; { -brand-name } n’ouvre pas cette base de données de l’appareil
# The check of the pages of the device database fails before a write.
kobo-damaged-write = la base de données de l’appareil est endommagée ; { -brand-name } n’écrit pas sur cet appareil
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = la base de données de cette sauvegarde est endommagée ; { -brand-name } ne la copie pas sur votre Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = La base de données de cette liseuse Kobo n’a pas de version de base de données : { -brand-name } n’y écrit donc rien.
kobo-layout-too-old = Le micrologiciel de cette liseuse Kobo est antérieur à la version 3.19 (version de base de données { $version }) : { -brand-name } n’écrit donc rien dans sa base de données. Mettez à jour votre Kobo.
kobo-layout-too-new = { -brand-name } ne connaît pas la base de données de cette liseuse Kobo (version de base de données { $version }) : il n’y écrit donc rien. Mettez à jour { -brand-name }.
kobo-layout-table = { -brand-name } ne connaît pas la table { $table } de la base de données de cette liseuse Kobo (version de base de données { $version }) : il n’y écrit donc rien. Mettez à jour { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Cette liseuse Kobo ne conserve aucun temps de lecture : sa base de données vient du micrologiciel 3.19, qui n’avait pas cette colonne.
kobo-lacks-colours = Ce micrologiciel Kobo ne conserve aucune couleur de surlignage. Les surlignages sont importés en jaune, et une couleur définie dans { -brand-name } reste.
kobo-lacks-words = Les versions du micrologiciel Kobo antérieures à 4.3 n’ont pas Mes mots.
kobo-lacks-collections = La base de données de cette liseuse Kobo n’a aucune collection.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Votre Kobo réserve la collection « { $name } » à son propre usage : { -brand-name } ne l’écrit donc pas.
