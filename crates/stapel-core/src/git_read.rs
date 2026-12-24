//! One reader of a repository for one History judgment (STP-81 step 1).
//!
//! `GitRead::open` makes the reader of the calling thread; it lives until the returned value is
//! dropped, also when the judgment fails. While it lives, the contents of files at full commit ids
//! come from one `git cat-file --batch` process, and the commits that touch a path come from one
//! read of the first-parent range. Outside a judgment, or for anything the reader does not
//! answer for, the callers start `git` as before.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The commits of one range in order, with the paths each one touches.
struct Walk {
    /// Commit id and message, oldest first.
    commits: Vec<(String, String)>,
    /// For each path, the indexes in `commits` of the commits that touch it, ascending.
    touched: HashMap<Vec<u8>, Vec<usize>>,
}

struct Reader {
    root: PathBuf,
    batch: Option<(Child, ChildStdin, BufReader<ChildStdout>)>,
    walks: HashMap<(String, String), Option<Walk>>,
}

thread_local! {
    static READER: RefCell<Option<Reader>> = const { RefCell::new(None) };
}

/// The open reader of the calling thread; dropping it closes the reader.
pub struct GitRead {
    owns: bool,
}

impl GitRead {
    /// Opens the reader for the repository at `root`. A reader that is open already stays.
    pub fn open(root: &Path) -> GitRead {
        let owns = READER.with(|r| {
            let mut r = r.borrow_mut();
            if r.is_some() {
                return false;
            }
            *r = Some(Reader {
                root: root.to_path_buf(),
                batch: None,
                walks: HashMap::new(),
            });
            true
        });
        GitRead { owns }
    }
}

impl Drop for GitRead {
    fn drop(&mut self) {
        if !self.owns {
            return;
        }
        let reader = READER.with(|r| r.borrow_mut().take());
        if let Some(Reader {
            batch: Some((mut child, stdin, out)),
            ..
        }) = reader
        {
            drop(stdin);
            drop(out);
            let _ = child.wait();
        }
    }
}

/// Whether `id` is a full commit id: 40 or 64 lower-case hexadecimal digits.
fn full_id(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Reader {
    fn start(&self) -> Option<(Child, ChildStdin, BufReader<ChildStdout>)> {
        let mut child = Command::new("git")
            .args(["cat-file", "--batch"])
            .current_dir(&self.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdin = child.stdin.take()?;
        let out = BufReader::new(child.stdout.take()?);
        Some((child, stdin, out))
    }

    /// The answer of the batch process for `spec`: `Some(Some(bytes))` for a blob, `Some(None)` for
    /// a name that does not exist, `None` when the caller must ask `git show`.
    fn object(&mut self, spec: &str) -> Option<Option<Vec<u8>>> {
        if spec.contains('\n') {
            return None;
        }
        if self.batch.is_none() {
            self.batch = Some(self.start()?);
        }
        let answer = {
            let (_, stdin, out) = self.batch.as_mut()?;
            // One request, flushed, and its whole answer read before the next request.
            let wrote = stdin
                .write_all(spec.as_bytes())
                .and_then(|_| stdin.write_all(b"\n"))
                .and_then(|_| stdin.flush());
            wrote.ok().and_then(|_| read_answer(out))
        };
        match answer {
            Some(Answer::Blob(bytes)) => Some(Some(bytes)),
            Some(Answer::Missing) => Some(None),
            Some(Answer::Other) => None,
            None => {
                // The process ended or spoke out of turn: it is not used again.
                if let Some((mut child, stdin, out)) = self.batch.take() {
                    drop(stdin);
                    drop(out);
                    let _ = child.kill();
                    let _ = child.wait();
                }
                None
            }
        }
    }

    fn walk(&mut self, from: &str, head: &str) -> Option<&Walk> {
        let key = (from.to_string(), head.to_string());
        if !self.walks.contains_key(&key) {
            let walk = read_walk(&self.root, from, head);
            self.walks.insert(key.clone(), walk);
        }
        self.walks[&key].as_ref()
    }
}

/// What the batch process said about one name.
enum Answer {
    Blob(Vec<u8>),
    Missing,
    /// An entry that is no blob, or a name that is ambiguous: `git show` answers.
    Other,
}

/// Reads one answer of `git cat-file --batch`; `None` means the process cannot be trusted.
fn read_answer(out: &mut BufReader<ChildStdout>) -> Option<Answer> {
    let mut line = String::new();
    if out.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let line = line.strip_suffix('\n')?;
    if line.ends_with(" missing") {
        return Some(Answer::Missing);
    }
    if line.ends_with(" ambiguous") {
        return Some(Answer::Other);
    }
    let mut tail = line.rsplitn(3, ' ');
    let size: usize = tail.next()?.parse().ok()?;
    let kind = tail.next()?;
    let mut body = vec![0u8; size];
    out.read_exact(&mut body).ok()?;
    let mut end = [0u8; 1];
    out.read_exact(&mut end).ok()?;
    if end[0] != b'\n' {
        return None;
    }
    // An entry that is no blob goes to `git show`.
    if kind != "blob" {
        return Some(Answer::Other);
    }
    Some(Answer::Blob(body))
}

/// The first-parent range `from..head` in one `git log`: ids, messages and raw changes with `-M`.
fn read_walk(root: &Path, from: &str, head: &str) -> Option<Walk> {
    let out = Command::new("git")
        .args([
            "log",
            "-z",
            "--first-parent",
            "--reverse",
            "--diff-merges=first-parent",
            "--raw",
            "-r",
            "-M",
            "--no-abbrev",
            "--format=%H%x00%B",
            &format!("{from}..{head}"),
        ])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let fields: Vec<&[u8]> = out.stdout.split(|b| *b == 0).collect();
    let mut walk = Walk {
        commits: Vec::new(),
        touched: HashMap::new(),
    };
    let mut i = 0;
    while i < fields.len() {
        let id = fields[i];
        if id.is_empty() || id == b"\n" {
            i += 1;
            continue;
        }
        let id = String::from_utf8_lossy(id).trim_start_matches('\n').to_string();
        if !full_id(&id) {
            return None;
        }
        let message = String::from_utf8_lossy(fields.get(i + 1)?).into_owned();
        i += 2;
        let index = walk.commits.len();
        walk.commits.push((id, message));
        // The raw records of the commit: `:modes ids status`, then one path or two for R and C.
        while i < fields.len() {
            // The first raw record of a commit follows a line end.
            let record = fields[i].strip_prefix(b"\n").unwrap_or(fields[i]);
            if record.is_empty() {
                i += 1;
                continue;
            }
            let Some(meta) = record.strip_prefix(b":") else {
                break;
            };
            let status = meta.split(|b| *b == b' ').nth(4)?.first().copied()?;
            let paths = if status == b'R' || status == b'C' { 2 } else { 1 };
            for path in fields.get(i + 1..i + 1 + paths)? {
                let list = walk.touched.entry(path.to_vec()).or_default();
                if list.last() != Some(&index) {
                    list.push(index);
                }
            }
            i += 1 + paths;
        }
    }
    Some(walk)
}

/// The blob `spec` (`<commit>:<path>` or an object id) when the reader answers for it: the outer
/// `None` means the caller asks `git`.
pub fn blob(root: &Path, commit: Option<&str>, spec: &str) -> Option<Option<Vec<u8>>> {
    if commit.is_some_and(|c| !full_id(c)) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        reader.object(spec)
    })
}

/// The commits after `from` up to `head` on the first-parent history that touch `path`, oldest
/// first, with their messages; `None` when the reader does not answer for the range.
pub fn touching(root: &Path, from: &str, head: &str, path: &str) -> Option<Vec<(String, String)>> {
    if !full_id(from) || !full_id(head) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        let walk = reader.walk(from, head)?;
        let prefix = format!("{path}/");
        let mut found: Vec<usize> = Vec::new();
        for (name, list) in &walk.touched {
            if name.as_slice() == path.as_bytes() || name.starts_with(prefix.as_bytes()) {
                found.extend(list);
            }
        }
        found.sort_unstable();
        found.dedup();
        Some(found.into_iter().map(|i| walk.commits[i].clone()).collect())
    })
}
