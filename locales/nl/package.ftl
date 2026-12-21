## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = E-bookbibliotheek
# The line under the name in the launcher of Linux and in the software centre.
package-summary = Je e-bookbibliotheek, leesapp en Kobo-beheer
# The description of the app in the software centre of Linux.
package-description = { -brand-name } brengt je boeken, je markeringen en je Kobo samen op één plek. De app leest EPUB, MOBI, AZW3, PDF en strips, importeert één keer een calibre-bibliotheek, synchroniseert een Kobo en deelt je bibliotheken met je andere apparaten.
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = ebook;e-book;epub;kobo;calibre;lezen;e-reader;bibliotheek;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name } leest de bibliotheken van je andere Macs op dit netwerk.
