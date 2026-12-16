//! STP-69: the spec tree under `docs/spec/`: the `[spec]` table and the format checks.

mod common;

use common::{git_config, git_in, stapel, stapel_repo};

/// The exit code, stdout and stderr of `stapel lint` in a repository whose `stapel.toml` ends with `spec`.
fn lint_with_table(spec: &str) -> (i32, String, String) {
    let repo = stapel_repo();
    stapel(repo.path()).args(["new", "First"]).assert().success();
    git_config(repo.path(), "user.email", "test-user.invalid");
    git_in(repo.path(), &["add", "-A"]);
    git_in(repo.path(), &["commit", "-q", "-m", "base"]);
    let path = repo.path().join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[spec]\n");
    text.push_str(spec);
    text.push('\n');
    std::fs::write(&path, text).unwrap();
    let out = stapel(repo.path()).arg("lint").output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// AC-2: a malformed `[spec]` is refused at load with exit 2 and no `spec:` line.
#[test]
fn bad_table_is_refused() {
    let (code, out, _) = lint_with_table("colour = 'red'");
    assert_eq!(code, 2, "unknown key");
    assert!(!out.contains("spec:"), "unknown key: {out}");
    for dir in [
        "dir = 7",
        "dir = ''",
        "dir = '/abs'",
        "dir = 'a/'",
        "dir = 'a//b'",
        "dir = '.'",
        "dir = './a'",
        "dir = 'a/../b'",
        "dir = 'a\\b'",
        "dir = '.git/x'",
        "dir = '.stapel'",
    ] {
        let (code, out, err) = lint_with_table(dir);
        assert_eq!(code, 2, "{dir}: {err}");
        assert!(!out.contains("spec:"), "{dir}: {out}");
        assert!(
            err.contains("spec.dir must be a relative folder inside the repository"),
            "{dir}: {err}"
        );
    }
}
