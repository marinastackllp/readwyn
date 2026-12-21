## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = { $device }이(가) 작업 중이어서 응답하지 않습니다. 잠시 기다린 다음 다시 시도하십시오.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = 다른 프로그램이 { $device }을(를) 사용하고 있습니다: 이미지 캡처, 사진 또는 Android File Transfer. 해당 프로그램을 종료하십시오. { $device }이(가) 계속 사용 중이면 연결을 해제했다가 다시 연결한 다음 다시 시도하십시오.
mtp-held-linux = 다른 프로그램이 { $device }을(를) 사용하고 있습니다: 데스크톱의 파일 관리자가 기기를 열었습니다. 파일 관리자에서 { $device }을(를) 마운트 해제한 다음 다시 시도하십시오.
mtp-held-windows = 다른 프로그램이 { $device }을(를) 사용하고 있습니다. { $device }을(를) 표시하는 다른 프로그램을 닫은 다음 다시 시도하십시오.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = 이 사용자는 { $device }을(를) 열 수 없습니다. 기기를 열 수 있게 하는 규칙을 추가하는 { -brand-name } 패키지를 설치한 다음, { $device }의 연결을 해제했다가 다시 연결하십시오.
mtp-refused = { $device }이(가) { $file }의 변경을 거부했습니다. { $device }을(를) 분리했다가 다시 연결한 다음 다시 시도하십시오.
mtp-full = { $device }의 저장 공간이 가득 찼습니다. { $device }에서 책을 제거한 다음 다시 시도하십시오.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = { $device }이(가) 예상대로 응답하지 않았습니다. { $device }을(를) 분리했다가 다시 연결한 다음 다시 시도하십시오.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { -brand-name }이 읽은 후 { $device }에서 { $file }이(가) 변경되었습니다. { -brand-name }은 이 파일을 변경하지 않았습니다. 새 파일을 읽으려면 다시 동기화하십시오.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file }이(가) 더 이상 { $device }에 없습니다. { -brand-name }은 이 파일을 기록하지 않았습니다. 다시 동기화하십시오.
