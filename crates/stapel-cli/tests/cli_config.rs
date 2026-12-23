//! STP-2 AC-13: every command refuses an invalid stapel.toml.

mod common;

use common::{repo_with_ticket, stapel};
use predicates::str::contains;

#[test]
fn bad_config_refused_by_every_command() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("id = \"design\"", "id = \"spec\"");
    std::fs::write(&path, text).unwrap();
    for args in [
        vec!["new", "x"],
        vec!["ok", "spec"],
        vec!["close", "--reason", "x"],
        vec!["status"],
    ] {
        stapel(dir)
            .args(&args)
            .assert()
            .code(1)
            .stderr(contains("duplicate"));
    }
}

// STP-36 AC-7, STP-75 AC-1: `[process] dialogs` is `all` (the default), `close` or `spec`; another word
// is a load error.
#[test]
fn process_dialogs() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for value in [None, Some("all"), Some("close"), Some("spec")] {
        let text = match value {
            None => common::replace_process_table(&base, None),
            Some(v) => common::replace_process_table(&base, Some(v)),
        };
        std::fs::write(&path, text).unwrap();
        stapel(dir).arg("status").assert().success();
    }
    for value in ["Close", "Spec", "none", ""] {
        std::fs::write(&path, common::replace_process_table(&base, Some(value))).unwrap();
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(format!(
                "process.dialogs must be all, close or spec: {value}"
            )));
    }
}

// STP-66 AC-4: `[editor] open` is a command with `{path}` in an argument; anything else is a load error.
#[test]
fn editor_open() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for body in [
        "open = \"open -a Zed {path}\"",
        "open = \"{path}\\u0020x {path}\"",
        "open = \"zed --new{path} x\"",
    ] {
        std::fs::write(&path, format!("{base}\n[editor]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().success();
    }
    for body in [
        "open = \"\"",
        "open = \"   \"",
        "open = \"open -a Zed\"",
        "open = \"{path} -a Zed\"",
    ] {
        std::fs::write(&path, format!("{base}\n[editor]\n{body}\n")).unwrap();
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(
                "editor.open must be a command with {path} in an argument",
            ));
    }
    for body in [
        "",
        "open = 5",
        "open = \"open -a Zed {path}\"\nother = \"x\"",
    ] {
        std::fs::write(&path, format!("{base}\n[editor]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().code(1);
    }
}

// STP-68 AC-3: `[precise]` names `rust` and `typescript` commands with `{output}` in an argument.
#[test]
fn precise_table() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for body in [
        "rust = \"rust-analyzer scip . --output {output}\"",
        "rust = \"rust-analyzer scip . --output {output}\"\ntypescript = \"scip-typescript index --output {output}\"",
        "typescript = \"scip-typescript --out={output}x\"",
    ] {
        std::fs::write(&path, format!("{base}\n[precise]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().success();
    }
    for (key, body) in [
        ("rust", "rust = \"\""),
        ("rust", "rust = \"   \""),
        ("rust", "rust = \"rust-analyzer scip .\""),
        ("typescript", "typescript = \"{output} scip\""),
        (
            "typescript",
            "rust = \"rust-analyzer scip {output}\"\ntypescript = \"scip-typescript index\"",
        ),
    ] {
        std::fs::write(&path, format!("{base}\n[precise]\n{body}\n")).unwrap();
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(format!(
                "precise.{key} must be a command with {{output}} in an argument"
            )));
    }
    for body in [
        "go = \"x {output}\"",
        "rust = 5",
        "rust = \"rust-analyzer scip {output}\"\nother = \"x {output}\"",
    ] {
        std::fs::write(&path, format!("{base}\n[precise]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().code(1);
    }
}

// STP-78 AC-4: `[ci] check_install` is one non-empty line; anything else is a load error, and
// `stapel init` then writes nothing.
#[test]
fn ci_check_install() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for body in [
        "install = \"x\"\ncheck_install = \"cargo install --path crates/stapel-cli --locked\"",
        "install = \"x\"\ncheck_install = \"y\"",
    ] {
        std::fs::write(&path, format!("{base}\n[ci]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().success();
    }
    let message = "ci.check_install must be a non-empty command on one line";
    let install_message = "ci.install must be a non-empty command on one line";
    for value in [
        "5",
        "\"\"",
        "\"   \"",
        "\"a\\nb\"",
        "\"a\\r\\nb\"",
        "\"a\\tb\"",
        "\"a\\u2028b\"",
        "\"a\\u2029b\"",
    ] {
        let text = format!("{base}\n[ci]\ninstall = \"x\"\ncheck_install = {value}\n");
        std::fs::write(&path, &text).unwrap();
        let allowlist = dir.join(".stapel/allowlist.toml");
        if allowlist.exists() {
            std::fs::remove_file(&allowlist).unwrap();
        }
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(message));
        stapel(dir)
            .arg("init")
            .assert()
            .code(1)
            .stderr(contains(message));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(!allowlist.exists(), "init wrote a file for {value:?}");
    }
    // No `install`: the message on `ci.install` comes, also when the check command is bad too.
    for value in ["\"y\"", "5"] {
        let text = format!("{base}\n[ci]\ncheck_install = {value}\n");
        std::fs::write(&path, &text).unwrap();
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(install_message));
    }
    let text = format!("{base}\n[ci]\ninstall = 5\ncheck_install = \"\"\n");
    std::fs::write(&path, &text).unwrap();
    stapel(dir)
        .arg("status")
        .assert()
        .code(1)
        .stderr(contains(install_message));
}

// STP-74 AC-1: `[ci] install` is one non-empty line; anything else is a load error, and
// `stapel init` then writes nothing.
#[test]
fn ci_install() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for body in [
        "install = \"cargo install --path crates/stapel-cli --locked\"",
        "install = \"x\"",
        "install = \"echo ${{ github.sha }}\"",
    ] {
        std::fs::write(&path, format!("{base}\n[ci]\n{body}\n")).unwrap();
        stapel(dir).arg("status").assert().success();
    }
    let message = "ci.install must be a non-empty command on one line";
    for body in [
        "",
        "install = 5",
        "install = \"\"",
        "install = \"   \"",
        "install = \"a\\nb\"",
        "install = \"a\\r\\nb\"",
        "install = \"a\\tb\"",
        "install = \"a\\u2028b\"",
        "install = \"a\\u2029b\"",
    ] {
        let text = format!("{base}\n[ci]\n{body}\n");
        std::fs::write(&path, &text).unwrap();
        let allowlist = dir.join(".stapel/allowlist.toml");
        if allowlist.exists() {
            std::fs::remove_file(&allowlist).unwrap();
        }
        stapel(dir)
            .arg("status")
            .assert()
            .code(1)
            .stderr(contains(message));
        stapel(dir)
            .arg("init")
            .assert()
            .code(1)
            .stderr(contains(message));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(!allowlist.exists(), "init wrote a file for {body:?}");
    }
    std::fs::write(
        &path,
        format!("{base}\n[ci]\ninstall = \"x\"\nother = \"y\"\n"),
    )
    .unwrap();
    stapel(dir)
        .arg("status")
        .assert()
        .code(1)
        .stderr(contains("unknown field"));
}
