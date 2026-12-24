kobo-still-adding-files = { $count ->
   *[other] { $maker }가 아직 책 { $count }권({ $files })을 추가하는 중이므로, { $maker }를 추출하고 추가가 끝나면 다시 연결하십시오
}
kobo-still-adding-highlights-files = { $count ->
   *[other] { $maker }가 아직 책 { $count }권({ $files })을 추가하는 중이므로, 하이라이트는 다음 동기화 때 기록됩니다
}
kobo-card-not-mounted = 카드가 마운트되지 않았습니다
kobo-book-not-on-device = 책 파일이 기기에 없습니다
kobo-not-opened = { $maker }가 아직 책을 열지 않았으므로, 책의 챕터가 { $maker } 데이터베이스에 없습니다
kobo-not-a-folder-open = { $path }은(는) 폴더가 아니므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
kobo-not-a-file-open = { $path }은(는) 파일이 아니므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
kobo-not-a-file-write = { $path }은(는) 파일이 아니므로, { -brand-name }은 이 기기에 기록하지 않습니다
kobo-too-large-write = { $path }이(가) { $size } MB보다 크므로, { -brand-name }은 이 기기에 기록하지 않습니다
kobo-database-unreadable = { -brand-name }이 기기 데이터베이스를 읽을 수 없습니다
kobo-database-unusable = 기기 데이터베이스에 { -brand-name }이 읽을 수 있는 책 테이블이 없으므로, { -brand-name }은 이 데이터베이스를 열지 않습니다
kobo-linked-file-open = { $path }은(는) 기기에서 다른 이름을 가지고 있으므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
kobo-damaged-write = 기기 데이터베이스가 손상되었으므로, { -brand-name }은 이 기기에 기록하지 않습니다
kobo-damaged-backup = 이 백업의 데이터베이스가 손상되었으므로, { -brand-name }은 이 백업을 { $maker }에 복원하지 않습니다
kobo-layout-no-version = 이 { $maker }의 데이터베이스에는 데이터베이스 버전이 없으므로, { -brand-name }은 이 데이터베이스에 아무것도 기록하지 않습니다.
kobo-layout-too-old = 이 { $maker }의 펌웨어는 3.19보다 이전 버전(데이터베이스 버전 { $version })이므로, { -brand-name }은 이 { $maker }의 데이터베이스에 아무것도 기록하지 않습니다. { $maker }를 업데이트하십시오.
kobo-layout-too-new = { -brand-name }은 이 { $maker }의 데이터베이스(데이터베이스 버전 { $version })를 알지 못하므로, 이 데이터베이스에 아무것도 기록하지 않습니다. { -brand-name }을 업데이트하십시오.
kobo-layout-table = { -brand-name }은 이 { $maker }의 데이터베이스(데이터베이스 버전 { $version })에 있는 { $table } 테이블을 알지 못하므로, 이 데이터베이스에 아무것도 기록하지 않습니다. { -brand-name }을 업데이트하십시오.
kobo-lacks-time = 이 { $maker }는 읽은 시간을 보관하지 않습니다. 데이터베이스가 해당 열을 제외한 펌웨어 3.19에서 만들어졌기 때문입니다.
kobo-lacks-time-old-firmware = 4.0보다 이전의 Kobo 펌웨어는 읽은 시간을 보관하지 않습니다.
kobo-lacks-colours = 이 { $maker } 펌웨어는 하이라이트 색상을 보관하지 않습니다. 하이라이트는 노란색으로 반영되며, { -brand-name }에서 지정한 색상은 유지됩니다.
kobo-lacks-words = 4.3보다 이전의 Kobo 펌웨어에는 내 단어장이 없습니다.
kobo-lacks-collections = 이 { $maker }의 데이터베이스에는 컬렉션이 없습니다.
kobo-system-collection = { $maker }는 “{ $name }” 컬렉션을 자체 용도로 보관하므로, { -brand-name }은 이 컬렉션을 기록하지 않습니다.
