## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = 전자책 서재
# The line under the name in the launcher of Linux and in the software centre.
package-summary = 전자책 서재, 리더 및 Kobo 동반 앱
# The description of the app in the software centre of Linux.
package-description = { -brand-name }은 책, 하이라이트 및 Kobo를 한곳에서 관리합니다. EPUB, MOBI, AZW3, PDF 및 만화를 읽고, calibre 서재를 한 번 가져오고, Kobo를 동기화하며, 다른 기기와 서재를 공유합니다.
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = 전자책;책;서재;리더;독서;ebook;epub;kobo;calibre;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name }은 이 네트워크에 있는 다른 Mac의 서재를 읽습니다.
