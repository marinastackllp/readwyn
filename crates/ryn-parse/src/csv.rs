//! The records of a CSV file (RFC 4180): fields separated by commas, records separated by a
//! line feed or a carriage return and a line feed, and a field in double quotes that holds
//! commas, line breaks, and `""` for one double quote. The Goodreads library export is such a
//! file (`docs/features.md`, "Import from Goodreads").
//!
//! The rules:
//!
//! - A byte order mark at the start does not count.
//! - A record without a character is no record: an empty line and the line break at the end
//!   of the file make no record.
//! - A field in quotes ends at its closing quote. A character other than a comma or a line
//!   break after the closing quote is an error: the file is not CSV.
//! - A field without quotes keeps each character, also a double quote inside it.
//! - A quote that does not close is an error.
//!
//! The caller bounds the size of the text. [`records`] bounds the fields of a record and the
//! records of the text (`docs/security.md`).

use std::fmt;

/// Why a text is not CSV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    /// A field in quotes does not close. `line` counts from 1: the line of its quote.
    OpenQuote { line: usize },
    /// A character other than a comma or a line break comes after the closing quote of a
    /// field.
    AfterQuote { line: usize },
    /// A record has more fields than the limit.
    TooManyFields { line: usize },
    /// The text has more records than the limit.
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

/// The limits of [`records`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvLimits {
    /// The most fields of one record.
    pub fields: usize,
    /// The most records of the text, with the record of the headings.
    pub records: usize,
}

/// The records of `text`, each with its fields, in the order of the text. The rules of the
/// module give the form.
pub fn records(text: &str, limits: CsvLimits) -> Result<Vec<Vec<String>>, CsvError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut line = 1;
    // True while the record has a character: a field, a comma, or a quote.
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
            // A quote opens a field only at its start: inside a field it is a character.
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
