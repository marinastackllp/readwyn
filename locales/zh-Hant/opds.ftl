## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = 你的網路上的任何裝置都能連線到書目，而且閱讀器應用程式會以明文傳送密碼。請只在你信任的網路上分享。
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = 你的 { $network } 上的任何裝置都能連線到書目，而且閱讀器應用程式會以明文傳送密碼。請只在你信任的網路上分享。
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = { $address } 所在網路上的任何裝置都能連線到書目，而且閱讀器應用程式會以明文傳送密碼。請只在你信任的網路上分享。
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] 只有這台 Mac 上的應用程式可以連線到書目。若要從手機或電子書閱讀器連線，請在「網路」中選擇一個網路。
   *[other] 只有這台電腦上的應用程式可以連線到書目。若要從手機或電子書閱讀器連線，請在「網路」中選擇一個網路。
}
