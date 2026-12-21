## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Redémarrez votre Kindle pour voir les collections
kindle-restart-steps = Une fois les modifications appliquées, éjectez et débranchez votre Kindle. Sur votre Kindle, appuyez sur Accueil, puis sur Menu, choisissez Paramètres, appuyez de nouveau sur Menu et choisissez Redémarrer. Un appui sur le bouton d’alimentation ne les charge pas. { -brand-name } sauvegarde d’abord l’ancien fichier des collections.
# The toast after a sync that wrote collections.
kindle-restart-toast = Redémarrez votre Kindle pour voir les collections.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Une collection du fichier de votre Kindle a une structure que { -brand-name } ne change pas.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Le fichier des collections de votre Kindle a une structure que { -brand-name } ne change pas.
kindle-collections-classic-only = Seules les versions 1 à 4 du micrologiciel Kindle conservent les collections dans un fichier.
kindle-collections-unreadable = Impossible de lire le fichier des collections de votre Kindle : ce n’est pas un fichier ordinaire, ou il est trop volumineux. { -brand-name } laisse les collections telles quelles.
kindle-collections-book-missing = { $path } : le fichier du livre n’est pas sur votre Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = La relecture des collections a échoué : l’ancien fichier est donc rétabli. Synchronisez à nouveau.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Une liseuse Kindle n’indique son modèle que dans son numéro de série, que { -brand-name } ne lit pas.
kindle-lacks-firmware = Cette liseuse Kindle n’écrit pas la version de son micrologiciel dans son stockage.
kindle-lacks-status = Une liseuse Kindle ne conserve aucun statut de lecture dans les fichiers auxquels { -brand-name } a accès en USB.
kindle-lacks-rating = Une liseuse Kindle ne conserve aucune évaluation dans son stockage.
kindle-lacks-time = Une liseuse Kindle ne conserve aucun temps de lecture dans son stockage.
kindle-lacks-colours = Les surlignages Kindle n’ont aucune couleur que { -brand-name } puisse lire. Ils sont importés en jaune, et une couleur définie dans { -brand-name } reste.
kindle-lacks-modern-colours = Une liseuse Kindle conserve la couleur d’un surlignage à partir du logiciel 5.18.1. Les surlignages jaunes, roses, bleus et verts sont importés avec leur couleur. Les autres surlignages sont importés en jaune, une couleur définie dans { -brand-name } reste, et aucune couleur n’est envoyée vers la liseuse Kindle.
kindle-lacks-classic-highlights = Le fichier d’annotations des versions 1 à 4 du micrologiciel Kindle n’a aucune description publique de la façon d’ajouter un enregistrement, et un fichier endommagé fait perdre les notes enregistrées sur la liseuse.
kindle-lacks-classic-words = Les versions 1 à 4 du micrologiciel Kindle n’ont pas de Générateur de vocabulaire.
kindle-lacks-unknown = Cette liseuse Kindle n’a encore ouvert aucun livre : { -brand-name } ne peut donc pas savoir quels fichiers elle conserve.
kindle-lacks-modern-highlights = Les positions de la version 5 du micrologiciel Kindle dans les livres MOBI n’ont aucune description publique, et la liseuse envoie ses propres annotations à Amazon.
kindle-lacks-modern-words = Le Générateur de vocabulaire des liseuses Kindle n’a aucune description publique de la façon d’ajouter un mot.
kindle-lacks-modern-collections = À partir de la version 5, le micrologiciel Kindle conserve les collections dans sa propre base de données, que le mode USB ne montre pas.
kindle-lacks-modern-progress = La position de dernière lecture de la version 5 du micrologiciel Kindle dans un livre MOBI n’a aucune description publique.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Cette liseuse Kindle masque son dossier système en USB (MTP), et la version du micrologiciel se trouve dans ce dossier.
kindle-mtp-lacks-words = Cette liseuse Kindle masque son dossier système en USB (MTP), et le Générateur de vocabulaire se trouve dans ce dossier.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Le fichier du livre n’est pas sur votre Kindle. Envoyez de nouveau le livre.
kindle-no-position = Votre Kindle ne conserve aucune position pour un livre dans ce format.
kindle-not-opened = Votre Kindle n’a pas encore ouvert ce livre. Ouvrez-le une fois sur votre Kindle.
kindle-file-unreadable = Impossible de lire le fichier de votre Kindle pour ce livre. { -brand-name } le laisse tel quel.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Le fichier de votre Kindle pour ce livre a une structure que { -brand-name } ne change pas.
kindle-position-unreadable = { $path } : impossible de lire le fichier de votre Kindle pour ce livre
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path } : la relecture de la position a échoué ; l’ancien fichier est rétabli
