## The texts that the packages of the app give the system, in each language of the app: the
## bundle of macOS (macos/Info.plist, macos/preview/Info.plist), and the menu entry and the
## AppStream metadata of Linux (linux/app/). No board shows them: the system draws them.
## tools/language-declarations writes them into the packages (docs/ui/text.md, "The
## declarations to the systems").

# The name of the app in the launcher, the Dock, the menu bar, and the software centre.
package-name = { -brand-name }
# The kind of app, after its name in the launcher of Linux ("Readwyn – Ebook library").
package-generic-name = 电子书书库
# The line under the name in the launcher of Linux and in the software centre.
package-summary = 你的电子书书库、阅读器和 Kobo 助手
# The description of the app in the software centre of Linux.
package-description = { -brand-name } 将你的图书、高亮和 Kobo 集中在一处。它可以阅读 EPUB、MOBI、AZW3、PDF 和漫画，一次性导入 calibre 书库，与 Kobo 同步，并与你的其他设备共享你的书库。
# The words that find the app in the search of the launcher of Linux. Each word ends with
# ";". Write the words that a person of the language types, and keep the ";".
package-keywords = 电子书;阅读器;书库;图书;ebook;epub;kobo;calibre;
# macOS shows this text when the app first looks for the libraries of the other Macs on
# the network, with the buttons of the system to allow it or not.
package-local-network = { -brand-name } 会读取你在此网络上的其他 Mac 中的书库。
