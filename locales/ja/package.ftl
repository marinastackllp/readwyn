## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = 電子書籍ライブラリ
# The line under the name in the launcher of Linux and in the software centre.
package-summary = 電子書籍ライブラリ、リーダー、そしてKoboのパートナー
# The description of the app in the software centre of Linux.
package-description = { -brand-name }は、本、ハイライト、Koboを1か所にまとめます。EPUB、MOBI、AZW3、PDF、コミックを読み、calibreライブラリを一度だけインポートし、Koboと同期し、ほかのデバイスとライブラリを共有します。
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = 電子書籍;本;読書;ライブラリ;リーダー;ebook;epub;kobo;calibre;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name }は、このネットワーク上にあるほかのMacのライブラリを読み込みます。
