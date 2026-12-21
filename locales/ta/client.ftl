## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name } சர்வருக்கு { -brand-name }.app தேவை: macOS அதை ஆப் பண்டிலிலிருந்து தொடங்குகிறது.
client-server-did-not-start = { -brand-name } சர்வர் தொடங்கவில்லை. மீண்டும் முயலவும்.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { -brand-name }-இன் இந்தப் பதிப்பால் படிக்க முடியாத ஒரு பதிலை { $name } அனுப்பியது. இரண்டு சாதனங்களிலும் { -brand-name }-ஐப் புதுப்பிக்கவும்.
client-server-did-not-stop = { -brand-name } சர்வர் நிற்கவில்லை. Activity Monitor-இல் அதை மூடவும்.
client-server-switch-in-the-app = { -brand-name } சர்வரை { -brand-name }-இல் இயக்கவும் அல்லது முடக்கவும்: readwyn-cli நூலகங்களை வைத்திருப்பதில்லை.
client-choose-this-mac-for-server = { $system ->
    [mac] { -brand-name } சர்வரை இயக்க, இதிலிருந்து நூலகங்களைக் காட்டு என்பதில் இந்த Mac என்பதைத் தேர்வுசெய்யவும்.
   *[other] { -brand-name } சர்வரை இயக்க, இதிலிருந்து நூலகங்களைக் காட்டு என்பதில் இந்தக் கணினி என்பதைத் தேர்வுசெய்யவும்.
}
client-libraries-held = { $system ->
    [mac] வேறொரு செயல்முறை இந்த Mac-இன் நூலகங்களைப் பிடித்து வைத்துள்ளது.
   *[other] வேறொரு செயல்முறை இந்தக் கணினியின் நூலகங்களைப் பிடித்து வைத்துள்ளது.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] மற்ற Mac-இன் முகவரியை உள்ளிடவும்.
   *[other] மற்ற கணினியின் முகவரியை உள்ளிடவும்.
}
client-cant-reach = { $name }-ஐத் தொடர்புகொள்ள முடியவில்லை. { $name } இயக்கத்தில் உள்ளதா எனச் சரிபார்த்துவிட்டு, மீண்டும் முயலவும்.
client-cant-reach-address = { $address }-ஐத் தொடர்புகொள்ள முடியவில்லை. இரண்டு சாதனங்களும் ஒரே நெட்வொர்க்கில் உள்ளனவா என்றும், அங்கே { -brand-name } சர்வர் இயக்கத்தில் உள்ளதா என்றும் சரிபார்க்கவும்.
client-not-readwyn = { $address }-இல் உள்ள சாதனம் { -brand-name } சர்வர் பதிலளிப்பது போலப் பதிலளிக்கவில்லை. முகவரியைச் சரிபார்த்துவிட்டு, மீண்டும் முயலவும்.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: இந்தச் சாக்கெட் வேறொரு பயனருக்குச் சொந்தமானது
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = மற்ற சாதனம் பதிலளிப்பதை நிறுத்தியது
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = மற்ற சாதனத்துக்காகக் காத்திருக்கும் ஒரு மாற்றம் { -brand-name }-இன் புதிய பதிப்பிலிருந்து வருகிறது. அதையும் அதற்குப் பிந்தைய மாற்றங்களையும் அனுப்ப, { -brand-name }-ஐப் புதுப்பிக்கவும்.
client-other-mac-unreachable = { $system ->
    [mac] மற்ற Mac-ஐத் தொடர்புகொள்ள முடியாது. அது இயக்கத்தில் உள்ளதா எனச் சரிபார்த்துவிட்டு, மீண்டும் முயலவும்.
   *[other] மற்ற கணினியைத் தொடர்புகொள்ள முடியாது. அது இயக்கத்தில் உள்ளதா எனச் சரிபார்த்துவிட்டு, மீண்டும் முயலவும்.
}
client-connect-first = { $system ->
    [mac] முதலில் மற்ற Mac-உடன் இணைக்கவும்.
   *[other] முதலில் மற்ற கணினியுடன் இணைக்கவும்.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] இதற்கு நூலகங்கள் உள்ள Mac அல்ல, இந்த Mac பதிலளிக்கிறது. மீண்டும் முயலவும்.
   *[other] இதற்கு நூலகங்கள் உள்ள கணினி அல்ல, இந்தக் கணினி பதிலளிக்கிறது. மீண்டும் முயலவும்.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] இந்த Mac-ஐ { $name } அனுமதிப்பதற்காகக் காத்திருக்கிறது.
   *[other] இந்தக் கணினியை { $name } அனுமதிப்பதற்காகக் காத்திருக்கிறது.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] { $name } கண்டறியப்பட்டது. அதற்கு முதலில் இந்த Mac-ஐத் தெரிந்திருக்க வேண்டும்.
   *[other] { $name } கண்டறியப்பட்டது. அதற்கு முதலில் இந்தக் கணினியைத் தெரிந்திருக்க வேண்டும்.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } அனுமதிக்கவில்லை: { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } இந்த Mac-ஐ அனுமதிக்கவில்லை.
   *[other] { $name } இந்தக் கணினியை அனுமதிக்கவில்லை.
}
client-removed-this-mac = { $system ->
    [mac] { $name } இந்த Mac-ஐ அகற்றியது. மீண்டும் ஜோடிசேர்க்கவும்.
   *[other] { $name } இந்தக் கணினியை அகற்றியது. மீண்டும் ஜோடிசேர்க்கவும்.
}
client-not-the-paired = { $system ->
    [mac] இந்த Mac ஜோடிசேர்ந்த { $name } இது அல்ல.
   *[other] இந்தக் கணினி ஜோடிசேர்ந்த { $name } இது அல்ல.
}
client-not-the-asked = { $system ->
    [mac] இந்த Mac ஜோடிசேரக் கோரிய { $name } இது அல்ல. முகவரியைச் சரிபார்த்துவிட்டு, மீண்டும் ஜோடிசேர்க்கவும்.
   *[other] இந்தக் கணினி ஜோடிசேரக் கோரிய { $name } இது அல்ல. முகவரியைச் சரிபார்த்துவிட்டு, மீண்டும் ஜோடிசேர்க்கவும்.
}
client-code-not-right = குறியீடு சரியில்லை. அதை { $name }-இல் சரிபார்க்கவும்.
client-mac-paired = Mac ஜோடிசேர்க்கப்பட்டது.
client-forget-only-another-key = { $system ->
    [mac] வேறொரு விசையைக் காட்டிய சாதனத்தை மட்டுமே இந்த Mac மறந்துவிட முடியும்.
   *[other] வேறொரு விசையைக் காட்டிய சாதனத்தை மட்டுமே இந்தக் கணினி மறந்துவிட முடியும்.
}
client-no-access-request-here = { $system ->
    [mac] இந்த Mac-இன் நூலகங்களுக்கு அணுகல் கோரிக்கை தேவையில்லை: இந்த Mac-க்கு எல்லா உரிமைகளும் உள்ளன.
   *[other] இந்தக் கணினியின் நூலகங்களுக்கு அணுகல் கோரிக்கை தேவையில்லை: இந்தக் கணினிக்கு எல்லா உரிமைகளும் உள்ளன.
}
client-guest-needs-read = { $system ->
    [mac] { $name }-இல் இந்த Mac-க்கு விருந்தினர் உரிமை உள்ளது. இதற்குப் படித்தல் உரிமை தேவை.
   *[other] { $name }-இல் இந்தக் கணினிக்கு விருந்தினர் உரிமை உள்ளது. இதற்குப் படித்தல் உரிமை தேவை.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] இந்த Mac-இன் புத்தகங்கள் எப்போதும் கிடைக்கும்.
   *[other] இந்தக் கணினியின் புத்தகங்கள் எப்போதும் கிடைக்கும்.
}
client-not-offline = இந்தப் புத்தகம் ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.
client-book-not-open = புத்தகம் திறந்திருக்கவில்லை. புத்தகத்தை மீண்டும் திறக்கவும்.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] மற்ற Mac-ஐத் தொடர்புகொள்ள முடியாதபோது ஹைலைட்டை மீட்டெடுக்க முடியாது. அது மீண்டும் கிடைக்கும்போது முயலவும்.
   *[other] மற்ற கணினியைத் தொடர்புகொள்ள முடியாதபோது ஹைலைட்டை மீட்டெடுக்க முடியாது. அது மீண்டும் கிடைக்கும்போது முயலவும்.
}
client-choose-calibre-folder = calibre நூலகக் கோப்புறையைத் தேர்வுசெய்யவும்.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } காலியாக உள்ளது
client-no-device = எந்தச் சாதனமும் இணைக்கப்படவில்லை.
client-preview-out-of-date = இந்த முன்னோட்டம் காலாவதியானது. ஒத்திசைவை மீண்டும் திறக்கவும்.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = சாதனத்தின் நகல் பதிவேற்றப்படவில்லை.
client-device-changed = ஒத்திசைவின்போது சாதனம் மாறியது. ஒத்திசைவை மீண்டும் திறக்கவும்.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = சாதனத்தில் உள்ள ஒரு கோப்பு அல்லது கோப்புறை வேறோர் இடத்துக்கான இணைப்பாக உள்ளது. { -brand-name } இணைப்பின் வழியாக எழுதாது. இணைப்பை அகற்றிவிட்டு, மீண்டும் முயலவும்.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] மற்ற Mac-இடம் இப்போது இ-ரீடரின் நகல் இல்லை. மீண்டும் முயலவும்.
   *[other] மற்ற கணினியிடம் இப்போது இ-ரீடரின் நகல் இல்லை. மீண்டும் முயலவும்.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = அணுகலை அனுமதிப்பதற்கான வலைப்பக்கத்தை மற்ற சாதனம் குறிப்பிடவில்லை.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] சாதனத்தில் அதன் கோப்பின் பெயர் மற்ற Mac-இல் உள்ள நகலுக்கு மிக நீளமானது, அதனால் { -brand-name } அந்தக் கோப்பை அப்படியே விடுகிறது. புத்தகம் முழுவதையும் ஒத்திசைக்க, சாதனத்தை நூலகத்தின் Mac-உடன் இணைக்கவும்.
   *[other] சாதனத்தில் அதன் கோப்பின் பெயர் மற்ற கணினியில் உள்ள நகலுக்கு மிக நீளமானது, அதனால் { -brand-name } அந்தக் கோப்பை அப்படியே விடுகிறது. புத்தகம் முழுவதையும் ஒத்திசைக்க, சாதனத்தை நூலகத்தின் கணினியுடன் இணைக்கவும்.
}
