## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Riavvia il Kindle per vedere le raccolte
kindle-restart-steps = Dopo aver applicato le modifiche, espelli il Kindle e staccalo. Sul Kindle, premi Home, poi Menu, scegli Impostazioni, premi di nuovo Menu e scegli Riavvia. Il pulsante di accensione non carica le raccolte. Prima { -brand-name } esegue il backup del vecchio file delle raccolte.
# The toast after a sync that wrote collections.
kindle-restart-toast = Riavvia il Kindle per vedere le raccolte.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Una raccolta del file del Kindle ha una struttura che { -brand-name } non modifica.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Il file delle raccolte del Kindle ha una struttura che { -brand-name } non modifica.
kindle-collections-classic-only = Solo il firmware del Kindle dalla versione 1 alla 4 conserva le raccolte in un file.
kindle-collections-unreadable = Impossibile leggere il file delle raccolte del Kindle: non è un file normale o è troppo grande. { -brand-name } lascia le raccolte come sono.
kindle-collections-book-missing = { $path }: il file del libro non è sul Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = La rilettura non ha mostrato le raccolte, quindi il vecchio file è stato ripristinato. Sincronizza di nuovo.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Un Kindle indica il suo modello solo nel numero di serie, che { -brand-name } non legge.
kindle-lacks-firmware = Questo Kindle non scrive la versione del firmware nel suo spazio di archiviazione.
kindle-lacks-status = Un Kindle non conserva lo stato di lettura nei file che { -brand-name } può raggiungere tramite USB.
kindle-lacks-rating = Un Kindle non conserva valutazioni nel suo spazio di archiviazione.
kindle-lacks-time = Un Kindle non conserva il tempo di lettura nel suo spazio di archiviazione.
kindle-lacks-colours = Le evidenziazioni del Kindle non hanno un colore che { -brand-name } possa leggere. Arrivano in giallo; un colore impostato in { -brand-name } resta.
kindle-lacks-modern-colours = Un Kindle conserva il colore di un’evidenziazione dalla versione 5.18.1 del software in poi. Le evidenziazioni gialle, rosa, blu e verdi arrivano con il loro colore. Le altre evidenziazioni arrivano in giallo, un colore impostato in { -brand-name } resta e nessun colore viene inviato al Kindle.
kindle-lacks-classic-highlights = Il file delle annotazioni del firmware del Kindle dalla versione 1 alla 4 non ha una descrizione pubblica di come aggiungere una voce, e un file danneggiato perde le note del Kindle stesso.
kindle-lacks-classic-words = Il firmware del Kindle dalla versione 1 alla 4 non ha il Costruttore di vocabolario.
kindle-lacks-unknown = Questo Kindle non ha ancora aperto nessun libro, quindi { -brand-name } non può sapere quali file conserva.
kindle-lacks-modern-highlights = Le posizioni del firmware 5 del Kindle nei libri MOBI non hanno una descrizione pubblica, e il Kindle invia le sue annotazioni ad Amazon.
kindle-lacks-modern-words = Il Costruttore di vocabolario del Kindle non ha una descrizione pubblica di come aggiungere una parola.
kindle-lacks-modern-collections = Il firmware del Kindle dalla versione 5 in poi conserva le raccolte in un proprio database, che la modalità USB non mostra.
kindle-lacks-modern-progress = La posizione di ultima lettura del firmware 5 del Kindle in un libro MOBI non ha una descrizione pubblica.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Questo Kindle nasconde la sua cartella di sistema tramite USB (MTP), e la versione del firmware si trova in quella cartella.
kindle-mtp-lacks-words = Questo Kindle nasconde la sua cartella di sistema tramite USB (MTP), e il Costruttore di vocabolario si trova in quella cartella.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Il file del libro non è sul Kindle. Invia di nuovo il libro.
kindle-no-position = Il Kindle non conserva nessuna posizione per un libro in questo formato.
kindle-not-opened = Il Kindle non ha ancora aperto questo libro. Aprilo una volta sul Kindle.
kindle-file-unreadable = Impossibile leggere il file del Kindle per questo libro. { -brand-name } lo lascia com’è.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Il file del Kindle per questo libro ha una struttura che { -brand-name } non modifica.
kindle-position-unreadable = { $path }: impossibile leggere il file del Kindle per questo libro
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: la rilettura non mostra la posizione; il vecchio file è stato ripristinato
