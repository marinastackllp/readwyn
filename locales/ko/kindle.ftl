## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = 컬렉션을 보려면 Kindle을 재시동하십시오
kindle-restart-steps = 적용한 후 Kindle을 추출하고 분리하십시오. Kindle에서 Home을 누른 다음 Menu를 누르고 Settings를 선택한 후, Menu를 다시 누르고 Restart를 선택하십시오. 전원 버튼으로는 컬렉션을 불러오지 않습니다. { -brand-name }은 이전 컬렉션 파일을 먼저 백업합니다.
# The toast after a sync that wrote collections.
kindle-restart-toast = 컬렉션을 보려면 Kindle을 재시동하십시오.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Kindle 파일에 있는 컬렉션 하나가 { -brand-name }이 변경하지 않는 구조로 되어 있습니다.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Kindle의 컬렉션 파일이 { -brand-name }이 변경하지 않는 구조로 되어 있습니다.
kindle-collections-classic-only = Kindle 펌웨어 1~4만 컬렉션을 파일에 보관합니다.
kindle-collections-unreadable = Kindle의 컬렉션 파일을 읽을 수 없습니다: 일반 파일이 아니거나 너무 큽니다. { -brand-name }은 컬렉션을 그대로 둡니다.
kindle-collections-book-missing = { $path }: Kindle에 책 파일이 없습니다
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = 컬렉션 파일에 새 컬렉션이 나타나지 않아 이전 파일을 복원했습니다. 다시 동기화하십시오.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Kindle은 일련번호로만 모델을 나타내며, { -brand-name }은 일련번호를 읽지 않습니다.
kindle-lacks-firmware = 이 Kindle은 펌웨어 버전을 저장 공간에 기록하지 않습니다.
kindle-lacks-status = Kindle은 { -brand-name }이 USB로 접근할 수 있는 파일에 독서 상태를 보관하지 않습니다.
kindle-lacks-rating = Kindle은 저장 공간에 평점을 보관하지 않습니다.
kindle-lacks-time = Kindle은 저장 공간에 읽은 시간을 보관하지 않습니다.
kindle-lacks-colours = Kindle 하이라이트에는 { -brand-name }이 읽을 수 있는 색상이 없습니다. 하이라이트는 노란색으로 반영되며, { -brand-name }에서 지정한 색상은 유지됩니다.
kindle-lacks-modern-colours = Kindle은 소프트웨어 5.18.1부터 하이라이트의 색상을 보관합니다. 노란색, 분홍색, 파란색 및 초록색 하이라이트는 그 색상 그대로 반영됩니다. 다른 하이라이트는 노란색으로 반영되며, { -brand-name }에서 지정한 색상은 유지되고, Kindle로는 색상을 보내지 않습니다.
kindle-lacks-classic-highlights = Kindle 펌웨어 1~4의 주석 데이터 파일에 레코드를 추가하는 방법은 공개된 문서가 없으며, 파일이 손상되면 Kindle 자체의 메모가 사라집니다.
kindle-lacks-classic-words = Kindle 펌웨어 1~4에는 Vocabulary Builder가 없습니다.
kindle-lacks-unknown = 이 Kindle은 아직 책을 연 적이 없으므로 { -brand-name }은 이 Kindle이 어떤 파일을 보관하는지 알 수 없습니다.
kindle-lacks-modern-highlights = Kindle 펌웨어 5가 MOBI 책에서 사용하는 위치는 공개된 문서가 없으며, Kindle은 자체 주석 데이터를 Amazon으로 보냅니다.
kindle-lacks-modern-words = Kindle의 Vocabulary Builder에 단어를 추가하는 방법은 공개된 문서가 없습니다.
kindle-lacks-modern-collections = Kindle 펌웨어 5 이상은 컬렉션을 자체 데이터베이스에 보관하며, USB 모드에서는 이 데이터베이스가 보이지 않습니다.
kindle-lacks-modern-progress = Kindle 펌웨어 5가 MOBI 책에서 마지막으로 읽던 위치는 공개된 문서가 없습니다.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = 이 Kindle은 USB(MTP)로 연결하면 시스템 폴더를 숨기며, 펌웨어 버전은 그 폴더에 있습니다.
kindle-mtp-lacks-words = 이 Kindle은 USB(MTP)로 연결하면 시스템 폴더를 숨기며, Vocabulary Builder는 그 폴더에 있습니다.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Kindle에 책 파일이 없습니다. 책을 다시 보내십시오.
kindle-no-position = Kindle은 이 형식의 책에 대해 읽던 위치를 보관하지 않습니다.
kindle-not-opened = Kindle에서 아직 이 책을 연 적이 없습니다. Kindle에서 이 책을 한 번 여십시오.
kindle-file-unreadable = 이 책에 대한 Kindle의 파일을 읽을 수 없습니다. { -brand-name }은 이 파일을 그대로 둡니다.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = 이 책에 대한 Kindle의 파일이 { -brand-name }이 변경하지 않는 구조로 되어 있습니다.
kindle-position-unreadable = { $path }: 이 책에 대한 Kindle의 파일을 읽을 수 없습니다
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: 다시 읽은 파일에 새 위치가 없어 이전 파일을 복원했습니다
