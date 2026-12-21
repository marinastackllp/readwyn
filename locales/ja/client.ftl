## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name }サーバーには{ -brand-name }.appが必要です。macOSはアプリバンドルからサーバーを起動します。
client-server-did-not-start = { -brand-name }サーバーが起動しませんでした。もう一度お試しください。
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name }から、このバージョンの{ -brand-name }では読み取れない応答が届きました。両方のデバイスで{ -brand-name }をアップデートしてください。
client-server-did-not-stop = { -brand-name }サーバーが停止しませんでした。アクティビティモニタで終了してください。
client-server-switch-in-the-app = { -brand-name }サーバーのオンとオフは{ -brand-name }で切り替えてください：readwyn-cliはライブラリを保持していません。
client-choose-this-mac-for-server = { $system ->
    [mac] { -brand-name }サーバーをオンにするには、「ライブラリの表示元」で「このMac」を選択してください。
   *[other] { -brand-name }サーバーをオンにするには、「ライブラリの表示元」で「このコンピューター」を選択してください。
}
client-libraries-held = { $system ->
    [mac] 別のプロセスがこのMacのライブラリを使用しています。
   *[other] 別のプロセスがこのコンピューターのライブラリを使用しています。
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] 相手のMacのアドレスを入力してください。
   *[other] 相手のコンピューターのアドレスを入力してください。
}
client-cant-reach = { $name }に接続できません。{ $name }の電源が入っていることを確認してから、もう一度お試しください。
client-cant-reach-address = { $address }に接続できません。両方のデバイスが同じネットワーク上にあり、そのデバイスで{ -brand-name }サーバーがオンになっていることを確認してください。
client-not-readwyn = { $address }のデバイスは、{ -brand-name }サーバーとして応答しませんでした。アドレスを確認してから、もう一度お試しください。
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }：このソケットは別のユーザーのものです
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = 相手のデバイスが応答しなくなりました
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = 相手のデバイスへの送信を待っている変更が、新しいバージョンの{ -brand-name }で作成されています。その変更と以降の変更を送信するには、{ -brand-name }をアップデートしてください。
client-other-mac-unreachable = { $system ->
    [mac] 相手のMacに接続できません。電源が入っていることを確認してから、もう一度お試しください。
   *[other] 相手のコンピューターに接続できません。電源が入っていることを確認してから、もう一度お試しください。
}
client-connect-first = { $system ->
    [mac] 先に相手のMacに接続してください。
   *[other] 先に相手のコンピューターに接続してください。
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] この操作には、ライブラリのあるMacではなく、このMacが応答します。もう一度お試しください。
   *[other] この操作には、ライブラリのあるコンピューターではなく、このコンピューターが応答します。もう一度お試しください。
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] { $name }がこのMacを許可するのを待っています。
   *[other] { $name }がこのコンピューターを許可するのを待っています。
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] { $name }が見つかりました。先に相手がこのMacを認識する必要があります。
   *[other] { $name }が見つかりました。先に相手がこのコンピューターを認識する必要があります。
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name }は{ $access }を許可しませんでした。
client-did-not-allow-this-mac = { $system ->
    [mac] { $name }はこのMacを許可しませんでした。
   *[other] { $name }はこのコンピューターを許可しませんでした。
}
client-removed-this-mac = { $system ->
    [mac] { $name }はこのMacを取り除きました。もう一度ペアリングしてください。
   *[other] { $name }はこのコンピューターを取り除きました。もう一度ペアリングしてください。
}
client-not-the-paired = { $system ->
    [mac] これは、このMacがペアリングした{ $name }ではありません。
   *[other] これは、このコンピューターがペアリングした{ $name }ではありません。
}
client-not-the-asked = { $system ->
    [mac] これは、このMacがペアリングを求めた{ $name }ではありません。アドレスを確認してから、もう一度ペアリングしてください。
   *[other] これは、このコンピューターがペアリングを求めた{ $name }ではありません。アドレスを確認してから、もう一度ペアリングしてください。
}
client-code-not-right = コードが正しくありません。{ $name }で確認してください。
client-mac-paired = Macはペアリング済みです。
client-forget-only-another-key = { $system ->
    [mac] このMacでは、別のキーを提示したデバイスの登録しか解除できません。
   *[other] このコンピューターでは、別のキーを提示したデバイスの登録しか解除できません。
}
client-no-access-request-here = { $system ->
    [mac] このMacのライブラリには、アクセスのリクエストは不要です：このMacにはすべてのアクセスレベルがあります。
   *[other] このコンピューターのライブラリには、アクセスのリクエストは不要です：このコンピューターにはすべてのアクセスレベルがあります。
}
client-guest-needs-read = { $system ->
    [mac] このMacの{ $name }でのアクセスレベルはゲストです。この操作には閲覧のアクセスレベルが必要です。
   *[other] このコンピューターの{ $name }でのアクセスレベルはゲストです。この操作には閲覧のアクセスレベルが必要です。
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] このMacの本は常に利用可能です。
   *[other] このコンピューターの本は常に利用可能です。
}
client-not-offline = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。
client-book-not-open = 本が開かれていません。もう一度本を開いてください。
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] 相手のMacに接続できない間は、削除したハイライトを元に戻せません。接続できるようになってから、もう一度お試しください。
   *[other] 相手のコンピューターに接続できない間は、削除したハイライトを元に戻せません。接続できるようになってから、もう一度お試しください。
}
client-choose-calibre-folder = calibreライブラリのフォルダーを選択してください。
# The folder of an import from calibre has no file.
client-folder-empty = { $folder }は空です
client-no-device = デバイスが接続されていません。
client-preview-out-of-date = このプレビューは古くなっています。同期をもう一度開いてください。
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = デバイスのコピーがアップロードされませんでした。
client-device-changed = 同期中にデバイスが変更されました。同期をもう一度開いてください。
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = デバイス上のファイルまたはフォルダーが、別の場所へのリンクです。{ -brand-name }はリンクを経由して書き込みません。リンクを取り除いてから、もう一度お試しください。
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] 相手のMacには、電子書籍リーダーのコピーがもうありません。もう一度お試しください。
   *[other] 相手のコンピューターには、電子書籍リーダーのコピーがもうありません。もう一度お試しください。
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = 相手のデバイスは、アクセスを許可するWebページを指定しませんでした。
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] デバイス上のこの本のファイル名は、相手のMac上のコピーには長すぎるため、{ -brand-name }はファイルをそのままにします。本全体を同期するには、ライブラリのMacにデバイスを接続してください。
   *[other] デバイス上のこの本のファイル名は、相手のコンピューター上のコピーには長すぎるため、{ -brand-name }はファイルをそのままにします。本全体を同期するには、ライブラリのコンピューターにデバイスを接続してください。
}
