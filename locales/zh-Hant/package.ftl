## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = 電子書書庫
# The line under the name in the launcher of Linux and in the software centre.
package-summary = 你的電子書書庫、閱讀器和 Kobo 夥伴
# The description of the app in the software centre of Linux.
package-description = { -brand-name } 將你的書籍、螢光標記和 Kobo 集中在一處。它能閱讀 EPUB、MOBI、AZW3、PDF 和漫畫，一次性匯入 calibre 書庫，與 Kobo 同步，並與你的其他裝置分享你的書庫。
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = 電子書;閱讀器;書庫;書籍;ebook;epub;kobo;calibre;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name } 會讀取你在此網路上其他 Mac 中的書庫。
