## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Jedes Gerät in deinen Netzwerken kann den Katalog erreichen, und die Lese-Apps senden ihr Passwort unverschlüsselt. Teile ihn nur in einem Netzwerk, dem du vertraust.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Jedes Gerät in deinem Netzwerk ({ $network }) kann den Katalog erreichen, und die Lese-Apps senden ihr Passwort unverschlüsselt. Teile ihn nur in einem Netzwerk, dem du vertraust.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Jedes Gerät im Netzwerk von { $address } kann den Katalog erreichen, und die Lese-Apps senden ihr Passwort unverschlüsselt. Teile ihn nur in einem Netzwerk, dem du vertraust.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Nur Apps auf diesem Mac können den Katalog erreichen. Um ihn von einem Smartphone oder einem E-⁠Reader aus zu erreichen, wähle unter „Netzwerk“ ein Netzwerk.
   *[other] Nur Apps auf diesem Computer können den Katalog erreichen. Um ihn von einem Smartphone oder einem E-⁠Reader aus zu erreichen, wähle unter „Netzwerk“ ein Netzwerk.
}
