window-place-library = Bibliothèque
window-place-notebook = Carnet
window-place-stats = Statistiques
window-place-health = Nettoyage
window-place-sync = Synchronisation
window-place-settings = Réglages
window-place-library-spoken = { $count ->
    [one] Bibliothèque, { $count } livre
    [many] Bibliothèque, { $shown } livres
   *[other] Bibliothèque, { $shown } livres
}
window-place-notebook-spoken = { $count ->
    [one] Carnet, { $count } surlignage
    [many] Carnet, { $shown } surlignages
   *[other] Carnet, { $shown } surlignages
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] { $count } mot
    [many] { $shown } mots
   *[other] { $shown } mots
}
window-place-notebook-description = Mes mots et vos notes sur les livres
window-place-year-review-description = Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
window-place-year-review-description-books = { $count ->
    [one] { $count } livre terminé. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
    [many] { $count } livres terminés. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
   *[other] { $count } livres terminés. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
}
window-year-review-line = { $count ->
    [one] { $count } livre · Voir votre année
    [many] { $count } livres · Voir votre année
   *[other] { $count } livres · Voir votre année
}
window-year-review-line-see = Voir votre année
window-sync-description = { $device } : « Éjecter l’appareil », les options de cet appareil et la vérification de ses modifications.
window-place-health-spoken = { $count ->
    [one] Nettoyage, { $count } constat
    [many] Nettoyage, { $shown } constats
   *[other] Nettoyage, { $shown } constats
}
window-show-sidebar = Afficher la barre latérale
window-sidebar = Barre latérale
window-title = { -brand-name }
window-search-placeholder = Rechercher titres, auteurs, séries
window-search-spoken = Rechercher titres, auteurs, séries
window-shelf-name-placeholder = Nouvelle étagère
window-find-author-placeholder = Rechercher un auteur
window-find-tag-placeholder = Rechercher une étiquette
window-review-placeholder = Qu’avez-vous pensé du livre ?
window-search-description = F1 énonce les touches de la fenêtre.

window-no-library = Aucune bibliothèque
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, une bibliothèque de l’appareil { $device }, accès : { $level }
window-switcher-switch-or-create = Passer à une autre, ou en créer une nouvelle
window-switcher-description-remote = Choisir une bibliothèque. Votre accès : { $access }
window-libraries-here = { $system ->
    [mac] Bibliothèques sur ce Mac
   *[other] Bibliothèques sur cet ordinateur
}
window-create-library = Créer une bibliothèque…
window-import-calibre = Importer depuis calibre…
window-use-libraries-here = { $system ->
    [mac] Utiliser les bibliothèques de ce Mac
   *[other] Utiliser les bibliothèques de cet ordinateur
}
window-use-libraries-other = Utiliser les bibliothèques sur un autre ordinateur…
window-manage-libraries = Gérer les bibliothèques…
window-no-device = Aucun appareil
window-pair-deny = Refuser
window-pair-allow = Autoriser
window-device-access = Donner l’accès…
window-device-open-sync = Ouvrir la synchronisation
window-device-review = Vérifier les modifications
window-device-more = Autres actions pour cet appareil
window-device-more-spoken = Autres actions pour { $device }
window-device-menu-sync = Synchronisation
window-eject-device = Éjecter { $name }
window-importing-calibre = Importation depuis calibre
window-quit-importing-title = Arrêter l’importation depuis calibre et quitter ?
window-quit-importing-device-title = Arrêter l’importation depuis { $device } et quitter ?
window-quit-importing-text = { $count ->
    [one] L’importation s’arrête après le livre en cours. { $count } livre déjà importé reste dans « { $library } ».
    [many] L’importation s’arrête après le livre en cours. Les { $count } livres déjà importés restent dans « { $library } ».
   *[other] L’importation s’arrête après le livre en cours. Les { $count } livres déjà importés restent dans « { $library } ».
}
window-quit-imports-title = Arrêter les importations et quitter ?
window-quit-imports-text = Chaque importation s’arrête après son livre en cours. Les livres déjà importés restent dans leurs bibliothèques.
window-quit-importing-keep = Continuer l’importation
window-quit-importing-quit = Arrêter et quitter
window-quit-stopping-import = Arrêt de l’importation…
window-quit-merge-title = Arrêter la fusion et quitter ?
window-quit-split-title = Arrêter la division et quitter ?
window-quit-add-title = Arrêter l’ajout de livres et quitter ?
window-quit-fetch-title = Arrêter la récupération des informations des livres et quitter ?
window-quit-covers-title = Arrêter la recherche de couvertures et quitter ?
window-quit-count-title = Arrêter le comptage des mots et quitter ?
window-quit-convert-title = Arrêter la conversion des livres et quitter ?
window-quit-check-title = Arrêter la vérification des fichiers des livres et quitter ?
window-quit-sync-title = Arrêter la synchronisation et quitter ?
window-quit-send-title = Arrêter l’envoi vers l’appareil et quitter ?
window-quit-remove-title = Arrêter le retrait du livre de l’appareil et quitter ?
window-quit-eject-title = Arrêter l’éjection de l’appareil et quitter ?
window-quit-restore-title = Arrêter la restauration de la sauvegarde et quitter ?
window-quit-goodreads-title = Arrêter l’importation depuis Goodreads et quitter ?
window-quit-offline-title = Arrêter le téléchargement du livre et quitter ?
window-quit-tasks-title = Arrêter ces tâches et quitter ?
window-quit-whole-text = Si l’opération n’est pas terminée, vos livres restent tels quels.
window-quit-parts-text = Ce qui est déjà fait est conservé.
window-quit-search-text = Ce qu’une recherche a trouvé jusqu’ici n’est pas ajouté à vos livres. Vous pourrez relancer la recherche plus tard.
window-quit-device-text = { -brand-name } termine d’abord ce qu’il écrit sur l’appareil, pendant une minute au maximum. Gardez l’appareil connecté jusqu’à la fermeture de { -brand-name }.
window-quit-tasks-device-text = Ce qui est déjà fait est conservé. Si un appareil est connecté, gardez-le connecté jusqu’à la fermeture de { -brand-name }.
window-quit-tasks-keep = Continuer le travail
window-quit-tasks-quit = Arrêter et quitter
window-quit-stopping-tasks = Arrêt des tâches…
window-quit-lost-notes-title = { $count ->
    [one] Votre note n’est pas enregistrée.
    [many] Vos notes ne sont pas enregistrées.
   *[other] Vos notes ne sont pas enregistrées.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } ne peut l’enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, la note sera perdue.
    [many] { -brand-name } ne peut les enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, les notes seront perdues.
   *[other] { -brand-name } ne peut les enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, les notes seront perdues.
}
window-quit-lost-reviews-title = { $count ->
    [one] Votre avis n’est pas enregistré.
    [many] Vos avis ne sont pas enregistrés.
   *[other] Vos avis ne sont pas enregistrés.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } ne peut l’enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, l’avis sera perdu.
    [many] { -brand-name } ne peut les enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, les avis seront perdus.
   *[other] { -brand-name } ne peut les enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, les avis seront perdus.
}
window-quit-lost-both-title = Vos notes et vos avis ne sont pas enregistrés.
window-quit-lost-both-text = { -brand-name } ne peut les enregistrer ni dans la bibliothèque ni sur cet ordinateur. Si vous quittez maintenant, les notes et les avis seront perdus.
window-quit-lost-quit = Quitter quand même
window-quit-lost-cancel = Annuler
window-quit-saving-title = Enregistrement de vos modifications toujours en cours
window-quit-saving-text = Si vous quittez maintenant, les modifications non enregistrées seront perdues.
window-quit-saving-keep = Continuer d’attendre
window-quit-saving-quit = Quitter quand même
window-waiting-to-send = En attente d’envoi

window-guest-private = Lecture privée
window-guest-badge = INVITÉ
window-guest-connected-line = Connecté à { $name }
window-guest-unreachable-line = Impossible de joindre { $name }
window-guest-open = Ouvrir et lire tous les livres
window-guest-nothing-saved = Rien n’est enregistré : ni progression, ni surlignages, ni évaluations

window-toast-error = Erreur
window-toast-dismiss = Fermer
window-toast-undo = Annuler
window-toast-held-spoken = { $text } Annuler se trouve dans la notification.
window-toast-more-failures = { $more ->
    [one] { $shown } Et { $more } autre problème.
    [many] { $shown } Et { $more } autres problèmes.
   *[other] { $shown } Et { $more } autres problèmes.
}
window-chooser-opens = Ouverture du sélecteur de fichiers…
window-chooser-failed = { $system ->
    [mac] Le sélecteur de fichiers ne s’est pas ouvert. Redémarrez { -brand-name }, puis réessayez.
    [windows] { -brand-name } n’a reçu ni fichier ni dossier du sélecteur de fichiers. Choisissez-en un sur un disque de cet ordinateur, puis réessayez.
   *[other] Le sélecteur de fichiers ne s’est pas ouvert. Installez xdg-desktop-portal-gtk, puis réessayez.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, bibliothèques sur { $name }
window-switcher-description-remote-read = Choisir une bibliothèque. Le niveau Lecture vous permet de définir le statut de lecture d’un livre, de conserver votre position, de surligner, de garder des livres hors ligne et de synchroniser une liseuse.
window-connection-description = Ouvre Autres appareils dans les Réglages : la connexion, votre accès et « Se déconnecter ».
window-device-status-spoken = { $device }, { $line }. « { $action } » se trouve dans la barre latérale : { $back } trois fois depuis la recherche.
window-pair-request-spoken = { $name } demande à se connecter, avec le numéro d’association { $number }. « Autoriser » et « Refuser » se trouvent dans la barre latérale : { $back } depuis la recherche y mène. Autres appareils, dans les Réglages, permet aussi de choisir son accès.
window-remote-status-spoken = Affichage des bibliothèques sur { $name }.
window-library-opened-spoken = La fenêtre affiche maintenant { $place }.
window-keys-spoken = Tab va de la barre latérale à la recherche et aux livres, et { $back } revient en arrière. La barre latérale contient la Bibliothèque, le Carnet avec vos surlignages et Mes mots, les Statistiques et la Synchronisation, avec la vérification d’une liseuse et « Éjecter l’appareil ». Les touches fléchées passent d’un livre à l’autre, et Retour ouvre la page d’un livre. { $menu } ouvre le menu d’un livre. { $search } va à la recherche. { $add } ajoute des livres. { $settings } ouvre les Réglages, avec les voix, les liseuses et les autres appareils. Échap revient à la bibliothèque. F1 répète ces touches.
window-keys-notebook-spoken = Flèche gauche et Flèche droite sur les onglets affichent Surlignages ou Mes mots. Tab va à la recherche, aux livres et à la liste. Dans la liste, Flèche haut et Flèche bas passent d’un élément à l’autre. Sur un surlignage, Retour mène à ses actions. Sur un mot, Retour affiche son entrée complète, et Tab mène au bouton Retirer. Échap revient à la bibliothèque. F1 répète ces touches.
window-keys-book-spoken = Tab parcourt les actions du livre jusqu’à ses onglets, et { $back } revient en arrière. Flèche gauche et Flèche droite sur les onglets affichent Vue d’ensemble, Surlignages, Avis et Informations. Vue d’ensemble contient les étagères du livre. Échap revient à la bibliothèque. F1 répète ces touches.
window-keys-filter-spoken = Tab va à la case à cocher ou à la section suivante, et { $back } revient en arrière. Espace coche une case ou choisit une pastille. Dans une section de pastilles, Flèche gauche et Flèche droite passent d’une pastille à l’autre. Échap ferme les filtres. F1 répète ces touches.
window-keys-place-spoken = Tab parcourt cette page puis la barre latérale, et { $back } revient en arrière. Échap revient à la bibliothèque. { $search } va à la recherche. { $settings } ouvre les Réglages. F1 répète ces touches.
window-start-failed-title = { -brand-name } n’a pas pu démarrer
window-start-failed-text = { $reason } Quittez { -brand-name } et rouvrez-le.
window-start-failed-quit = Quitter
window-start-failed-no-window = Le système n’a pas ouvert de fenêtre pour { -brand-name }.
