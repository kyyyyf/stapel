//! The places block of the Frame (STP-60): where the Frame is in `ticket.md` and how a block is put into it.

use stapel_core::markdown::{Blocks, Scanned};

pub const BEGIN: &str = "<!-- stapel:places:begin -->";
pub const END: &str = "<!-- stapel:places:end -->";

/// The lines of `text` by the Markdown rule: the byte offset where each line starts, the offset after
/// it with its line break, and what the rule says of it.
fn read(text: &str) -> Vec<(usize, usize, Scanned)> {
    let mut blocks = Blocks::default();
    let mut offset = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let at = offset;
            offset += line.len();
            (at, offset, blocks.next(line.trim_end_matches(['\n', '\r'])))
        })
        .collect()
}

/// Whether the line is the whole `marker`, outside a Fence and a Comment of several lines.
fn is_marker(line: &Scanned, marker: &str) -> bool {
    !line.inside && line.line == marker
}

/// The byte range of the Frame in `text`: from the line after the Heading titled `Frame` (in any case)
/// to the start of the next Heading, or to the end; none when there is no such Heading. These are the
/// bounds that `stapel brief` prints.
pub fn frame_range(text: &str) -> Option<(usize, usize)> {
    let mut start = None;
    for (at, after, line) in read(text) {
        match start {
            None => {
                if line
                    .heading
                    .as_ref()
                    .is_some_and(|(_, title)| title.eq_ignore_ascii_case("frame"))
                {
                    start = Some(after);
                }
            }
            Some(from) => {
                if line.heading.is_some() {
                    return Some((from, at));
                }
            }
        }
    }
    start.map(|from| (from, text.len()))
}

/// Whether the markers of `text` are sound: none, or one begin line then one end line, both in the Frame.
/// A marker is a whole line. Returns the cause when they are broken.
pub fn check_markers(text: &str) -> Result<(), String> {
    let frame = frame_range(text);
    let mut begins: Vec<usize> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    for (at, _, line) in read(text) {
        if is_marker(&line, BEGIN) {
            begins.push(at);
        } else if is_marker(&line, END) {
            ends.push(at);
        }
    }
    if begins.is_empty() && ends.is_empty() {
        return Ok(());
    }
    let broken = |why: &str| Err(format!("the places markers are broken: {why}"));
    if begins.len() > 1 || ends.len() > 1 {
        return broken("more than one block");
    }
    let (Some(b), Some(e)) = (begins.first(), ends.first()) else {
        return broken("a lone marker");
    };
    if e < b {
        return broken("the end marker comes first");
    }
    match frame {
        Some((from, to)) if *b >= from && *e < to => Ok(()),
        _ => broken("the block is outside the Frame"),
    }
}

/// The byte range of the block in `text`: from the start of the first whole begin line to the end of the
/// first whole end line after it, with its newline. A marker is a whole line, as `check_markers` reads it.
pub fn block_range(text: &str) -> Option<(usize, usize)> {
    let mut begin = None;
    for (at, after, line) in read(text) {
        match begin {
            None if is_marker(&line, BEGIN) => begin = Some(at),
            Some(from) if is_marker(&line, END) => return Some((from, after)),
            _ => {}
        }
    }
    None
}

/// Whether any line of `text` is a whole marker line.
pub fn has_marker_line(text: &str) -> bool {
    read(text)
        .iter()
        .any(|(_, _, line)| is_marker(line, BEGIN) || is_marker(line, END))
}

/// `text` with `block` (the lines from the begin marker to the end marker, each with its newline) put after
/// the last non-empty line of the Frame, with one empty line before it and one after it. The text outside
/// the block does not change. A ticket with no Frame gives none.
pub fn place(text: &str, block: &str) -> Option<String> {
    let (from, to) = frame_range(text)?;
    let frame = &text[from..to];
    // The block takes the line ending of the file.
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let block = &block.replace("\r\n", "\n").replace('\n', eol);
    // A block in the Frame is replaced where it stands.
    if let Some((b, e)) = block_range(frame) {
        let mut out = String::with_capacity(text.len() + block.len());
        out.push_str(&text[..from + b]);
        out.push_str(block);
        out.push_str(&frame[e..]);
        out.push_str(&text[to..]);
        return Some(out);
    }
    // The end of the last non-empty line of the Frame, with its newline.
    let mut end = 0;
    let mut offset = 0;
    for line in frame.split_inclusive('\n') {
        offset += line.len();
        if !line.trim().is_empty() {
            end = offset;
        }
    }
    let at = from + end;
    let mut out = String::with_capacity(text.len() + block.len() + 2);
    out.push_str(&text[..at]);
    if !out.ends_with('\n') {
        out.push_str(eol);
    }
    out.push_str(eol);
    out.push_str(block);
    let rest = &text[at..];
    if !rest.is_empty() && !rest.starts_with(['\r', '\n']) {
        out.push_str(eol);
    }
    out.push_str(rest);
    Some(out)
}
