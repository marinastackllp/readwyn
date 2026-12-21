## About Readwyn: crates/ryn-ui/src/about.rs, and the boards About.dc.html and
## LinuxAbout.dc.html of design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# in the Window menu and to a screen reader.
about-window-title = Über { -brand-name }
# The name under the icon.
about-name = { -brand-name }
# The line under the name.
about-tagline = { $system ->
    [mac] Deine E-⁠Book-Bibliothek, deine Lese-App und dein Kobo-Begleiter für den Mac.
    [windows] Deine E-⁠Book-Bibliothek, deine Lese-App und dein Kobo-Begleiter für Windows.
   *[other] Deine E-⁠Book-Bibliothek, deine Lese-App und dein Kobo-Begleiter für Linux.
}
# The version of the app: "Version 1.0".
about-version = Version { $version }
# The version with the year and the month of the build: "Version 1.0 (2026.10)".
about-version-with-build = Version { $version } ({ $month })
# The button that opens the website.
about-home = readwyn.com
# The button that opens the acknowledgements on the website.
about-acknowledgements = Danksagungen
# The fonts that a reader of the app can see: the UI, the books, the tiles of the Text
# panel, and the scripts that the faces of the UI do not have (Noto). Manrope is not one:
# the wordmark is outlines.
about-credit = Gesetzt in Geist, Literata, Atkinson Hyperlegible Next, Lexend und Noto, lizenziert unter der SIL Open Font License.
# The name in the standard about panel of macOS (crates/ryn-ui/src/app_icon.rs).
about-panel-name = { -brand-name }
