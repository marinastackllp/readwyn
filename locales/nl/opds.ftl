## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Alles op je netwerken kan de catalogus bereiken, en de leesapps sturen hun wachtwoord onversleuteld. Deel alleen op een netwerk dat je vertrouwt.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Alles op je { $network } kan de catalogus bereiken, en de leesapps sturen hun wachtwoord onversleuteld. Deel alleen op een netwerk dat je vertrouwt.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Alles op het netwerk van { $address } kan de catalogus bereiken, en de leesapps sturen hun wachtwoord onversleuteld. Deel alleen op een netwerk dat je vertrouwt.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Alleen apps op deze Mac kunnen de catalogus bereiken. Kies een netwerk bij ‘Netwerk’ om de catalogus vanaf een telefoon of een e-⁠reader te bereiken.
   *[other] Alleen apps op deze computer kunnen de catalogus bereiken. Kies een netwerk bij ‘Netwerk’ om de catalogus vanaf een telefoon of een e-⁠reader te bereiken.
}
