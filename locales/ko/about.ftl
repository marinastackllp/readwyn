## About Readwyn: crates/ryn-ui/src/about.rs, and the boards About.dc.html and
## LinuxAbout.dc.html of design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# in the Window menu and to a screen reader.
about-window-title = { -brand-name }에 관하여
# The name under the icon.
about-name = { -brand-name }
# The line under the name.
about-tagline = { $system ->
    [mac] Mac용 전자책 서재, 리더 및 Kobo 동반 앱.
    [windows] Windows용 전자책 서재, 리더 및 Kobo 동반 앱.
   *[other] Linux용 전자책 서재, 리더 및 Kobo 동반 앱.
}
# The version of the app: "Version 1.0".
about-version = 버전 { $version }
# The version with the year and the month of the build: "Version 1.0 (2026.10)".
about-version-with-build = 버전 { $version }({ $month })
# The button that opens the website.
about-home = readwyn.com
# The button that opens the acknowledgements on the website.
about-acknowledgements = 감사의 말
# The fonts that a reader of the app can see: the UI, the books, the tiles of the Text
# panel, and the scripts that the faces of the UI do not have (Noto). Manrope is not one:
# the wordmark is outlines.
about-credit = SIL Open Font License에 따른 Geist, Literata, Atkinson Hyperlegible Next, Lexend 및 Noto 서체로 조판했습니다.
# The name in the standard about panel of macOS (crates/ryn-ui/src/app_icon.rs).
about-panel-name = { -brand-name }
