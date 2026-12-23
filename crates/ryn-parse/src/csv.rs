use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    OpenQuote { line: usize },
    AfterQuote { line: usize },
    TooManyFields { line: usize },
    TooManyRecords,
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: the message of a fault for developers; the caller names it to the user.
        match self {
            CsvError::OpenQuote { line } => write!(f, "a quote on line {line} does not close"),
            CsvError::AfterQuote { line } => {
                write!(f, "a character follows a closing quote on line {line}")
            }
            CsvError::TooManyFields { line } => {
                write!(f, "the record on line {line} has too many fields")
            }
            CsvError::TooManyRecords => f.write_str("the text has too many records"),
        }
    }
}

impl std::error::Error for CsvError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvLimits {
    pub fields: usize,
    pub records: usize,
}

pub fn records(text: &str, limits: CsvLimits) -> Result<Vec<Vec<String>>, CsvError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut line = 1;
    let mut started = false;
    let mut end_record = |record: &mut Vec<String>,
                          field: &mut String,
                          started: &mut bool,
                          line: usize|
     -> Result<(), CsvError> {
        if *started {
            record.push(std::mem::take(field));
            if record.len() > limits.fields {
                return Err(CsvError::TooManyFields { line });
            }
            if out.len() >= limits.records {
                return Err(CsvError::TooManyRecords);
            }
            out.push(std::mem::take(record));
        }
        *started = false;
        Ok(())
    };
    while let Some(c) = chars.next() {
        match c {
            '"' if field.is_empty() => {
                started = true;
                let open_line = line;
                loop {
                    match chars.next() {
                        Some('"') if chars.peek() == Some(&'"') => {
                            chars.next();
                            field.push('"');
                        }
                        Some('"') => break,
                        Some(c) => {
                            if c == '\n' {
                                line += 1;
                            }
                            field.push(c);
                        }
                        None => return Err(CsvError::OpenQuote { line: open_line }),
                    }
                }
                match chars.peek() {
                    None | Some(',') | Some('\n') | Some('\r') => {}
                    Some(_) => return Err(CsvError::AfterQuote { line }),
                }
            }
            ',' => {
                started = true;
                record.push(std::mem::take(&mut field));
                if record.len() > limits.fields {
                    return Err(CsvError::TooManyFields { line });
                }
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                end_record(&mut record, &mut field, &mut started, line)?;
                line += 1;
            }
            c => {
                started = true;
                field.push(c);
            }
        }
    }
    end_record(&mut record, &mut field, &mut started, line)?;
    Ok(out)
}

#[cfg(test)]
#[path = "csv_tests.rs"]
mod tests;
