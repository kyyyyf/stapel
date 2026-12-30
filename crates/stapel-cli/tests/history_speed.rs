//! STP-81 3b-8a: the `git` processes of the History judgment do not grow with the files of the commits.

mod common;

use common::stapel;
use std::path::Path;
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Commits everything with `message`.
fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A stapel repository with a one-crate cargo workspace and the ticket ABC-1 whose base is the
/// first commit; no check record stands.
fn speed_repo() -> TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    common::set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |",
    );
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
    );
    common::confirm_sections(dir, "ABC-1");
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "// base\n");
    write(dir, ".gitignore", "/target\n");
    commit(dir, "initial");
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: base");
    repo
}

/// The steps 1 and 2, each a RED of `files` test files and a GREEN of `files` code files, and a
/// commit with no step that changes `files` files.
fn add_history(dir: &Path, files: usize) {
    for step in 1..=2 {
        for n in 1..=files {
            write(
                dir,
                &format!("crates/tiny/tests/s{step}f{n}.rs"),
                &format!("#[test]\nfn s{step}f{n}() {{\n    assert_eq!(tiny::s{step}f{n}(), 1);\n}}\n"),
            );
        }
        commit(dir, &format!("ABC-1 step {step} RED: tests"));
        let mut lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        for n in 1..=files {
            lib.push_str(&format!("pub fn s{step}f{n}() -> u32 {{\n    1\n}}\n"));
        }
        write(dir, "crates/tiny/src/lib.rs", &lib);
        commit(dir, &format!("ABC-1 step {step} GREEN: code"));
    }
    for n in 1..=files {
        write(dir, &format!("docs/loose{n}.md"), "loose\n");
    }
    commit(dir, "ABC-1: loose notes");
}

/// The number of `git` processes that `args` start in `dir`, counted from `GIT_TRACE`.
fn git_processes(dir: &Path, args: &[&str], stdin: &str) -> usize {
    let outside = tempfile::tempdir().unwrap();
    let trace = outside.path().join("git-trace.txt");
    let out = stapel(dir)
        .args(args)
        .env("GIT_TRACE", &trace)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?} ended with {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read_to_string(&trace)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
        .count()
}

/// The exit code of `stapel <args>` in `dir`, its standard output and the number of `git`
/// processes it starts, counted from `GIT_TRACE`.
fn traced_run(dir: &Path, args: &[&str]) -> (Option<i32>, String, usize) {
    let outside = tempfile::tempdir().unwrap();
    let trace = outside.path().join("git-trace.txt");
    let out = stapel(dir).args(args).env("GIT_TRACE", &trace).output().unwrap();
    let count = std::fs::read_to_string(&trace)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
        .count();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        count,
    )
}

/// `steps` steps, each a RED of one test file and a GREEN of one code function.
fn add_steps(dir: &Path, steps: usize) {
    for step in 1..=steps {
        write(
            dir,
            &format!("crates/tiny/tests/s{step}.rs"),
            &format!("#[test]\nfn s{step}() {{\n    assert_eq!(tiny::s{step}(), 1);\n}}\n"),
        );
        commit(dir, &format!("ABC-1 step {step} RED: tests"));
        let mut lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        lib.push_str(&format!("pub fn s{step}() -> u32 {{\n    1\n}}\n"));
        write(dir, "crates/tiny/src/lib.rs", &lib);
        commit(dir, &format!("ABC-1 step {step} GREEN: code"));
    }
}

/// Merges a branch of `files` new files, made at the current commit, back into the current branch.
fn merge_base_branch(dir: &Path, files: usize) {
    let branch = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    let fork = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    git(dir, &["switch", "-q", "-c", "side-base", &fork]);
    for n in 1..=files {
        write(dir, &format!("docs/from-base{n}.md"), "from the base branch\n");
    }
    commit(dir, "the base branch moves on");
    git(dir, &["switch", "-q", &branch]);
    write(dir, "docs/own.md", "own\n");
    commit(dir, "ABC-1: own notes");
    git(dir, &["merge", "-q", "--no-ff", "-m", "Merge the base branch", "side-base"]);
}

// AC-2
#[test]
fn commits_start_few() {
    let judge = |dir: &Path| {
        let (code, out, count) = traced_run(dir, &["check", "ABC-1", "--history"]);
        assert_eq!(code, Some(0), "check --history: {out}");
        assert!(out.contains("result: no history faults"), "check --history: {out}");
        count
    };
    let steps = |n: usize| {
        let repo = speed_repo();
        add_steps(repo.path(), n);
        judge(repo.path())
    };
    // Four more steps are eight more commits: at most 2 processes for each.
    let (two, six) = (steps(2), steps(6));
    assert!(two > 0, "no git calls traced");
    assert!(six <= two + 8 * 2, "2 steps: {two} processes, 6 steps: {six}");
    // A merge of the base branch costs at most 8 processes, whatever its files.
    let merged = |files: usize| {
        let repo = speed_repo();
        add_steps(repo.path(), 2);
        merge_base_branch(repo.path(), files);
        judge(repo.path())
    };
    let plain = {
        let repo = speed_repo();
        add_steps(repo.path(), 2);
        write(repo.path(), "docs/own.md", "own\n");
        commit(repo.path(), "ABC-1: own notes");
        judge(repo.path())
    };
    let (one, eight) = (merged(1), merged(8));
    assert!(
        one <= plain + 8 && eight <= plain + 8,
        "no merge: {plain} processes, merge of 1 file: {one}, merge of 8 files: {eight}"
    );
}

// AC-2
#[test]
fn base_branch_starts_few() {
    /// What the base branch does to the data files before the merge.
    #[derive(Clone, Copy)]
    enum Merge {
        None,
        Change(usize),
        Delete(usize),
    }
    /// The git processes of `stapel check ABC-1 --history` in a ticket with `base_branch` whose
    /// steps are `steps`, for the runner of cargo or of a JUnit report, with the merge of the base
    /// branch `merge`. The run must end 0 and name each step `needs-run`.
    fn scenario(junit: bool, steps: usize, merge: Merge) -> usize {
        let (dir, _keep): (std::path::PathBuf, Box<dyn std::any::Any>) = if junit {
            let repo = common::junit_repo();
            (repo.dir().to_path_buf(), Box::new(repo))
        } else {
            let repo = speed_repo();
            (repo.path().to_path_buf(), Box::new(repo))
        };
        let dir = dir.as_path();
        let data = if junit { "__tests__" } else { "crates/tiny/tests/data" };
        let main = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        for n in 1..=8 {
            write(dir, &format!("{data}/d{n}.json"), "one\n");
        }
        commit(dir, "a data file");
        let mut state = common::state_json(dir, "ABC-1");
        state["base_branch"] = serde_json::json!(main);
        state["base"] = serde_json::json!(git(dir, &["rev-parse", "HEAD"]).trim());
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: base branch");
        git(dir, &["checkout", "-q", "-b", "ticket"]);
        for step in 1..=steps {
            if junit {
                write(
                    dir,
                    &format!("__tests__/s{step}.test.ts"),
                    &format!("it(\"s{step}\", () => {{ /* needs src/s{step}.ts */ }});\n"),
                );
            } else {
                write(
                    dir,
                    &format!("crates/tiny/tests/s{step}.rs"),
                    &format!("#[test]\nfn s{step}() {{\n    assert_eq!(tiny::s{step}(), 1);\n}}\n"),
                );
            }
            commit(dir, &format!("ABC-1 step {step} RED: tests"));
            if junit {
                write(dir, &format!("src/s{step}.ts"), "export const s = 1;\n");
            } else {
                let mut lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
                lib.push_str(&format!("pub fn s{step}() -> u32 {{\n    1\n}}\n"));
                write(dir, "crates/tiny/src/lib.rs", &lib);
            }
            commit(dir, &format!("ABC-1 step {step} GREEN: code"));
        }
        if !matches!(merge, Merge::None) {
            git(dir, &["checkout", "-q", &main]);
            match merge {
                Merge::Change(files) => {
                    for n in 1..=files {
                        write(dir, &format!("{data}/d{n}.json"), "two\n");
                    }
                }
                Merge::Delete(files) => {
                    for n in 1..=files {
                        git(dir, &["rm", "-q", &format!("{data}/d{n}.json")]);
                    }
                }
                Merge::None => {}
            }
            commit(dir, "main: the data files");
            git(dir, &["checkout", "-q", "ticket"]);
            write(dir, "docs/own.md", "own\n");
            commit(dir, "ABC-1: own notes");
            git(
                dir,
                &[
                    "-c",
                    "user.name=test-user",
                    "-c",
                    "user.email=test-user.invalid",
                    "merge",
                    "-q",
                    "--no-ff",
                    "-m",
                    "ABC-1: merge the base branch",
                    &main,
                ],
            );
        }
        let (code, out, count) = traced_run(dir, &["check", "ABC-1", "--history"]);
        assert_eq!(code, Some(0), "junit {junit}, {steps} steps: {out}");
        assert!(
            out.contains("result: no history faults"),
            "junit {junit}, {steps} steps: {out}"
        );
        for step in 1..=steps {
            assert!(
                out.lines().any(|l| l == format!("step {step}: needs-run")),
                "junit {junit}, {steps} steps, no line for step {step}: {out}"
            );
        }
        count
    }

    let mut counts: Vec<(String, usize)> = Vec::new();
    for (name, junit) in [("cargo", false), ("junit", true)] {
        for (label, steps, merge) in [
            ("2 steps", 2, Merge::None),
            ("6 steps", 6, Merge::None),
            ("merge changes 1", 2, Merge::Change(1)),
            ("merge changes 8", 2, Merge::Change(8)),
            ("merge deletes 1", 2, Merge::Delete(1)),
            ("merge deletes 8", 2, Merge::Delete(8)),
        ] {
            counts.push((format!("{name}, {label}"), scenario(junit, steps, merge)));
        }
    }
    let count = |name: &str| counts.iter().find(|c| c.0 == name).unwrap().1;
    let mut over: Vec<String> = Vec::new();
    for name in ["cargo", "junit"] {
        let two = count(&format!("{name}, 2 steps"));
        if two == 0 {
            over.push(format!("{name}: no git calls traced"));
        }
        // Four more steps are eight more commits: at most 2 processes for each.
        let six = count(&format!("{name}, 6 steps"));
        if six > two + 8 * 2 {
            over.push(format!("{name}: 2 steps {two}, 6 steps {six}"));
        }
        // A merge costs at most 8 processes more, whatever the number of its files.
        for label in ["merge changes 1", "merge changes 8", "merge deletes 1", "merge deletes 8"] {
            let merged = count(&format!("{name}, {label}"));
            if merged > two + 8 {
                over.push(format!("{name}, {label}: {merged} against {two} without a merge"));
            }
        }
    }
    assert!(over.is_empty(), "over the bound: {over:?}; all counts: {counts:?}");
}

// AC-1
#[test]
fn files_start_no_git() {
    let payload = |dir: &Path| {
        serde_json::json!({
            "hook_event_name": "PostToolUse",
            "tool_name": "Bash",
            "tool_input": {"command": "git commit -m x"},
            "cwd": dir,
        })
        .to_string()
    };
    let runs: [(&str, &[&str], bool); 4] = [
        ("check --history", &["check", "ABC-1", "--history"], false),
        ("next", &["next", "ABC-1"], false),
        ("post-tool-use", &["hook", "post-tool-use"], true),
        ("session-start", &["hook", "session-start"], false),
    ];
    let mut counts = Vec::new();
    for (label, args, with_payload) in runs {
        let count = |files: usize| {
            let repo = speed_repo();
            let dir = repo.path();
            add_history(dir, files);
            let stdin = if with_payload { payload(dir) } else { String::new() };
            git_processes(dir, args, &stdin)
        };
        counts.push((label, count(1), count(8)));
    }
    let silent: Vec<&str> = counts.iter().filter(|c| c.1 == 0).map(|c| c.0).collect();
    assert!(silent.is_empty(), "no git calls traced: {silent:?}");
    let grown: Vec<String> = counts
        .iter()
        .filter(|c| c.1 != c.2)
        .map(|c| format!("{}: {} and {}", c.0, c.1, c.2))
        .collect();
    assert!(
        grown.is_empty(),
        "git processes grow with the files: {grown:?}; all runs: {counts:?}"
    );
}

// AC-3
#[test]
fn same_judgment() {
    use std::ffi::OsStr;
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    use std::process::Stdio;

    /// `git` with arguments of any bytes; the standard output, trimmed.
    fn raw_git(dir: &Path, args: &[&[u8]], stdin: &[u8]) -> String {
        let mut child = std::process::Command::new("git")
            .args(args.iter().map(|a| OsStr::from_bytes(a)))
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(stdin).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "git {:?}: {}",
            args.iter().map(|a| String::from_utf8_lossy(a)).collect::<Vec<_>>(),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
    /// An entry of the index only, as a file system that refuses the name needs it.
    fn put(dir: &Path, path: &[u8], mode: &str, text: &str) {
        let id = raw_git(dir, &[b"hash-object", b"-w", b"--stdin"], text.as_bytes());
        put_id(dir, path, mode, &id);
    }
    fn put_id(dir: &Path, path: &[u8], mode: &str, id: &str) {
        let mut arg = format!("{mode},{id},").into_bytes();
        arg.extend_from_slice(path);
        raw_git(dir, &[b"update-index", b"--add", b"--cacheinfo", &arg], b"");
    }
    fn drop_entry(dir: &Path, path: &[u8]) {
        raw_git(dir, &[b"update-index", b"--force-remove", b"--", path], b"");
    }
    /// A commit of the index as it is: an entry that has no file stays.
    fn save(dir: &Path, message: &str) {
        raw_git(
            dir,
            &[b"commit", b"-q", b"--allow-empty", b"-m", message.as_bytes()],
            b"",
        );
    }
    /// The commit ids of a text replaced by `<sha>`.
    fn masked(text: &str) -> String {
        text.split_inclusive(|c: char| !c.is_ascii_hexdigit())
            .map(|word| {
                let digits = word.trim_end_matches(|c: char| !c.is_ascii_hexdigit());
                if matches!(digits.len(), 7 | 40) && !digits.chars().any(|c| c.is_ascii_uppercase()) {
                    format!("<sha>{}", &word[digits.len()..])
                } else {
                    word.to_string()
                }
            })
            .collect()
    }
    /// The exit code and the output of `stapel check ABC-1 --history`.
    fn judge(dir: &Path) -> String {
        let out = stapel(dir)
            .args(["check", "ABC-1", "--history"])
            .output()
            .unwrap();
        let mut text = format!(
            "exit {:?}\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout)
        );
        if !out.stderr.is_empty() {
            text.push_str(&format!("stderr:\n{}", String::from_utf8_lossy(&out.stderr)));
        }
        masked(&text)
    }
    const DATA: &str = "crates/tiny/tests/data/table.txt";
    /// The step 1: a RED of one test file, with the entries `data` puts into the index, and a GREEN;
    /// then `later` makes more commits.
    fn after_step(data: &dyn Fn(&Path), later: &dyn Fn(&Path)) -> TempDir {
        let repo = speed_repo();
        let dir = repo.path();
        write(
            dir,
            "crates/tiny/tests/s1.rs",
            "#[test]\nfn s1() {\n    assert_eq!(tiny::s1(), 1);\n}\n",
        );
        git(dir, &["add", "-A"]);
        data(dir);
        save(dir, "ABC-1 step 1 RED: tests");
        write(dir, "crates/tiny/src/lib.rs", "pub fn s1() -> u32 {\n    1\n}\n");
        git(dir, &["add", "--", "crates/tiny/src/lib.rs"]);
        save(dir, "ABC-1 step 1 GREEN: code");
        later(dir);
        repo
    }
    let table = |dir: &Path| {
        write(dir, DATA, "one\n");
        git(dir, &["add", "--", DATA]);
    };
    let nothing = |_: &Path| {};
    /// A ticket with a base branch: `before` commits on it first, `on_base` commits on it after
    /// step 1, and the merge of it into the ticket branch is resolved by `resolve`.
    fn merged(
        before: &dyn Fn(&Path),
        on_base: &dyn Fn(&Path),
        resolve: &dyn Fn(&Path),
    ) -> TempDir {
        let repo = speed_repo();
        let dir = repo.path();
        let main = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        before(dir);
        commit(dir, "a data file");
        let mut state = common::state_json(dir, "ABC-1");
        state["base_branch"] = serde_json::json!(main);
        state["base"] = serde_json::json!(git(dir, &["rev-parse", "HEAD"]).trim());
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: base branch");
        git(dir, &["checkout", "-q", "-b", "ticket"]);
        write(
            dir,
            "crates/tiny/tests/s1.rs",
            "#[test]\nfn s1() {\n    assert_eq!(tiny::s1(), 1);\n}\n",
        );
        commit(dir, "ABC-1 step 1 RED: tests");
        write(dir, "crates/tiny/src/lib.rs", "pub fn s1() -> u32 {\n    1\n}\n");
        commit(dir, "ABC-1 step 1 GREEN: code");
        git(dir, &["checkout", "-q", &main]);
        on_base(dir);
        git(dir, &["checkout", "-q", "ticket"]);
        git(
            dir,
            &[
                "-c",
                "user.name=test-user",
                "-c",
                "user.email=test-user.invalid",
                "merge",
                "-q",
                "--no-ff",
                "--no-commit",
                &main,
            ],
        );
        resolve(dir);
        commit(dir, "ABC-1: merge the base branch");
        repo
    }
    let edit_table = |text: &'static str| {
        move |dir: &Path| {
            write(dir, DATA, text);
            commit(dir, "main: the table");
        }
    };
    let own_table = |dir: &Path| {
        write(dir, DATA, "three\n");
    };
    let odd: [(&str, &[u8]); 3] = [
        ("space", b"crates/tiny/tests/data/with space.txt"),
        ("line end", b"crates/tiny/tests/data/line\nend.txt"),
        ("byte", b"crates/tiny/tests/data/bad\xffbyte.txt"),
    ];

    let mut cases: Vec<(String, String)> = Vec::new();
    for (label, path) in odd {
        let there = move |dir: &Path| put(dir, path, "100644", "one\n");
        let delete = move |dir: &Path| {
            drop_entry(dir, path);
            save(dir, "ABC-1: a data file goes");
        };
        let rename = move |dir: &Path| {
            drop_entry(dir, path);
            let mut renamed = path.to_vec();
            renamed.extend_from_slice(b".moved");
            put(dir, &renamed, "100644", "one\n");
            save(dir, "ABC-1: a data file moves");
        };
        let kept = after_step(&there, &nothing);
        cases.push((format!("{label}: kept"), judge(kept.path())));
        let deleted = after_step(&there, &delete);
        cases.push((format!("{label}: deleted"), judge(deleted.path())));
        let renamed = after_step(&there, &rename);
        cases.push((format!("{label}: renamed"), judge(renamed.path())));
    }
    let link = b"crates/tiny/tests/data/link";
    let sub = b"crates/tiny/tests/data/sub";
    let head = |dir: &Path| raw_git(dir, &[b"rev-parse", b"HEAD"], b"");
    let r = after_step(&|dir| put(dir, link, "120000", "target.txt"), &|dir| {
        put(dir, link, "120000", "other.txt");
        save(dir, "ABC-1: the link points elsewhere");
    });
    cases.push(("link: retargeted".into(), judge(r.path())));
    let r = after_step(&|dir| put(dir, link, "120000", "target.txt"), &|dir| {
        drop_entry(dir, link);
        save(dir, "ABC-1: the link goes");
    });
    cases.push(("link: deleted".into(), judge(r.path())));
    let r = after_step(&nothing, &|dir| {
        put(dir, link, "120000", "target.txt");
        save(dir, "ABC-1: a link comes");
    });
    cases.push(("link: added later".into(), judge(r.path())));
    let r = after_step(&nothing, &|dir| {
        let id = head(dir);
        put_id(dir, sub, "160000", &id);
        save(dir, "ABC-1: a submodule comes");
    });
    cases.push(("submodule: added later".into(), judge(r.path())));
    let r = after_step(
        &|dir| {
            let id = head(dir);
            put_id(dir, sub, "160000", &id);
        },
        &|dir| {
            let id = head(dir);
            put_id(dir, sub, "160000", &id);
            save(dir, "ABC-1: the submodule moves");
        },
    );
    cases.push(("submodule: moved".into(), judge(r.path())));
    let r = after_step(
        &|dir| {
            let id = head(dir);
            put_id(dir, sub, "160000", &id);
        },
        &|dir| {
            drop_entry(dir, sub);
            save(dir, "ABC-1: the submodule goes");
        },
    );
    cases.push(("submodule: deleted".into(), judge(r.path())));

    let r = after_step(&table, &|dir| {
        write(dir, "crates/tiny/tests/s1.rs", "#[test]\nfn s1() {\n    assert_eq!(1, 1);\n}\n");
        commit(dir, "ABC-1: the test changes");
    });
    cases.push(("test: changed".into(), judge(r.path())));
    let r = after_step(&table, &|dir| {
        git(dir, &["mv", "crates/tiny/tests/s1.rs", "crates/tiny/tests/s1b.rs"]);
        save(dir, "ABC-1: the test moves");
    });
    cases.push(("test: renamed by a commit".into(), judge(r.path())));
    let r = after_step(&table, &|dir| {
        git(dir, &["mv", DATA, "crates/tiny/tests/data/table2.txt"]);
        save(dir, "ABC-1: the data moves");
    });
    cases.push(("data: renamed by a commit".into(), judge(r.path())));
    let r = after_step(&table, &|dir| {
        write(dir, DATA, "two\n");
        commit(dir, "ABC-1: the data changes");
    });
    cases.push(("data: changed by a commit".into(), judge(r.path())));

    let r = merged(&|_| {}, &|_| {}, &|_| {});
    cases.push(("merge: nothing comes".into(), judge(r.path())));
    let r = merged(&|dir| write(dir, DATA, "one\n"), &edit_table("two\n"), &|_| {});
    cases.push(("merge: the base changes the data".into(), judge(r.path())));
    let r = merged(&|dir| write(dir, DATA, "one\n"), &edit_table("two\n"), &own_table);
    cases.push(("merge: the merge changes the data".into(), judge(r.path())));
    let r = merged(
        &|dir| write(dir, DATA, "one\n"),
        &|dir| {
            git(dir, &["rm", "-q", DATA]);
            commit(dir, "main: the table goes");
        },
        &|_| {},
    );
    cases.push(("merge: the base deletes the data".into(), judge(r.path())));
    let r = merged(&|dir| write(dir, DATA, "one\n"), &edit_table("two\n"), &|dir| {
        std::fs::remove_file(dir.join(DATA)).unwrap();
    });
    cases.push(("merge: the merge deletes the data".into(), judge(r.path())));
    let r = merged(
        &|dir| write(dir, DATA, "one\n"),
        &|dir| {
            git(dir, &["mv", DATA, "crates/tiny/tests/data/table2.txt"]);
            commit(dir, "main: the table moves");
        },
        &|_| {},
    );
    cases.push(("merge: the base renames the data".into(), judge(r.path())));
    let r = merged(&|dir| write(dir, DATA, "one\n"), &edit_table("two\n"), &|dir| {
        git(dir, &["mv", "crates/tiny/tests/s1.rs", "crates/tiny/tests/s1b.rs"]);
    });
    cases.push(("merge: the merge renames the test".into(), judge(r.path())));
    let r = merged(&|dir| write(dir, DATA, "one\n"), &edit_table("two\n"), &|dir| {
        git(dir, &["mv", DATA, "crates/tiny/tests/data/table2.txt"]);
    });
    cases.push(("merge: the merge renames the data".into(), judge(r.path())));

    /// The exit code and the output of `stapel hook session-start` in `dir`.
    fn session(dir: &Path) -> String {
        let out = stapel(dir).args(["hook", "session-start"]).output().unwrap();
        masked(&format!(
            "exit {:?}\n{}{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
    for (label, fault) in [("clean", false), ("changed test", true)] {
        let r = after_step(&table, &|dir| {
            if fault {
                write(dir, "crates/tiny/tests/s1.rs", "#[test]\nfn s1() {\n    assert_eq!(1, 1);\n}\n");
                commit(dir, "ABC-1: the test changes");
            }
        });
        let dir = r.path();
        stapel(dir).args(["new", "Second"]).assert().success();
        cases.push((format!("session-start, {label}: first ticket"), session(dir)));
        let second = dir.join(".claude/worktrees/ABC-2");
        cases.push((format!("session-start, {label}: second ticket"), session(&second)));
    }

    // The lines of the code before STP-81, each case as it prints (a path as the lossy text).
    let pass = "exit Some(0)\nticket: ABC-1 at <sha>\nstep 1: needs-run\nresult: no history faults\n";
    let fail = |line: String| {
        format!("exit Some(1)\nticket: ABC-1 at <sha>\n{line}\nresult: fail\n")
    };
    let moved = |path: &str| fail(format!("step 1: unverified: build-input-changed: {path} at <sha>"));
    let changed = |path: &str| fail(format!("step 1: tests-changed: {path}"));
    let session_start = |ticket: &str, next: &str| {
        format!(
            "exit Some(0)\nThis repository follows the stapel process: load the skill stapel and follow it.\nstapel next:\nticket: {ticket}\n{next}"
        )
    };
    let mut expected: Vec<(String, String)> = Vec::new();
    for (label, path) in odd {
        let path = String::from_utf8_lossy(path).into_owned();
        expected.push((format!("{label}: kept"), pass.to_string()));
        expected.push((format!("{label}: deleted"), moved(&path)));
        expected.push((format!("{label}: renamed"), moved(&path)));
    }
    let data = "crates/tiny/tests/data";
    expected.extend([
        ("link: retargeted".to_string(), fail(format!("step 1: red-changes-code: {data}/link"))),
        ("link: deleted".to_string(), fail(format!("step 1: red-changes-code: {data}/link"))),
        ("link: added later".to_string(), moved(&format!("{data}/link"))),
        ("submodule: added later".to_string(), moved(&format!("{data}/sub"))),
        ("submodule: moved".to_string(), changed(&format!("{data}/sub"))),
        ("submodule: deleted".to_string(), moved(&format!("{data}/sub"))),
        ("test: changed".to_string(), changed("tiny/s1::s1")),
        ("test: renamed by a commit".to_string(), moved("crates/tiny/tests/s1b.rs")),
        ("data: renamed by a commit".to_string(), moved(&format!("{data}/table.txt"))),
        ("data: changed by a commit".to_string(), changed(&format!("{data}/table.txt"))),
        ("merge: nothing comes".to_string(), pass.to_string()),
        ("merge: the base changes the data".to_string(), pass.to_string()),
        ("merge: the merge changes the data".to_string(), changed(&format!("{data}/table.txt"))),
        ("merge: the base deletes the data".to_string(), pass.to_string()),
        ("merge: the merge deletes the data".to_string(), moved(&format!("{data}/table.txt"))),
        ("merge: the base renames the data".to_string(), pass.to_string()),
        ("merge: the merge renames the test".to_string(), moved("crates/tiny/tests/s1b.rs")),
        ("merge: the merge renames the data".to_string(), moved(&format!("{data}/table.txt"))),
        (
            "session-start, clean: first ticket".to_string(),
            session_start("ABC-1 — First", "next: build-step step 2 — stapel brief ABC-1 2\n"),
        ),
        (
            "session-start, clean: second ticket".to_string(),
            session_start("ABC-2 — Second", "next: write-frame — .stapel/tickets/ABC-2/ticket.md\n"),
        ),
        (
            "session-start, changed test: first ticket".to_string(),
            session_start(
                "ABC-1 — First",
                "blocked: step 1: tests-changed at <sha> — tiny/s1::s1\nnext: fix-history step 1 — stapel check --history ABC-1\n",
            ),
        ),
        (
            "session-start, changed test: second ticket".to_string(),
            session_start("ABC-2 — Second", "next: write-frame — .stapel/tickets/ABC-2/ticket.md\n"),
        ),
    ]);
    let names: Vec<&String> = cases.iter().map(|c| &c.0).collect();
    assert_eq!(names, expected.iter().map(|c| &c.0).collect::<Vec<_>>(), "the cases");
    for (got, want) in cases.iter().zip(&expected) {
        assert_eq!(got.1, want.1, "{}", got.0);
    }
}

// AC-3
#[test]
fn git_settings_and_carriage_return() {
    use std::ffi::OsStr;
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    use std::process::Stdio;

    /// `git` with arguments of any bytes; the standard output, trimmed.
    fn raw_git(dir: &Path, args: &[&[u8]]) -> String {
        let mut child = std::process::Command::new("git")
            .args(args.iter().map(|a| OsStr::from_bytes(a)))
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"").unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "git {:?}: {}",
            args.iter().map(|a| String::from_utf8_lossy(a)).collect::<Vec<_>>(),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
    /// An entry of the index only, with the text `text`.
    fn put(dir: &Path, path: &[u8], text: &str) {
        let mut child = std::process::Command::new("git")
            .args(["hash-object", "-w", "--stdin"])
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let id = String::from_utf8(out.stdout).unwrap().trim().to_string();
        put_id(dir, path, "100644", &id);
    }
    fn put_id(dir: &Path, path: &[u8], mode: &str, id: &str) {
        let mut arg = format!("{mode},{id},").into_bytes();
        arg.extend_from_slice(path);
        raw_git(dir, &[b"update-index", b"--add", b"--cacheinfo", &arg]);
    }
    fn save(dir: &Path, message: &str) {
        raw_git(
            dir,
            &[b"commit", b"-q", b"--allow-empty", b"-m", message.as_bytes()],
        );
    }
    /// The commit ids of a text replaced by `<sha>`.
    fn masked(text: &str) -> String {
        text.split_inclusive(|c: char| !c.is_ascii_hexdigit())
            .map(|word| {
                let digits = word.trim_end_matches(|c: char| !c.is_ascii_hexdigit());
                if matches!(digits.len(), 7 | 40) && !digits.chars().any(|c| c.is_ascii_uppercase()) {
                    format!("<sha>{}", &word[digits.len()..])
                } else {
                    word.to_string()
                }
            })
            .collect()
    }
    /// The exit code and the output of `stapel check ABC-1 --history`.
    fn judge(dir: &Path) -> String {
        let out = stapel(dir)
            .args(["check", "ABC-1", "--history"])
            .output()
            .unwrap();
        let mut text = format!(
            "exit {:?}\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout)
        );
        if !out.stderr.is_empty() {
            text.push_str(&format!("stderr:\n{}", String::from_utf8_lossy(&out.stderr)));
        }
        masked(&text)
    }
    /// The step 1 with the entries `data` puts into the index in its RED, then `later` commits more
    /// after `config` set the settings of git.
    fn after_step(
        config: &[(&str, &str)],
        data: &dyn Fn(&Path),
        later: &dyn Fn(&Path),
    ) -> TempDir {
        let repo = speed_repo();
        let dir = repo.path();
        for (key, value) in config {
            git(dir, &["config", key, value]);
        }
        write(
            dir,
            "crates/tiny/tests/s1.rs",
            "#[test]\nfn s1() {\n    assert_eq!(tiny::s1(), 1);\n}\n",
        );
        git(dir, &["add", "-A"]);
        data(dir);
        save(dir, "ABC-1 step 1 RED: tests");
        write(dir, "crates/tiny/src/lib.rs", "pub fn s1() -> u32 {\n    1\n}\n");
        git(dir, &["add", "--", "crates/tiny/src/lib.rs"]);
        save(dir, "ABC-1 step 1 GREEN: code");
        later(dir);
        repo
    }
    let data = "crates/tiny/tests/data";
    let sub = b"crates/tiny/tests/data/sub";
    let head = |dir: &Path| raw_git(dir, &[b"rev-parse", b"HEAD"]);

    let order_dir = tempfile::tempdir().unwrap();
    let order = order_dir.path().join("order.txt");
    std::fs::write(&order, "*b.txt\n*a.txt\n").unwrap();
    let order = order.to_string_lossy().into_owned();
    let two_files = |dir: &Path| {
        write(dir, &format!("{data}/a.txt"), "one\n");
        write(dir, &format!("{data}/b.txt"), "one\n");
        git(dir, &["add", "--", &format!("{data}/a.txt"), &format!("{data}/b.txt")]);
    };
    let delete_both = |dir: &Path| {
        git(dir, &["rm", "-q", &format!("{data}/a.txt"), &format!("{data}/b.txt")]);
        commit(dir, "ABC-1: both data files go");
    };
    let moves = |dir: &Path| {
        let id = head(dir);
        put_id(dir, sub, "160000", &id);
    };
    let moves_later = |dir: &Path| {
        let id = head(dir);
        put_id(dir, sub, "160000", &id);
        save(dir, "ABC-1: the submodule moves");
    };
    let cr: &[u8] = b"crates/tiny/tests/data/line\r";
    let plain: &[u8] = b"crates/tiny/tests/data/line";
    let cr_one = |dir: &Path| put(dir, cr, "one\n");
    let cr_both = |dir: &Path| {
        put(dir, cr, "one\n");
        put(dir, plain, "plain\n");
    };
    let cr_changes = |dir: &Path| {
        put(dir, cr, "two\n");
        save(dir, "ABC-1: the data changes");
    };

    let mut cases: Vec<(String, String)> = Vec::new();
    let r = after_step(&[("diff.ignoreSubmodules", "all")], &moves, &moves_later);
    cases.push(("submodule moved, ignoreSubmodules=all".into(), judge(r.path())));
    let r = after_step(&[], &two_files, &delete_both);
    cases.push(("two inputs go, no order file".into(), judge(r.path())));
    let r = after_step(&[("diff.orderFile", order.as_str())], &two_files, &delete_both);
    cases.push(("two inputs go, orderFile".into(), judge(r.path())));
    let r = after_step(&[], &cr_one, &cr_changes);
    cases.push(("carriage return, alone".into(), judge(r.path())));
    let r = after_step(&[], &cr_both, &cr_changes);
    cases.push(("carriage return, with the name without it".into(), judge(r.path())));

    // The lines of the code before STP-81 (the binary built from 2a6c8b6f).
    let fail = |line: String| {
        format!("exit Some(1)\nticket: ABC-1 at <sha>\n{line}\nresult: fail\n")
    };
    let changed = |path: &str| fail(format!("step 1: tests-changed: {path}"));
    let moved = |path: &str| fail(format!("step 1: unverified: build-input-changed: {path} at <sha>"));
    let expected: Vec<(String, String)> = vec![
        (
            "submodule moved, ignoreSubmodules=all".into(),
            changed(&format!("{data}/sub")),
        ),
        (
            "two inputs go, no order file".into(),
            moved(&format!("{data}/a.txt")),
        ),
        (
            "two inputs go, orderFile".into(),
            moved(&format!("{data}/a.txt")),
        ),
        (
            "carriage return, alone".into(),
            changed(&format!("{data}/line\r")),
        ),
        (
            "carriage return, with the name without it".into(),
            changed(&format!("{data}/line\r")),
        ),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .zip(&expected)
        .filter(|(got, want)| got != want)
        .map(|(got, want)| format!("{}:\n got  {:?}\n want {:?}", got.0, got.1, want.1))
        .collect();
    assert!(wrong.is_empty(), "cases that differ:\n{}", wrong.join("\n"));
}

// AC-3
#[test]
fn log_follow_does_not_count() {
    let repo = speed_repo();
    let dir = repo.path();
    let data = "crates/tiny/tests/data/table.txt";
    let text: String = (1..=40).map(|n| format!("{n}\n")).collect();
    write(dir, "crates/tiny/other.txt", &text);
    commit(dir, "ABC-1: another file");
    write(dir, data, &text);
    write(
        dir,
        "crates/tiny/tests/s1.rs",
        "#[test]\nfn s1() {\n    assert_eq!(tiny::s1(), 1);\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: tests");
    write(dir, "crates/tiny/src/lib.rs", "pub fn s1() -> u32 {\n    1\n}\n");
    commit(dir, "ABC-1 step 1 GREEN: code");
    std::fs::remove_file(dir.join(data)).unwrap();
    commit(dir, "ABC-1: the data goes");
    std::fs::remove_file(dir.join("crates/tiny/other.txt")).unwrap();
    write(dir, data, &text);
    commit(dir, "ABC-1: another file takes the name");
    write(dir, data, "two\n");
    commit(dir, "ABC-1: the data changes later");

    let judge = || {
        let out = stapel(dir)
            .args(["check", "ABC-1", "--history"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let without = judge();
    assert!(
        without.contains(&format!("step 1: tests-changed: {data}\n")),
        "without the setting: {without}"
    );
    git(dir, &["config", "log.follow", "true"]);
    assert_eq!(judge(), without, "with log.follow=true");
}

// AC-3
#[test]
fn submodule_ignore_and_junit_order() {
    /// The exit code and the output of `stapel check ABC-1 --history`, commit ids as `<sha>`.
    fn judge(dir: &Path) -> String {
        let out = stapel(dir).args(["check", "ABC-1", "--history"]).output().unwrap();
        let text = format!(
            "exit {:?}\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout)
        );
        text.split_inclusive(|c: char| !c.is_ascii_hexdigit())
            .map(|word| {
                let digits = word.trim_end_matches(|c: char| !c.is_ascii_hexdigit());
                if matches!(digits.len(), 7 | 40) && !digits.chars().any(|c| c.is_ascii_uppercase()) {
                    format!("<sha>{}", &word[digits.len()..])
                } else {
                    word.to_string()
                }
            })
            .collect()
    }
    /// A commit of the index as it stands, with `message`.
    fn save(dir: &Path, message: &str) {
        git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
    }
    /// Puts a submodule entry for `path` at the commit `id` into the index.
    fn gitlink(dir: &Path, path: &str, id: &str) {
        git(
            dir,
            &["update-index", "--add", "--cacheinfo", &format!("160000,{id},{path}")],
        );
    }

    let mut cases: Vec<(String, String)> = Vec::new();

    // A submodule that `.gitmodules` says to ignore, and a later commit that moves it.
    let repo = speed_repo();
    let dir = repo.path();
    let sub = "crates/tiny/tests/data/sub";
    write(
        dir,
        ".gitmodules",
        &format!("[submodule \"sub\"]\n\tpath = {sub}\n\turl = ./nowhere\n\tignore = all\n"),
    );
    commit(dir, "ABC-1: the submodule settings");
    write(
        dir,
        "crates/tiny/tests/s1.rs",
        "#[test]\nfn s1() {\n    assert_eq!(tiny::s1(), 1);\n}\n",
    );
    git(dir, &["add", "--", "crates/tiny/tests/s1.rs"]);
    let id = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    gitlink(dir, sub, &id);
    save(dir, "ABC-1 step 1 RED: tests");
    write(dir, "crates/tiny/src/lib.rs", "pub fn s1() -> u32 {\n    1\n}\n");
    git(dir, &["add", "--", "crates/tiny/src/lib.rs"]);
    save(dir, "ABC-1 step 1 GREEN: code");
    let id = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    gitlink(dir, sub, &id);
    save(dir, "ABC-1: the submodule moves");
    cases.push(("submodule moved, ignore = all".into(), judge(dir)));

    // Two changed inputs in one commit under the runner junit, and an order file that puts the
    // second one first.
    let order_dir = tempfile::tempdir().unwrap();
    let order = order_dir.path().join("order.txt");
    std::fs::write(&order, "*tsconfig.json\n*package.json\n").unwrap();
    let repo = common::junit_repo();
    let dir = repo.dir();
    git(dir, &["config", "diff.orderFile", &order.to_string_lossy()]);
    write(
        dir,
        "__tests__/x.test.ts",
        "it(\"one\", () => { /* needs src/ok.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: one");
    write(dir, "src/ok.ts", "export const ok = 1;\n");
    write(dir, "package.json", "{\"name\": \"x\"}\n");
    write(dir, "tsconfig.json", "{}\n");
    commit(dir, "ABC-1 step 1 GREEN: one");
    cases.push(("junit, orderFile".into(), judge(dir)));

    // The lines of the code before STP-81 (the binary built from 2a6c8b6f).
    let expected: Vec<(String, String)> = vec![
        (
            "submodule moved, ignore = all".into(),
            format!(
                "exit Some(1)\nticket: ABC-1 at <sha>\nstep 1: tests-changed: {sub}\nresult: fail\n"
            ),
        ),
        (
            "junit, orderFile".into(),
            "exit Some(1)\nticket: ABC-1 at <sha>\n\
             step 1: unverified: build-input-changed: tsconfig.json at <sha>\nresult: fail\n"
                .into(),
        ),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .zip(&expected)
        .filter(|(got, want)| got != want)
        .map(|(got, want)| format!("{}:\n got  {:?}\n want {:?}", got.0, got.1, want.1))
        .collect();
    assert!(wrong.is_empty(), "cases that differ:\n{}", wrong.join("\n"));
}

// AC-2
#[test]
fn order_file_starts_few() {
    /// The `git` processes of `stapel check ABC-1 --history` after each commit of three steps (a
    /// RED, a GREEN and a commit with no step each), under the runner junit; `ordered` sets
    /// `diff.orderFile`. Each line names a commit that adds more than 2 processes.
    fn growth(ordered: bool) -> Vec<String> {
        let order_dir = tempfile::tempdir().unwrap();
        let order = order_dir.path().join("order.txt");
        std::fs::write(&order, "*tsconfig.json\n*package.json\n").unwrap();
        let repo = common::junit_repo();
        let dir = repo.dir();
        if ordered {
            git(dir, &["config", "diff.orderFile", &order.to_string_lossy()]);
        }
        let mut counts: Vec<(String, usize)> = Vec::new();
        let mut count = |dir: &Path, message: String| {
            let (_, _, n) = traced_run(dir, &["check", "ABC-1", "--history"]);
            counts.push((message, n));
        };
        for step in 1..=3 {
            write(
                dir,
                &format!("__tests__/s{step}.test.ts"),
                &format!("it(\"s{step}\", () => {{ /* needs src/s{step}.ts */ }});\n"),
            );
            let message = format!("ABC-1 step {step} RED: tests");
            commit(dir, &message);
            count(dir, message);
            write(dir, &format!("src/s{step}.ts"), &format!("export const s{step} = {step};\n"));
            write(dir, "package.json", &format!("{{\"name\": \"x{step}\"}}\n"));
            write(dir, "tsconfig.json", &format!("{{\"step\": {step}}}\n"));
            let message = format!("ABC-1 step {step} GREEN: code");
            commit(dir, &message);
            count(dir, message);
            write(dir, &format!("docs/note{step}.md"), "note\n");
            let message = format!("ABC-1: note {step}");
            commit(dir, &message);
            count(dir, message);
        }
        // The reads that happen once are in the count after the first step; the growth is judged
        // from the commits of step 2 on.
        counts
            .windows(2)
            .skip(2)
            .filter(|w| w[1].1 > w[0].1 + 2)
            .map(|w| format!("{}: +{} processes ({} to {})", w[1].0, w[1].1 - w[0].1, w[0].1, w[1].1))
            .collect()
    }

    let plain = growth(false);
    let ordered = growth(true);
    assert!(
        plain.is_empty() && ordered.is_empty(),
        "more than 2 processes for a commit; no order file: {plain:?}; with diff.orderFile: {ordered:?}"
    );
}

// AC-10
#[test]
fn old_tests_start_few() {
    /// A refactor ticket ABC-1 (cargo workspace, `files` test files each with one test, all in the
    /// first commit, the base of the ticket), then `commits` Refactor commits; the first one
    /// changes the test of each of the `files` files, the others change one test file each. Every
    /// commit gives a reason. Returns the `git` processes of `check --history`.
    fn scenario(files: usize, commits: usize) -> usize {
        let repo = common::repo_with_ticket();
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        let entry = "[[sections]]\nid = \"spec\"";
        assert!(text.contains(entry), "no spec section in: {text}");
        let mut text = text.replacen(
            entry,
            &format!(
                "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
            ),
            1,
        );
        text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
        text.push_str("\n[process]\ndialogs = \"spec\"\n");
        std::fs::write(&toml, text).unwrap();
        common::set_section(
            dir,
            "ABC-1",
            "Description",
            "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n**Kind:** refactor\n\n\
             **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n**Promise (closed list).** One item.\n\n\
             **Size.** Small.",
        );
        common::set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |",
        );
        common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. Refactor: tidy it (AC-1).");
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        write(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
        write(
            dir,
            "crates/tiny/Cargo.toml",
            "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/tiny/src/lib.rs", "// base\n");
        write(dir, ".gitignore", "/target\n");
        let body = |n: usize, v: usize| {
            format!("#[test]\nfn f{n}() {{\n    assert_eq!(1 * {}, 1);\n}}\n", v + 1)
        };
        for n in 1..=files.max(commits) {
            write(dir, &format!("crates/tiny/tests/f{n}.rs"), &body(n, 0));
        }
        commit(dir, "initial");
        let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
        let mut state = common::state_json(dir, "ABC-1");
        state["base"] = serde_json::json!(base);
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: base");
        for c in 1..=commits {
            let touched = if c == 1 { files } else { 1 };
            for n in 1..=touched {
                let n = if c == 1 { n } else { c };
                write(dir, &format!("crates/tiny/tests/f{n}.rs"), &body(n, c));
            }
            commit(dir, &format!("ABC-1 step 1 refactor: change {c}\n\nhistory: the test reads another way"));
        }
        let (code, out, count) = traced_run(dir, &["check", "ABC-1", "--history"]);
        assert_eq!(code, Some(0), "check --history: {out}");
        assert!(out.contains("old tests: "), "no old tests line: {out}");
        assert!(!out.contains("old tests: fail"), "old tests failed: {out}");
        count
    }
    // 39 more changed files in one commit cost at most 8 processes.
    let (one, forty) = (scenario(1, 1), scenario(40, 1));
    assert!(one > 0, "no git calls traced");
    assert!(forty <= one + 8, "1 file: {one} processes, 40 files: {forty}");
    // 18 more commits cost at most 2 processes each.
    let (two, twenty) = (scenario(1, 2), scenario(1, 20));
    assert!(twenty <= two + 18 * 2, "2 commits: {two} processes, 20 commits: {twenty}");
}
