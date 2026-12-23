//! An appearance that did not read at the start of the app stays stored: a change of the user
//! goes over the stored values, not over the default ones that the app showed
//! (`docs/storage.md`, "Faults of the computer").

use ryn_api::{Accent, Accessibility, LargerText, PartialBackend, Scheme};

use super::*;

/// The settings of a user whose next reads fail, as while another program holds the file.
struct Held {
    faults: Mutex<u32>,
    stored: Mutex<Appearance>,
}

impl Held {
    fn new(faults: u32) -> Held {
        Held {
            faults: Mutex::new(faults),
            stored: Mutex::new(of_the_user()),
        }
    }
}

impl PartialBackend for Held {
    fn appearance(&self) -> ApiResult<Appearance> {
        let mut faults = self.faults.lock();
        if *faults > 0 {
            *faults -= 1;
            return Err(ApiError::other("Another program holds the file."));
        }
        Ok(*self.stored.lock())
    }

    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        *self.stored.lock() = appearance;
        Ok(())
    }
}

fn of_the_user() -> Appearance {
    Appearance {
        scheme: Scheme::Dark,
        accent: Accent::Mint,
        accessibility: Accessibility {
            larger_text: LargerText::Percent150,
            stronger_contrast: Some(true),
            introduced: true,
            ..Accessibility::default()
        },
        ..Appearance::default()
    }
}

/// Each save of the app after the failed read stores only the values that the user changed,
/// also a value that goes back, from the library window and from the Settings window.
#[test]
fn a_change_after_a_failed_read_keeps_the_stored_appearance() {
    let backend = Held::new(1);
    let mut shown = stored_appearance(&backend);
    assert_eq!(shown, Appearance::default());

    shown.larger_covers = true;
    crate::library::actions::set_appearance(&backend, shown).unwrap();
    let mut expected = Appearance {
        larger_covers: true,
        ..of_the_user()
    };
    assert_eq!(*backend.stored.lock(), expected);

    shown.larger_covers = false;
    shown.accessibility.shapes = Some(true);
    set_appearance(&backend, shown).unwrap();
    expected.larger_covers = false;
    expected.accessibility.shapes = Some(true);
    assert_eq!(*backend.stored.lock(), expected);
}

/// While the file does not read, a change fails with the fault, and the next change stores
/// both.
#[test]
fn a_change_over_an_appearance_that_still_does_not_read_fails() {
    let backend = Held::new(2);
    let mut shown = stored_appearance(&backend);

    shown.accent = Accent::Ember;
    let error = set_appearance(&backend, shown).unwrap_err();
    assert_eq!(error.message, "Another program holds the file.");
    assert_eq!(*backend.stored.lock(), of_the_user());

    shown.group_series = true;
    set_appearance(&backend, shown).unwrap();
    assert_eq!(
        *backend.stored.lock(),
        Appearance {
            accent: Accent::Ember,
            group_series: true,
            ..of_the_user()
        }
    );
}
