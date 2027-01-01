use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::{Entity, Role, TestAppContext, VisualTestContext};
use ryn_api::health::*;
use ryn_api::*;
use ryn_ui::window::{LibraryWindow, Menu};
use ryn_view::edit::{EditForm, Field};
use ryn_view::health::EditFrom;
use ryn_view::many::ManyField;
use ryn_view::state::Screen;

const AWAY: &str = "The study is away.";
pub const FOUND: &str = "/covers/found.jpg";
pub const NEW: &str = "/covers/new.jpg";

#[derive(Default)]
pub enum Load {
    #[default]
    Answers,
    Fails,
    /// The other computer is away, and the app has only these details.
    Copy(Box<BookDetail>),
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Save {
    #[default]
    Answers,
    LosesItsAnswer,
    Refused,
}

#[derive(Default)]
pub struct TheLibrary {
    pub jobs: Mutex<Vec<Job>>,
    pub books: Mutex<Vec<BookDetail>>,
    load: Mutex<Load>,
    save: Mutex<Save>,
    pub lookups: Mutex<u32>,
    pub book_loads: Mutex<u32>,
    pub many_loads: Mutex<u32>,
    pub lists_without_a_book: Mutex<u32>,
    /// The next load read the book already when it runs this.
    pub during_load: DuringCall,
    /// The next save stores its values when all other work is done.
    slow_save: SlowCall,
}

fn set_cover(detail: &mut BookDetail, path: &str) {
    detail.row.cover_path = Some(path.into());
    detail.row.thumb_path = Some(path.into());
}

impl TheLibrary {
    pub fn book_now(&self) -> BookDetail {
        self.books.lock().unwrap()[0].clone()
    }

    pub fn loads(&self, load: Load) {
        *self.load.lock().unwrap() = load;
    }

    pub fn write(&self, book: BookId, change: impl FnOnce(&mut BookDetail)) {
        let mut books = self.books.lock().unwrap();
        change(books.iter_mut().find(|d| d.row.id == book).unwrap());
    }

    pub fn edit(&self, book: BookId, edit: &BookEdit) {
        let mut books = self.books.lock().unwrap();
        let detail = books.iter_mut().find(|d| d.row.id == book).unwrap();
        let edit = edit.clone();
        if let Some(Some(_)) = edit.cover {
            set_cover(detail, NEW);
        }
        let row = &mut detail.row;
        row.title = edit.title.unwrap_or_else(|| row.title.clone());
        row.authors = edit.authors.unwrap_or_else(|| row.authors.clone());
        row.series = edit.series.unwrap_or_else(|| row.series.clone());
        detail.genres = edit.genres.unwrap_or_else(|| detail.genres.clone());
        detail.tags = edit.tags.unwrap_or_else(|| detail.tags.clone());
        let publisher = detail.publisher.clone();
        detail.publisher = edit.publisher.unwrap_or(publisher);
        let description = detail.description.clone();
        detail.description = edit.description.unwrap_or(description);
    }
}

impl PartialBackend for TheLibrary {
    fn services(&self) -> ryn_api::ApiResult<Vec<ryn_api::ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        let books = self.books.lock().unwrap();
        let text = query.filter.text.as_deref().unwrap_or_default();
        let found = books.iter().filter(|book| book.row.title.contains(text));
        let rows: Vec<BookRow> = found.map(|book| book.row.clone()).collect();
        if rows.is_empty() {
            *self.lists_without_a_book.lock().unwrap() += 1;
        }
        Ok(rows)
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        let mut connection = Connection::this_mac("This Mac");
        if matches!(*self.load.lock().unwrap(), Load::Copy(_)) {
            connection.state = LinkState::Unreachable;
            connection.message = Some(AWAY.into());
        }
        Ok(connection)
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        match &*self.load.lock().unwrap() {
            Load::Answers => {}
            Load::Fails => return Err(ApiError::other("the load failed")),
            Load::Copy(copy) => return Ok(copy.as_ref().clone()),
        }
        *self.book_loads.lock().unwrap() += 1;
        let books = self.books.lock().unwrap().clone();
        let during = self.during_load.lock().unwrap().take();
        if let Some(during) = during {
            during();
        }
        let found = books.into_iter().find(|detail| detail.row.id == book);
        found.ok_or_else(|| ApiError::not_found("no book"))
    }
    fn edit_details(&self, _: &LibraryId, book: BookId, edit: &BookEdit) -> ApiResult<EditReport> {
        let slow = self.slow_save.lock().unwrap().take();
        if let Some(executor) = slow {
            executor.run_until_parked();
        }
        let save = *self.save.lock().unwrap();
        if save == Save::Refused {
            return Err(ApiError::other("the library refused the save"));
        }
        self.edit(book, edit);
        if save == Save::LosesItsAnswer {
            return Err(ApiError::new(ErrorKind::Network, "no answer came"));
        }
        Ok(EditReport {
            changed_fields: vec!["title".into()],
        })
    }
    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }
    fn fetch_metadata(&self, _: &LibraryId, book: BookId) -> ApiResult<FetchReport> {
        self.write(book, |detail| detail.genres.push("Classics".into()));
        Ok(FetchReport {
            changed_fields: vec!["genres".into()],
            ..FetchReport::default()
        })
    }
    fn apply_fix(&self, _: &LibraryId, changes: &[FixChange]) -> ApiResult<()> {
        for change in changes {
            self.write(change.book, |detail| {
                detail.row.authors.clone_from(&change.authors)
            });
        }
        Ok(())
    }
    fn merge_duplicates(&self, _: &LibraryId, merge: &BookMerge) -> ApiResult<()> {
        self.write(merge.keep, |detail| detail.tags.push("tea".into()));
        let mut books = self.books.lock().unwrap();
        books.retain(|detail| !merge.others.contains(&detail.row.id));
        Ok(())
    }
    fn apply_found_details(&self, _: JobId, picks: &[FieldPick]) -> ApiResult<AppliedFound> {
        let mut books: Vec<BookId> = picks.iter().map(|pick| pick.book).collect();
        books.dedup();
        for book in books {
            self.write(book, |detail| detail.genres.push("Classics".into()));
        }
        Ok(AppliedFound {
            saved: picks.len() as u32,
            ..AppliedFound::default()
        })
    }
    fn apply_found_covers(&self, _: JobId, books: &[BookId]) -> ApiResult<AppliedFound> {
        for book in books {
            self.write(*book, |detail| set_cover(detail, FOUND));
        }
        Ok(AppliedFound {
            saved: books.len() as u32,
            ..AppliedFound::default()
        })
    }
    fn books_details(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<BooksDetails> {
        if !matches!(*self.load.lock().unwrap(), Load::Answers) {
            return Err(ApiError::other("the load failed"));
        }
        *self.many_loads.lock().unwrap() += 1;
        let mut details = self.books.lock().unwrap().clone();
        let during = self.during_load.lock().unwrap().take();
        if let Some(during) = during {
            during();
        }
        details.retain(|detail| books.contains(&detail.row.id));
        Ok(BooksDetails::of(&details))
    }
    fn edit_books(
        &self,
        _: &LibraryId,
        books: &[BookId],
        edit: &BooksEdit,
    ) -> ApiResult<BooksEditReport> {
        let mut details = self.books.lock().unwrap();
        for detail in details.iter_mut().filter(|d| books.contains(&d.row.id)) {
            if let Some(tags) = &edit.tags {
                detail.tags = tags.apply(&detail.tags);
            }
        }
        let count = books.len() as u32;
        Ok(BooksEditReport {
            books_changed: count,
            records: count,
        })
    }
    fn library_health(&self, _: &LibraryId) -> ApiResult<LibraryHealth> {
        let checks = Check::ALL.iter().map(|check| CheckCount {
            check: *check,
            count: 1,
            ignored: 0,
        });
        Ok(LibraryHealth {
            checks: checks.collect(),
            ..LibraryHealth::default()
        })
    }
    fn health_findings(&self, _: &LibraryId, check: Check) -> ApiResult<Findings> {
        Ok(Findings {
            check,
            findings: vec![Finding {
                row: self.book_now().row,
                detail: "330 × 500".into(),
            }],
            total: 1,
            ignored: 0,
            settled: 0,
            ignored_findings: Vec::new(),
        })
    }
    fn set_review(&self, _: &LibraryId, book: BookId, review: Option<String>) -> ApiResult<()> {
        self.write(book, |detail| detail.review = review);
        Ok(())
    }
    fn fetch_taller_cover(&self, _: &LibraryId, _: BookId) -> ApiResult<Option<CoverImage>> {
        Ok(Some(CoverImage {
            bytes: vec![1],
            extension: "jpg".into(),
            width: 800,
            height: 1200,
            origin: CoverOrigin::Fetched("google".into()),
            replaces: None,
        }))
    }
    fn lookup_metadata(
        &self,
        _: &LibraryId,
        _: BookId,
        _: Option<&FetchQuery>,
    ) -> ApiResult<MetadataLookup> {
        *self.lookups.lock().unwrap() += 1;
        Err(ApiError::other("no details"))
    }
}

pub fn open_page_of(
    cx: &mut TestAppContext,
) -> (
    Arc<TheLibrary>,
    Entity<LibraryWindow>,
    &mut VisualTestContext,
) {
    open_page_with(cx, |_| {})
}

pub fn open_page_with(
    cx: &mut TestAppContext,
    change: fn(&mut BookDetail),
) -> (
    Arc<TheLibrary>,
    Entity<LibraryWindow>,
    &mut VisualTestContext,
) {
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.tags = vec!["sea".into()];
    change(&mut book);
    let other = detail(row(2, "Persuasion", &["Jane Austen"]));
    let library = Arc::new(TheLibrary {
        books: Mutex::new(vec![book, other]),
        ..TheLibrary::default()
    });
    let backend: Arc<dyn Backend> = library.clone();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(1280.), gpui::px(800.)),
        true,
        move |window, cx| LibraryWindow::new(backend, window, cx),
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    (library, view, vcx)
}

type Change = fn(&mut EditForm);
type Stored = fn(&BookDetail) -> String;

fn add(form: &mut EditForm, field: Field, name: &str) {
    let _ = form.add_name(&field, name);
}

/// The save ends, and the page did not load the book again yet.
pub fn save(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    view.update_in(vcx, |v, window, cx| v.save_edit(window, cx));
    until_the_save_ends(view, vcx);
}

pub fn change_and_save(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, change: Change) {
    view.update_in(vcx, |v, window, cx| {
        change(v.edit_form_mut().expect("the sheet"));
        v.edit_changed(cx);
        v.save_edit(window, cx);
    });
    until_the_save_ends(view, vcx);
}

fn until_the_save_ends(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    while view.read_with(vcx, |v, _| v.edit_open()) {
        assert!(vcx.executor().tick(), "the save does not end");
    }
}

pub fn open_edit(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.open_edit(window, cx));
}

type AfterASave = (&'static str, Change, Change, Stored, &'static str);

const AFTER_A_SAVE: [AfterASave; 6] = [
    (
        "tags",
        |f| add(f, Field::Tags, "tea"),
        |f| add(f, Field::Tags, "gulls"),
        |d| d.tags.join(", "),
        "sea, tea, gulls",
    ),
    (
        "genres",
        |f| add(f, Field::Genres, "Classics"),
        |f| add(f, Field::Genres, "Satire"),
        |d| d.genres.join(", "),
        "Fiction, Classics, Satire",
    ),
    (
        "authors",
        |f| add(f, Field::Authors, "Ova Lind"),
        |f| add(f, Field::Authors, "Ada Pike"),
        |d| d.row.authors.join(", "),
        "George Eliot, Ova Lind, Ada Pike",
    ),
    (
        "the series and its number",
        |f| f.values.series = "Provincial Life".into(),
        |f| f.values.number = "2".into(),
        |d| format!("{:?}", d.row.series.as_ref().map(|s| (&s.name, s.index))),
        r#"Some(("Provincial Life", 2.0))"#,
    ),
    (
        "the description",
        |f| f.values.description.push_str(" With tea."),
        |f| f.values.description.push_str(" And gulls."),
        |d| d.description.clone().unwrap_or_default(),
        "A short description. With tea. And gulls.",
    ),
    (
        "two fields",
        |f| f.values.title = "Middlemarch, again".into(),
        |f| f.values.publisher = "Penguin".into(),
        |d| format!("{}, {:?}", d.row.title, d.publisher),
        r#"Middlemarch, again, Some("Penguin")"#,
    ),
];

#[test]
fn a_sheet_that_opens_directly_after_a_save_keeps_the_saved_values() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    change_and_save(&view, vcx, |f| {
        AFTER_A_SAVE.iter().for_each(|(_, first, ..)| first(f))
    });
    open_edit(&view, vcx);
    change_and_save(&view, vcx, |f| {
        AFTER_A_SAVE.iter().for_each(|(_, _, second, ..)| second(f))
    });
    settle(vcx);
    for (what, _, _, stored, wanted) in AFTER_A_SAVE {
        assert_eq!(stored(&library.book_now()), wanted, "{what}");
    }
}

pub fn add_tag(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, tag: &'static str) {
    view.update_in(vcx, |v, _, cx| {
        add(v.edit_form_mut().expect("the sheet"), Field::Tags, tag);
        v.edit_changed(cx);
    });
}

pub fn tags_of_the_sheet(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> Option<String> {
    view.read_with(vcx, |v, _| v.edit_form().map(|f| f.values.tags.join(", ")))
}

fn said(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        notices.message.clone().filter(|_| notices.is_error)
    })
}

fn press_menu_item(vcx: &mut VisualTestContext, item: &str) {
    let nodes = tree(vcx);
    let (id, _) = find_with_id(&nodes, Role::MenuItem, item).expect("the item");
    a11y_press(vcx, id);
}

fn save_and_keep_the_old_page(
    library: &TheLibrary,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    tag: &'static str,
) {
    open_edit(view, vcx);
    add_tag(view, vcx, tag);
    save(view, vcx);
    library.loads(Load::Fails);
    settle(vcx);
    library.loads(Load::Answers);
}

#[test]
fn a_sheet_after_a_save_of_many_books_keeps_the_saved_tags() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    update(&view, vcx, |v, window, cx| {
        for book in [1, 2] {
            v.state.selection.toggle(BookId(book));
        }
        v.open_edit_many(window, cx);
    });
    view.update_in(vcx, |v, window, cx| {
        let form = v.many_form_mut().expect("the sheet for many books");
        form.add_name(ManyField::Tags, "tea");
        v.many_changed(cx);
        v.save_many(window, cx);
    });
    library.loads(Load::Fails);
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    library.loads(Load::Answers);
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("tea"));
}

#[test]
fn no_sheet_opens_with_old_values_if_the_load_after_a_save_fails() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    library.loads(Load::Fails);
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx), None);
    assert_eq!(
        said(&view, vcx).as_deref(),
        Some("The details of the book did not load. the load failed")
    );

    library.loads(Load::Answers);
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert_eq!(tags_of_the_sheet(&view, vcx), None, "the wait ended");
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
}

fn after_the_failed_load() -> String {
    format!("The details of the book did not load. the load failed {AWAY}")
}

#[test]
fn no_sheet_opens_with_the_offline_copy_from_before_a_save() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let before = Box::new(library.book_now());
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    library.loads(Load::Copy(before));
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx), None);
    assert_eq!(said(&view, vcx), Some(after_the_failed_load()));

    library.loads(Load::Answers);
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
}

#[test]
fn library_health_opens_no_sheet_with_the_offline_copy_from_before_a_save() {
    for saved in [true, false] {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        let before = Box::new(library.book_now());
        if saved {
            save_and_keep_the_old_page(&library, &view, vcx, "tea");
        }
        update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
        library.loads(Load::Copy(before));
        update(&view, vcx, |v, window, cx| {
            v.edit_from_health(BookId(1), EditFrom::Plain, window, cx)
        });
        let shown = tags_of_the_sheet(&view, vcx);
        let wanted = (!saved).then_some("sea");
        assert_eq!(shown.as_deref(), wanted, "after a save: {saved}");
        let wanted = saved.then(after_the_failed_load);
        assert_eq!(said(&view, vcx), wanted, "after a save: {saved}");
    }
}

#[test]
fn a_sheet_with_no_save_before_it_opens_with_the_offline_copy() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    library.loads(Load::Copy(Box::new(library.book_now())));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    open_edit(&view, vcx);
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea"));
}

#[test]
fn a_sheet_after_a_save_that_failed_shows_what_the_library_holds() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    for (answer, tag, typed, wanted) in [
        (Save::LosesItsAnswer, "tea", "sea, tea", "sea, tea"),
        (Save::Refused, "gulls", "sea, tea, gulls", "sea, tea"),
    ] {
        *library.save.lock().unwrap() = answer;
        add_tag(&view, vcx, tag);
        update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
        let kept = tags_of_the_sheet(&view, vcx);
        assert_eq!(kept.as_deref(), Some(typed), "{answer:?}: the sheet stays");
        update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
        open_edit(&view, vcx);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some(wanted), "{answer:?}");
    }
}

#[test]
fn a_sheet_that_opens_while_a_save_runs_waits_for_the_end_of_the_save() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    for (answer, slow, tag, wanted) in [
        (Save::Answers, false, "tea", "sea, tea"),
        (Save::Answers, true, "gulls", "sea, tea, gulls"),
        (Save::LosesItsAnswer, true, "rain", "sea, tea, gulls, rain"),
        (Save::Refused, true, "ships", "sea, tea, gulls, rain"),
    ] {
        *library.save.lock().unwrap() = answer;
        *library.slow_save.lock().unwrap() = slow.then(|| vcx.executor());
        view.update_in(vcx, |v, window, cx| {
            add(v.edit_form_mut().expect("the sheet"), Field::Tags, tag);
            v.edit_changed(cx);
            v.save_edit(window, cx);
            v.close_edit(window, cx);
        });
        view.update_in(vcx, |v, window, cx| {
            v.open_edit(window, cx);
            assert!(!v.edit_open(), "the save still runs");
        });
        settle(vcx);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some(wanted), "{answer:?}, slow: {slow}");
    }
}

#[test]
fn a_tag_of_another_computer_between_two_sheets_stays() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    add_tag(&view, vcx, "tea");
    save(&view, vcx);
    let of_the_other = BookEdit {
        tags: Some(vec!["sea".into(), "tea".into(), "ships".into()]),
        ..BookEdit::default()
    };
    library.edit(BookId(1), &of_the_other);
    open_edit(&view, vcx);
    add_tag(&view, vcx, "gulls");
    save(&view, vcx);
    assert_eq!(library.book_now().tags, ["sea", "tea", "ships", "gulls"]);
}

#[test]
fn the_section_menu_starts_after_the_wait() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    update(&view, vcx, |v, window, cx| v.change_section(window, cx));
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::Section));
}

#[test]
fn the_metadata_search_starts_after_the_wait() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    update(&view, vcx, |v, window, cx| v.fetch_into_edit(window, cx));
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
    assert_eq!(*library.lookups.lock().unwrap(), 1);
}

#[test]
fn the_edit_key_on_a_book_of_the_library_after_a_save_shows_the_saved_values() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    a11y_focus_on(vcx, "Middlemarch");
    press(vcx, &shortcut("cmd-e"));
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
    update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, Screen::Library, "the closed sheet gives it back");
}

#[test]
fn edit_details_of_a_book_of_the_library_after_a_save_shows_the_saved_values() {
    the_menu_after_a_save_shows_the_saved_values("Edit details", 0);
}

#[test]
fn fetch_details_of_a_book_of_the_library_after_a_save_shows_the_saved_values() {
    the_menu_after_a_save_shows_the_saved_values("Fetch details", 1);
}

fn the_menu_after_a_save_shows_the_saved_values(item: &str, lookups: u32) {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    a11y_focus_on(vcx, "Middlemarch");
    library.loads(Load::Fails);
    press(vcx, "shift-f10");
    library.loads(Load::Answers);
    press_menu_item(vcx, item);
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
    assert_eq!(*library.lookups.lock().unwrap(), lookups);
    update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, Screen::Library);
}

/// The menu of a series is a menu of the page of its book, and the page leaves with that menu.
#[test]
fn the_menu_of_a_series_after_a_save_opens_a_sheet_with_the_saved_values() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    save_and_keep_the_old_page(&library, &view, vcx, "tea");
    {
        let mut books = library.books.lock().unwrap();
        let rows: Vec<BookRow> = books.iter().map(|book| book.row.clone()).collect();
        books[0].row.series_group = Some(Box::new(SeriesGroup {
            name: "Middlemarch".into(),
            size: None,
            read: None,
            rows,
        }));
    }
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    a11y_focus_on(vcx, "Middlemarch");
    library.loads(Load::Fails);
    press(vcx, "shift-f10");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    library.loads(Load::Answers);
    press_menu_item(vcx, "Edit details");
    assert_eq!(tags_of_the_sheet(&view, vcx).as_deref(), Some("sea, tea"));
}

#[test]
fn a_sheet_that_waits_does_not_open_over_another_screen_or_the_reader() {
    type Leave = fn(&mut LibraryWindow, &mut gpui::Window, &mut gpui::Context<LibraryWindow>);
    let cases: [(&str, Leave); 2] = [
        ("the library", |v, _, cx| v.go(Screen::Library, cx)),
        ("the reader", |v, window, cx| v.open_reader(window, cx)),
    ];
    for (what, leave) in cases {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        save_and_keep_the_old_page(&library, &view, vcx, "tea");
        view.update_in(vcx, |v, window, cx| {
            v.open_edit(window, cx);
            leave(v, window, cx);
        });
        settle(vcx);
        assert_eq!(tags_of_the_sheet(&view, vcx), None, "{what}");
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        assert_eq!(tags_of_the_sheet(&view, vcx), None, "back from {what}");
    }
}

#[test]
fn a_quit_directly_after_the_second_save_waits_for_it() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    open_edit(&view, vcx);
    add_tag(&view, vcx, "tea");
    save(&view, vcx);
    open_edit(&view, vcx);
    add_tag(&view, vcx, "gulls");
    let may_close = view.update_in(vcx, |v, window, cx| {
        v.save_edit(window, cx);
        v.close_may_go_on(window, cx)
    });
    assert!(!may_close, "the save still runs");
    settle(vcx);
    assert_eq!(library.book_now().tags, ["sea", "tea", "gulls"]);
}
