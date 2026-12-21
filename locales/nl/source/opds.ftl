## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Anything on your networks can reach the catalogue, and the reader apps send their password in clear. Share only on a network you trust.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Anything on your { $network } can reach the catalogue, and the reader apps send their password in clear. Share only on a network you trust.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Anything on the network of { $address } can reach the catalogue, and the reader apps send their password in clear. Share only on a network you trust.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Only apps on this Mac can reach the catalogue. To reach it from a phone or an e-reader, choose a network in “Network”.
   *[other] Only apps on this computer can reach the catalogue. To reach it from a phone or an e-reader, choose a network in “Network”.
}
