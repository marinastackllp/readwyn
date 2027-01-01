use ryn_api::calls::*;
use ryn_api::edit_form::EditValues;
use ryn_api::{
    BookId, CoverImage, CoverOrigin, LibraryId, SheetOf, TypedChanges, TypedDetails, TypedOfMany,
    TypedOfOne,
};

use crate::two_computers::Computer;

fn sheet(books: &[u64]) -> SheetOf {
    SheetOf {
        library: LibraryId("home".into()),
        books: books.iter().copied().map(BookId).collect(),
    }
}

fn of_one(book: u64, title: &str) -> TypedDetails {
    let values = EditValues {
        title: title.into(),
        ..EditValues::default()
    };
    let cover = CoverImage {
        bytes: vec![0, 128, 255],
        extension: "png".into(),
        width: 1,
        height: 1,
        origin: CoverOrigin::default(),
        replaces: None,
    };
    TypedDetails {
        sheet: sheet(&[book]),
        changes: TypedChanges::One(Box::new(TypedOfOne {
            values,
            cover: Some(Some(cover)),
            // The user removed the spine.
            spine: Some(None),
            ..TypedOfOne::default()
        })),
    }
}

fn of_many() -> TypedDetails {
    TypedDetails {
        sheet: sheet(&[2, 1]),
        changes: TypedChanges::Many(Box::new(TypedOfMany {
            // The user took the language away.
            language: Some(None),
            ..TypedOfMany::default()
        })),
    }
}

fn keep(mac: &Computer, typed: &TypedDetails) {
    let kept = mac.client.keep_typed_details(&typed.sheet, Some(typed));
    kept.unwrap();
}

#[test]
fn the_typed_details_stay_on_the_disk_until_the_app_takes_them_off() {
    let mut mac = Computer::new();
    let file = mac.paths().app_support.join("typed-details.json");
    keep(&mac, &of_one(1, "Older"));
    keep(&mac, &of_many());
    keep(&mac, &of_one(1, "Newer"));
    mac.start_again();
    let typed = mac.client.typed_details().unwrap();
    assert_eq!(typed, [of_many(), of_one(1, "Newer")]);

    mac.client
        .keep_typed_details(&sheet(&[1, 2]), None)
        .unwrap();
    assert_eq!(mac.client.typed_details().unwrap(), [of_one(1, "Newer")]);
    mac.client.keep_typed_details(&sheet(&[1]), None).unwrap();
    assert!(!file.exists());
}

#[test]
fn a_damaged_file_of_typed_details_stays_beside_the_new_one() {
    let mac = Computer::new();
    let folder = &mac.paths().app_support;
    std::fs::write(folder.join("typed-details.json"), "[{").unwrap();
    assert!(mac.client.typed_details().is_err());
    keep(&mac, &of_one(1, "New"));
    assert_eq!(mac.client.typed_details().unwrap(), [of_one(1, "New")]);
    let names = std::fs::read_dir(folder).unwrap();
    let mut names = names.map(|entry| entry.unwrap().file_name());
    assert!(names.any(|name| {
        name.to_string_lossy()
            .starts_with("typed-details.json.damaged")
    }));
}
