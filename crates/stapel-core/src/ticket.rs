//! Sections of `ticket.md` (STP-2 AC-9).
//!
//! A section heading is an ATX level-2 heading (`## Title`, up to three leading spaces, an optional
//! closing run of `#`) outside fenced code blocks and HTML comment blocks. Setext headings and
//! indented code are not headings. A section runs to the next level-2 heading.

use std::path::Path;

pub use crate::markdown::{ends_open, is_table_line, is_table_separator, scan, table_cells, Scanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    /// The text between this heading and the next level-2 heading, without the heading line.
    pub body: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Lookup<'a> {
    Found(&'a str),
    Missing,
    Duplicated,
}

/// Reads `ticket.md`; a missing or non-UTF-8 file is an error that names the file.
pub fn read(path: &Path) -> Result<String, String> {
    crate::state::read_bounded(path)
}

pub fn parse(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for scanned in scan(text) {
        match scanned.heading {
            Some((2, title)) => sections.push(Section {
                title,
                body: String::new(),
            }),
            _ => {
                if let Some(current) = sections.last_mut() {
                    current.body.push_str(&scanned.line);
                    current.body.push('\n');
                }
            }
        }
    }
    sections
}

/// The section whose heading equals `title`, compared without case.
pub fn find<'a>(sections: &'a [Section], title: &str) -> Lookup<'a> {
    let mut matches = sections
        .iter()
        .filter(|s| s.title.trim().eq_ignore_ascii_case(title.trim()));
    match (matches.next(), matches.next()) {
        (None, _) => Lookup::Missing,
        (Some(s), None) => Lookup::Found(&s.body),
        (Some(_), Some(_)) => Lookup::Duplicated,
    }
}

impl<'a> Lookup<'a> {
    /// The body when the section was found exactly once.
    pub fn found(&self) -> Option<&'a str> {
        match self {
            Lookup::Found(body) => Some(body),
            _ => None,
        }
    }
}
