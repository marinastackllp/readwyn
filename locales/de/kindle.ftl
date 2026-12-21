## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Kindle neu starten, um die Sammlungen zu sehen
kindle-restart-steps = Wirf den Kindle aus und ziehe ihn ab, nachdem du die Änderungen angewendet hast. Drücke auf dem Kindle „Startseite“, dann „Menü“, wähle „Einstellungen“, drücke erneut „Menü“ und wähle „Neu starten“. Über die Ein-/Aus-Taste werden sie nicht geladen. { -brand-name } sichert zuerst die alte Sammlungsdatei.
# The toast after a sync that wrote collections.
kindle-restart-toast = Starte den Kindle neu, um die Sammlungen zu sehen.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Eine Sammlung in der Datei des Kindle hat einen Aufbau, den { -brand-name } nicht ändert.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Die Sammlungsdatei des Kindle hat einen Aufbau, den { -brand-name } nicht ändert.
kindle-collections-classic-only = Nur die Kindle-Firmware 1 bis 4 speichert ihre Sammlungen in einer Datei.
kindle-collections-unreadable = Die Sammlungsdatei des Kindle kann nicht gelesen werden: Sie ist keine reguläre Datei, oder sie ist zu groß. { -brand-name } lässt die Sammlungen unverändert.
kindle-collections-book-missing = { $path }: Die Buchdatei ist nicht auf dem Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = Die Sammlungen ließen sich nicht zurücklesen, daher ist die alte Datei wiederhergestellt. Synchronisiere erneut.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Ein Kindle nennt sein Modell nur in seiner Seriennummer, die { -brand-name } nicht liest.
kindle-lacks-firmware = Dieser Kindle schreibt seine Firmwareversion nicht in seinen Speicher.
kindle-lacks-status = Ein Kindle legt keinen Lesestatus in den Dateien ab, die { -brand-name } über USB erreichen kann.
kindle-lacks-rating = Ein Kindle legt keine Bewertung in seinem Speicher ab.
kindle-lacks-time = Ein Kindle legt keine Lesezeit in seinem Speicher ab.
kindle-lacks-colours = Kindle-Markierungen haben keine Farbe, die { -brand-name } lesen kann. Sie werden gelb übernommen, und eine in { -brand-name } festgelegte Farbe bleibt erhalten.
kindle-lacks-modern-colours = Ein Kindle speichert die Farbe einer Markierung ab Software 5.18.1. Gelbe, rosa, blaue und grüne Markierungen werden mit ihrer Farbe übernommen. Andere Markierungen werden gelb übernommen, eine in { -brand-name } festgelegte Farbe bleibt erhalten, und keine Farbe wird an den Kindle übertragen.
kindle-lacks-classic-highlights = Für die Anmerkungsdatei der Kindle-Firmware 1 bis 4 gibt es keine öffentliche Beschreibung, wie man einen Eintrag hinzufügt, und bei einer beschädigten Datei gehen die eigenen Notizen des Kindle verloren.
kindle-lacks-classic-words = Die Kindle-Firmware 1 bis 4 hat keinen Vokabeltrainer.
kindle-lacks-unknown = Dieser Kindle hat noch kein Buch geöffnet, daher kann { -brand-name } nicht erkennen, welche Dateien er speichert.
kindle-lacks-modern-highlights = Für die Positionsangaben der Kindle-Firmware 5 in MOBI-Büchern gibt es keine öffentliche Beschreibung, und der Kindle sendet seine eigenen Anmerkungen an Amazon.
kindle-lacks-modern-words = Für den Vokabeltrainer des Kindle gibt es keine öffentliche Beschreibung, wie man ein Wort hinzufügt.
kindle-lacks-modern-collections = Ab Kindle-Firmware 5 werden Sammlungen in einer eigenen Datenbank des Kindle gespeichert, die der USB-Modus nicht zeigt.
kindle-lacks-modern-progress = Für die zuletzt gelesene Stelle der Kindle-Firmware 5 in einem MOBI-Buch gibt es keine öffentliche Beschreibung.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Dieser Kindle verbirgt seinen Systemordner über USB (MTP), und die Firmwareversion steht in diesem Ordner.
kindle-mtp-lacks-words = Dieser Kindle verbirgt seinen Systemordner über USB (MTP), und der Vokabeltrainer liegt in diesem Ordner.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Die Buchdatei ist nicht auf dem Kindle. Sende das Buch erneut.
kindle-no-position = Der Kindle speichert für ein Buch in diesem Format keine Lesestelle.
kindle-not-opened = Der Kindle hat dieses Buch noch nicht geöffnet. Öffne es einmal auf dem Kindle.
kindle-file-unreadable = Die Datei des Kindle zu diesem Buch kann nicht gelesen werden. { -brand-name } lässt sie unverändert.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Die Datei des Kindle zu diesem Buch hat einen Aufbau, den { -brand-name } nicht ändert.
kindle-position-unreadable = { $path }: Die Datei des Kindle zu diesem Buch kann nicht gelesen werden
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: Die Lesestelle lässt sich nicht zurücklesen; die alte Datei ist wiederhergestellt
