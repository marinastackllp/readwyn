## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = L’EPUB ne contient pas de fichier META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml n’indique aucun fichier de paquet.
formats-epub-package-missing = Le fichier de paquet { $path } n’est pas dans l’EPUB.
formats-epub-manifest-missing = Le manifeste mentionne { $name }, qui n’est pas dans l’EPUB.
formats-epub-not-in-manifest = L’EPUB contient { $name }, que le manifeste ne mentionne pas.
formats-epub-link-missing = Un lien de la table des matières pointe vers { $target }, qui n’est pas dans l’EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] Et { $count } autre problème.
    [many] Et { $shown } autres problèmes.
   *[other] Et { $shown } autres problèmes.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Ce fichier n’est pas une police. { -brand-name } lit les polices TrueType et OpenType. Choisissez un fichier de police.
formats-font-damaged = Ce fichier de police est endommagé. Choisissez un autre fichier de police.
formats-font-too-large = Ce fichier de police est trop volumineux. Choisissez un fichier de police moins volumineux.
formats-font-no-latin = Cette police n’a pas de lettres latines, donc un livre ne peut pas l’utiliser.
formats-font-no-name = Cette police n’a pas de nom utilisable.
