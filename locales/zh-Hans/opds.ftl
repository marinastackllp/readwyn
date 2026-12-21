## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = 你的网络上的任何设备都可以连接到书目，而且阅读器应用会以明文发送密码。请只在你信任的网络上共享。
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = 你的 { $network } 上的任何设备都可以连接到书目，而且阅读器应用会以明文发送密码。请只在你信任的网络上共享。
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = { $address } 所在网络上的任何设备都可以连接到书目，而且阅读器应用会以明文发送密码。请只在你信任的网络上共享。
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] 只有这台 Mac 上的应用可以连接到书目。要从手机或电子阅读器连接，请在“网络”中选择一个网络。
   *[other] 只有这台电脑上的应用可以连接到书目。要从手机或电子阅读器连接，请在“网络”中选择一个网络。
}
