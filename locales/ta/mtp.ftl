## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = { $device } பணிமிகுதியாக உள்ளது, பதிலளிக்கவில்லை. சிறிது நேரம் காத்திருந்து, மீண்டும் முயலவும்.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = வேறொரு நிரல் { $device }-ஐப் பயன்படுத்துகிறது: Image Capture, Photos, அல்லது Android File Transfer. அந்த நிரலிலிருந்து வெளியேறவும். { $device } தொடர்ந்து பணிமிகுதியாக இருந்தால், அதன் கேபிளை எடுத்து மீண்டும் இணைத்துவிட்டு, மீண்டும் முயலவும்.
mtp-held-linux = வேறொரு நிரல் { $device }-ஐப் பயன்படுத்துகிறது: உங்கள் டெஸ்க்டாப்பின் கோப்பு நிர்வாகி அதைத் திறந்துள்ளது. கோப்பு நிர்வாகியில் { $device }-ஐ அன்மவுண்ட் செய்துவிட்டு, மீண்டும் முயலவும்.
mtp-held-windows = வேறொரு நிரல் { $device }-ஐப் பயன்படுத்துகிறது. { $device }-ஐக் காட்டும் மற்ற நிரல்களை மூடிவிட்டு, மீண்டும் முயலவும்.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = இந்தப் பயனரால் { $device }-ஐத் திறக்க முடியாது. அதைத் திறக்க அனுமதிக்கும் விதியைச் சேர்க்கும் { -brand-name } பேக்கேஜை நிறுவி, பின்னர் { $device }-இன் கேபிளை எடுத்து மீண்டும் இணைக்கவும்.
mtp-refused = { $file }-இன் மாற்றத்தை { $device } மறுத்தது. { $device }-இன் கேபிளை எடுத்து மீண்டும் இணைத்துவிட்டு, மீண்டும் முயலவும்.
mtp-full = { $device }-இன் சேமிப்பகம் நிரம்பியுள்ளது. { $device }-இலிருந்து புத்தகங்களை அகற்றிவிட்டு, மீண்டும் முயலவும்.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = { $device } எதிர்பார்த்தபடி பதிலளிக்கவில்லை. { $device }-இன் கேபிளை எடுத்து மீண்டும் இணைத்துவிட்டு, மீண்டும் முயலவும்.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { -brand-name } படித்த பிறகு { $device }-இல் { $file } மாறியது. { -brand-name } அதை மாற்றவில்லை. புதிய கோப்பைப் படிக்க மீண்டும் ஒத்திசைக்கவும்.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } இப்போது { $device }-இல் இல்லை. { -brand-name } அதை எழுதவில்லை. மீண்டும் ஒத்திசைக்கவும்.
