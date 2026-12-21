## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = Die EPUB-Datei enthält keine Datei META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml nennt keine Paketdatei.
formats-epub-package-missing = Die Paketdatei { $path } ist nicht in der EPUB-Datei.
formats-epub-manifest-missing = Das Manifest führt die Datei { $name } auf, die nicht in der EPUB-Datei ist.
formats-epub-not-in-manifest = Die EPUB-Datei enthält die Datei { $name }, die das Manifest nicht aufführt.
formats-epub-link-missing = Ein Link des Inhaltsverzeichnisses zeigt auf das Ziel { $target }, das nicht in der EPUB-Datei ist.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] Und 1 weiteres Problem.
   *[other] Und { $shown } weitere Probleme.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Diese Datei ist keine Schrift. { -brand-name } liest TrueType- und OpenType-Schriften. Wähle eine Schriftdatei.
formats-font-damaged = Diese Schriftdatei ist beschädigt. Wähle eine andere Schriftdatei.
formats-font-too-large = Diese Schriftdatei ist zu groß. Wähle eine kleinere Schriftdatei.
formats-font-no-latin = Diese Schrift hat keine lateinischen Buchstaben, daher kann ein Buch sie nicht verwenden.
formats-font-no-name = Diese Schrift hat keinen verwendbaren Namen.
