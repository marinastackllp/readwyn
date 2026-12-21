## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = கோப்பு சேதமடைந்துள்ளது, அல்லது அது முழுமையான புத்தகம் அல்ல
conversion-converter-failed = இந்தக் கோப்பில் மாற்றி தோல்வியடைந்தது
conversion-damaged = கோப்பு சேதமடைந்துள்ளது
conversion-drm = கோப்பில் DRM உள்ளது
conversion-unsupported = இந்த வகைக் கோப்பை மாற்றி மாற்றாது
# A reason that a newer version of the app recorded.
conversion-other = கோப்பு மாற்றப்படவில்லை
conversion-note-kf8-part-left-out = கோப்பின் KF8 பகுதி மாற்றப்படவில்லை: MOBI 6 பகுதி பயன்படுத்தப்பட்டது
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } மிகப் பெரியது: வரம்புக்குப் பிறகு உள்ள அதன் உரை விடப்பட்டது
conversion-note-document-too-complex = { $document } மிகச் சிக்கலானது: வரம்புக்குப் பிறகு உள்ள அதன் உரை விடப்பட்டது
conversion-note-book-too-complex = புத்தகம் மிகச் சிக்கலானது: வரம்புக்குப் பிறகு உள்ள { $document }-இன் உரை விடப்பட்டது
conversion-note-links-left-out = பக்கம் { $page }-இன் சில இணைப்புகள் விடப்பட்டன
conversion-note-image-left-out = பக்கம் { $page }-இன் ஒரு படம் மாற்றப்படவில்லை
conversion-note-images-over-limit = { $count ->
    [one] { $count } படம் வரம்பைத் தாண்டியதால் மாற்றப்படவில்லை
   *[other] { $count } படங்கள் வரம்பைத் தாண்டியதால் மாற்றப்படவில்லை
}
# A note that a newer version of the app recorded.
conversion-note-other = புத்தகத்தின் ஒரு பகுதி மாற்றப்படவில்லை
