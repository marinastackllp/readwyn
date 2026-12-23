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
    pub(crate) fn as_words(&self) -> &dyn WordsHost {
        self
    }

    pub fn look_up_plain(
        &self,
        paragraph: &str,
        position: usize,
        source: Option<&str>,
    ) -> ApiResult<Option<Lookup>> {
        self.as_words().look_up_plain(paragraph, position, source)
    }

    pub fn words_saved(&self, terms: &[String]) -> ApiResult<Vec<bool>> {
        self.as_words().words_saved(terms)
    }

    pub fn regroup_words(&self, words: MyWords) -> MyWords {
        self.as_words().regroup_words(words)
    }
}
