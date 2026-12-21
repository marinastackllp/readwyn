## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = விருந்தினர்
server-level-read = படித்தல்
server-level-admin = நிர்வாகி
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = புத்தகங்களைப் படிக்கலாம். எதுவும் சேமிக்கப்படாது; ஒவ்வொரு புத்தகமும் தனிப்பட்ட முறையில் திறக்கும்.
server-level-read-summary = மேலும், முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகள், என் சொற்கள் ஆகியவற்றை வைத்திருக்கலாம், புத்தகங்களை ஆஃப்லைனில் வைத்திருக்கலாம், ஒரு Kobo-ஐ ஒத்திசைக்கலாம்.
server-level-admin-summary = அனைத்தும், புத்தகங்களைச் சேர்த்தல், அகற்றுதல், விவரங்கள், நூலகங்கள், இந்த அமைப்புகள் ஆகியவற்றைத் திருத்துதல் உட்பட.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = புத்தகங்களைப் படிக்கலாம், மேலும் முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகள், என் சொற்கள் ஆகியவற்றை வைத்திருக்கலாம், புத்தகங்களை ஆஃப்லைனில் வைத்திருக்கலாம், ஒரு Kobo-ஐ ஒத்திசைக்கலாம்.
# The warning under the level Admin in the level menu.
server-level-admin-caution = உங்களுக்குச் சொந்தமான சாதனத்துக்கு மட்டும். இதனால் எல்லாச் சாதனங்களுக்குமான புத்தகங்களையும் நூலகங்களையும் நீக்க முடியும்.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level } அணுகல்
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = { $access } கேள்…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = { $name }-இடம் { $access } கேள்…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = ஒவ்வொரு புத்தகத்தையும் தனிப்பட்ட முறையில் படிக்கலாம். எதுவும் சேமிக்கப்படாது.
server-your-access-read = படிக்கலாம், படித்த இடத்தை நினைவில் வைக்கலாம், ஹைலைட் செய்யலாம், புத்தகங்களை ஆஃப்லைனில் வைத்திருக்கலாம், ஒரு Kobo-ஐ ஒத்திசைக்கலாம்.
server-your-access-admin = அனைத்தும், புத்தகங்களைச் சேர்த்தல், அகற்றுதல், விவரங்கள், நூலகங்கள், சர்வரின் அமைப்புகள் ஆகியவற்றைத் திருத்துதல் உட்பட.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = இந்தச் சர்வரின் சேமித்த விசையை { -brand-name }-ஆல் படிக்க முடியவில்லை, எனவே பிற சாதனங்களால் இணைய முடியாது. { -brand-name }-இன் புதிய பதிப்பு அதைச் சேமித்திருக்கலாம், அல்லது விசை சேதமடைந்திருக்கலாம். { -brand-name } விசையை அப்படியே வைத்திருக்கும்.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = இந்தச் சர்வரின் சேமித்த விசையை { -brand-name }-ஆல் இப்போது படிக்க முடிகிறது, எனவே அது புதிய விசையை உருவாக்காது.
server-devices-connected = { $count ->
    [0] எந்தச் சாதனமும் இணைக்கப்படவில்லை
    [one] 1 சாதனம் இணைக்கப்பட்டுள்ளது
   *[other] { $count } சாதனங்கள் இணைக்கப்பட்டுள்ளன
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] 1 இணைக்கக் கோருகிறது
   *[other] { $count } இணைக்கக் கோருகின்றன
}
server-access-requests = { $count ->
    [one] 1 கூடுதல் அணுகலைக் கோருகிறது
   *[other] { $count } கூடுதல் அணுகலைக் கோருகின்றன
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] 1 சாதனம் இணைக்கக் கோருகிறது
   *[other] { $count } சாதனங்கள் இணைக்கக் கோருகின்றன
}
server-access-requests-spoken = { $count ->
    [one] 1 சாதனம் கூடுதல் அணுகலைக் கோருகிறது
   *[other] { $count } சாதனங்கள் கூடுதல் அணுகலைக் கோருகின்றன
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] இந்த Mac மட்டும்
   *[other] இந்தக் கணினி மட்டும்
}
server-listen-all = அனைத்து நெட்வொர்க்குகள்
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] உங்கள் நெட்வொர்க்குகளில் உள்ள எதுவும் இந்த Mac-ஐத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
   *[other] உங்கள் நெட்வொர்க்குகளில் உள்ள எதுவும் இந்தக் கணினியைத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
}
server-listen-warning-network = { $system ->
    [mac] உங்கள் { $network }-இல் உள்ள எதுவும் இந்த Mac-ஐத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
   *[other] உங்கள் { $network }-இல் உள்ள எதுவும் இந்தக் கணினியைத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
}
server-listen-warning-address = { $system ->
    [mac] { $address }-இன் நெட்வொர்க்கில் உள்ள எதுவும் இந்த Mac-ஐத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
   *[other] { $address }-இன் நெட்வொர்க்கில் உள்ள எதுவும் இந்தக் கணினியைத் தொடர்புகொள்ள முடியும். ஜோடிசேர்க்கப்பட்ட சாதனங்கள் மட்டுமே நூலகங்களைத் திறக்க முடியும்.
}

### Pairing.

server-too-many-wrong-codes = தவறான குறியீடுகள் மிக அதிகம். புதிய குறியீட்டை உருவாக்கவும்.
# The check of a pairing number before Allow.
server-same-number = { $name } அதே எண்ணைக் காட்டினால் மட்டும் அனுமதிக்கவும்.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } இணைப்பை மூடியது, அதற்கு எதையும் அனுப்பவில்லை.
# The heading of the code entry.
server-pair-title-headless = { $name } தரும் குறியீட்டைத் தட்டச்சு செய்யவும்
server-pair-title = { $name } காட்டும் குறியீட்டைத் தட்டச்சு செய்யவும்
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = { $name }-இல் இதை இயக்கவும்:
server-pair-hint = { $name }-இல்: அமைப்புகள் › பிற சாதனங்கள் › சாதனத்தை ஜோடிசேர்…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] இந்த Mac-இல் எந்தப் புத்தகமும் வைக்கப்படவில்லை
       *[other] இந்தக் கணினியில் எந்தப் புத்தகமும் வைக்கப்படவில்லை
    }
    [one] { $system ->
        [mac] இந்த Mac-இல் வைத்திருக்கும் 1 புத்தகம் · { $size }
       *[other] இந்தக் கணினியில் வைத்திருக்கும் 1 புத்தகம் · { $size }
    }
   *[other] { $system ->
        [mac] இந்த Mac-இல் வைத்திருக்கும் { $count } புத்தகங்கள் · { $size }
       *[other] இந்தக் கணினியில் வைத்திருக்கும் { $count } புத்தகங்கள் · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
    [one] 1 புத்தகத்தின் முன்னேற்றம்
   *[other] { $count } புத்தகங்களின் முன்னேற்றம்
}
server-pending-highlights = { $count ->
    [one] 1 ஹைலைட்
   *[other] { $count } ஹைலைட்டுகள்
}
server-pending-bookmarks = { $count ->
    [one] 1 புக்மார்க்
   *[other] { $count } புக்மார்க்குகள்
}
server-pending-words = { $count ->
    [one] 1 சேமித்த சொல்
   *[other] { $count } சேமித்த சொற்கள்
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } மற்றும் { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $name } மீண்டும் கிடைத்ததும் { $list } அதற்கு அனுப்பப்படும்.
server-pending-many = { $name } மீண்டும் கிடைத்ததும் { $list } அதற்கு அனுப்பப்படும்.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $title }-இல் நீங்கள் ஆஃப்லைனில் செய்த மாற்றங்களை { $name } ஏற்கவில்லை. அந்தப் புத்தகம் { $name }-இல் உள்ளதைக் காட்டுகிறது.
    [one] { $title }-இலும் மேலும் 1 புத்தகத்திலும் நீங்கள் ஆஃப்லைனில் செய்த மாற்றங்களை { $name } ஏற்கவில்லை. அந்தப் புத்தகங்கள் { $name }-இல் உள்ளதைக் காட்டுகின்றன.
   *[other] { $title }-இலும் மேலும் { $more } புத்தகங்களிலும் நீங்கள் ஆஃப்லைனில் செய்த மாற்றங்களை { $name } ஏற்கவில்லை. அந்தப் புத்தகங்கள் { $name }-இல் உள்ளதைக் காட்டுகின்றன.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] 1 புத்தகத்தில் நீங்கள் ஆஃப்லைனில் செய்த மாற்றங்களை { $name } ஏற்கவில்லை. அந்தப் புத்தகம் { $name }-இல் உள்ளதைக் காட்டுகிறது.
   *[other] { $count } புத்தகங்களில் நீங்கள் ஆஃப்லைனில் செய்த மாற்றங்களை { $name } ஏற்கவில்லை. அந்தப் புத்தகங்கள் { $name }-இல் உள்ளதைக் காட்டுகின்றன.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
# The toast of a book that is not available offline.
server-not-offline = { $title } ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.
# The same toast for a book without a known title.
server-not-offline-untitled = இந்தப் புத்தகம் ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.
# The button of a request to the other Mac while the request waits.
server-waiting-for = { $name }-க்காகக் காத்திருக்கிறது…
# The error of Try Again.
server-cant-reach = { $name }-ஐத் தொடர்புகொள்ள முடியவில்லை. { $name } இயக்கத்தில் உள்ளதா எனச் சரிபார்த்துவிட்டு, மீண்டும் முயலவும்.
# The status while the app connects again.
server-connecting = இணைக்கிறது

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = ஈதர்நெட்
server-libraries-held = { $system ->
    [mac] வேறொரு செயல்முறை இந்த Mac-இன் நூலகங்களைப் பிடித்து வைத்துள்ளது.
   *[other] வேறொரு செயல்முறை இந்தக் கணினியின் நூலகங்களைப் பிடித்து வைத்துள்ளது.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name } சர்வரால் { $port } போர்ட்டைப் பயன்படுத்த முடியாது. அதைப் பயன்படுத்தும் நிரலை மூடவும், அல்லது வேறொரு போர்ட்டைத் தேர்வுசெய்யவும்.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = நூற்பட்டியலால் { $port } போர்ட்டைப் பயன்படுத்த முடியாது. அதைப் பயன்படுத்தும் நிரலை மூடவும், அல்லது வேறொரு போர்ட்டைத் தேர்வுசெய்யவும்.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = { -brand-name }-க்குத் தேவையான ஒரு கோப்புறை இந்தக் கணினியின் வேறொரு பயனருக்குத் திறந்துள்ளது. இந்தக் கணினியை மறுதொடக்கம் செய்யவும்.
server-turn-on-to-connect = பிற சாதனங்கள் இணைய, { -brand-name } சர்வரை இயக்கவும்.
server-not-the-command-host = இந்தச் செயல்முறை readwyn-cli-இன் கட்டளை ஹோஸ்ட் அல்ல. readwyn-cli-ஐ மீண்டும் தொடங்கிவிட்டு, மீண்டும் முயலவும்.
server-command-host-no-network = readwyn-cli-இன் கட்டளை ஹோஸ்ட் இப்போது நூலகங்களை வைத்திருக்கிறது: அது எந்த நெட்வொர்க் போர்ட்டையும் திறப்பதில்லை. { -brand-name } சர்வரை இயக்க, { -brand-name }-ஐத் திறக்கவும்.
server-port-range = போர்ட் 1 முதல் 65535 வரை இருக்க வேண்டும்.
server-not-an-ip = { $ip } ஒரு IP முகவரி அல்ல. 192.168.1.20 போன்ற ஒரு முகவரியை உள்ளிடவும்.
server-upload-interrupted = பதிவேற்றம் தடைபட்டது. அதை மீண்டும் தொடங்கவும்.
server-too-many-uploads = இந்த Mac-இல் { $count } பதிவேற்றங்கள் நடந்துகொண்டிருக்கின்றன. அவை சேர்க்கப்படும் வரை காத்திருந்து, பின்னர் மேலும் அனுப்பவும்.
server-answer-not-sent = { -brand-name } சர்வரால் அதன் பதிலை அனுப்ப முடியவில்லை. மீண்டும் முயலவும்.
server-almost-out-of-space = { $name }-இல் இடம் கிட்டத்தட்டத் தீர்ந்துவிட்டது.
server-removed-this-mac = { $name } இந்த Mac-ஐ அகற்றியது.
server-stopped-sharing = { $name } தன் நூலகங்களைப் பகிர்வதை நிறுத்தியது. { $name }-இல் { -brand-name } சர்வரை இயக்கிவிட்டு, மீண்டும் முயலவும்.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = { $name }-இல் உள்ள ஆப் மட்டுமே இதைச் செய்ய முடியும்.
server-app-has-every-level = இந்த Mac-இன் ஆப்புக்கு எல்லா உரிமைகளும் உள்ளன.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = { $name }-இல் இந்த Mac-க்கு { $level } உரிமை உள்ளது. இதற்கு { $needed } உரிமை தேவை. { $name }-இடம் { $needed } உரிமையைக் கேட்கவும்.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = { $name }-இல் இந்த Mac-க்கு { $level } உரிமை உள்ளது. இந்த உரிமையில் ஓர் அழைப்பு அதிகபட்சம் { $size } MiB அளவு இருக்கலாம். ஒரு நேரத்தில் குறைவாக அனுப்பவும்.
server-call-too-many-values = { $name }-க்கு இந்த அழைப்பில் மிக அதிகமான மதிப்புகள் உள்ளன. ஓர் அழைப்பில் அதிகபட்சம் { $count } மதிப்புகள் இருக்கலாம். ஒரு நேரத்தில் குறைவாக அனுப்பவும்.
server-other-version = இந்த Mac-இல் { -brand-name }-இன் வேறொரு பதிப்பு உள்ளது.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name }-இல் { -brand-name }-இன் பழைய பதிப்பு உள்ளது, அதனால் இதைச் செய்ய முடியாது. { $name }-இல் { -brand-name }-ஐப் புதுப்பிக்கவும்.
server-device-name-too-long = இந்தச் சாதனத்தின் பெயர் மிக நீளமானது. அதற்குச் சிறிய பெயரைக் கொடுக்கவும்.
server-device-id-not-valid = இந்தச் சாதனத்தின் ID செல்லாதது. இந்தச் சாதனத்தை மீண்டும் ஜோடிசேர்க்கவும்.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] வேறொரு macOS பயனரால் இந்த நூலகங்களைப் பயன்படுத்த முடியாது.
    [windows] வேறொரு Windows பயனரால் இந்த நூலகங்களைப் பயன்படுத்த முடியாது.
   *[other] இந்தக் கணினியின் வேறொரு பயனரால் இந்த நூலகங்களைப் பயன்படுத்த முடியாது.
}
server-must-pair-first = இந்த Mac முதலில் ஜோடிசேர்க்கப்பட வேண்டும்.
server-code-not-right-headless = குறியீடு சரியில்லை. { $name }-இல் ryn-server code-ஐ மீண்டும் இயக்கவும்.
server-code-not-right = குறியீடு சரியில்லை. அதை { $name }-இல் சரிபார்க்கவும்.
server-no-code-headless = { $name }-இடம் ஜோடிசேர்ப்புக் குறியீடு இல்லை. முதலில் அங்கே ryn-server code-ஐ இயக்கவும்.
server-no-code = { $name } ஜோடிசேர்ப்புக் குறியீட்டைக் காட்டவில்லை. முதலில் அங்கே சாதனத்தை ஜோடிசேர் என்பதைத் தேர்வுசெய்யவும்.
server-blocked-headless = இந்த Mac-இலிருந்து தவறான குறியீடுகள் மிக அதிகம். { $name }-இல் ryn-server code-ஐ மீண்டும் இயக்கவும்.
server-blocked = இந்த Mac-இலிருந்து தவறான குறியீடுகள் மிக அதிகம். { $name }-இல் புதிய குறியீட்டை உருவாக்கவும்.
server-key-did-not-match = இந்த Mac-இன் விசை குறியீட்டுடன் பொருந்தவில்லை. புதிய குறியீட்டை உருவாக்கிவிட்டு, மீண்டும் ஜோடிசேர்க்கவும்.
server-key-not-valid = இந்த Mac-இன் விசை செல்லாதது. இந்த Mac-ஐ மீண்டும் ஜோடிசேர்க்கவும்.
server-too-many-requests = { $name }-க்கு ஜோடிசேர்ப்புக் கோரிக்கைகள் மிக அதிகம். அதற்குப் பதிலாக ஒரு குறியீட்டைக் கொண்டு ஜோடிசேர்க்கவும்.
server-request-waits = இந்த Mac-இன் வேறொரு கோரிக்கை { $name }-இல் காத்திருக்கிறது. முதலில் அங்கே அதற்குப் பதிலளிக்கவும்.
server-request-not-open = கோரிக்கை இனி திறந்த நிலையில் இல்லை. மீண்டும் கேட்கவும்.
server-request-changed = கோரிக்கை மாறிவிட்டது.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Mac ஜோடிசேர்க்கப்படவில்லை. முதலில் அதை ஜோடிசேர்க்கவும்.
   *[other] கணினி ஜோடிசேர்க்கப்படவில்லை. முதலில் அதை ஜோடிசேர்க்கவும்.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = இந்த Mac-க்கு ஏற்கெனவே { $access } உள்ளது.
server-sync-not-previewed = இந்த Mac இந்த ஒத்திசைவை முன்னோட்டம் பார்க்கவில்லை. ஒத்திசைவை மீண்டும் திறக்கவும்.
server-only-files-it-sends = இந்த Mac தான் அனுப்பும் கோப்புகளை மட்டுமே பயன்படுத்த முடியும். இந்த Mac-ஆல் { $name }-இன் கோப்பைப் பயன்படுத்த முடியாது.
server-device-of-another-mac = ஒரு சாதனம் தான் இணைக்கப்பட்டுள்ள கணினியுடன் செயல்படுகிறது. இந்த Mac-ஆல் { $name }-இன் சாதனத்தைப் பயன்படுத்த முடியாது.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = சாதனத்தின் இந்த நகல் அறியப்படாதது.
server-file-does-not-exist = இந்தக் கோப்பு இப்போது நூலகங்களில் இல்லை. மீண்டும் ஒத்திசைத்துவிட்டு, மீண்டும் முயலவும்.
server-not-a-file-of-libraries = இந்தக் கோப்பு நூலகங்களின் கோப்பு அல்ல, அதனால் { -brand-name } சர்வர் அதை அனுப்பாது.
server-not-a-plain-file-name = “{ $name }” ஓர் எளிய கோப்புப் பெயர் அல்ல. கோப்புறை இல்லாத ஒரு பெயரைப் பயன்படுத்தவும்.
server-upload-folder-not-valid = இந்தக் கோரிக்கையின் பதிவேற்றக் கோப்புறை செல்லாதது. மீண்டும் முயலவும்.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = ரீடர் ஆப்புக்குப் பெயரிடவும்.
server-reader-app-removed = இந்த ரீடர் ஆப் அகற்றப்பட்டது.
server-catalogue-not-found = இந்தப் பக்கம் நூற்பட்டியலில் இல்லை. நூற்பட்டியலின் தொடக்கத்துக்குத் திரும்பிச் செல்லவும்.
server-catalogue-could-not-answer = இந்தக் கோரிக்கைக்கு நூற்பட்டியலால் பதிலளிக்க முடியவில்லை. மீண்டும் முயலவும்.
server-catalogue-no-page = இந்தப் பக்கம் நூற்பட்டியலில் இல்லை. நூற்பட்டியலின் தொடக்கத்துக்குத் திரும்பிச் செல்லவும்.
server-catalogue-sign-in = இந்த நூற்பட்டியலுக்கு ஒரு ரீடர் ஆப்பின் பயனர்பெயரும் கடவுச்சொல்லும் தேவை. { -brand-name } › அமைப்புகள் › பிற சாதனங்கள் › ரீடர் ஆப்ஸ் என்பதில் அவற்றை உருவாக்கலாம்.
server-catalogue-too-many = இணைப்புகள் மிக அதிகம். பிறகு மீண்டும் முயலவும்.
server-catalogue-bad-request = இந்தக் கோரிக்கை நூற்பட்டியலுக்குத் தெரியாது. நூற்பட்டியலின் தொடக்கத்துக்குத் திரும்பிச் செல்லவும்.
server-catalogue-moved = நூற்பட்டியல் இடம் மாறிவிட்டது. மீண்டும் இணைக்கவும்.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] இந்த Mac இந்தப் பெயரில் நூற்பட்டியலை வழங்குவதில்லை. அதன் முகவரியைப் பயன்படுத்தவும், அல்லது { -brand-name } › அமைப்புகள் › பிற சாதனங்கள் › ரீடர் ஆப்ஸ் › பிற பெயர்கள் என்பதில் இந்தப் பெயரைச் சேர்க்கவும்.
   *[other] இந்தக் கணினி இந்தப் பெயரில் நூற்பட்டியலை வழங்குவதில்லை. அதன் முகவரியைப் பயன்படுத்தவும், அல்லது { -brand-name } › அமைப்புகள் › பிற சாதனங்கள் › ரீடர் ஆப்ஸ் › பிற பெயர்கள் என்பதில் இந்தப் பெயரைச் சேர்க்கவும்.
}
server-catalogue-name-bad = “{ $name }” ஒரு கணினியின் பெயர் அல்ல. ஒரு பெயரில் எழுத்துகள், இலக்கங்கள், இணைப்புக்குறிகள் இருக்கும், அதன் பகுதிகளுக்கு இடையே புள்ளிகள் இருக்கும், எடுத்துக்காட்டாக mac.home.
server-catalogue-names-too-many = இந்தப் பட்டியலில் அதிகபட்சம் { $count } பெயர்கள் இருக்கலாம்.
server-catalogue-off = நூற்பட்டியல் ஆஃப் நிலையில் உள்ளது.
server-catalogue-read-only = நூற்பட்டியலைப் படிக்க மட்டுமே முடியும்.
server-catalogue-other-site = நூற்பட்டியல் ரீடர் ஆப்ஸுக்குப் பதிலளிக்கிறது, வலைத்தளத்தின் பக்கங்களுக்கு அல்ல.
server-catalogue-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
server-catalogue-recent = சமீபத்தில் சேர்த்தவை
server-catalogue-recent-summary = கடைசியாகச் சேர்த்த புத்தகங்கள்.
server-catalogue-reading = தற்போது படிப்பவை
server-catalogue-all = அனைத்துப் புத்தகங்கள்
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, தலைப்பின்படி.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = தேடல்: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = { $name }-இல் உள்ள { $library }-இல் தேடு
server-catalogue-by-author = ஆசிரியர் வாரியாக
server-catalogue-by-author-summary = ஒவ்வொரு ஆசிரியரின் புத்தகங்கள்.
server-catalogue-by-series = தொடர் வாரியாக
server-catalogue-by-series-summary = ஒவ்வொரு தொடரின் புத்தகங்கள், அவற்றின் வரிசையில்.
server-catalogue-by-shelf = அலமாரி வாரியாக
server-catalogue-by-shelf-summary = ஒவ்வொரு அலமாரியின் புத்தகங்கள்.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, புத்தகம் { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (அசல்)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] இந்த Mac-இல் உள்ள நூலகங்களைக் காட்டுகிறது.
   *[other] இந்தக் கணினியில் உள்ள நூலகங்களைக் காட்டுகிறது.
}
