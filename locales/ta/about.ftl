## About Readwyn: crates/ryn-ui/src/about.rs, and the boards About.dc.html and
## LinuxAbout.dc.html of design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# in the Window menu and to a screen reader.
about-window-title = { -brand-name } பற்றி
# The name under the icon.
about-name = { -brand-name }
# The line under the name.
about-tagline = { $system ->
    [mac] Mac-க்கான உங்கள் மின்னூல் நூலகம், ரீடர் மற்றும் Kobo துணை.
    [windows] Windows-க்கான உங்கள் மின்னூல் நூலகம், ரீடர் மற்றும் Kobo துணை.
   *[other] Linux-க்கான உங்கள் மின்னூல் நூலகம், ரீடர் மற்றும் Kobo துணை.
}
# The version of the app: "Version 1.0".
about-version = பதிப்பு { $version }
# The version with the year and the month of the build: "Version 1.0 (2026.10)".
about-version-with-build = பதிப்பு { $version } ({ $month })
# The button that opens the website.
about-home = readwyn.com
# The button that opens the acknowledgements on the website.
about-acknowledgements = நன்றியுரை
# The fonts that a reader of the app can see: the UI, the books, the tiles of the Text
# panel, and the scripts that the faces of the UI do not have (Noto). Manrope is not one:
# the wordmark is outlines.
about-credit = Geist, Literata, Atkinson Hyperlegible Next, Lexend, Noto ஆகிய எழுத்துருக்களில், SIL Open Font License-இன் கீழ் அமைக்கப்பட்டது.
# The name in the standard about panel of macOS (crates/ryn-ui/src/app_icon.rs).
about-panel-name = { -brand-name }
