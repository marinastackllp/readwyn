//! The macOS Dictionary, through Dictionary Services. It uses the dictionaries that are
//! on in Dictionary › Settings, in their order.

use std::ffi::c_void;
use std::ops::Range;

use core_foundation::base::{CFIndex, CFRange, TCFType, kCFNotFound};
use core_foundation::string::{CFString, CFStringRef};

use crate::Lexicon;

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn DCSGetTermRangeInString(
        dictionary: *const c_void,
        text: CFStringRef,
        offset: CFIndex,
    ) -> CFRange;
    fn DCSCopyTextDefinition(
        dictionary: *const c_void,
        text: CFStringRef,
        range: CFRange,
    ) -> CFStringRef;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MacDictionary;

fn utf16_offset(text: &str, position: usize) -> usize {
    text.chars().take(position).map(char::len_utf16).sum()
}

fn char_position(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (n, c) in text.chars().enumerate() {
        if units >= offset {
            return n;
        }
        units += c.len_utf16();
    }
    text.chars().count()
}

impl Lexicon for MacDictionary {
    fn name(&self) -> &str {
        // Not UI text: the name of a dictionary, which the settings store as its key.
        "macOS Dictionary"
    }

    fn term_at(&self, text: &str, position: usize) -> Option<Range<usize>> {
        let string = CFString::new(text);
        let offset = utf16_offset(text, position) as CFIndex;
        // SAFETY: the string lives for the call; a null dictionary means all the
        // dictionaries that are on.
        let range = unsafe {
            DCSGetTermRangeInString(std::ptr::null(), string.as_concrete_TypeRef(), offset)
        };
        if range.location == kCFNotFound || range.length <= 0 {
            return None;
        }
        let start = range.location as usize;
        let end = start + range.length as usize;
        Some(char_position(text, start)..char_position(text, end))
    }

    fn definition(&self, term: &str) -> Option<String> {
        let string = CFString::new(term);
        let range = CFRange::init(0, string.char_len());
        // SAFETY: the string lives for the call. The result follows the create rule.
        let definition =
            unsafe { DCSCopyTextDefinition(std::ptr::null(), string.as_concrete_TypeRef(), range) };
        if definition.is_null() {
            return None;
        }
        // SAFETY: a non-null result is a CFString that the call created.
        let definition = unsafe { CFString::wrap_under_create_rule(definition) };
        Some(definition.to_string())
    }
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
