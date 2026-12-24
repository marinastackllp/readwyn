//! Readwyn: the list of the files of a drag comes late, and the drag can leave the window or drop
//! its files before the list is there.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Waiting,
    Listed,
    DroppedBeforeList,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ListCame {
    Over,
    Dropped,
}

#[derive(Debug, Default)]
pub(crate) struct FileDrag(Option<(u32, Step)>);

impl FileDrag {
    pub(crate) fn enter(&mut self, drag: u32) {
        self.0 = Some((drag, Step::Waiting));
    }

    pub(crate) fn listed(&self) -> bool {
        matches!(self.0, Some((_, Step::Listed)))
    }

    pub(crate) fn leave(&mut self) {
        // A compositor can send a leave after the drop.
        if !matches!(self.0, Some((_, Step::DroppedBeforeList))) {
            self.0 = None;
        }
    }

    /// True if the window can take the files now. If not, `list_came` gives `Dropped` later.
    pub(crate) fn drop_files(&mut self) -> bool {
        let listed = self.listed();
        self.0 = match self.0 {
            Some((drag, Step::Waiting)) => Some((drag, Step::DroppedBeforeList)),
            _ => None,
        };
        listed
    }

    /// `None`: the drag ended without a drop, or its list was here before.
    pub(crate) fn list_came(&mut self, drag: u32) -> Option<ListCame> {
        match self.0 {
            Some((now, Step::Waiting)) if now == drag => {
                self.0 = Some((drag, Step::Listed));
                Some(ListCame::Over)
            }
            Some((now, Step::DroppedBeforeList)) if now == drag => {
                self.0 = None;
                Some(ListCame::Dropped)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod readwyn_file_drag_tests {
    use super::*;

    #[test]
    fn a_list_that_comes_after_the_drag_left_shows_nothing() {
        let mut drag = FileDrag::default();
        drag.enter(1);
        drag.leave();
        assert_eq!(drag.list_came(1), None);
    }

    #[test]
    fn the_list_of_an_earlier_drag_is_not_the_list_of_this_drag() {
        let mut drag = FileDrag::default();
        drag.enter(1);
        drag.leave();
        drag.enter(2);
        assert_eq!(drag.list_came(1), None);
        assert_eq!(drag.list_came(2), Some(ListCame::Over));
    }

    #[test]
    fn files_dropped_before_their_list_arrive_with_the_list() {
        let mut drag = FileDrag::default();
        drag.enter(1);
        assert!(!drag.drop_files());
        drag.leave();
        assert_eq!(drag.list_came(1), Some(ListCame::Dropped));
        assert_eq!(drag.list_came(1), None);
    }

    #[test]
    fn a_drag_over_the_window_drops_at_once() {
        let mut drag = FileDrag::default();
        drag.enter(1);
        assert_eq!(drag.list_came(1), Some(ListCame::Over));
        assert_eq!(drag.list_came(1), None);
        assert!(drag.drop_files());
    }
}
