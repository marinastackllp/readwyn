## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = Biblioteca de libros electrónicos
# The line under the name in the launcher of Linux and in the software centre.
package-summary = Tu biblioteca de libros electrónicos, lector y compañero de tu Kobo
# The description of the app in the software centre of Linux.
package-description = { -brand-name } reúne tus libros, tus resaltados y tu Kobo en un solo lugar. Lee EPUB, MOBI, AZW3, PDF y cómics, importa una sola vez una biblioteca de calibre, sincroniza un Kobo y comparte tus bibliotecas con tus otros dispositivos.
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = libro;ebook;epub;kobo;calibre;lector;biblioteca;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name } lee las bibliotecas de tus otras Mac en esta red.
