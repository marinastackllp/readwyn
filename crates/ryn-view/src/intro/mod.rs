pub mod actions;

use ryn_api::Accessibility;
use ryn_text::text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    Search,
    BookMenu,
    ReaderText,
    GoBack,
    SyncReview,
    Start,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slide {
    pub topic: &'static str,
    pub sentence: &'static str,
    pub picture: Picture,
}

impl Slide {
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

pub const SLIDES: [Picture; 6] = [
    Picture::Search,
    Picture::BookMenu,
    Picture::ReaderText,
    Picture::GoBack,
    Picture::SyncReview,
    Picture::Start,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroStep {
    Choices,
    Slide(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intro {
    pub step: IntroStep,
    pub first_run: bool,
}

impl Intro {
    pub fn first_run() -> Intro {
        Intro {
            step: IntroStep::Choices,
            first_run: true,
        }
    }

    pub fn again() -> Intro {
        Intro {
            step: IntroStep::Slide(0),
            first_run: false,
        }
    }

    pub fn slide(&self) -> Option<Slide> {
        match self.step {
            IntroStep::Choices => None,
            IntroStep::Slide(index) => SLIDES.get(index).copied().map(Slide::of),
        }
    }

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

    pub fn back(&mut self) {
        if let IntroStep::Slide(index) = self.step {
            self.step = IntroStep::Slide(index.saturating_sub(1));
        }
    }

    pub fn can_go_back(&self) -> bool {
        matches!(self.step, IntroStep::Slide(index) if index > 0)
    }

    pub fn can_close(&self) -> bool {
        matches!(self.step, IntroStep::Slide(_))
    }

    pub fn can_skip(&self) -> bool {
        matches!(self.step, IntroStep::Slide(_)) && !self.on_last_slide()
    }

    pub fn on_last_slide(&self) -> bool {
        matches!(self.step, IntroStep::Slide(index) if index + 1 == SLIDES.len())
    }

    pub fn can_skip_choices(&self) -> bool {
        self.step == IntroStep::Choices
    }

    pub fn skip_choices_label(&self) -> &'static str {
        text!("intro-choices-skip")
    }

    pub fn ends_first_run(&self) -> bool {
        self.first_run
    }

    pub fn ended(&self, choices: Accessibility) -> Accessibility {
        Accessibility {
            introduced: choices.introduced || self.ends_first_run(),
            ..choices
        }
    }

    pub fn skip_label(&self) -> &'static str {
        text!("intro-skip")
    }

    pub fn skip_tip(&self) -> &'static str {
        text!("intro-skip-tip")
    }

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

    pub fn next_label(&self, empty_library: bool) -> &'static str {
        if !self.on_last_slide() {
            text!("intro-next")
        } else if empty_library {
            text!("intro-go-to-library")
        } else {
            text!("intro-start-reading")
        }
    }

    pub fn next_tip(&self, empty_library: bool) -> Option<&'static str> {
        match self.step {
            IntroStep::Choices => None,
            IntroStep::Slide(_) if !self.on_last_slide() => Some(text!("intro-next-tip")),
            IntroStep::Slide(_) if empty_library => Some(text!("intro-go-to-library-tip")),
            IntroStep::Slide(_) => Some(text!("intro-start-reading-tip")),
        }
    }

    pub fn back_tip(&self) -> &'static str {
        text!("intro-back-tip")
    }

    /// On `Choices` this is true for each focus: the caller first checks the buttons that take
    /// Return ("Skip introduction").
    pub fn return_presses_next(&self, focus_elsewhere: bool) -> bool {
        self.step == IntroStep::Choices || !focus_elsewhere
    }

    pub fn spoken(&self) -> Option<String> {
        let slide = self.slide()?;
        Some(text!(
            "intro-spoken",
            sentence = slide.sentence,
            place = self.place()?
        ))
    }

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
