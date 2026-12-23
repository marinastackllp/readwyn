//! The fake backend of the window checks: a small library with its books, chapters, and
//! find results, and the calls that the checks count.

use super::*;

pub(crate) struct FakeBackend {
    pub(crate) books: Mutex<Vec<BookRow>>,
    pub(crate) calls: Mutex<Vec<String>>,
    options: Mutex<DeviceOptions>,
    pub(crate) device: Mutex<Option<DeviceInfo>>,
    /// The server's records of the devices (`known_devices`).
    pub(crate) known: Mutex<Vec<KnownDevice>>,
    pub(crate) position: Mutex<Option<ReadingPosition>>,
    reader_settings: Mutex<ReaderSettings>,
    pub(crate) highlights: Mutex<Vec<(u32, PlacedHighlight)>>,
    previews: Mutex<u64>,
    appearance: Mutex<Appearance>,
    /// A picture at the end of chapter 2, if set.
    pub(crate) picture: Mutex<Option<PathBuf>>,
    /// The paragraphs of chapter 1 instead of 90, if set.
    pub(crate) long_chapter: Mutex<Option<usize>>,
    /// The chapters of the book instead of 2, if set: the others are like chapter 2.
    pub(crate) chapters: Mutex<Option<u32>>,
    pub(crate) list_delay: Mutex<Duration>,
    pub(crate) words: Mutex<Vec<(String, BookId)>>,
    /// The number of the current speech turn: a speech goes on until it changes.
    speech: Mutex<u64>,
    speech_changed: Condvar,
}

pub(crate) const CHAPTERS: [&str; 2] = ["text/one.xhtml", "text/two.xhtml"];

fn chapter_path(index: u32) -> String {
    CHAPTERS
        .get(index as usize)
        .map_or_else(|| format!("text/more{index}.xhtml"), |c| c.to_string())
}

pub(crate) const FOOTNOTE: &str = "A footnote in the reader.";

/// A chapter of the fake book: a heading and many paragraphs. The second paragraph of
/// chapter 0 has a footnote reference, and its first paragraph a highlight.
pub(crate) fn fake_chapter(index: u32) -> RenderChapter {
    fake_chapter_with(index, if index == 0 { 90 } else { 10 })
}

fn fake_chapter_with(index: u32, paragraphs: usize) -> RenderChapter {
    let mut blocks = Vec::new();
    let mut offset = 0u32;
    let run = |text: &str, start: u32, link: Option<LinkTarget>| {
        Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            link: link.map(std::sync::Arc::new),
            ..Default::default()
        })
    };
    let heading = format!("Chapter {}", index + 1);
    blocks.push(RenderBlock::Text(TextBlock {
        role: BlockRole::Heading(1),
        align: TextAlignment::Center,
        scale: 1.6,
        space_after: 1.0,
        inlines: vec![run(&heading, 0, None)],
        ..TextBlock::default()
    }));
    offset += heading.chars().count() as u32 + 1;
    let mut highlight = None;
    for p in 0..paragraphs {
        let text = format!(
            "Paragraph {p} of chapter {}. The halls went on and on, and the tide came in at the fourth hour as it always did, quiet and grey and very cold.",
            index + 1
        );
        let mut inlines = vec![run(&text, offset, None)];
        let length = text.chars().count() as u32;
        if index == 0 && p == 0 {
            highlight = Some(PlacedHighlight {
                id: "h-reader".into(),
                start: offset + 4,
                end: offset + 30,
                color: HighlightColor::Yellow,
                note: None,
            });
        }
        let mut end = offset + length;
        if index == 0 && p == 1 {
            inlines.push(run(
                "1",
                end,
                Some(LinkTarget {
                    chapter: 1,
                    offset: 0,
                    footnote: Some(FOOTNOTE.into()),
                    web: None,
                }),
            ));
            end += 1;
        }
        blocks.push(RenderBlock::Text(TextBlock {
            text_indent: 1.5,
            scale: 1.0,
            inlines,
            ..TextBlock::default()
        }));
        offset = end + 1;
    }
    RenderChapter {
        index,
        path: chapter_path(index),
        blocks,
        highlights: highlight.into_iter().collect(),
        length: offset,
        ..Default::default()
    }
}

/// The matches of `query` in the first two chapters of the fake book: the text in any
/// case, as one run of each paragraph holds it.
fn fake_matches(query: &str) -> Vec<BookMatch> {
    let query = query.trim().to_lowercase();
    let mut out = Vec::new();
    if query.is_empty() {
        return out;
    }
    for chapter in 0..2 {
        for block in fake_chapter(chapter).blocks {
            let RenderBlock::Text(block) = block else {
                continue;
            };
            for inline in block.inlines {
                let Inline::Text(run) = inline else { continue };
                let lower = run.text.to_lowercase();
                let mut from = 0;
                while let Some(at) = lower[from..].find(&query) {
                    let byte = from + at;
                    let start = run.start + lower[..byte].chars().count() as u32;
                    let end = start + query.chars().count() as u32;
                    out.push(BookMatch {
                        chapter,
                        start,
                        end,
                    });
                    from = byte + query.len();
                }
            }
        }
    }
    out
}

pub(crate) fn row(
    id: u64,
    title: &str,
    author: &str,
    lang: &str,
    status: Option<ReadingStatus>,
) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        status,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(1_700_000_000_000 + id as i64),
        languages: vec![lang.into()],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 1,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

impl FakeBackend {
    pub(crate) fn new() -> FakeBackend {
        FakeBackend {
            books: Mutex::new(vec![
                row(1, "Dune", "Frank Herbert", "eng", Some(ReadingStatus::Read)),
                row(2, "Emma", "Jane Austen", "eng", None),
                row(
                    9,
                    "அறம்",
                    "ஜெயமோகன்",
                    "tam",
                    Some(ReadingStatus::CurrentlyReading),
                ),
            ]),
            calls: Mutex::new(Vec::new()),
            options: Mutex::new(DeviceOptions::default()),
            device: Mutex::new(None),
            known: Mutex::new(Vec::new()),
            position: Mutex::new(None),
            reader_settings: Mutex::new(ReaderSettings::default()),
            highlights: Mutex::new(Vec::new()),
            previews: Mutex::new(0),
            appearance: Mutex::new(Appearance::default()),
            picture: Mutex::new(None),
            long_chapter: Mutex::new(None),
            chapters: Mutex::new(None),
            list_delay: Mutex::new(Duration::ZERO),
            words: Mutex::new(Vec::new()),
            speech: Mutex::new(0),
            speech_changed: Condvar::new(),
        }
    }

    pub(crate) fn finish_speech(&self) {
        *self.speech.lock().unwrap() += 1;
        self.speech_changed.notify_all();
    }

    pub(crate) fn count(&self, prefix: &str) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with(prefix))
            .count()
    }

    fn chapter_count(&self) -> u32 {
        self.chapters
            .lock()
            .unwrap()
            .unwrap_or(CHAPTERS.len() as u32)
    }

    fn chapter(&self, index: u32) -> RenderChapter {
        match *self.long_chapter.lock().unwrap() {
            Some(paragraphs) if index == 0 => fake_chapter_with(0, paragraphs),
            _ => {
                let mut chapter = fake_chapter(index.min(1));
                chapter.index = index;
                chapter.path = chapter_path(index);
                chapter
            }
        }
    }

    fn record(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }

    pub(crate) fn library() -> LibraryInfo {
        LibraryInfo {
            id: LibraryId("main".into()),
            name: "Main".into(),
            data_folder: PathBuf::from("/tmp/main"),
        }
    }
}

fn unsupported<T>() -> ApiResult<T> {
    Err(ApiError::other("not in the fake"))
}

impl ryn_api::PartialBackend for FakeBackend {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![FakeBackend::library()])
    }
    fn create_library(&self, _: &str) -> ApiResult<LibraryInfo> {
        unsupported()
    }
    fn default_calibre_library(&self) -> PathBuf {
        PathBuf::from("/Users/test/Calibre Library")
    }
    fn import_calibre(&self, _: Option<PathBuf>) -> ApiResult<ImportReport> {
        unsupported()
    }
    fn convert_library(&self, _: &LibraryId) -> ApiResult<ConversionReport> {
        self.record("convert".to_owned());
        Ok(ConversionReport::default())
    }
    fn compact(&self, _: &LibraryId) -> ApiResult<CompactReport> {
        unsupported()
    }
    fn list_books(&self, _: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        self.record(format!("list {:?}", query.filter.language));
        let delay = *self.list_delay.lock().unwrap();
        if !delay.is_zero() && !query.filter.highlighted {
            std::thread::sleep(delay);
            self.record("list done".to_owned());
        }
        let books = self.books.lock().unwrap();
        Ok(books
            .iter()
            .filter(|b| !query.filter.highlighted || b.highlights > 0)
            .filter(|b| {
                query
                    .filter
                    .language
                    .as_ref()
                    .is_none_or(|l| b.languages.contains(l))
            })
            .filter(|b| {
                query
                    .filter
                    .text
                    .as_ref()
                    .is_none_or(|t| b.title.to_lowercase().contains(&t.to_lowercase()))
            })
            .cloned()
            .collect())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets {
            authors: vec![
                FacetValue {
                    value: "Frances Hardinge".into(),
                    count: 2,
                },
                FacetValue {
                    value: "Frank Herbert".into(),
                    count: 1,
                },
            ],
            languages: vec![
                FacetValue {
                    value: "eng".into(),
                    count: 2,
                },
                FacetValue {
                    value: "tam".into(),
                    count: 1,
                },
            ],
            ..Facets::default()
        })
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let row = self
            .books
            .lock()
            .unwrap()
            .iter()
            .find(|b| b.id == book)
            .cloned();
        let row = row.ok_or_else(|| ApiError::not_found("no book"))?;
        Ok(BookDetail {
            spine: None,
            file_spine: false,
            narrated: false,
            row,
            description: Some("<p>Text.</p>".into()),
            publisher: None,
            pubdate: None,
            identifiers: BTreeMap::new(),
            genres: vec![],
            tags: vec![],
            page_count: None,
            page_count_estimated: false,
            word_count: None,
            time_spent_seconds: None,
            rest_of_book_estimate_seconds: None,
            review: Some("First line.\nSecond line.".into()),
            reads: vec![],
            bookmarks: vec![],
            annotations: vec![Annotation {
                id: "n1".into(),
                source: "kobo".into(),
                color: HighlightColor::Yellow,
                kind: AnnotationKind::Note,
                text: "A highlighted line.".into(),
                note: Some("First line of the note.\nSecond line.".into()),
                chapter_title: Some("Chapter One".into()),
                chapter_index: Some(1),
                chapter_progress: 0.4,
                created: Some(Timestamp(1_700_000_000_000)),
                modified: Some(Timestamp(1_700_000_000_000)),
                context: Some(AnnotationContext {
                    before: "The paragraph before.\nThe start of the paragraph. ".into(),
                    after: "¹ The rest.".into(),
                    notes: vec![ryn_api::Footnote {
                        label: "¹".into(),
                        text: "A footnote.".into(),
                        place: Some(ryn_api::LabelPlace::After(0)),
                    }],
                }),
                anchor: None,
                location: None,
                page: Some(ryn_api::PageNumber::Print("142".into())),
            }],
            files: vec![],
            extra: BTreeMap::new(),
            voice: BookVoice::default(),
            review_spoilers: false,
            service_reviews: Vec::new(),
            service_progress: Vec::new(),
            word_count_at: None,
            metadata_fetched: None,
            origin: Default::default(),
            time_left_seconds: None,
            comic: None,
            section: Default::default(),
        })
    }
    /// Adds a book for each file, titled by the file stem. A stem that is already a
    /// title is a duplicate of that book.
    fn add_books(&self, _: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        let names: Vec<String> = files
            .iter()
            .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        self.record(format!("add {}", names.join(", ")));
        let mut books = self.books.lock().unwrap();
        let mut report = AddReport::default();
        for file in files {
            let title = file.file_stem().unwrap().to_string_lossy().into_owned();
            if let Some(existing) = books.iter().find(|b| b.title == title) {
                report.duplicates.push((file.clone(), existing.id));
                continue;
            }
            let id = books.iter().map(|b| b.id.0).max().unwrap_or(0) + 1;
            books.push(row(id, &title, "Someone", "eng", None));
            report.added.push(BookId(id));
        }
        Ok(report)
    }
    fn remove_book(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        unsupported()
    }
    fn book_file(&self, _: &LibraryId, _: BookId) -> ApiResult<PathBuf> {
        unsupported()
    }
    fn set_status(
        &self,
        _: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.record(format!("status {book} {status:?}"));
        for b in self
            .books
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|b| b.id == book)
        {
            b.status = status;
        }
        Ok(())
    }
    fn set_shelf(&self, _: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.record(format!("shelf {book} {shelf} {on}"));
        Ok(())
    }
    fn set_rating(&self, _: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.record(format!("rating {book} {rating:?}"));
        for b in self
            .books
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|b| b.id == book)
        {
            b.rating = rating;
        }
        Ok(())
    }
    fn set_review(&self, _: &LibraryId, book: BookId, review: Option<String>) -> ApiResult<()> {
        self.record(format!("review {book} {review:?}"));
        Ok(())
    }
    fn record_progress(&self, _: &LibraryId, _: BookId, _: f32) -> ApiResult<()> {
        Ok(())
    }
    fn fetch_metadata(&self, _: &LibraryId, _: BookId) -> ApiResult<FetchReport> {
        unsupported()
    }
    fn book_voice(&self, _: &LibraryId, _: BookId) -> ApiResult<BookVoice> {
        Ok(BookVoice {
            automatic: Some("en-AU".into()),
            source: Some(VoiceSource::Setting),
            chosen: None,
        })
    }
    fn voices(&self, _: &str) -> ApiResult<Vec<String>> {
        Ok(["en-AU", "en-GB", "en-US"].map(String::from).to_vec())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<ryn_api::SpeakSettings> {
        let heart = ryn_api::VoiceOption {
            id: "natural-heart".into(),
            name: "Heart".into(),
            tag: "en-US".into(),
            accent: "American".into(),
            quality: ryn_api::VoiceQuality::Natural,
            pack: "natural".into(),
            ready: true,
            prepares_ahead: false,
        };
        let fable = ryn_api::VoiceOption {
            id: "natural-fable".into(),
            name: "Fable".into(),
            tag: "en-GB".into(),
            accent: "British".into(),
            ..heart.clone()
        };
        Ok(ryn_api::SpeakSettings {
            languages: vec![ryn_api::SpeakLanguage {
                language: "en".into(),
                voice: Some(heart.clone()),
                chosen: false,
                voices: vec![heart, fable],
                offer: None,
            }],
            ..ryn_api::SpeakSettings::default()
        })
    }
    fn edit_details(&self, _: &LibraryId, book: BookId, edit: &BookEdit) -> ApiResult<EditReport> {
        if let Some(voice) = &edit.voice {
            self.record(format!("voice {voice:?}"));
        }
        self.record(format!("edit {:?} {:?}", edit.title, edit.authors));
        let mut books = self.books.lock().unwrap();
        let row = books.iter_mut().find(|b| b.id == book).unwrap();
        let mut changed = Vec::new();
        if let Some(title) = &edit.title {
            row.title = title.clone();
            changed.push("title".to_owned());
        }
        if let Some(authors) = &edit.authors {
            row.authors = authors.clone();
            changed.push("authors".to_owned());
        }
        Ok(EditReport {
            changed_fields: changed,
        })
    }
    fn count_words(&self, _: &LibraryId, _: BookId) -> ApiResult<WordCountReport> {
        unsupported()
    }
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        Ok(self.device.lock().unwrap().clone())
    }
    fn send_to_device(&self, _: &LibraryId, _: &[BookId]) -> ApiResult<SendReport> {
        unsupported()
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(self.device.lock().unwrap().clone().into_iter().collect())
    }
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        let device = self.device.lock().unwrap().clone();
        let mut known = self.known.lock().unwrap().clone();
        for record in &mut known {
            record.connected = device
                .as_ref()
                .filter(|d| d.key.as_deref() == Some(record.key.as_str()))
                .map(|d| d.mount_point.clone());
        }
        Ok(known)
    }
    fn preview_device_sync(
        &self,
        _: &LibraryId,
        device: &std::path::Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        self.record(format!("preview {} {direction:?}", device.display()));
        let mut previews = self.previews.lock().unwrap();
        *previews += 1;
        let version = |note: Option<&str>, color| HighlightVersion {
            note: note.map(str::to_owned),
            color,
        };
        let row = |id: u32, book: u64, title: &str, item| SyncRow {
            id,
            book: BookId(book),
            book_title: title.into(),
            item,
            target_newer: id == 2,
            target_modified: None,
            moves_back: false,
            device_ahead: false,
        };
        Ok(SyncPreview {
            id: *previews,
            direction,
            device_name: "Kobo Libra Colour".into(),
            rows: vec![
                row(
                    1,
                    1,
                    "Dune",
                    SyncItem::AddHighlight {
                        text: "Fear is the mind-killer.".into(),
                        version: version(Some("The litany"), HighlightColor::Pink),
                    },
                ),
                row(
                    2,
                    1,
                    "Dune",
                    SyncItem::TargetOnlyHighlight {
                        text: "The spice must flow.".into(),
                        version: version(None, HighlightColor::Yellow),
                    },
                ),
                row(
                    3,
                    9,
                    "அறம்",
                    SyncItem::Field {
                        field: SyncField::Progress,
                        from: Some("80 % · last read 2027-01-15".into()),
                        to: "30 % · last read 2026-01-01".into(),
                    },
                ),
            ],
            notes: vec!["Emma: “A quote”: the highlight has no anchor".into()],
            left_out: vec![],
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            notice: None,
        })
    }
    fn apply_device_sync(
        &self,
        _: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        self.record(format!(
            "apply {preview} merge={} unchecked={:?}",
            choices.merge, choices.unchecked
        ));
        Ok(SyncReport {
            highlights_added: 1,
            ..SyncReport::default()
        })
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        if self.device.lock().unwrap().is_none() {
            return Err(ApiError::new(
                ErrorKind::NotConnected,
                "No device is connected.",
            ));
        }
        Ok(DeviceContents {
            in_library: vec![BookId(1), BookId(9)],
            not_in_library: vec![DeviceBookInfo {
                title: "A Stranger".into(),
                author: Some("Someone".into()),
                path: "Books/A Stranger.epub".into(),
                on_card: false,
                percent_read: Some(10.0),
                in_device_database: true,
                size: None,
            }],
            registered: None,
            not_yet_added: 0,
        })
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(*self.options.lock().unwrap())
    }
    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.record(format!("options {}", options.skip_finished_when_reopened));
        *self.options.lock().unwrap() = options;
        Ok(())
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(vec![ServiceInfo {
            id: "goodreads".into(),
            name: "Goodreads".into(),
            connected: false,
            last_synced: None,
            developer_key: ryn_api::DeveloperKeyState::Configured,
        }])
    }
    fn begin_connect(&self, _: &str) -> ApiResult<AuthStart> {
        unsupported()
    }
    fn finish_connect(&self, _: &str) -> ApiResult<()> {
        unsupported()
    }
    fn sync_service(
        &self,
        _: &LibraryId,
        _: &str,
        _: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        unsupported()
    }
    fn search_book(&self, _: &LibraryId, book: BookId, query: &str) -> ApiResult<BookSearch> {
        self.record(format!("search book {book} {query}"));
        Ok(BookSearch {
            query: query.to_owned(),
            matches: fake_matches(query),
        })
    }
    fn match_contexts(
        &self,
        _: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.record(format!("contexts {book} {}", matches.len()));
        Ok(matches
            .iter()
            .map(|m| MatchContext {
                before: "…".into(),
                text: format!("{}–{}", m.start, m.end),
                after: "…".into(),
                chapter_title: Some(format!("Chapter {}", m.chapter + 1)),
                percent: m.chapter as f32 * 50.0,
            })
            .collect())
    }
    fn open_reader(&self, _: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.record(format!("open reader {book}"));
        Ok(ReaderBook {
            opened_from_device: None,
            book,
            bookmarks: Vec::new(),
            title: "Dune".into(),
            chapters: (0..self.chapter_count()).map(chapter_path).collect(),
            chapter_lengths: (0..self.chapter_count())
                .map(|i| self.chapter(i).length)
                .collect(),
            toc: vec![
                TocEntry {
                    title: "Chapter 1".into(),
                    depth: 0,
                    chapter: 0,
                    offset: 0,
                },
                TocEntry {
                    title: "Chapter 2".into(),
                    depth: 0,
                    chapter: 1,
                    offset: 0,
                },
            ],
            position: self.position.lock().unwrap().clone(),
            // No language: the checks of the selection count on lines that start a
            // word, so the reader does not hyphenate.
            language: None,
        })
    }
    fn reader_chapter(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<RenderChapter> {
        if index >= self.chapter_count() {
            return Err(ApiError::not_found("no chapter"));
        }
        let mut chapter = self.chapter(index);
        if index == 1
            && let Some(path) = self.picture.lock().unwrap().clone()
        {
            chapter.blocks.push(RenderBlock::Image(ImageBlock {
                path,
                width: Some(400),
                height: Some(300),
                alt: None,
                offset: chapter.length - 1,
                ..ImageBlock::default()
            }));
        }
        chapter.highlights.extend(
            self.highlights
                .lock()
                .unwrap()
                .iter()
                .filter(|(c, _)| *c == index)
                .map(|(_, h)| h.clone()),
        );
        Ok(chapter)
    }
    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.record(format!("position {} {}", position.chapter, position.offset));
        *self.position.lock().unwrap() = Some(position.clone());
        Ok(())
    }
    fn close_reader(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.record(format!("close reader {}", book.0));
        Ok(())
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(*self.reader_settings.lock().unwrap())
    }
    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.record(format!("reader settings {:?}", settings.page_turn));
        *self.reader_settings.lock().unwrap() = settings;
        Ok(())
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        Ok(*self.appearance.lock().unwrap())
    }
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.record(format!("accent {:?}", appearance.accent));
        *self.appearance.lock().unwrap() = appearance;
        Ok(())
    }
    fn create_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        self.record(format!(
            "create {} {}..{} {:?} {:?}",
            highlight.chapter, highlight.start, highlight.end, highlight.color, highlight.note
        ));
        let mut highlights = self.highlights.lock().unwrap();
        let id = format!("mac-{}", highlights.len() + 1);
        highlights.push((
            highlight.chapter,
            PlacedHighlight {
                id: id.clone(),
                start: highlight.start,
                end: highlight.end,
                color: highlight.color,
                note: highlight.note.clone(),
            },
        ));
        Ok(Annotation {
            id,
            source: SOURCE_MAC.into(),
            kind: AnnotationKind::Highlight,
            color: highlight.color,
            text: String::new(),
            note: highlight.note.clone(),
            chapter_title: None,
            chapter_index: Some(highlight.chapter),
            chapter_progress: 0.0,
            created: None,
            modified: None,
            context: None,
            anchor: None,
            location: None,
            page: None,
        })
    }
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        // The record names the note and the colour after the change, as the core stores them.
        let mut after = change.applied(None, HighlightColor::default());
        for (_, highlight) in self.highlights.lock().unwrap().iter_mut() {
            if highlight.id == id {
                after = change.applied(highlight.note.clone(), highlight.color);
                highlight.note = after.0.clone();
                highlight.color = after.1;
            }
        }
        let (note, color) = after;
        self.record(format!("update {id} {note:?} {color:?}"));
        Ok(())
    }
    fn delete_highlight(&self, _: &LibraryId, _: BookId, id: &str) -> ApiResult<()> {
        self.record(format!("delete {id}"));
        self.highlights.lock().unwrap().retain(|(_, h)| h.id != id);
        Ok(())
    }
    /// The word at the position, and the word with the next one as a phrase before it.
    fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<Lookup>> {
        let chars: Vec<char> = paragraph.chars().collect();
        let at = position as usize;
        if !chars.get(at).is_some_and(|c| c.is_alphanumeric()) {
            return Ok(None);
        }
        let word_at = |mut i: usize| {
            while i > 0 && chars[i - 1].is_alphanumeric() {
                i -= 1;
            }
            let mut end = i;
            while end < chars.len() && chars[end].is_alphanumeric() {
                end += 1;
            }
            i..end
        };
        let word = word_at(at);
        self.record(format!("look up {}..{}", word.start, word.end));
        let reading = |range: std::ops::Range<usize>| {
            let text: String = chars[range.clone()].iter().collect();
            Reading {
                text: text.clone(),
                start: range.start as u32,
                end: range.end as u32,
                entry: Some(Entry {
                    headword: text.clone(),
                    source: "Fake".into(),
                    ..Entry::default()
                }),
                saved: self.saved(&text),
            }
        };
        let mut readings = Vec::new();
        if chars.get(word.end) == Some(&' ')
            && chars.get(word.end + 1).is_some_and(|c| c.is_alphanumeric())
        {
            let next = word_at(word.end + 1);
            readings.push(reading(word.start..next.end));
        }
        readings.push(reading(word));
        Ok(Some(Lookup {
            source: "Fake".into(),
            sources: vec!["Fake".into(), "Second".into()],
            readings,
        }))
    }
    fn look_up_in(
        &self,
        paragraph: &str,
        position: u32,
        source: &str,
    ) -> ApiResult<Option<Lookup>> {
        self.record(format!("look up in {source}"));
        let found = self.look_up(paragraph, position)?;
        Ok(found.map(|mut lookup| {
            lookup.source = source.into();
            lookup.sources = vec![source.into(), "Fake".into()];
            lookup
        }))
    }
    fn save_word(&self, term: &str, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.record(format!("save word {term} {book}"));
        self.words.lock().unwrap().push((term.to_owned(), book));
        Ok(())
    }
    fn remove_words(&self, terms: &[String]) -> ApiResult<()> {
        self.record(format!("remove words {}", terms.join(", ")));
        let keys: Vec<String> = terms.iter().map(|t| word_key(t)).collect();
        self.words
            .lock()
            .unwrap()
            .retain(|(t, _)| !keys.contains(&word_key(t)));
        Ok(())
    }
    /// Speaks until the speech is stopped, a new one starts, or a test ends it.
    fn speak(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()> {
        let book = book.map_or("-".to_owned(), |b| b.book.to_string());
        self.record(format!("speak {text} {book}"));
        let mut turn = self.speech.lock().unwrap();
        *turn += 1;
        let mine = *turn;
        self.speech_changed.notify_all();
        let start = Instant::now();
        while *turn == mine && start.elapsed() < Duration::from_secs(20) {
            turn = self
                .speech_changed
                .wait_timeout(turn, Duration::from_millis(50))
                .unwrap()
                .0;
        }
        Ok(())
    }
    fn stop_speaking(&self) -> ApiResult<()> {
        self.record("stop speaking".into());
        self.finish_speech();
        Ok(())
    }
    fn my_words(&self, _: Option<&WordBook>) -> ApiResult<MyWords> {
        let words = self.words.lock().unwrap();
        let groups = words
            .iter()
            .rev()
            .map(|(term, book)| WordGroup {
                headword: term.clone(),
                entry: None,
                terms: vec![SavedWord {
                    term: term.clone(),
                    book: Some(WordBook {
                        library: LibraryId("lib".into()),
                        book: *book,
                    }),
                    book_title: Some("Dune".into()),
                    saved_at: Timestamp(1_790_000_000_000),
                }],
            })
            .collect();
        Ok(MyWords {
            groups,
            books: Vec::new(),
            total: words.len() as u32,
        })
    }
}

impl FakeBackend {
    fn saved(&self, term: &str) -> bool {
        let key = word_key(term);
        self.words
            .lock()
            .unwrap()
            .iter()
            .any(|(t, _)| word_key(t) == key)
    }
}
