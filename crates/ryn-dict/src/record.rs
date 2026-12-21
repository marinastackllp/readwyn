//! Recorded answers of the dictionary, for the parser tests.
//!
//! The parser asks the dictionary where the term at the start of a text ends. A
//! recording keeps each question and its answer, so a test asks the same questions of
//! the recording without the dictionary. A `.terms` file has one line for each
//! question: the length in bytes of the answer (empty for none), a tab, and the first
//! [`KEY_CHARS`] characters of the question.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

/// The characters of a question that identify it.
pub const KEY_CHARS: usize = 80;

fn key(question: &str) -> String {
    question.chars().take(KEY_CHARS).collect()
}

#[derive(Debug, Default)]
pub struct Recorded {
    answers: BTreeMap<String, Option<usize>>,
}

impl Recorded {
    pub fn load(path: &Path) -> io::Result<Recorded> {
        let text = std::fs::read_to_string(path)?;
        let answers = text
            .lines()
            .filter_map(|line| {
                let (answer, question) = line.split_once('\t')?;
                Some((question.to_owned(), answer.parse().ok()))
            })
            .collect();
        Ok(Recorded { answers })
    }

    /// The recorded answer to a question. It panics if the question was not recorded:
    /// the parser asks other questions than when the recording was made, so record the
    /// fixtures again.
    pub fn answer(&self, question: &str) -> Option<usize> {
        match self.answers.get(&key(question)) {
            Some(answer) => *answer,
            // Only the tests of the parser call this: the panic fails the test and names the
            // question of the stale fixture.
            None => panic!(
                "no recorded answer for {:?}; record the fixtures again",
                key(question)
            ),
        }
    }
}

#[derive(Debug, Default)]
pub struct Recorder {
    answers: RefCell<BTreeMap<String, Option<usize>>>,
}

impl Recorder {
    pub fn ask(&self, question: &str, terms: impl Fn(&str) -> Option<usize>) -> Option<usize> {
        let answer = terms(question);
        self.answers.borrow_mut().insert(key(question), answer);
        answer
    }

    pub fn to_text(&self) -> String {
        self.answers
            .borrow()
            .iter()
            .map(|(question, answer)| {
                let answer = answer.map(|a| a.to_string()).unwrap_or_default();
                format!("{answer}\t{question}\n")
            })
            .collect()
    }
}
