## About Readwyn: crates/ryn-ui/src/about.rs, and the boards About.dc.html and
## LinuxAbout.dc.html of design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# in the Window menu and to a screen reader.
about-window-title = 关于 { -brand-name }
# The name under the icon.
about-name = { -brand-name }
# The line under the name.
about-tagline = { $system ->
    [mac] 适用于 Mac 的电子书书库、阅读器和 Kobo 助手。
    [windows] 适用于 Windows 的电子书书库、阅读器和 Kobo 助手。
   *[other] 适用于 Linux 的电子书书库、阅读器和 Kobo 助手。
}
# The version of the app: "Version 1.0".
about-version = 版本 { $version }
# The version with the year and the month of the build: "Version 1.0 (2026.10)".
about-version-with-build = 版本 { $version }（{ $month }）
# The button that opens the website.
about-home = readwyn.com
# The button that opens the acknowledgements on the website.
about-acknowledgements = 致谢
# The fonts that a reader of the app can see: the UI, the books, the tiles of the Text
# panel, and the scripts that the faces of the UI do not have (Noto). Manrope is not one:
# the wordmark is outlines.
about-credit = 使用 Geist、Literata、Atkinson Hyperlegible Next、Lexend 和 Noto 字体排版，许可协议为 SIL Open Font License。
# The name in the standard about panel of macOS (crates/ryn-ui/src/app_icon.rs).
about-panel-name = { -brand-name }
