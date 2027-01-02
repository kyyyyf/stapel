//! STP-81 step 12: the reader answers for a range the same after a narrower range of one head.

use stapel_core::git_read::{touching, GitRead};
use std::path::Path;

stapel_testkit::drop_git_variables!();

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test-user")
        .env("GIT_AUTHOR_EMAIL", "test-user.invalid")
        .env("GIT_COMMITTER_NAME", "test-user")
        .env("GIT_COMMITTER_EMAIL", "test-user.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn wider_walk_after_a_narrow_one() {
    /// A history of six commits; `p` changes in the second and the fifth, `q` in the others.
    fn history() -> (tempfile::TempDir, Vec<String>) {
        let repo = tempfile::tempdir().unwrap();
        let dir = repo.path();
        git(dir, &["init", "-q"]);
        let mut ids = Vec::new();
        for (n, file) in ["q", "p", "q", "q", "p", "q"].iter().enumerate() {
            std::fs::write(dir.join(file), format!("{n}\n")).unwrap();
            git(dir, &["add", "-A"]);
            git(dir, &["commit", "-q", "-m", &format!("commit {n}")]);
            ids.push(git(dir, &["rev-parse", "HEAD"]).trim().to_string());
        }
        (repo, ids)
    }
    /// The ids and messages that `git log` names for `path` after `from` up to `head`.
    fn expected(dir: &Path, from: &str, head: &str, path: &str) -> Vec<(String, String)> {
        git(
            dir,
            &[
                "log",
                "--first-parent",
                "--reverse",
                "--format=%H",
                &format!("{from}..{head}"),
                "--",
                path,
            ],
        )
        .lines()
        .map(|id| {
            let message = git(dir, &["log", "-1", "--format=%B", id]);
            (id.to_string(), format!("{}\n", message.trim_end()))
        })
        .collect()
    }

    let mut wrong: Vec<String> = Vec::new();
    // The narrow range first, then the wider one; then the other order.
    for (label, first, second) in [("narrow first", 3, 0), ("wide first", 0, 3)] {
        let (repo, ids) = history();
        let dir = repo.path();
        let head = ids[5].as_str();
        let _reader = GitRead::open(dir);
        for at in [first, second] {
            let got = touching(dir, &ids[at], head, "p");
            let want = expected(dir, &ids[at], head, "p");
            if got.as_ref() != Some(&want) {
                wrong.push(format!(
                    "{label}, after commit {at}:\n got  {got:?}\n want {want:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "answers that differ:\n{}", wrong.join("\n"));
}
