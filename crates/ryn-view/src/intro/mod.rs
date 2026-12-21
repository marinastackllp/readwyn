//! The first run (`docs/ui/accessibility.md`, "The first run"): the sheet "Make Readwyn easy
//! for you" with the accessibility choices, then a short introduction of 6 slides. Help ›
//! Readwyn Introduction shows the slides again. "Skip" (on each slide but the last) and
//! Escape close the slides, at the first run too, as the last button does
//! (`design/quire/Introduction.dc.html`). The owner decided this on 2026-12-02
//! (`docs/ui/accessibility.md`, "The decisions of the owner"). Escape does nothing on the sheet
//! of the choices. Its quiet button "Skip introduction", left of "Next", ends the first run
//! there without the slides, as "Skip" of a slide does; the choices of the sheet stay
//! (`design/quire/FirstRunAccessibility.dc.html`).

pub mod actions;

use ryn_api::Accessibility;
use ryn_text::text;

/// What the picture of a slide shows: a crop of a screen of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// The search field and the first covers, the focus ring on one cover.
    Search,
    /// "Read" and the open menu of the "…" button (More actions) with "Send to device".
    BookMenu,
    /// The page, the "Aa" button (Text), and the size row, the focus ring on the larger
    /// "A".
    ReaderText,
    /// The back button of the reader with the title of the book, and "Library" of the
    /// sidebar.
    GoBack,
    /// The changes of a sync with their check boxes.
    SyncReview,
    /// "Add books" and "Import from calibre".
    Start,
}

/// One slide: one picture and one sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slide {
    pub topic: &'static str,
    pub sentence: &'static str,
    pub picture: Picture,
}

impl Slide {
    /// The slide of `picture`, with its words.
    pub fn of(picture: Picture) -> Slide {
        let (topic, sentence) = match picture {
            Picture::Search => (
                text!("intro-slide-search"),
                text!("intro-slide-search-sentence"),
            ),
            Picture::BookMenu => (
                text!("intro-slide-book-menu"),
                text!("intro-slide-book-menu-sentence"),
            ),
            Picture::ReaderText => (
                text!("intro-slide-reader-text"),
                text!("intro-slide-reader-text-sentence"),
            ),
            Picture::GoBack => (
                text!("intro-slide-go-back"),
                text!("intro-slide-go-back-sentence"),
            ),
            Picture::SyncReview => (
                text!("intro-slide-sync-review"),
                text!("intro-slide-sync-review-sentence"),
            ),
            Picture::Start => (
                text!("intro-slide-start"),
                text!("intro-slide-start-sentence"),
            ),
        };
        Slide {
            topic,
            sentence,
            picture,
        }
    }
}

/// The slides, as a group of four reviewers chose them: the picture of each, in order.
/// [`Slide::of`] gives its words.
pub const SLIDES: [Picture; 6] = [
    Picture::Search,
    Picture::BookMenu,
    Picture::ReaderText,
    Picture::GoBack,
    Picture::SyncReview,
    Picture::Start,
];

/// The step that shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroStep {
    /// The sheet of the accessibility choices.
    Choices,
    /// The slide at this index of [`SLIDES`].
    Slide(usize),
}

/// The first run or the introduction that Help opens again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intro {
    pub step: IntroStep,
    /// The first run: its end is stored, so that it does not show again. Escape does not
    /// close the sheet of the choices; its "Skip introduction" ends the first run.
    pub first_run: bool,
}

impl Intro {
    pub fn first_run() -> Intro {
        Intro {
            step: IntroStep::Choices,
            first_run: true,
        }
    }

    /// The slides from Help › Readwyn Introduction.
    pub fn again() -> Intro {
        Intro {
            step: IntroStep::Slide(0),
            first_run: false,
        }
    }

    /// The slide that shows, if a slide shows.
    pub fn slide(&self) -> Option<Slide> {
        match self.step {
            IntroStep::Choices => None,
            IntroStep::Slide(index) => SLIDES.get(index).copied().map(Slide::of),
        }
    }

    /// Goes to the next step. It returns true when the introduction ends: the last button
    /// of the last slide ([`Self::next_label`]).
    pub fn advance(&mut self) -> bool {
        match self.step {
            IntroStep::Choices => {
                self.step = IntroStep::Slide(0);
                false
            }
            IntroStep::Slide(index) if index + 1 < SLIDES.len() => {
                self.step = IntroStep::Slide(index + 1);
                false
            }
            IntroStep::Slide(_) => true,
        }
    }

    /// Goes to the slide before. The first slide stays: the choices do not come back.
    pub fn back(&mut self) {
        if let IntroStep::Slide(index) = self.step {
            self.step = IntroStep::Slide(index.saturating_sub(1));
        }
    }

    pub fn can_go_back(&self) -> bool {
        matches!(self.step, IntroStep::Slide(index) if index > 0)
    }

    /// Escape closes the introduction on every slide, at the first run too, with the result
    /// of the last button. The sheet of the choices does not close.
    pub fn can_close(&self) -> bool {
        matches!(self.step, IntroStep::Slide(_))
    }

    /// True if the slide has "Skip": each slide but the last, whose last button does the
    /// same. Skip does what Escape does. The sheet of the choices has "Skip introduction" in
    /// its place ([`Self::can_skip_choices`]).
    pub fn can_skip(&self) -> bool {
        matches!(self.step, IntroStep::Slide(_)) && !self.on_last_slide()
    }

    /// True if this is the last slide, whose default button ends the introduction.
    pub fn on_last_slide(&self) -> bool {
        matches!(self.step, IntroStep::Slide(index) if index + 1 == SLIDES.len())
    }

    /// True if the sheet of the choices shows, with its quiet button "Skip introduction"
    /// left of "Next". The button ends the first run at once, without the slides, as "Skip"
    /// of a slide does ([`Self::ended`]). Escape still does nothing there.
    pub fn can_skip_choices(&self) -> bool {
        self.step == IntroStep::Choices
    }

    /// The label of "Skip introduction", and its name for a screen reader: the label says
    /// what it skips, so the button has no tooltip.
    pub fn skip_choices_label(&self) -> &'static str {
        text!("intro-choices-skip")
    }

    /// Whether the end of the introduction (the last button, "Skip", "Skip introduction",
    /// or Escape) ends the first run, so that it does not show again
    /// (`Accessibility::introduced`).
    pub fn ends_first_run(&self) -> bool {
        self.first_run
    }

    /// The accessibility choices after the end of the introduction: the `choices` that the
    /// user made, which apply at once and stay, and at the first run
    /// `Accessibility::introduced`, so that the first run does not show again.
    pub fn ended(&self, choices: Accessibility) -> Accessibility {
        Accessibility {
            introduced: choices.introduced || self.ends_first_run(),
            ..choices
        }
    }

    /// The label of "Skip".
    pub fn skip_label(&self) -> &'static str {
        text!("intro-skip")
    }

    /// The tooltip of "Skip", and its name for a screen reader.
    pub fn skip_tip(&self) -> &'static str {
        text!("intro-skip-tip")
    }

    /// The place of the slide: "3 of 6".
    pub fn place(&self) -> Option<String> {
        match self.step {
            IntroStep::Choices => None,
            IntroStep::Slide(index) => Some(text!(
                "intro-place",
                place = index + 1,
                total = SLIDES.len()
            )),
        }
    }

    /// The label of the default button. On the last slide, "Go to my library" if the
    /// library has no books (`empty_library`: the welcome page shows behind the slides),
    /// else "Start reading" (`IntroductionStartReading.dc.html`).
    pub fn next_label(&self, empty_library: bool) -> &'static str {
        if !self.on_last_slide() {
            text!("intro-next")
        } else if empty_library {
            text!("intro-go-to-library")
        } else {
            text!("intro-start-reading")
        }
    }

    /// The tooltip of "Next" on a slide: its label and the arrow key that does the same.
    /// The sheet of the choices has no arrow keys. `empty_library` is as for
    /// [`Self::next_label`].
    pub fn next_tip(&self, empty_library: bool) -> Option<&'static str> {
        match self.step {
            IntroStep::Choices => None,
            IntroStep::Slide(_) if !self.on_last_slide() => Some(text!("intro-next-tip")),
            IntroStep::Slide(_) if empty_library => Some(text!("intro-go-to-library-tip")),
            IntroStep::Slide(_) => Some(text!("intro-start-reading-tip")),
        }
    }

    /// The tooltip of "Back": its label and the arrow key that does the same.
    pub fn back_tip(&self) -> &'static str {
        text!("intro-back-tip")
    }

    /// Whether Return presses "Next". On the sheet of the choices it does from each choice;
    /// Return on "Skip introduction" presses that button, as Return on "Skip" and "Back" of
    /// a slide does, and the caller checks those buttons first. On a slide it does while the
    /// focus is on "Next" or on no control: Return on another control of the slide ("Back")
    /// presses that control. `focus_elsewhere` is true while a control other than "Next"
    /// has the focus.
    pub fn return_presses_next(&self, focus_elsewhere: bool) -> bool {
        self.step == IntroStep::Choices || !focus_elsewhere
    }

    /// What a screen reader says after each change of slide: the sentence and the place.
    pub fn spoken(&self) -> Option<String> {
        let slide = self.slide()?;
        Some(text!(
            "intro-spoken",
            sentence = slide.sentence,
            place = self.place()?
        ))
    }

    /// The name of the sheet for a screen reader.
    pub fn dialog_label(&self) -> String {
        match self.place() {
            Some(place) => text!("intro-dialog", place = place),
            None => text!("intro-choices-title").to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
