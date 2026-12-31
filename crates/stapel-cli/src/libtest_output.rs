//! STP-78, STP-85: the limits of a Message for `stapel suite`. This file holds only the limits; the reading
//! of the output of libtest is `stapel_core::libtest`.

/// A Message after the limits: the last 50 lines at most, each of 1000 characters at most.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Message {
    /// The number of earlier lines that the cut left out; 0 when nothing was cut.
    pub left_out: usize,
    /// The lines that stay.
    pub lines: Vec<String>,
}

impl Message {
    /// The line `<n> earlier lines left out`, when lines were left out.
    pub fn cut_line(&self) -> Option<String> {
        (self.left_out > 0).then(|| format!("{} earlier lines left out", self.left_out))
    }
}

const MAX_LINES: usize = 50;
const MAX_CHARS: usize = 1000;

/// Applies the limits to the lines of a Message: control characters other than the tab go first, then
/// the blank lines at both ends, then a line over 1000 characters is cut, then only the last 50 lines stay.
pub(crate) fn trimmed(lines: Vec<String>) -> Message {
    let mut lines: Vec<String> = lines
        .into_iter()
        .map(|l| l.chars().filter(|c| *c == '\t' || !c.is_control()).collect())
        .collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let blank = lines.iter().take_while(|l| l.trim().is_empty()).count();
    lines.drain(..blank);
    for line in &mut lines {
        if let Some((end, _)) = line.char_indices().nth(MAX_CHARS) {
            line.truncate(end);
            line.push('…');
        }
    }
    let left_out = lines.len().saturating_sub(MAX_LINES);
    lines.drain(..left_out);
    Message { left_out, lines }
}
