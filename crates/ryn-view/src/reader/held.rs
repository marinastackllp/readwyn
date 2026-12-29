/// The way to the place that shows. Until a layout knows if this is the last spread, a turn, a
/// scroll, or the open can still read the book to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    Opened,
    Moved,
    /// Also each jump: it never reads the book to its end.
    Shown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadPlace {
    pub chapter: u32,
    pub offset: u32,
    /// A turn, a scroll, or the open showed the last spread of the book: the place is 100 %, and it
    /// is not at the top of the view.
    pub end: bool,
}

/// Only these methods write the reading position and the place that waits for a layout: a writer
/// that moves one of them alone would store the place before its move.
#[derive(Debug)]
pub struct HeldPlace {
    target: Option<u32>,
    /// Until the chapter loads, `target` is the place of the anchor, which can be of another file
    /// of the book.
    awaited_highlight: Option<(u32, String)>,
    /// The reading position: the place of the open or of the last move, in the layout that showed
    /// it first. Only a move ends it: a new layout can show another start of the page, and the
    /// stored position and the percent stay. `None` until a layout shows the place.
    read: Option<ReadPlace>,
    arrival: Arrival,
    /// The place that each new layout shows again. It is not `read`: the page of a jump can start
    /// far before the place of the jump.
    anchor: Option<(u32, u32)>,
    /// A new layout moved the pages of the anchor, and nothing moved the place since.
    relaid: bool,
    /// `read` at `ReaderPlace::back_to`.
    kept: Option<ReadPlace>,
}

impl HeldPlace {
    pub fn open(at: Option<(u32, u32)>) -> HeldPlace {
        HeldPlace {
            target: at.map(|(_, offset)| offset),
            awaited_highlight: None,
            read: at.map(|(chapter, offset)| ReadPlace {
                chapter,
                offset,
                end: false,
            }),
            arrival: if at.is_some() {
                Arrival::Shown
            } else {
                Arrival::Opened
            },
            anchor: None,
            relaid: false,
            kept: None,
        }
    }

    pub fn target(&self) -> Option<u32> {
        self.target
    }

    pub fn awaits_highlight(&self) -> bool {
        self.awaited_highlight.is_some()
    }

    pub fn read(&self) -> Option<ReadPlace> {
        self.read
    }

    pub fn arrival(&self) -> Arrival {
        self.arrival
    }

    pub fn anchor(&self) -> Option<(u32, u32)> {
        self.anchor
    }

    pub fn relaid(&self) -> bool {
        self.relaid
    }

    pub fn kept(&self) -> Option<ReadPlace> {
        self.kept
    }

    /// `read`: the reading position, if the jump goes to a place that it holds already.
    pub fn jump(&mut self, offset: u32, read: Option<ReadPlace>) {
        self.move_on(Some(offset), read);
        self.arrival = Arrival::Shown;
    }

    /// A turn or a scroll: the page shows.
    pub fn turn(&mut self) {
        self.move_on(None, None);
        self.arrival = Arrival::Moved;
    }

    /// A move that does not change if the last spread is the end of the book.
    pub fn move_on(&mut self, target: Option<u32>, read: Option<ReadPlace>) {
        self.target = target;
        self.awaited_highlight = None;
        self.read = read;
        self.anchor = None;
        self.relaid = false;
    }

    /// The page that comes is news. The place moves only when the turn ends.
    pub fn begin_turn(&mut self) {
        self.relaid = false;
    }

    /// No move: a layout must show `target`.
    pub fn wait_for(&mut self, target: Option<u32>) {
        self.target = target;
    }

    /// No move: a new layout must show the place. The anchor of a jump comes only with its layout.
    pub fn show_again(&mut self, chapter: u32, offset: u32) {
        self.target = Some(offset);
        self.anchor = Some((chapter, offset));
    }

    /// No move: a new layout moved the pages.
    pub fn relay(&mut self) {
        self.relaid = true;
    }

    /// No move: a layout shows the target.
    pub fn reach(&mut self, chapter: u32, offset: u32) {
        self.target = None;
        self.anchor = Some((chapter, offset));
    }

    /// No move: a layout shows the place.
    pub fn keep(&mut self, read: Option<ReadPlace>, knows_last_spread: bool) {
        self.read = read;
        if knows_last_spread {
            self.arrival = Arrival::Shown;
        }
    }

    pub fn await_highlight(&mut self, chapter: u32, id: String) {
        self.awaited_highlight = Some((chapter, id));
    }

    pub fn take_highlight(&mut self, chapter: u32) -> Option<String> {
        let awaited = self.awaited_highlight.take_if(|(of, _)| *of == chapter)?;
        Some(awaited.1)
    }

    pub fn keep_for_back(&mut self, read: Option<ReadPlace>) {
        self.kept = read;
    }

    /// The kept page of a look shows again. The end that a move of the look reached stays.
    pub fn return_to_kept(&mut self) {
        let end = self.read.filter(|read| read.end);
        self.read = end.or(self.kept).or(self.read);
    }
}
