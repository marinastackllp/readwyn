## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = EPUB-இல் META-INF/container.xml இல்லை.
formats-epub-no-package = META-INF/container.xml எந்தப் பேக்கேஜ் கோப்பையும் குறிப்பிடவில்லை.
formats-epub-package-missing = பேக்கேஜ் கோப்பு { $path } EPUB-இல் இல்லை.
formats-epub-manifest-missing = மேனிஃபெஸ்ட் { $name }-ஐப் பட்டியலிடுகிறது, ஆனால் அது EPUB-இல் இல்லை.
formats-epub-not-in-manifest = EPUB-இல் { $name } உள்ளது, ஆனால் மேனிஃபெஸ்ட் அதைப் பட்டியலிடவில்லை.
formats-epub-link-missing = பொருளடக்கத்தின் ஓர் இணைப்பு { $target }-ஐச் சுட்டுகிறது, ஆனால் அது EPUB-இல் இல்லை.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] மேலும் 1 சிக்கல்.
   *[other] மேலும் { $shown } சிக்கல்கள்.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = இந்தக் கோப்பு ஓர் எழுத்துரு அல்ல. { -brand-name } TrueType, OpenType எழுத்துருக்களைப் படிக்கும். ஓர் எழுத்துருக் கோப்பைத் தேர்வுசெய்யவும்.
formats-font-damaged = இந்த எழுத்துருக் கோப்பு சேதமடைந்துள்ளது. வேறோர் எழுத்துருக் கோப்பைத் தேர்வுசெய்யவும்.
formats-font-too-large = இந்த எழுத்துருக் கோப்பு மிகப் பெரியது. சிறிய எழுத்துருக் கோப்பைத் தேர்வுசெய்யவும்.
formats-font-no-latin = இந்த எழுத்துருவில் லத்தீன் எழுத்துகள் இல்லை, எனவே புத்தகம் இதைப் பயன்படுத்த முடியாது.
formats-font-no-name = இந்த எழுத்துருவுக்குப் பயன்படுத்தக்கூடிய பெயர் இல்லை.
