## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Restart the Kindle to see the collections
kindle-restart-steps = After you apply, eject the Kindle and unplug it. On the Kindle, press Home, then Menu, choose Settings, press Menu again, and choose Restart. The power button does not load them. { -brand-name } backs up the old collections file first.
# The toast after a sync that wrote collections.
kindle-restart-toast = Restart the Kindle to see the collections.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = A collection of the Kindle's file has a form that { -brand-name } does not change.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = The Kindle's collections file has a form that { -brand-name } does not change.
kindle-collections-classic-only = Only Kindle firmware 1 to 4 keeps its collections in a file.
kindle-collections-unreadable = The Kindle's collections file cannot be read: it is not a regular file, or it is too large. { -brand-name } leaves the collections as they are.
kindle-collections-book-missing = { $path }: the book file is not on the Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = The collections did not read back, so the old file is back. Sync again.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = A Kindle names its model only in its serial number, which { -brand-name } does not read.
kindle-lacks-firmware = This Kindle does not write its firmware version to its storage.
kindle-lacks-status = A Kindle keeps no reading status in the files that { -brand-name } can reach over USB.
kindle-lacks-rating = A Kindle keeps no rating on its storage.
kindle-lacks-time = A Kindle keeps no time read on its storage.
kindle-lacks-colours = Kindle highlights have no colour that { -brand-name } can read. They come in as yellow, and a colour set in { -brand-name } stays.
kindle-lacks-modern-colours = A Kindle keeps the colour of a highlight from software 5.18.1 on. Yellow, pink, blue, and green highlights come in with their colour. Other highlights come in as yellow, a colour set in { -brand-name } stays, and no colour goes to the Kindle.
kindle-lacks-classic-highlights = The annotation file of Kindle firmware 1 to 4 has no public description of how to add a record, and a damaged file loses the Kindle's own notes.
kindle-lacks-classic-words = Kindle firmware 1 to 4 has no Vocabulary Builder.
kindle-lacks-early-words = Kindle firmware before 5.4.2 has no Vocabulary Builder.
kindle-lacks-unknown = This Kindle has not opened a book yet, so { -brand-name } cannot tell which files it keeps.
kindle-lacks-modern-highlights = The positions of Kindle firmware 5 in MOBI books have no public description, and the Kindle sends its own annotations to Amazon.
kindle-lacks-modern-words = The Vocabulary Builder of the Kindle has no public description of how to add a word.
kindle-lacks-modern-collections = Kindle firmware 5 and later keeps collections in its own database, which USB mode does not show.
kindle-lacks-modern-progress = The last-read position of Kindle firmware 5 in a MOBI book has no public description.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = This Kindle hides its system folder over USB (MTP), and the firmware version is in that folder.
kindle-mtp-lacks-words = This Kindle hides its system folder over USB (MTP), and the Vocabulary Builder is in that folder.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = The book file is not on the Kindle. Send the book again.
kindle-no-position = The Kindle keeps no position for a book in this format.
kindle-not-opened = The Kindle has not opened this book yet. Open it once on the Kindle.
kindle-file-unreadable = The Kindle's file of this book cannot be read. { -brand-name } leaves it as it is.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = The Kindle's file of this book has a form that { -brand-name } does not change.
kindle-position-unreadable = { $path }: the Kindle's file of this book cannot be read
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: the position does not read back; the old file is back
