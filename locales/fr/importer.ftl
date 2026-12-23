## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }) : le format { $format } n’est pas pris en charge et a été ignoré
importer-file-outside = { $title } ({ $id }) : le fichier { $path } est en dehors de la bibliothèque calibre et a été ignoré
importer-file-missing = { $title } ({ $id }) : le fichier { $path } est manquant
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }) : le fichier { $file } a été ignoré : le livre conserve un seul fichier de son format, { $kept }
importer-file-repeated = { $title } ({ $id }) : le fichier { $path } est le même fichier qu’un autre format du livre et a été ignoré
importer-file-not-a-book = { $title } ({ $id }) : le fichier { $path } n’est pas un livre { $format } et a été ignoré
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }) : cover.jpg n’est pas une image
    [too-large] { $title } ({ $id }) : cover.jpg dépasse { $size } Mo et a été ignoré
    [outside] { $title } ({ $id }) : cover.jpg est en dehors de la bibliothèque calibre et a été ignoré
    [not-a-file] { $title } ({ $id }) : cover.jpg n’est pas un fichier et a été ignoré
   *[missing] { $title } ({ $id }) : cover.jpg est manquant
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }) : plusieurs étagères exclusives { $shelves } ; statut conservé : { $kept }
importer-review-skipped = { $title } ({ $id }) : l’avis Goodreads dépasse { $size } Mo et a été ignoré
importer-description-cut = { $title } ({ $id }) : la description dépasse { $size } Mo et a été tronquée
importer-description-skipped = { $title } ({ $id }) : la description ne peut pas être lue et a été ignorée
importer-column-value-skipped = { $title } ({ $id }) : la valeur de la colonne personnalisée { $column } est trop volumineuse et a été ignorée
importer-shelves-cut = { $title } ({ $id }) : le livre est sur { $count } étagères Goodreads et conserve les { $kept } premières
importer-book-number-changed = { $title } ({ $id }) : le numéro dans calibre est hors limites ; le livre reçoit donc le numéro { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }) : { $count } autre avertissement sur le livre n’est pas affiché
    [many] { $title } ({ $id }) : { $count } autres avertissements sur le livre ne sont pas affichés
   *[other] { $title } ({ $id }) : { $count } autres avertissements sur le livre ne sont pas affichés
}
importer-table-skipped = La table { $table } de la base de données calibre ne peut pas être lue ; l’importation continue sans elle
importer-column-skipped = La colonne personnalisée { $column } de la base de données calibre ne peut pas être lue ; l’importation continue sans elle
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = La colonne { $column } de la table { $table } de la base de données calibre calcule ses valeurs ; l’importation continue sans elle
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = La bibliothèque calibre n’a pas été lue, car calibre s’est arrêté au milieu d’une modification. Ouvrez la bibliothèque dans calibre, puis réessayez.
