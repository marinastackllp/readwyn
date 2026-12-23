use gpui::{App, actions};

actions!(readwyn_help, [OpenHelp]);

pub const MANUAL: &str = "https://readwyn.com/help/";

pub fn open(cx: &mut App) {
    cx.open_url(MANUAL);
}

#[cfg(test)]
#[path = "help_tests.rs"]
mod tests;
