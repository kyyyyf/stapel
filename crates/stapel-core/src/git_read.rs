//! One reader of a repository for one History judgment (STP-81 step 1).
//!
//! `GitRead::open` makes the reader of the calling thread; it lives until the returned value is
//! dropped, also when the judgment fails. While it lives, the contents of files at full commit ids
//! come from one `git cat-file --batch` process, and the commits that touch a path come from one
//! read of the first-parent range. Outside a judgment, or for anything the reader does not
//! answer for, the callers start `git` as before.
//!
//! A range is read by up to three `git log` processes, which answer different questions:
//! - the raw walk (the person's settings): the commits, their messages and parents, and the
//!   changes that `parent_and_changes` gives;
//! - the plain walk (the settings of `git diff-tree`): the changes that `plain_changes` gives;
//! - the touch walk (`--ignore-submodules=none` on the command line): the paths that `touching`
//!   gives, which sees a submodule that `.gitmodules` says to ignore.
//!
//! A fourth read, the names walk, answers `changed_names`: the same range with
//! `git log --name-only --no-renames -z` and the settings of the person, so that the names come in
//! the order of `git diff --name-only --no-renames -z` (`diff.orderFile` included). Like the plain
//! and the touch walk it is read only when asked, dropped with the walk of its key, and
//! remembered when it failed. A commit that no walk holds is one read of the same form.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The commits of one range in order, with the paths each one touches.
struct Walk {
    /// The commit the range starts after.
    from: String,
    /// Commit id and message, oldest first.
    commits: Vec<(String, String)>,
    /// For each path, the indexes in `commits` of the commits that touch it, ascending.
    touched: HashMap<Vec<u8>, Vec<usize>>,
    /// All parents of each commit, in order of `commits`.
    parents: Vec<Vec<String>>,
    /// The raw changes of each commit against its first parent, in the form of
    /// `git diff --raw -M -z`.
    raws: Vec<Vec<u8>>,
    /// The index in `commits` of each commit id.
    index: HashMap<String, usize>,
}

/// The first parent of a commit, its raw changes against it (`git diff --raw -M -z` form) and its
/// message.
type Info = Option<(String, Vec<u8>, String)>;

struct Reader {
    root: PathBuf,
    batch: Option<(Child, ChildStdin, BufReader<ChildStdout>)>,
    /// The widest walk read for each head; a narrower walk read later for the same head is kept
    /// under `<head>\n<from>`.
    walks: HashMap<String, Walk>,
    /// The same ranges read with the settings of `git diff-tree`, by the keys of `walks`.
    plains: HashMap<String, Walk>,
    /// The same ranges read with `--ignore-submodules=none`, by the keys of `walks`.
    touches: HashMap<String, Walk>,
    /// The keys of `walks` whose `plains` or `touches` read failed.
    failed_derived: std::collections::HashSet<(String, Kind)>,
    /// The same ranges read as the names walk, by the keys of `walks`.
    names: HashMap<String, Walk>,
    /// The names walk of single commits that no walk holds.
    name_infos: HashMap<String, Option<(bool, Vec<u8>)>>,
    /// The same reads for the commits that no walk holds.
    plain_infos: HashMap<String, Info>,
    /// The commit ids that names resolved to.
    refs: HashMap<String, Option<String>>,
    /// The ranges `git` could not read.
    failed: std::collections::HashSet<(String, String)>,
    infos: HashMap<String, Info>,
    trees: HashMap<String, Option<Vec<u8>>>,
    /// The entries of a tree listing by path: the commit, then the path, then the listing line.
    entries: HashMap<String, HashMap<Vec<u8>, Vec<u8>>>,
    /// The answers of `merge-base --is-ancestor`.
    ancestors: HashMap<(String, String), bool>,
    /// The answers of `merge-base` for a pair of commits.
    bases: HashMap<(String, String), Option<String>>,
    /// The output of `git log --name-only` for a range.
    touched_logs: HashMap<(String, String), Result<Vec<u8>, String>>,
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
                plains: HashMap::new(),
                touches: HashMap::new(),
                failed_derived: std::collections::HashSet::new(),
                names: HashMap::new(),
                name_infos: HashMap::new(),
                plain_infos: HashMap::new(),
                refs: HashMap::new(),
                failed: std::collections::HashSet::new(),
                infos: HashMap::new(),
                trees: HashMap::new(),
                entries: HashMap::new(),
                ancestors: HashMap::new(),
                bases: HashMap::new(),
                touched_logs: HashMap::new(),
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
        // `cat-file --batch` drops a carriage return at the end of an input line.
        if spec.contains('\n') || spec.contains('\r') {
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

    /// The walk that holds the range `from..head` and the index of its first commit in it. A
    /// commit of the first-parent line that a read walk holds starts a range of it; an older one
    /// reads a wider walk.
    fn walk(&mut self, from: &str, head: &str) -> Option<(&Walk, usize)> {
        let (key, start) = self.walk_key(from, head)?;
        Some((self.walks.get(&key)?, start))
    }

    /// The same read as the key of the walk in `walks` and the index of the first commit.
    fn walk_key(&mut self, from: &str, head: &str) -> Option<(String, usize)> {
        let inside = |walk: &Walk| {
            if walk.from == from {
                return Some(0);
            }
            walk.commits.iter().position(|(id, _)| id == from).map(|i| i + 1)
        };
        let wide = head.to_string();
        let narrow = format!("{head}\n{from}");
        let mut found: Option<(String, usize)> = None;
        for key in [&wide, &narrow] {
            if let Some(start) = self.walks.get(key).and_then(inside) {
                found = Some((key.clone(), start));
                break;
            }
        }
        if found.is_none() {
            let failed = (from.to_string(), head.to_string());
            if self.failed.contains(&failed) {
                return None;
            }
            let Some(walk) = read_walk(&self.root, from, head, Kind::Raw) else {
                self.failed.insert(failed);
                return None;
            };
            // A narrower walk does not replace the wider one of the same head.
            let keep = self
                .walks
                .get(&wide)
                .is_some_and(|old| old.commits.len() > walk.commits.len());
            let key = if keep { narrow } else { wide };
            let start = inside(&walk)?;
            // A walk that replaces another one takes its range: what was read from the old one
            // does not fit it.
            self.plains.remove(&key);
            self.touches.remove(&key);
            self.names.remove(&key);
            for kind in [Kind::Plain, Kind::Touch, Kind::Names] {
                self.failed_derived.remove(&(key.clone(), kind));
            }
            self.walks.insert(key.clone(), walk);
            found = Some((key, start));
        }
        found
    }

    /// The walk of the key `key` read with the settings of `git diff-tree`.
    fn plain_walk(&mut self, key: &str) -> Option<&Walk> {
        self.derived(key, Kind::Plain)
    }

    /// The walk of the key `key` read with `--ignore-submodules=none`.
    fn touch_walk(&mut self, key: &str) -> Option<&Walk> {
        self.derived(key, Kind::Touch)
    }

    /// The walk of the key `key` read as `kind` says, once; a read that failed is not started again.
    fn derived(&mut self, key: &str, kind: Kind) -> Option<&Walk> {
        let held = |r: &Self| match kind {
            Kind::Touch => r.touches.contains_key(key),
            Kind::Names => r.names.contains_key(key),
            _ => r.plains.contains_key(key),
        };
        if !held(self) {
            let failed = (key.to_string(), kind);
            if self.failed_derived.contains(&failed) {
                return None;
            }
            let from = self.walks.get(key)?.from.clone();
            let head = key.split('\n').next().unwrap_or("");
            let read = if kind == Kind::Names {
                read_names_walk(&self.root, &format!("{from}..{head}"), false)
            } else {
                read_walk(&self.root, &from, head, kind)
            };
            let Some(walk) = read else {
                self.failed_derived.insert(failed);
                return None;
            };
            let slot = match kind {
                Kind::Touch => &mut self.touches,
                Kind::Names => &mut self.names,
                _ => &mut self.plains,
            };
            slot.insert(key.to_string(), walk);
        }
        match kind {
            Kind::Touch => self.touches.get(key),
            Kind::Names => self.names.get(key),
            _ => self.plains.get(key),
        }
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

/// The settings that make a `git log` read the changes as `git diff-tree` does; `diff-tree` reads
/// none of them.
const PLAIN: [&str; 6] = [
    "-c",
    "diff.ignoreSubmodules=none",
    "-c",
    "diff.orderFile=/dev/null",
    "-c",
    "diff.relative=false",
];

/// How a range is read: with the settings of the person (`Raw`), as `git diff-tree` reads it
/// (`Plain`), or as `Plain` with `--ignore-submodules=none` on the command line (`Touch`), which
/// is the only way to see a submodule that `.gitmodules` says to ignore.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Raw,
    Plain,
    Touch,
    /// The names of the changes with the settings of the person (`read_names_walk`).
    Names,
}

/// The `-c` settings before `log`: a root commit shows its changes whatever `log.showRoot` says.
fn settings(kind: Kind) -> Vec<&'static str> {
    let mut args = vec!["-c", "log.showRoot=true"];
    if kind == Kind::Plain || kind == Kind::Touch {
        args.extend(PLAIN);
    }
    args
}

/// A range (`from..head`) or one commit (`-1 <sha>` with `single`) read as the names walk: the
/// commits with their parents and the names `git diff --name-only --no-renames -z` gives for each,
/// joined, each name followed by a NUL.
fn read_names_walk(root: &Path, spec: &str, single: bool) -> Option<Walk> {
    let out = Command::new("git")
        .args(settings(Kind::Names))
        .args(["log", "--no-show-signature", "--name-only", "--no-renames", "-z"])
        .args(["--first-parent", "--diff-merges=first-parent", "--format=%H %P"])
        .args(if single { &["-1"][..] } else { &[][..] })
        .arg(spec)
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut walk = Walk {
        from: String::new(),
        commits: Vec::new(),
        touched: HashMap::new(),
        parents: Vec::new(),
        raws: Vec::new(),
        index: HashMap::new(),
    };
    for field in out.stdout.split(|b| *b == 0) {
        let line = field.strip_prefix(b"\n").unwrap_or(field);
        // A header is a full id, a space and the parent ids; a name never is one.
        let header = std::str::from_utf8(field).ok().and_then(|text| {
            let (id, rest) = text.split_once(' ')?;
            (full_id(id) && rest.split(' ').all(|p| p.is_empty() || full_id(p)) && !rest.contains("  "))
                .then(|| (id.to_string(), rest.split_whitespace().map(String::from).collect::<Vec<_>>()))
        });
        if let Some((id, parents)) = header {
            walk.index.insert(id.clone(), walk.commits.len());
            walk.commits.push((id, String::new()));
            walk.parents.push(parents);
            walk.raws.push(Vec::new());
        } else if !line.is_empty() {
            let raw = walk.raws.last_mut()?;
            raw.extend_from_slice(line);
            raw.push(0);
        }
    }
    Some(walk)
}

/// The first-parent range `from..head` in one `git log`: ids, messages and raw changes with `-M`,
/// read as `kind` says.
fn read_walk(root: &Path, from: &str, head: &str, kind: Kind) -> Option<Walk> {
    let out = Command::new("git")
        .args(settings(kind))
        .args(["log", "--no-show-signature"])
        .args(if kind == Kind::Touch { &["--ignore-submodules=none"][..] } else { &[][..] })
        .args([
            "-z",
            "--first-parent",
            "--reverse",
            "--diff-merges=first-parent",
            "--raw",
            "-r",
            "-M",
            "--no-abbrev",
            "--format=%H%x00%P%x00%B",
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
        from: from.to_string(),
        commits: Vec::new(),
        touched: HashMap::new(),
        parents: Vec::new(),
        raws: Vec::new(),
        index: HashMap::new(),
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
        let parents: Vec<String> = std::str::from_utf8(fields.get(i + 1)?)
            .ok()?
            .split_whitespace()
            .map(String::from)
            .collect();
        if !parents.iter().all(|p| full_id(p)) {
            return None;
        }
        let message = String::from_utf8_lossy(fields.get(i + 2)?).into_owned();
        i += 3;
        let index = walk.commits.len();
        walk.index.insert(id.clone(), index);
        walk.commits.push((id, message));
        walk.parents.push(parents);
        let mut raw: Vec<u8> = Vec::new();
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
            raw.extend_from_slice(record);
            raw.push(0);
            for path in fields.get(i + 1..i + 1 + paths)? {
                let list = walk.touched.entry(path.to_vec()).or_default();
                if list.last() != Some(&index) {
                    list.push(index);
                }
                raw.extend_from_slice(path);
                raw.push(0);
            }
            i += 1 + paths;
        }
        walk.raws.push(raw);
    }
    Some(walk)
}

/// The first parent of `sha` and its raw changes against it, from one `git log`.
fn read_info(root: &Path, sha: &str, kind: Kind) -> Info {
    let out = Command::new("git")
        .args(settings(kind))
        .args([
            "log",
            "--no-show-signature",
            "-1",
            "-z",
            "--first-parent",
            "--diff-merges=first-parent",
            "--raw",
            "-r",
            "-M",
            "--no-abbrev",
            "--format=%P%x00%B%x00",
            sha,
        ])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut fields = out.stdout.split(|b| *b == 0);
    let parents = std::str::from_utf8(fields.next()?).ok()?.trim();
    // A root commit has no parent: the caller asks `git`.
    let parent = parents.split(' ').next().filter(|p| full_id(p))?.to_string();
    let message = String::from_utf8_lossy(fields.next()?).into_owned();
    // The format ends with its own NUL, and the first raw record follows a line end.
    let mut raw = Vec::new();
    for (n, field) in fields.skip(1).enumerate() {
        let field = if n == 0 { field.strip_prefix(b"\n").unwrap_or(field) } else { field };
        raw.extend_from_slice(field);
        raw.push(0);
    }
    // The last split field is the empty tail after the final NUL.
    if raw.len() >= 2 && raw[raw.len() - 2] == 0 {
        raw.pop();
    }
    if raw == [0] {
        raw.clear();
    }
    Some((parent, raw, message))
}

/// The message of the full commit id `sha` when the reader answers for it.
pub fn message(root: &Path, sha: &str) -> Option<String> {
    parent_and_changes(root, sha).map(|(_, _, message)| message)
}

/// The first parent of the full commit id `sha` and its changes against it as the output of
/// `git diff --raw -M -z <parent> <sha>`; `None` when the reader does not answer for `sha`.
pub fn parent_and_changes(root: &Path, sha: &str) -> Info {
    if !full_id(sha) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        // A commit of a read walk answers from it; a root commit has no parent to answer with.
        if let Some((walk, at)) = reader.walks.values().find_map(|w| w.index.get(sha).map(|at| (w, *at))) {
            let parent = walk.parents[at].first()?.clone();
            return Some((parent, walk.raws[at].clone(), walk.commits[at].1.clone()));
        }
        if !reader.infos.contains_key(sha) {
            let info = read_info(&reader.root, sha, Kind::Raw);
            reader.infos.insert(sha.to_string(), info);
        }
        reader.infos[sha].clone()
    })
}

/// The changes of the full commit id `sha` against its first parent in the form of
/// `git diff-tree --raw -z -M`, whatever `diff.ignoreSubmodules`, `diff.orderFile` and
/// `diff.relative` say; a range read once holds them for all its commits. `None` when the reader
/// does not answer for `sha`.
pub fn plain_changes(root: &Path, sha: &str) -> Option<Vec<u8>> {
    if !full_id(sha) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        let held = reader
            .walks
            .iter()
            .find(|(_, w)| w.index.contains_key(sha))
            .map(|(key, _)| key.clone());
        if let Some(key) = held {
            let walk = reader.plain_walk(&key)?;
            let at = *walk.index.get(sha)?;
            walk.parents[at].first()?;
            return Some(walk.raws[at].clone());
        }
        if !reader.plain_infos.contains_key(sha) {
            let info = read_info(&reader.root, sha, Kind::Plain);
            reader.plain_infos.insert(sha.to_string(), info);
        }
        reader.plain_infos[sha].as_ref().map(|(_, raw, _)| raw.clone())
    })
}

/// The names `git diff --name-only --no-renames -z <parent> <sha>` gives for the full commit id
/// `sha`, each followed by a NUL, in the order of `git` with the settings of the person. A commit
/// of a range read before comes from the names walk of that range, any other commit from one read
/// of the same form. `None` when the reader does not answer for `sha`, and for a root commit.
pub fn changed_names(root: &Path, sha: &str) -> Option<Vec<u8>> {
    if !full_id(sha) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        let held = reader
            .walks
            .iter()
            .find(|(_, w)| w.index.contains_key(sha))
            .map(|(key, _)| key.clone());
        if let Some(key) = held {
            let walk = reader.derived(&key, Kind::Names)?;
            let at = *walk.index.get(sha)?;
            walk.parents[at].first()?;
            return Some(walk.raws[at].clone());
        }
        if !reader.name_infos.contains_key(sha) {
            let info = read_names_walk(&reader.root, sha, true).and_then(|walk| {
                let at = *walk.index.get(sha)?;
                let has_parent = !walk.parents[at].is_empty();
                Some((has_parent, walk.raws[at].clone()))
            });
            reader.name_infos.insert(sha.to_string(), info);
        }
        reader.name_infos[sha]
            .as_ref()
            .filter(|(has_parent, _)| *has_parent)
            .map(|(_, names)| names.clone())
    })
}

/// The commit id of `name` (a reference); asked once while a reader is open.
pub fn resolve(root: &Path, name: &str) -> Option<String> {
    let known = READER.with(|r| {
        let r = r.borrow();
        let reader = r.as_ref().filter(|r| r.root == root)?;
        reader.refs.get(name).cloned()
    });
    if let Some(answer) = known {
        return answer;
    }
    let answer = crate::steps::git(
        root,
        &["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")],
    )
    .ok()
    .map(|b| String::from_utf8_lossy(&b).trim().to_string())
    .filter(|id| full_id(id));
    READER.with(|r| {
        if let Some(reader) = r.borrow_mut().as_mut().filter(|r| r.root == root) {
            reader.refs.insert(name.to_string(), answer.clone());
        }
    });
    answer
}

/// Reads the first-parent range `from..head` now, so that its commits answer from one `git log`:
/// parents, messages and raw changes. Nothing happens without an open reader.
pub fn prefetch(root: &Path, from: &str, head: &str) {
    if !full_id(from) || !full_id(head) {
        return;
    }
    READER.with(|r| {
        if let Some(reader) = r.borrow_mut().as_mut().filter(|r| r.root == root) {
            let _ = reader.walk(from, head);
        }
    });
}

/// All parents of the commit `sha` when a read walk holds it.
pub fn parents(root: &Path, sha: &str) -> Option<Vec<String>> {
    READER.with(|r| {
        let r = r.borrow();
        let reader = r.as_ref().filter(|r| r.root == root)?;
        reader
            .walks
            .values()
            .find_map(|w| w.index.get(sha).map(|at| w.parents[*at].clone()))
    })
}

/// Whether `commit` is an ancestor of `reference`; asked once for each pair of full commit ids while
/// a reader is open, and every time for a name, which can move. A failed `git` call counts as no.
pub fn is_ancestor(root: &Path, commit: &str, reference: &str) -> bool {
    if !full_id(commit) || !full_id(reference) {
        return crate::steps::git(root, &["merge-base", "--is-ancestor", commit, reference]).is_ok();
    }
    let key = (commit.to_string(), reference.to_string());
    let known = READER.with(|r| {
        let r = r.borrow();
        let reader = r.as_ref().filter(|r| r.root == root)?;
        reader.ancestors.get(&key).copied()
    });
    if let Some(answer) = known {
        return answer;
    }
    let answer =
        crate::steps::git(root, &["merge-base", "--is-ancestor", commit, reference]).is_ok();
    READER.with(|r| {
        if let Some(reader) = r.borrow_mut().as_mut().filter(|r| r.root == root) {
            reader.ancestors.insert(key, answer);
        }
    });
    answer
}

/// The merge base of two commits; asked once for each pair of full commit ids while a reader is
/// open, and every time for a name. A failed `git` call gives `None`.
pub fn merge_base(root: &Path, a: &str, b: &str) -> Option<String> {
    if !full_id(a) || !full_id(b) {
        return crate::steps::git(root, &["merge-base", a, b])
            .ok()
            .map(|out| String::from_utf8_lossy(&out).trim().to_string());
    }
    let key = (a.to_string(), b.to_string());
    let known = READER.with(|r| {
        let r = r.borrow();
        let reader = r.as_ref().filter(|r| r.root == root)?;
        reader.bases.get(&key).cloned()
    });
    if let Some(answer) = known {
        return answer;
    }
    let answer = crate::steps::git(root, &["merge-base", a, b])
        .ok()
        .map(|b| String::from_utf8_lossy(&b).trim().to_string());
    READER.with(|r| {
        if let Some(reader) = r.borrow_mut().as_mut().filter(|r| r.root == root) {
            reader.bases.insert(key, answer.clone());
        }
    });
    answer
}

/// The entry that `git ls-tree -z <commit> -- <path>` lists for `path`: its line for a file, a
/// link or a submodule, the lines of the files below it for a folder, `None` for no entry. The
/// outer `None` means the reader does not answer and the caller asks `git`.
pub fn entry(root: &Path, commit: &str, path: &str) -> Option<Option<Vec<u8>>> {
    if !full_id(commit) {
        return None;
    }
    READER.with(|r| {
        let mut r = r.borrow_mut();
        let reader = r.as_mut().filter(|r| r.root == root)?;
        if !reader.entries.contains_key(commit) {
            if !reader.trees.contains_key(commit) {
                let listed = crate::steps::git(&reader.root, &["ls-tree", "-r", "-z", commit]).ok();
                reader.trees.insert(commit.to_string(), listed);
            }
            let listing = reader.trees[commit].as_ref()?;
            let mut map: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
            for line in listing.split(|b| *b == 0).filter(|l| !l.is_empty()) {
                let at = line.iter().position(|b| *b == b'\t')?;
                map.insert(line[at + 1..].to_vec(), line.to_vec());
            }
            reader.entries.insert(commit.to_string(), map);
        }
        let map = &reader.entries[commit];
        if let Some(line) = map.get(path.as_bytes()) {
            return Some(Some(line.clone()));
        }
        // A folder: the lines of the files below it, in the order of the listing.
        let prefix = format!("{path}/");
        let listing = reader.trees[commit].as_ref()?;
        let mut folder: Vec<u8> = Vec::new();
        for line in listing.split(|b| *b == 0).filter(|l| !l.is_empty()) {
            let at = line.iter().position(|b| *b == b'\t')?;
            if line[at + 1..].starts_with(prefix.as_bytes()) {
                folder.extend_from_slice(line);
                folder.push(0);
            }
        }
        Some((!folder.is_empty()).then_some(folder))
    })
}

/// The output of `git ls-tree -z --name-only <commit> [-- :(literal)<folder>/]`: the names
/// directly in `folder` (a file or a folder name, the whole path), `folder` empty for the top.
pub fn tree_children(root: &Path, commit: &str, folder: &str) -> Result<Vec<u8>, String> {
    let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    if full_id(commit) && READER.with(|r| r.borrow().as_ref().is_some_and(|r| r.root == root)) {
        let names = tree_listing(root, commit, true)?;
        let mut out: Vec<u8> = Vec::new();
        let mut last: Option<Vec<u8>> = None;
        for name in names.split(|b| *b == 0).filter(|n| !n.is_empty()) {
            let Some(rest) = name.strip_prefix(prefix.as_bytes()) else {
                continue;
            };
            let first = rest.split(|b| *b == b'/').next().unwrap_or(rest);
            let mut child = prefix.as_bytes().to_vec();
            child.extend_from_slice(first);
            if last.as_ref() != Some(&child) {
                out.extend_from_slice(&child);
                out.push(0);
                last = Some(child);
            }
        }
        return Ok(out);
    }
    let literal = format!(":(literal){prefix}");
    let mut args = vec!["ls-tree", "-z", "--name-only", commit, "--"];
    if !prefix.is_empty() {
        args.push(&literal);
    }
    crate::steps::git(root, &args)
}

/// The output of `git log -z --format= --name-only --no-renames <from>..<head>`, read once for
/// each range while a reader is open.
pub fn touched_names(root: &Path, from: &str, head: &str) -> Result<Vec<u8>, String> {
    let range = format!("{from}..{head}");
    let run = || {
        crate::steps::git(
            root,
            &["log", "-z", "--format=", "--name-only", "--no-renames", &range],
        )
    };
    // A name can move: only two full commit ids keep an answer.
    if !full_id(from) || !full_id(head) {
        return run();
    }
    let key = (from.to_string(), head.to_string());
    let known = READER.with(|r| {
        let r = r.borrow();
        let reader = r.as_ref().filter(|r| r.root == root)?;
        reader.touched_logs.get(&key).cloned()
    });
    if let Some(answer) = known {
        return answer;
    }
    let answer = run();
    READER.with(|r| {
        if let Some(reader) = r.borrow_mut().as_mut().filter(|r| r.root == root) {
            reader.touched_logs.insert(key, answer.clone());
        }
    });
    answer
}

/// The output of `git ls-tree -r -z <commit>` (or with `--name-only`), the same listing for both
/// kinds while a reader is open and `commit` is a full commit id.
pub fn tree_listing(root: &Path, commit: &str, name_only: bool) -> Result<Vec<u8>, String> {
    let cached = if full_id(commit) {
        READER.with(|r| {
            let mut r = r.borrow_mut();
            let reader = r.as_mut().filter(|r| r.root == root)?;
            if !reader.trees.contains_key(commit) {
                let listed = crate::steps::git(root, &["ls-tree", "-r", "-z", commit]).ok();
                reader.trees.insert(commit.to_string(), listed);
            }
            reader.trees[commit].clone()
        })
    } else {
        None
    };
    match cached {
        Some(full) if !name_only => Ok(full),
        Some(full) => {
            let mut names = Vec::new();
            for rec in full.split(|b| *b == 0).filter(|r| !r.is_empty()) {
                let at = rec.iter().position(|b| *b == b'\t').map_or(0, |i| i + 1);
                names.extend_from_slice(&rec[at..]);
                names.push(0);
            }
            Ok(names)
        }
        None if name_only => crate::steps::git(root, &["ls-tree", "-r", "-z", "--name-only", commit]),
        None => crate::steps::git(root, &["ls-tree", "-r", "-z", commit]),
    }
}

/// The output of `git ls-tree -r -z --name-only <commit> -- :(literal)<folder>/`: the names of
/// the files below `folder` (given without a closing slash).
pub fn tree_names_under(root: &Path, commit: &str, folder: &str) -> Result<Vec<u8>, String> {
    if full_id(commit) && READER.with(|r| r.borrow().as_ref().is_some_and(|r| r.root == root)) {
        let names = tree_listing(root, commit, true)?;
        let prefix = format!("{folder}/");
        let mut out = Vec::new();
        for name in names.split(|b| *b == 0).filter(|n| !n.is_empty()) {
            if name.starts_with(prefix.as_bytes()) {
                out.extend_from_slice(name);
                out.push(0);
            }
        }
        return Ok(out);
    }
    crate::steps::git(
        root,
        &[
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            commit,
            "--",
            &format!(":(literal){folder}/"),
        ],
    )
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
        let (key, start) = reader.walk_key(from, head)?;
        // A path limit of `git log` reads the trees, whatever `diff.ignoreSubmodules` and the
        // `ignore` of `.gitmodules` say.
        reader.touch_walk(&key)?;
        let touched = &reader.touches.get(&key)?.touched;
        let walk = reader.walks.get(&key)?;
        let prefix = format!("{path}/");
        let mut found: Vec<usize> = Vec::new();
        for (name, list) in touched {
            if name.as_slice() == path.as_bytes() || name.starts_with(prefix.as_bytes()) {
                found.extend(list);
            }
        }
        found.sort_unstable();
        found.dedup();
        Some(
            found
                .into_iter()
                .filter(|i| *i >= start)
                .map(|i| walk.commits[i].clone())
                .collect(),
        )
    })
}
