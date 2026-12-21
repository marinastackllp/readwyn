## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
   *[other] Kobo가 아직 책 { $count }권({ $files })을 추가하는 중이므로, Kobo를 추출하고 추가가 끝나면 다시 연결하십시오
}
kobo-still-adding-highlights-files = { $count ->
   *[other] Kobo가 아직 책 { $count }권({ $files })을 추가하는 중이므로, 하이라이트는 다음 동기화 때 기록됩니다
}
kobo-card-not-mounted = 카드가 마운트되지 않았습니다
kobo-book-not-on-device = 책 파일이 기기에 없습니다
kobo-not-opened = Kobo가 아직 책을 열지 않았으므로, 책의 챕터가 Kobo 데이터베이스에 없습니다
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path }은(는) 폴더가 아니므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
kobo-not-a-file-open = { $path }은(는) 파일이 아니므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
kobo-not-a-file-write = { $path }은(는) 파일이 아니므로, { -brand-name }은 이 기기에 기록하지 않습니다
kobo-too-large-write = { $path }이(가) { $size } MB보다 크므로, { -brand-name }은 이 기기에 기록하지 않습니다
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name }이 기기 데이터베이스를 읽을 수 없습니다
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = 기기 데이터베이스에 { -brand-name }이 읽을 수 있는 책 테이블이 없으므로, { -brand-name }은 이 데이터베이스를 열지 않습니다
kobo-linked-file-open = { $path }은(는) 기기에서 다른 이름을 가지고 있으므로, { -brand-name }은 이 기기 데이터베이스를 열지 않습니다
# The check of the pages of the device database fails before a write.
kobo-damaged-write = 기기 데이터베이스가 손상되었으므로, { -brand-name }은 이 기기에 기록하지 않습니다
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = 이 백업의 데이터베이스가 손상되었으므로, { -brand-name }은 이 백업을 Kobo에 복원하지 않습니다
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = 이 Kobo의 데이터베이스에는 데이터베이스 버전이 없으므로, { -brand-name }은 이 데이터베이스에 아무것도 기록하지 않습니다.
kobo-layout-too-old = 이 Kobo의 펌웨어는 3.19보다 이전 버전(데이터베이스 버전 { $version })이므로, { -brand-name }은 이 Kobo의 데이터베이스에 아무것도 기록하지 않습니다. Kobo를 업데이트하십시오.
kobo-layout-too-new = { -brand-name }은 이 Kobo의 데이터베이스(데이터베이스 버전 { $version })를 알지 못하므로, 이 데이터베이스에 아무것도 기록하지 않습니다. { -brand-name }을 업데이트하십시오.
kobo-layout-table = { -brand-name }은 이 Kobo의 데이터베이스(데이터베이스 버전 { $version })에 있는 { $table } 테이블을 알지 못하므로, 이 데이터베이스에 아무것도 기록하지 않습니다. { -brand-name }을 업데이트하십시오.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = 이 Kobo는 읽은 시간을 보관하지 않습니다. 데이터베이스가 해당 열을 제외한 펌웨어 3.19에서 만들어졌기 때문입니다.
kobo-lacks-colours = 이 Kobo 펌웨어는 하이라이트 색상을 보관하지 않습니다. 하이라이트는 노란색으로 반영되며, { -brand-name }에서 지정한 색상은 유지됩니다.
kobo-lacks-words = 4.3보다 이전의 Kobo 펌웨어에는 내 단어장이 없습니다.
kobo-lacks-collections = 이 Kobo의 데이터베이스에는 컬렉션이 없습니다.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Kobo는 “{ $name }” 컬렉션을 자체 용도로 보관하므로, { -brand-name }은 이 컬렉션을 기록하지 않습니다.
