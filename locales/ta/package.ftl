## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = மின்னூல் நூலகம்
# The line under the name in the launcher of Linux and in the software centre.
package-summary = உங்கள் மின்னூல் நூலகம், ரீடர் மற்றும் Kobo துணை
# The description of the app in the software centre of Linux.
package-description = { -brand-name } உங்கள் புத்தகங்கள், ஹைலைட்டுகள், Kobo ஆகியவற்றை ஒரே இடத்தில் வைத்திருக்கிறது. இது EPUB, MOBI, AZW3, PDF, காமிக்ஸ் ஆகியவற்றைப் படிக்கிறது, calibre நூலகத்தை ஒருமுறை இறக்குமதிசெய்கிறது, Kobo-ஐ ஒத்திசைக்கிறது, உங்கள் நூலகங்களை உங்கள் மற்ற சாதனங்களுடன் பகிர்கிறது.
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = மின்னூல்;புத்தகம்;நூலகம்;ரீடர்;ebook;epub;kobo;calibre;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name } இந்த நெட்வொர்க்கில் உள்ள உங்கள் மற்ற Mac கணினிகளின் நூலகங்களைப் படிக்கிறது.
