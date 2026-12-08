//! The places block of the Frame (STP-60): where the Frame is in `ticket.md` and how a block is put into it.

pub const BEGIN: &str = "<!-- stapel:places:begin -->";
pub const END: &str = "<!-- stapel:places:end -->";

/// Whether the line is an ATX heading, as `stapel_core::brief::frame_of` reads one.
fn is_heading(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    line.len() - rest.len() <= 3
        && (1..=6).contains(&hashes)
        && rest[hashes..].starts_with([' ', '\t'])
}

/// The state of a code fence while the lines of a text are read one after another.
#[derive(Default)]
struct Fence(Option<(u8, usize)>);

impl Fence {
    /// Feeds the next line; true when the line is a fence line or stands inside a fence.
    fn skips(&mut self, bare: &str) -> bool {
        let rest = bare.trim_start_matches(' ');
        let indent = bare.len() - rest.len();
        let ch = rest.bytes().next().unwrap_or(0);
        let run = rest.bytes().take_while(|b| *b == ch).count();
        let marks = indent <= 3 && (ch == b'`' || ch == b'~') && run >= 3;
        match self.0 {
            None => {
                if marks && !(ch == b'`' && rest[run..].contains('`')) {
                    self.0 = Some((ch, run));
                    return true;
                }
                false
            }
            Some((open, len)) => {
                if marks && ch == open && run >= len && rest[run..].trim().is_empty() {
                    self.0 = None;
                }
                true
            }
        }
    }
}

/// The byte range of the Frame in `text`: from the line after the `### Frame` heading to the start of the
/// next heading line, or to the end; none when there is no Frame heading.
pub fn frame_range(text: &str) -> Option<(usize, usize)> {
    let mut offset = 0;
    let mut start = None;
    for line in text.split_inclusive('\n') {
        let at = offset;
        offset += line.len();
        let bare = line.trim_end_matches(['\n', '\r']);
        match start {
            None => {
                if is_heading(bare)
                    && bare
                        .trim()
                        .trim_start_matches('#')
                        .trim()
                        .eq_ignore_ascii_case("frame")
                {
                    start = Some(offset);
                }
            }
            Some(from) => {
                if is_heading(bare) {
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
    let mut offset = 0;
    let mut fence = Fence::default();
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        if fence.skips(bare) {
            offset += line.len();
            continue;
        }
        if bare == BEGIN {
            begins.push(offset);
        } else if bare == END {
            ends.push(offset);
        }
        offset += line.len();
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
    let mut offset = 0;
    let mut begin = None;
    let mut fence = Fence::default();
    for line in text.split_inclusive('\n') {
        let at = offset;
        offset += line.len();
        let bare = line.trim_end_matches(['\n', '\r']);
        if fence.skips(bare) {
            continue;
        }
        match begin {
            None if bare == BEGIN => begin = Some(at),
            Some(from) if bare == END => return Some((from, offset)),
            _ => {}
        }
    }
    None
}

/// Whether any line of `text` is a whole marker line.
pub fn has_marker_line(text: &str) -> bool {
    let mut fence = Fence::default();
    text.lines().any(|l| {
        let bare = l.trim_end_matches('\r');
        !fence.skips(bare) && matches!(bare, BEGIN | END)
    })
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
