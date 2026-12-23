use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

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

    pub fn answer(&self, question: &str) -> Option<usize> {
        match self.answers.get(&key(question)) {
            Some(answer) => *answer,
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
