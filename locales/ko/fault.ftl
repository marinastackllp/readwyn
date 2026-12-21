## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = 디스크가 꽉 찼습니다. 디스크에 공간을 확보한 다음 다시 시도하십시오.
fault-disk-error = 디스크에서 파일을 읽거나 기록할 수 없습니다. 디스크를 확인한 다음 다시 시도하십시오.
fault-no-access = { -brand-name }에는 필요한 파일 또는 폴더를 변경할 권한이 없습니다. { -brand-name }에 접근 권한을 부여한 다음 다시 시도하십시오.
fault-read-only = 디스크가 읽기 전용이므로 { -brand-name }은 이 디스크에 저장할 수 없습니다. 디스크를 쓰기 가능하도록 설정한 다음 다시 시도하십시오.
fault-folder-gone = { -brand-name }에 필요한 폴더가 없습니다. 폴더가 있는 디스크를 다시 연결하거나 폴더를 원래 위치로 되돌린 다음 다시 시도하십시오.
fault-file-gone = { -brand-name }에 필요한 파일이 없습니다. 파일을 원래 위치로 되돌린 다음 다시 시도하십시오.
fault-file-in-use = 다른 프로그램이 { -brand-name }에 필요한 파일을 사용하고 있습니다. 해당 프로그램을 닫은 다음 다시 시도하십시오.
fault-low-memory = 메모리가 부족합니다. 다른 앱을 종료한 다음 다시 시도하십시오.

### The network.

fault-network-lost = 연결이 끊어졌습니다. 연결이 복구되면 다시 시도하십시오.
fault-network-slow = 연결이 너무 느립니다. 나중에 다시 시도하십시오.
fault-network-offline = { $system ->
    [mac] 이 Mac이 인터넷에 연결되어 있지 않습니다. 인터넷에 연결한 다음 다시 시도하십시오.
   *[other] 이 컴퓨터가 인터넷에 연결되어 있지 않습니다. 인터넷에 연결한 다음 다시 시도하십시오.
}
fault-network-portal = 네트워크에 로그인해야 합니다. 브라우저에서 네트워크에 로그인한 다음 다시 시도하십시오.

### An e-reader.

fault-device-gone = 전자책 리더기의 연결이 끊어졌습니다. 다시 연결한 다음 다시 시도하십시오.
fault-device-read-only = 전자책 리더기가 읽기 전용이므로 { -brand-name }은 이 기기에 저장할 수 없습니다. 전자책 리더기를 쓰기 가능하도록 설정한 다음 다시 시도하십시오.
