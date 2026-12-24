use std::mem::take;

#[derive(Default)]
pub struct Command {
    /// Without the quotes. A `$(...)` stays as its text.
    pub words: Vec<String>,
    /// Each file after the first character of its operator: `>out.txt` for `>>out.txt`.
    pub redirects: Vec<String>,
}

#[derive(Default)]
pub struct Script {
    pub commands: Vec<Command>,
    pub here_documents: Vec<String>,
}

pub fn parse(text: &str) -> Script {
    let mut parser = Parser {
        rest: text,
        backticks: false,
        waiting: Vec::new(),
        script: Script::default(),
    };
    parser.commands(None);
    parser.script
}

struct HereDocument {
    delimiter: String,
    strips_tabs: bool,
    expands: bool,
}

struct Parser<'a> {
    rest: &'a str,
    backticks: bool,
    waiting: Vec<HereDocument>,
    script: Script,
}

impl Parser<'_> {
    fn next(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }

    fn eat(&mut self, text: &str) -> bool {
        let rest = self.rest.strip_prefix(text);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    fn commands(&mut self, end: Option<char>) {
        let mut command = Command::default();
        while let Some(c) = self.rest.chars().next() {
            if Some(c) == end {
                self.next();
                break;
            }
            match c {
                '\\' if self.eat("\\\n") => {}
                '`' if self.backticks => break,
                '&' if self.rest.starts_with("&>") => {
                    self.next();
                }
                '\n' | ';' | '&' | '|' | '(' | ')' => {
                    self.next();
                    self.finish(&mut command);
                    match c {
                        '\n' => self.here_documents(),
                        '(' => self.commands(Some(')')),
                        _ => {}
                    }
                }
                '#' => self.rest = &self.rest[self.rest.find('\n').unwrap_or(self.rest.len())..],
                '<' | '>' if !self.rest[1..].starts_with('(') => self.redirect(&mut command),
                c if c.is_whitespace() => {
                    self.next();
                }
                _ => {
                    let word = self.word();
                    let descriptor = self.rest.starts_with(['<', '>'])
                        && !word.is_empty()
                        && word.chars().all(|c| c.is_ascii_digit());
                    if !descriptor {
                        command.words.push(word);
                    }
                }
            }
        }
        self.finish(&mut command);
    }

    fn finish(&mut self, command: &mut Command) {
        if !command.words.is_empty() || !command.redirects.is_empty() {
            self.script.commands.push(take(command));
        }
    }

    fn word(&mut self) -> String {
        let mut word = String::new();
        while let Some(c) = self.rest.chars().next() {
            match c {
                '<' | '>' if self.rest[1..].starts_with('(') => {
                    self.substitution(&mut word, 2, ')');
                }
                '`' if !self.backticks => self.substitution(&mut word, 1, '`'),
                '$' if self.rest.starts_with("$(") => self.substitution(&mut word, 2, ')'),
                ';' | '&' | '|' | '(' | ')' | '<' | '>' | '`' => break,
                c if c.is_whitespace() => break,
                '$' if self.eat("$'") => self.ansi_quoted(&mut word),
                '\'' => {
                    self.next();
                    let text = self.rest.split('\'').next().unwrap_or_default();
                    word.push_str(text);
                    self.rest = &self.rest[text.len()..];
                    self.next();
                }
                '"' => {
                    self.next();
                    self.expanded(&mut word, Some('"'));
                }
                '\\' => {
                    self.next();
                    word.extend(self.next().filter(|c| *c != '\n'));
                }
                c => {
                    self.next();
                    word.push(c);
                }
            }
        }
        word
    }

    fn ansi_quoted(&mut self, word: &mut String) {
        while let Some(c) = self.next().filter(|c| *c != '\'') {
            word.extend(match c {
                '\\' => self.next().map(|c| if c == 'n' { '\n' } else { c }),
                c => Some(c),
            });
        }
    }

    fn expanded(&mut self, word: &mut String, end: Option<char>) {
        while let Some(c) = self.rest.chars().next() {
            if self.rest.starts_with("$(") {
                self.substitution(word, 2, ')');
                continue;
            }
            if c == '`' && !self.backticks {
                self.substitution(word, 1, '`');
                continue;
            }
            self.next();
            if Some(c) == end {
                break;
            }
            if c != '\\' {
                word.push(c);
                continue;
            }
            match self.next() {
                Some('\n') | None => {}
                Some(c @ ('"' | '\\' | '$' | '`')) => word.push(c),
                Some(c) => word.extend(['\\', c]),
            }
        }
    }

    fn substitution(&mut self, word: &mut String, opening: usize, end: char) {
        let start = self.rest;
        self.rest = &start[opening..];
        let outer = self.backticks;
        self.backticks |= end == '`';
        self.commands(Some(end));
        self.backticks = outer;
        word.push_str(&start[..start.len() - self.rest.len()]);
    }

    fn redirect(&mut self, command: &mut Command) {
        if self.eat("<<<") {
            self.blanks();
            let text = self.word();
            self.script.here_documents.push(text);
        } else if self.eat("<<") {
            let strips_tabs = self.eat("-");
            self.blanks();
            let expands = !self.rest.starts_with(['\'', '"', '\\']);
            let delimiter = self.word();
            self.waiting.push(HereDocument {
                delimiter,
                strips_tabs,
                expands,
            });
        } else {
            let mut redirect: String = self.next().into_iter().collect();
            self.rest = self.rest.trim_start_matches(['>', '|', '&']);
            self.blanks();
            redirect.push_str(&self.word());
            command.redirects.push(redirect);
        }
    }

    fn blanks(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
    }

    fn here_documents(&mut self) {
        for document in take(&mut self.waiting) {
            let mut length = 0;
            let last = self.rest.split_inclusive('\n').find(|line| {
                let text = line.trim_end_matches('\n');
                let ends = text == document.delimiter
                    || document.strips_tabs && text.trim_start_matches('\t') == document.delimiter;
                length += if ends { 0 } else { line.len() };
                ends
            });
            // Without its last line it is the shift of `$((1<<4))`, and the next lines are commands.
            let Some(last) = last else { continue };
            let (body, rest) = self.rest.split_at(length);
            if document.expands {
                self.rest = body;
                self.expanded(&mut String::new(), None);
            }
            self.rest = &rest[last.len()..];
            self.script.here_documents.push(body.to_owned());
        }
    }
}
