## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = El EPUB no tiene META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml no indica ningún archivo de paquete.
formats-epub-package-missing = El archivo de paquete { $path } no está en el EPUB.
formats-epub-manifest-missing = El manifiesto incluye { $name }, que no está en el EPUB.
formats-epub-not-in-manifest = El EPUB contiene { $name }, que el manifiesto no incluye.
formats-epub-link-missing = Un enlace del contenido apunta a { $target }, que no está en el EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] Y 1 problema más.
    [many] Y { $shown } de problemas más.
   *[other] Y { $shown } problemas más.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Este archivo no es un tipo de letra. { -brand-name } lee tipos de letra TrueType y OpenType. Elige un archivo de tipo de letra.
formats-font-damaged = Este archivo de tipo de letra está dañado. Elige otro archivo de tipo de letra.
formats-font-too-large = Este archivo de tipo de letra es demasiado grande. Elige un archivo de tipo de letra más pequeño.
formats-font-no-latin = Este tipo de letra no tiene letras latinas, por lo que un libro no puede usarlo.
formats-font-no-name = Este tipo de letra no tiene un nombre utilizable.
