## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = உங்கள் நெட்வொர்க்குகளில் உள்ள எதுவும் நூற்பட்டியலைத் தொடர்புகொள்ள முடியும், மேலும் ரீடர் ஆப்ஸ் தங்கள் கடவுச்சொல்லை மறையாக்கம் இல்லாமல் அனுப்புகின்றன. நீங்கள் நம்பும் நெட்வொர்க்கில் மட்டும் பகிரவும்.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = உங்கள் { $network }-இல் உள்ள எதுவும் நூற்பட்டியலைத் தொடர்புகொள்ள முடியும், மேலும் ரீடர் ஆப்ஸ் தங்கள் கடவுச்சொல்லை மறையாக்கம் இல்லாமல் அனுப்புகின்றன. நீங்கள் நம்பும் நெட்வொர்க்கில் மட்டும் பகிரவும்.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = { $address } முகவரியின் நெட்வொர்க்கில் உள்ள எதுவும் நூற்பட்டியலைத் தொடர்புகொள்ள முடியும், மேலும் ரீடர் ஆப்ஸ் தங்கள் கடவுச்சொல்லை மறையாக்கம் இல்லாமல் அனுப்புகின்றன. நீங்கள் நம்பும் நெட்வொர்க்கில் மட்டும் பகிரவும்.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] இந்த Mac-இல் உள்ள ஆப்ஸ் மட்டுமே நூற்பட்டியலைத் தொடர்புகொள்ள முடியும். ஒரு ஃபோனிலிருந்தோ இ-ரீடரிலிருந்தோ அதைத் தொடர்புகொள்ள, “நெட்வொர்க்” என்பதில் ஒரு நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
   *[other] இந்தக் கணினியில் உள்ள ஆப்ஸ் மட்டுமே நூற்பட்டியலைத் தொடர்புகொள்ள முடியும். ஒரு ஃபோனிலிருந்தோ இ-ரீடரிலிருந்தோ அதைத் தொடர்புகொள்ள, “நெட்வொர்க்” என்பதில் ஒரு நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
}
