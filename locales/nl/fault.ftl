## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = De schijf is vol. Maak ruimte vrij op de schijf en probeer het opnieuw.
fault-disk-error = De schijf kon een bestand niet lezen of schrijven. Controleer de schijf en probeer het opnieuw.
fault-no-access = { -brand-name } heeft geen toestemming om een bestand of map te wijzigen die het nodig heeft. Geef { -brand-name } toegang en probeer het opnieuw.
fault-read-only = De schijf is alleen-lezen, dus { -brand-name } kan er niets op bewaren. Maak de schijf beschrijfbaar en probeer het opnieuw.
fault-folder-gone = Een map die { -brand-name } nodig heeft, is verdwenen. Sluit de schijf van de map opnieuw aan of zet de map terug, en probeer het opnieuw.
fault-file-gone = Een bestand dat { -brand-name } nodig heeft, is verdwenen. Zet het bestand terug en probeer het opnieuw.
fault-file-in-use = Een ander programma gebruikt een bestand dat { -brand-name } nodig heeft. Sluit dat programma en probeer het opnieuw.
fault-low-memory = Er is niet genoeg geheugen. Stop andere apps en probeer het opnieuw.

### The network.

fault-network-lost = De verbinding is verbroken. Probeer het opnieuw als de verbinding werkt.
fault-network-slow = De verbinding is te traag. Probeer het later opnieuw.
fault-network-offline = { $system ->
    [mac] Deze Mac is niet verbonden met het internet. Maak verbinding met het internet en probeer het opnieuw.
   *[other] Deze computer is niet verbonden met het internet. Maak verbinding met het internet en probeer het opnieuw.
}
fault-network-portal = Het netwerk vraagt om in te loggen. Log in bij het netwerk in een browser en probeer het opnieuw.

### An e-reader.

fault-device-gone = De verbinding met de e-⁠reader is verbroken. Sluit hem opnieuw aan en probeer het opnieuw.
fault-device-read-only = De e-⁠reader is alleen-lezen, dus { -brand-name } kan er niets op bewaren. Maak de e-⁠reader beschrijfbaar en probeer het opnieuw.
