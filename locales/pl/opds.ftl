## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Każde urządzenie w Twoich sieciach może połączyć się z katalogiem, a aplikacje do czytania wysyłają swoje hasło jawnym tekstem. Udostępniaj tylko w zaufanej sieci.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Każde urządzenie w Twojej sieci { $network } może połączyć się z katalogiem, a aplikacje do czytania wysyłają swoje hasło jawnym tekstem. Udostępniaj tylko w zaufanej sieci.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Każde urządzenie w sieci adresu { $address } może połączyć się z katalogiem, a aplikacje do czytania wysyłają swoje hasło jawnym tekstem. Udostępniaj tylko w zaufanej sieci.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Tylko aplikacje na tym Macu mogą połączyć się z katalogiem. Aby połączyć się z nim z telefonu lub czytnika, wybierz sieć w polu „Sieć”.
   *[other] Tylko aplikacje na tym komputerze mogą połączyć się z katalogiem. Aby połączyć się z nim z telefonu lub czytnika, wybierz sieć w polu „Sieć”.
}
