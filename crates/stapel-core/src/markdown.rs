//! The Markdown rule of `stapel-core` (STP-87): the lines of a text with their headings, fenced code
//! blocks and HTML comment blocks, and the cells of a table line. `ticket`, the spec delta and the spec
//! tree read through it.

/// One line of a text as `parse` sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scanned {
    /// The line without its line break.
    pub line: String,
    /// The level (1 to 6) and title of an ATX heading outside fences and HTML comment blocks.
    pub heading: Option<(usize, String)>,
    /// The line opens, closes or lies inside a fenced code block or an HTML comment block.
    pub in_block: bool,
    /// The line lies inside a fenced code block, or inside an HTML comment block that began on an
    /// earlier line; the fence lines and the first line of a comment are not inside.
    pub inside: bool,
    /// The line belongs to an HTML comment outside a fence: its first line, the lines inside and its
    /// last line, also a comment of one line. A fence line is no comment line.
    pub comment: bool,
}

/// The lines of `text` with the heading and block rules of `parse`.
pub fn scan(text: &str) -> Vec<Scanned> {
    scan_state(text).0
}

/// Whether the scanned line is the whole `marker`, outside a Fence and a Comment of several lines.
pub fn is_marker(line: &Scanned, marker: &str) -> bool {
    !line.inside && line.line == marker
}

/// The cells of a table line by the Row rule (STP-73), not trimmed: `None` when the line has more than
/// three leading blanks or does not then start with `|`. A `|` splits the line, except inside a
/// backticked span (a run of backticks up to the next run of the same length; a run with no closing run
/// opens none) and when escaped: outside a span a `\` escapes the next character. The first `|` and a
/// last `|` that splits are borders and give no cell.
pub fn table_cells(line: &str) -> Option<Vec<&str>> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let rest = rest.strip_prefix('|')?;
    let bytes = rest.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'`' => {
                let run = bytes[at..].iter().take_while(|b| **b == b'`').count();
                let mut close = None;
                let mut k = at + run;
                while k < bytes.len() {
                    if bytes[k] == b'`' {
                        let n = bytes[k..].iter().take_while(|b| **b == b'`').count();
                        if n == run {
                            close = Some(k + n);
                            break;
                        }
                        k += n;
                    } else {
                        k += 1;
                    }
                }
                at = close.unwrap_or(at + run);
            }
            b'|' => {
                out.push(&rest[start..at]);
                start = at + 1;
                at += 1;
            }
            _ => at += 1,
        }
    }
    if !rest[start..].trim().is_empty() {
        out.push(&rest[start..]);
    }
    Some(out)
}

/// Whether a line is a table line by the Row rule (`table_cells`).
pub fn is_table_line(line: &str) -> bool {
    table_cells(line).is_some()
}

/// Whether a line is the separator under a table header: a table line with at least one cell, each
/// cell of `-` and `:` with at least one `-`.
pub fn is_table_separator(line: &str) -> bool {
    table_cells(line).is_some_and(|cells| {
        !cells.is_empty()
            && cells.iter().all(|c| {
                let c = c.trim();
                c.contains('-') && c.bytes().all(|b| matches!(b, b'-' | b':'))
            })
    })
}

/// Whether `text` ends inside a fence or an HTML comment block that no line closes.
pub fn ends_open(text: &str) -> bool {
    scan_state(text).1
}

fn scan_state(text: &str) -> (Vec<Scanned>, bool) {
    // Lone CR (old Mac editors) ends a line too.
    let text = &text.replace("\r\n", "\n").replace('\r', "\n");
    let mut blocks = Blocks::default();
    let out = text.split('\n').map(|line| blocks.next(line)).collect();
    (out, blocks.is_open())
}

/// The state of a reader that takes the lines of a text one after another: whether it stands in a
/// Fence or in a Comment. `scan` uses it; so does a reader that needs the byte offsets of the lines.
#[derive(Debug, Default, Clone)]
pub struct Blocks {
    fence: Option<(char, usize)>,
    in_comment: bool,
}

impl Blocks {
    /// Takes the next line (without its line break; a `\r` at its end is ignored) and says what it is.
    pub fn next(&mut self, line: &str) -> Scanned {
        let line_nl = line.strip_suffix('\r').unwrap_or(line);
        let mut in_block = true;
        let mut inside = false;
        let mut comment = false;
        let heading = if let Some((ch, len)) = self.fence {
            inside = !closes_fence(line_nl, ch, len);
            if !inside {
                self.fence = None;
            }
            None
        } else if self.in_comment {
            inside = true;
            comment = true;
            if line_nl.contains("-->") {
                self.in_comment = false;
            }
            None
        } else if let Some(open) = opens_fence(line_nl) {
            self.fence = Some(open);
            None
        } else if let Some(rest) = indented_at_most_3(line_nl).strip_prefix("<!--") {
            self.in_comment = !rest.contains("-->");
            comment = true;
            None
        } else {
            in_block = false;
            atx_heading(line_nl)
        };
        Scanned {
            line: line.to_string(),
            heading,
            in_block,
            inside,
            comment,
        }
    }

    /// Whether a Fence or a Comment is open, that is, no line closed it yet.
    pub fn is_open(&self) -> bool {
        self.fence.is_some() || self.in_comment
    }
}

/// Whether `text` has a Heading of `level` with the title `title`.
pub fn has_heading(text: &str, level: usize, title: &str) -> bool {
    scan(text)
        .iter()
        .any(|s| s.heading.as_ref().is_some_and(|(n, t)| *n == level && t == title))
}

/// The line without up to three leading spaces, or `""` when it is indented four or more.
fn indented_at_most_3(line: &str) -> &str {
    let spaces = line.len() - line.trim_start_matches(' ').len();
    if spaces > 3 { "" } else { &line[spaces..] }
}

fn opens_fence(line: &str) -> Option<(char, usize)> {
    let rest = indented_at_most_3(line);
    let ch = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = rest.chars().take_while(|c| *c == ch).count();
    // A backtick fence's info string may not contain backticks.
    let info = &rest[len..];
    (len >= 3 && !(ch == '`' && info.contains('`'))).then_some((ch, len))
}

fn closes_fence(line: &str, ch: char, len: usize) -> bool {
    let rest = indented_at_most_3(line);
    let run = rest.chars().take_while(|c| *c == ch).count();
    run >= len && rest[run..].trim().is_empty()
}

fn atx_heading(line: &str) -> Option<(usize, String)> {
    let rest = indented_at_most_3(line);
    let level = rest.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &rest[level..];
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let title = rest.trim_matches([' ', '\t']);
    if title.is_empty() {
        return None;
    }
    // A closing run of `#` goes away only after a blank or a tab; a title of only `#` stays.
    let before_run = title.trim_end_matches('#');
    let title = if before_run.ends_with([' ', '\t']) {
        before_run.trim_end_matches([' ', '\t'])
    } else {
        title
    };
    Some((level, title.to_string()))
}

/// A table of scanned lines: the header at `start`, the separator under it, the rows up to `end`
/// (exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    pub start: usize,
    pub end: usize,
}

/// Whether the scanned line starts a table row: no Block line, and a table line by `table_cells`.
pub fn is_row(line: &Scanned) -> bool {
    !line.in_block && is_table_line(&line.line)
}

/// The run of row lines that starts at `from`, as the end of the run (`from` when `lines[from]` is no row).
pub fn row_run_end(lines: &[Scanned], from: usize) -> usize {
    let mut end = from;
    while end < lines.len() && is_row(&lines[end]) {
        end += 1;
    }
    end
}

/// The tables of scanned lines: each maximal run of row lines whose second line is a separator.
pub fn tables(lines: &[Scanned]) -> Vec<Table> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let end = row_run_end(lines, at);
        if end == at {
            at += 1;
            continue;
        }
        if end - at >= 2 && is_table_separator(&lines[at + 1].line) {
            out.push(Table { start: at, end });
        }
        at = end;
    }
    out
}
