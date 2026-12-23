## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Même fichier
health-match-same-edition = Même édition
health-match-same-text = Même texte
health-match-other-edition = Même livre, autre édition
# The groups of the checks.
health-group-details = Informations
health-group-series = Séries
health-group-names = Noms
health-group-files = Fichiers
# The names of the checks.
health-check-missing-details = Informations manquantes
health-check-small-cover = Petite couverture
health-check-invalid-isbn = ISBN non valide
health-check-series-gap = Lacune dans une série
health-check-series-same-number = Numéro en double
health-check-series-order = Ordre de la série
health-check-series-in-title = Série dans le titre
# The letter case: a text in capitals or in lower case.
health-check-case = Casse
health-check-author-spellings = Un auteur, deux orthographes
health-check-did-not-convert = Non converti
health-check-partly-converted = Converti en partie
health-check-broken-epub = EPUB endommagé
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Ces livres n’ont pas de valeur dans un champ pris en compte.
health-about-small-cover = La couverture fait moins de 870 pixels de haut.
health-about-invalid-isbn = L’ISBN a une longueur incorrecte ou une clé de contrôle incorrecte.
health-about-series-gap = La bibliothèque contient des livres de la série avant et après un numéro manquant.
health-about-series-same-number = Deux livres d’une série ont le même numéro.
health-about-series-order = L’ordre des numéros de la série diffère de l’ordre des dates de publication.
health-about-series-in-title = Le livre n’a pas de série et son titre contient des informations de série.
health-about-case = Un titre ou un auteur est entièrement en majuscules ou entièrement en minuscules.
health-about-author-spellings = Deux noms d’auteur sont identiques après normalisation.
health-about-did-not-convert = Un fichier n’a pas été converti. Une version ultérieure du convertisseur réessaiera.
health-about-partly-converted = Un fichier n’a été converti qu’en partie : le convertisseur a laissé de côté le texte au-delà d’une limite. Une version ultérieure du convertisseur réessaiera.
health-about-broken-epub = Le manifeste et les fichiers de l’EPUB ne concordent pas, ou un lien de la table des matières ne mène nulle part.
health-about-drm = L’EPUB contient un fichier chiffré qui n’est pas une police obscurcie.
# The fields that "Missing details" counts.
health-field-cover = Couverture
health-field-description = Description
health-field-isbn = ISBN
health-field-publisher = Éditeur
health-field-published = Date de publication
health-field-language = Langue
health-field-genre = Genre
health-field-pages = Pages
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = couverture
health-missing-description = description
health-missing-isbn = ISBN
health-missing-publisher = éditeur
health-missing-published = date de publication
health-missing-language = langue
health-missing-genre = genre
health-missing-pages = nombre de pages
# The fields that a fix changes.
health-fix-title = Titre
health-fix-authors = Auteur
health-fix-series = Série

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Corriger la casse…
health-panel-use-one-name = Utiliser un seul nom…
health-panel-move-to-series = Déplacer vers la série…
health-panel-from-the-kept-book = Du livre conservé
health-panel-from-the-other-book = De l’autre livre
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · présent dans le livre conservé
health-panel-comes-from-another-book = · vient d’un autre livre
health-panel-comes-from-other-book = · vient de l’autre livre

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formats
health-rules-size = Taille
health-rules-added = Ajouté
health-rules-status = Statut
health-rules-highlights = Surlignages
health-rules-shelves = Étagères
health-rules-no-books-look-like-same = Aucun livre ne semble être en double.
health-rules-these-books-look-like-same = Ces livres semblent être le même livre. Réunissez-les en un seul, ou indiquez qu’ils ne sont pas des doublons.
health-rules-nothing-to-fix = Rien à corriger.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Rien n’a été trouvé dans les fichiers lus jusqu’ici.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Livres indiqués comme n’étant pas des doublons.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Masquer les ignorés
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Aucune couverture plus haute sur Open Library ou Google Books. Ce livre quitte « Petite couverture » jusqu’à ce que sa couverture change.
health-rules-fetch-metadata = Récupérer les informations
health-rules-fetch-a-cover = Récupérer une couverture
health-rules-edit-details = Modifier les informations
health-rules-fix-case = Corriger la casse…
health-rules-move-to-series = Déplacer vers la série…
health-rules-fix-case-2 = Corriger la casse
health-rules-each-title-author-capitals-lower = Chaque titre et chaque auteur en majuscules ou en minuscules reçoit la casse d’un titre. Cochez ce qu’il faut changer. Rien ne change tant que vous n’enregistrez pas.
health-rules-use-one-name = Utiliser un seul nom
health-rules-these-are-two-spellings-one = Ce sont deux orthographes d’un même auteur. Choisissez le nom que reçoivent tous les livres.
health-rules-move-to-series-2 = Déplacer vers la série
health-rules-series-information-moves-from-title = Les informations de série passent du titre à la série. Cochez ce qu’il faut changer. Rien ne change tant que vous n’enregistrez pas.
health-rules-save = Enregistrer
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Lectures
health-rules-identifiers = Identifiants
health-rules-reading-data = Données de lecture
health-rules-data-status = Statut
health-rules-data-progress = Progression
health-rules-data-rating = Évaluation
health-rules-data-review = Avis
health-rules-data-bookmarks = Signets
health-rules-data-time-read = Temps de lecture
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Choisissez que faire de ce fichier.
health-rules-choose-what-do-each-these = Choisissez que faire de chacun de ces fichiers.
health-rules-done = Terminé
health-rules-add-to-that-book = Ajouter à ce livre
health-rules-add-as-new-book = Ajouter comme nouveau livre
health-rules-skip = Passer

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Récupérer les informations manquantes…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Depuis Open Library et Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] « { $library } » recherche de meilleures couvertures. Une seule recherche s’exécute à la fois : attendez qu’elle se termine.
   *[details] « { $library } » récupère les informations manquantes. Une seule recherche s’exécute à la fois : attendez qu’elle se termine.
}
health-fetch-search-details-stopped-error = La recherche d’informations s’est arrêtée avant la fin. Relancez-la.
health-fetch-starting-search-covers = Démarrage de la recherche de couvertures
health-fetch-starting-search-details = Démarrage de la recherche d’informations
health-fetch-open-library-asks-one-request = Open Library n’accepte qu’une demande par seconde : l’opération prend donc du temps. Rien ne change tant que vous ne vérifiez pas les informations.
health-fetch-nothing-changes-until-you-review = Rien ne change tant que vous ne les vérifiez pas.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Rien n’a changé dans la bibliothèque.
health-fetch-page-count = Nombre de pages
health-fetch-genres = Genres
health-fetch-published-date = Date de publication
health-fetch-no-source-knows-book = Aucune source ne connaît ce livre.
health-fetch-no-source-has-missing-fields = Aucune source n’a les champs manquants.
health-fetch-save-details = Enregistrer les informations

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Enregistrement
health-screen-merging = Réunion des copies
health-screen-fetching-a-cover = Récupération d’une couverture
health-screen-adding-books = Ajout des livres
health-screen-duplicates = Doublons
health-screen-checks = Vérifications
health-screen-library-health = Nettoyage
health-screen-loading = Chargement…
health-screen-fields-that-count = Champs pris en compte
health-screen-ignore-for-this-book = Ignorer pour ce livre
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Afficher de nouveau
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Annuler
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · les deux livres en ont un. Choisissez le fichier à conserver.
health-screen-files = Fichiers
health-screen-the-kept-book-gets = Le livre conservé reçoit
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Aucune donnée de lecture des autres livres : seulement leurs fichiers.
health-screen-status-progress-rating-review-kept = Le statut, la progression, l’évaluation et l’avis du livre conservé restent.
health-screen-compaction-frees-files-removed-book = Les fichiers du livre retiré quittent le disque quand vous cliquez sur « Libérer de l’espace » dans Réglages › Bibliothèques.
health-screen-cancel = Annuler
health-screen-merge = Réunir
health-screen-nothing-to-change = Rien à changer.
health-screen-skip-all = Tout passer
health-screen-not-duplicates = Pas des doublons
health-screen-merge-2 = Réunir les copies…
health-screen-keep-this-book = Conserver ce livre

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Enregistrement des informations
health-fetch-review-details = Vérifier les informations
health-fetch-stop = Arrêter
health-fetch-review-the-missing-details = Vérifier les informations manquantes

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Copies de « { $title } » réunies.
health-rules-saved-changes = { $count ->
    [one] { $count } modification enregistrée.
    [many] { $count } modifications enregistrées.
   *[other] { $count } modifications enregistrées.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] { $books } livre ajouté.
    [many] { $books } livres ajoutés.
   *[other] { $books } livres ajoutés.
}
health-rules-added-files = { $files ->
    [one] { $files } fichier ajouté à son livre.
    [many] { $files } fichiers ajoutés à leurs livres.
   *[other] { $files } fichiers ajoutés à leurs livres.
}
health-rules-added-books-and-files = { $books ->
    [one] { $books } livre ajouté
    [many] { $books } livres ajoutés
   *[other] { $books } livres ajoutés
}, { $files ->
    [one] { $files } fichier ajouté à son livre
    [many] { $files } fichiers ajoutés à leurs livres
   *[other] { $files } fichiers ajoutés à leurs livres
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = En cours · { $percent } %
health-rules-duplicates-first = Ces livres semblent être le même livre. Réunissez-les en un seul, ou indiquez qu’ils ne sont pas des doublons. Les { $shown } premiers groupes sur { $total } sont affichés.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] { $shown } livre n’a pas de valeur dans un champ pris en compte.
    [many] { $shown } livres n’ont pas de valeur dans un champ pris en compte.
   *[other] { $shown } livres n’ont pas de valeur dans un champ pris en compte.
}
health-rules-findings = { $count ->
    [one] { $shown } constat.
    [many] { $shown } constats.
   *[other] { $shown } constats.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = Ignorés : { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Afficher les ignorés ({ $shown })
health-rules-no-taller-covers = { $count ->
    [one] { $shown } livre n’a pas de couverture plus haute.
    [many] { $shown } livres n’ont pas de couverture plus haute.
   *[other] { $shown } livres n’ont pas de couverture plus haute.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Les { $shown } premiers sont affichés.
health-rules-save-changes = { $count ->
    [one] Enregistrer { $count } modification
    [many] Enregistrer { $count } modifications
   *[other] Enregistrer { $count } modifications
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Réunir { $count } copies
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Choisissez le livre à conserver. Il reçoit les fichiers et les données de lecture { $others ->
    [one] de l’autre livre, et l’autre livre est retiré
    [many] des autres livres, et les autres livres sont retirés
   *[other] des autres livres, et les autres livres sont retirés
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] { $count } lecture
    [many] { $count } lectures
   *[other] { $count } lectures
}
health-rules-highlights-count = { $count ->
    [one] { $count } surlignage ou note
    [many] { $count } surlignages et notes
   *[other] { $count } surlignages et notes
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · ajouté le { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] { $count } livre ressemble à un livre que vous avez
    [many] { $count } livres ressemblent à des livres que vous avez
   *[other] { $count } livres ressemblent à des livres que vous avez
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] { $count } autre livre a été ajouté. { $each }
    [many] { $count } autres livres ont été ajoutés. { $each }
   *[other] { $count } autres livres ont été ajoutés. { $each }
}
health-rules-review-summary = { $adds } à ajouter · { $skips } à passer
health-rules-add-files = { $count ->
    [one] Ajouter { $count } fichier
    [many] Ajouter { $count } fichiers
   *[other] Ajouter { $count } fichiers
}
health-rules-match-format = · { $format } · ressemble à un livre que vous avez :
health-rules-match-authors = par { $authors }
health-rules-match-line = { $formats } · ajouté le { $date }
health-rules-add-note = Ce livre a déjà un fichier { $format }, ce fichier ne peut donc pas y être ajouté.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Récupération des informations manquantes · { $done } sur { $count ->
    [one] { $total } livre
    [many] { $total } livres
   *[other] { $total } livres
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $fields ->
    [one] { $fields_shown } information manquante trouvée
    [many] { $fields_shown } informations manquantes trouvées
   *[other] { $fields_shown } informations manquantes trouvées
} pour { $books } sur { $looked ->
    [one] { $looked_shown } livre
    [many] { $looked_shown } livres
   *[other] { $looked_shown } livres
}
health-fetch-kept-not-found = Aucune source ne connaît { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}.
health-fetch-kept-no-values = Aucune source n’a les champs manquants de { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}.
health-fetch-kept-failed = Les sources n’ont pas répondu pour { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}.
health-fetch-none = { $count ->
    [one] Aucune source n’a les informations manquantes de ce livre.
    [many] Aucune source n’a les informations manquantes de ces { $shown } livres.
   *[other] Aucune source n’a les informations manquantes de ces { $shown } livres.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] Les sources n’ont pas répondu pour ce livre.
    [many] Les sources n’ont pas répondu pour ces { $shown } livres.
   *[other] Les sources n’ont pas répondu pour ces { $shown } livres.
}
health-fetch-review-subtitle = { $fields ->
    [one] { $fields_shown } information manquante
    [many] { $fields_shown } informations manquantes
   *[other] { $fields_shown } informations manquantes
} pour { $books ->
    [one] { $books_shown } livre
    [many] { $books_shown } livres
   *[other] { $books_shown } livres
} · uniquement les champs sans valeur dans les livres. Rien ne change tant que vous n’enregistrez pas.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Hauteur inférieure à { $height } pixels : Nettoyage la range dans « Petite couverture ».
health-fetch-ticked = { $ticked } sur { $count ->
    [one] { $all } information cochée
    [many] { $all } informations cochées
   *[other] { $all } informations cochées
}
health-fetch-save-count = { $count ->
    [one] Enregistrer { $shown } information
    [many] Enregistrer { $shown } informations
   *[other] Enregistrer { $shown } informations
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] { $shown } information enregistrée.
    [many] { $shown } informations enregistrées.
   *[other] { $shown } informations enregistrées.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } { $shown } champ a reçu une valeur depuis la récupération et la conserve.
    [many] { $saved } { $shown } champs ont reçu une valeur depuis la récupération et la conservent.
   *[other] { $saved } { $shown } champs ont reçu une valeur depuis la récupération et la conservent.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Lecture des fichiers de la bibliothèque : il en reste { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] { $count } fichier n’est pas encore lu. Les vérifications l’ignorent jusqu’à ce que ce panneau s’ouvre sur { $name }.
    [many] { $shown } fichiers ne sont pas encore lus. Les vérifications les ignorent jusqu’à ce que ce panneau s’ouvre sur { $name }.
   *[other] { $shown } fichiers ne sont pas encore lus. Les vérifications les ignorent jusqu’à ce que ce panneau s’ouvre sur { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] { $count } fichier n’est pas encore lu. Les vérifications l’ignorent.
    [many] { $shown } fichiers ne sont pas encore lus. Les vérifications les ignorent.
   *[other] { $shown } fichiers ne sont pas encore lus. Les vérifications les ignorent.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = De « { $title } »
