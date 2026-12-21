//! The glue of `ryn-words`: `impl WordsHost for Core`, `Core::as_words`, and the `pub` methods of
//! `Core` that forward to My Words and to the dictionaries of this computer (`ryn_words`).

use ryn_api::{ApiResult, Lookup, MyWords};
use ryn_covers::KnownThumbs;
use ryn_words::{WordsFields, WordsHost};

use crate::Core;

impl WordsHost for Core {
    fn words_fields(&self) -> &WordsFields {
        &self.words_fields
    }

    fn known_thumbs(&self) -> &KnownThumbs {
        &self.known_thumbs
    }

    fn dictionaries(&self) -> &ryn_dict::Dictionaries {
        &self.services.dictionaries
    }
}

impl Core {
    /// `Core` as the host of `ryn-words`.
    pub(crate) fn as_words(&self) -> &dyn WordsHost {
        self
    }

    /// Looks up the text at `position` in the dictionaries of this Mac
    /// (`ryn_words::words`).
    pub fn look_up_plain(
        &self,
        paragraph: &str,
        position: usize,
        source: Option<&str>,
    ) -> ApiResult<Option<Lookup>> {
        self.as_words().look_up_plain(paragraph, position, source)
    }

    /// For each of `terms`, true if My Words has it in any case (`ryn_words::words`).
    pub fn words_saved(&self, terms: &[String]) -> ApiResult<Vec<bool>> {
        self.as_words().words_saved(terms)
    }

    /// The Words view of another Mac's server, grouped again with the dictionaries of this
    /// Mac (`ryn_words::words`).
    pub fn regroup_words(&self, words: MyWords) -> MyWords {
        self.as_words().regroup_words(words)
    }
}
