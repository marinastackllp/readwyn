use super::blocks::Spot;
use super::continuous::ReadBy;

/// The way to the place that shows. Until a layout knows if this is the last spread, a turn, a
/// scroll, or the open can still read the book to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    Opened,
    Moved,
    /// Also each jump: it never reads the book to its end.
    Shown,
    /// The voice read to this place, on a page that a jump can show. A recording gives no word times:
    /// `offset` is then the end of a passage that it read to its end.
    Heard {
        chapter: u32,
        offset: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadPlace {
    pub at: Spot,
    /// A turn, a scroll, or the open showed the last spread of the book: the place is 100 %, and it
    /// is not at the top of the view.
    pub end: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointKind {
    Text,
    /// `BlankLine::number`.
    Blank(usize),
    /// Its number among all pictures of the chapter.
    Picture(usize),
}

/// A node of a screen reader, or a place of a voice. A new layout keeps the point, and only the layout
/// gives the order of two points (`spoken::node_place`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadPoint {
    chapter: u32,
    offset: u32,
    kind: PointKind,
}

impl ReadPoint {
    pub fn text(chapter: u32, offset: u32) -> ReadPoint {
        ReadPoint::new(chapter, offset, PointKind::Text)
    }

    pub fn new(chapter: u32, offset: u32, kind: PointKind) -> ReadPoint {
        ReadPoint {
            chapter,
            offset,
            kind,
        }
    }

    pub fn chapter(&self) -> u32 {
        self.chapter
    }

    pub fn offset(&self) -> u32 {
        self.offset
    }

    pub fn kind(&self) -> PointKind {
        self.kind
    }

    pub fn is_picture(&self) -> bool {
        matches!(self.kind, PointKind::Picture(_))
    }
}

/// A reading went from `from` to `to`, and no other move came between them. It can go on before the
/// end of a paragraph, and pass pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadLines {
    pub from: ReadPoint,
    pub to: ReadPoint,
    /// Before `to` after a reading back.
    pub last: ReadPoint,
}

impl ReadLines {
    pub fn begin(at: ReadPoint) -> ReadLines {
        ReadLines {
            from: at,
            to: at,
            last: at,
        }
    }
}

/// What a new layout does with the caret of the screen reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaretKeep {
    /// A move can leave the caret behind. If it did not show since, it is an old place: a screen
    /// reader that reads on from there would bring that place back.
    CanBeOld,
    /// It showed since the last move. Also outside the pages of a new layout, it is the point of
    /// the reading.
    Showed,
    MustShow,
}

/// The caret that the reader put, not the user or the screen reader. If a move leaves it behind, it
/// can bring the old place back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedCaret {
    pub at: (u32, u32),
    /// It replaced a caret of another chapter, which the document did not show.
    pub for_other_chapter: bool,
}

/// Only these methods write the reading position and the place that waits for a layout: a writer
/// that moves one of them alone would store the place before its move.
#[derive(Debug)]
pub struct HeldPlace {
    /// The offset, and the block: see [`Spot`].
    target: Option<(u32, u32)>,
    /// The start of the view that showed before its layout went. It is old if a layout shows the
    /// place again.
    showed_from: Option<(u32, u32)>,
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
    anchor: Option<Spot>,
    /// A new layout moved the pages of the anchor, and nothing moved the place since.
    relaid: bool,
    caret: CaretKeep,
    placed_caret: Option<PlacedCaret>,
    /// Where a screen reader read last or a key put the caret, if no other move came after it. A new
    /// layout can show a page after it, and leave no caret there.
    read_lines: Option<ReadLines>,
    /// The end of the last `read_lines` or of what a voice read. A turn or a scroll keeps it, a jump
    /// does not.
    read_to: Option<(ReadPoint, ReadBy)>,
    /// The end that the turn of a reading on keeps, also a turn back.
    end_after_turn: Option<ReadPlace>,
    /// `read` at `ReaderPlace::back_to`.
    kept: Option<ReadPlace>,
}

impl HeldPlace {
    pub fn open(at: Option<Spot>) -> HeldPlace {
        HeldPlace {
            target: at.map(|at| (at.offset, at.block)),
            showed_from: None,
            awaited_highlight: None,
            read: at.map(|at| ReadPlace { at, end: false }),
            arrival: if at.is_some() {
                Arrival::Shown
            } else {
                Arrival::Opened
            },
            anchor: None,
            relaid: false,
            caret: CaretKeep::CanBeOld,
            placed_caret: None,
            read_lines: None,
            read_to: None,
            end_after_turn: None,
            kept: None,
        }
    }

    pub fn target(&self) -> Option<u32> {
        self.target.map(|(offset, _)| offset)
    }

    pub fn target_in(&self, chapter: u32) -> Option<Spot> {
        self.target.map(|(offset, block)| Spot {
            chapter,
            offset,
            block,
        })
    }

    pub fn showed_from(&self) -> Option<(u32, u32)> {
        self.showed_from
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

    pub fn anchor(&self) -> Option<Spot> {
        self.anchor
    }

    pub fn relaid(&self) -> bool {
        self.relaid
    }

    pub fn caret(&self) -> CaretKeep {
        self.caret
    }

    pub fn keep_caret(&mut self, caret: CaretKeep) {
        self.caret = caret;
    }

    pub fn placed_caret(&self) -> Option<PlacedCaret> {
        self.placed_caret
    }

    pub fn place_caret(&mut self, caret: Option<PlacedCaret>) {
        self.placed_caret = caret;
        self.caret = CaretKeep::Showed;
    }

    /// Call it after a move that keeps the caret: the next text size or view still takes a placed
    /// caret along, a window size does not.
    pub fn leave_placed_caret(&mut self, caret: Option<PlacedCaret>) {
        self.placed_caret = caret;
        self.caret = CaretKeep::CanBeOld;
    }

    /// The screen reader puts its caret, which can be at the offset of the placed one.
    pub fn take_placed_caret(&mut self) {
        if let Some(placed) = &mut self.placed_caret {
            placed.for_other_chapter = false;
        }
    }

    pub fn kept(&self) -> Option<ReadPlace> {
        self.kept
    }

    /// `read`: the reading position, if the jump goes to a place that it holds already.
    pub fn jump(&mut self, to: Spot, read: Option<ReadPlace>) {
        self.move_on(None, read);
        self.wait_again(to);
        self.read_to = None;
        self.arrival = Arrival::Shown;
    }

    /// A turn or a scroll: the page shows.
    pub fn turn(&mut self, forward: bool) {
        self.move_on(None, self.end_ahead().filter(|_| forward));
        self.arrival = Arrival::Moved;
    }

    /// `read_lines` and `end_after_turn` are of the reading that began the turn, or of one after it.
    pub fn finish_turn(&mut self, forward: bool) {
        let (read_lines, end) = (self.read_lines, self.end_after_turn);
        self.turn(forward);
        self.read_lines = read_lines;
        self.keep_end(end);
    }

    pub fn read_lines(&self) -> Option<ReadLines> {
        self.read_lines
    }

    pub fn read_to(&self) -> Option<(ReadPoint, ReadBy)> {
        self.read_to
    }

    pub fn last_read(&self) -> Option<ReadPoint> {
        self.read_lines.map(|lines| lines.last)
    }

    pub fn keep_read_lines(&mut self, lines: ReadLines) {
        self.read_lines = Some(lines);
        self.read_to = Some((lines.to, ReadBy::ScreenReader));
    }

    pub fn end_after_turn(&self) -> Option<ReadPlace> {
        self.end_after_turn
    }

    pub fn keep_end_after_turn(&mut self, end: Option<ReadPlace>) {
        self.end_after_turn = end.or(self.end_after_turn);
    }

    /// The end of a book that was read. A new layout can show a page before it, and a move on from
    /// there does not lower the place.
    pub fn end_ahead(&self) -> Option<ReadPlace> {
        self.read.filter(|read| read.end)
    }

    /// No move back: a voice or a screen reader reads on in a book that was read.
    pub fn keep_end(&mut self, end: Option<ReadPlace>) {
        self.read = end.or(self.read);
    }

    /// A move that does not change if the last spread is the end of the book.
    pub fn move_on(&mut self, target: Option<u32>, read: Option<ReadPlace>) {
        self.wait_for(target);
        self.awaited_highlight = None;
        self.read = read;
        self.anchor = None;
        self.relaid = false;
        self.caret = CaretKeep::CanBeOld;
        self.placed_caret = None;
        self.read_lines = None;
        self.end_after_turn = None;
    }

    /// The page that comes is news. The place moves only when the turn ends.
    pub fn begin_turn(&mut self) {
        self.relaid = false;
        self.caret = CaretKeep::CanBeOld;
        self.read_lines = None;
        self.end_after_turn = None;
    }

    /// No move: a layout must show `target`.
    pub fn wait_for(&mut self, target: Option<u32>) {
        self.target = target.map(|offset| (offset, 0));
        self.showed_from = None;
    }

    /// No move: a new layout must show `target` again.
    pub fn wait_again(&mut self, target: Spot) {
        self.target = Some((target.offset, target.block));
    }

    /// No move. `None`: the layout went before, and the start that it left stays.
    pub fn leave_view(&mut self, showed_from: Option<(u32, u32)>) {
        self.showed_from = showed_from.or(self.showed_from);
    }

    /// No move: the pages of a new layout show the place.
    pub fn relay(&mut self, at: Spot) {
        self.anchor = Some(at);
        self.relaid = true;
    }

    /// No move: a layout shows the target.
    pub fn reach(&mut self, chapter: u32, offset: u32) {
        let block = self.target.take().map_or(0, |(_, block)| block);
        self.anchor = Some(Spot {
            chapter,
            offset,
            block,
        });
    }

    /// No move: a layout shows the place.
    pub fn keep(&mut self, read: Option<ReadPlace>, knows_last_spread: bool) {
        self.read = read;
        if knows_last_spread {
            self.arrival = Arrival::Shown;
        }
    }

    /// No move: the voice read to a place that the page shows or goes to.
    pub fn hear(&mut self, chapter: u32, start: u32, read_to: Option<u32>) {
        let to = ReadPoint::text(chapter, read_to.unwrap_or(start));
        let is_behind = |last: ReadPoint| (last.chapter, last.offset) < (chapter, to.offset);
        if self.last_read().is_none_or(is_behind) {
            self.read_to = Some((to, ReadBy::Voice));
        }
        if matches!(self.arrival, Arrival::Shown | Arrival::Heard { .. }) {
            self.arrival =
                read_to.map_or(Arrival::Shown, |offset| Arrival::Heard { chapter, offset });
        }
    }

    pub fn read_line(&mut self, line: Spot) {
        self.read = Some(ReadPlace {
            at: line,
            end: false,
        });
        self.anchor = None;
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
