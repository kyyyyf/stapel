//! STP-54: the rules of `stapel pyramid`: the condition `path` and the glob of the term Glob. No test runs
//! a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::{Path, PathBuf};

const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The shipped rule file, read at run time so that the asset is no build input of this test.
fn shipped_rules() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in into the target folder of the build; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps: PathBuf = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::create_dir_all(bin).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         cp '{deps}/lib'\"$L\".{ext} \"$T/release/lib$L.{ext}\" || exit 1\n\
         exit 0\n",
        deps = deps.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The level of each test file in the output of `stapel pyramid --list`.
fn levels_by_file(dir: &Path, home: &Path) -> Vec<(String, String)> {
    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", home)
        .assert()
        .success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    text.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let level = words.next()?;
            let _technique = words.next()?;
            let place = words.next()?;
            let (file, _line) = place.rsplit_once(':')?;
            Some((file.to_string(), level.to_string()))
        })
        .collect()
}

#[test]
fn path_condition() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "mod ab;\nmod abc;\nmod d;\nmod e;\n#[test]\nfn top() {}\n");
    write(dir, "src/ab.rs", "#[test]\nfn t_ab() {}\n");
    write(dir, "src/abc.rs", "#[test]\nfn t_abc() {}\n");
    write(dir, "src/d/mod.rs", "mod e;\n");
    write(dir, "src/d/e.rs", "#[test]\nfn t_e() {}\n");
    write(dir, "src/e.rs", "#[test]\nfn t_top_e() {}\n");
    write(dir, "tests/guards/main.rs", "mod deep;\n#[test]\nfn g_main() {}\n");
    write(dir, "tests/guards/deep.rs", "#[test]\nfn g_deep() {}\n");
    write(dir, "tests/plain.rs", "#[test]\nfn plain() {}\n");
    write(dir, "tests/ab.e2e.rs", "#[test]\nfn e2e_ab() {}\n");
    let rule_path = dir.join(RULE_FILE);
    std::fs::create_dir_all(rule_path.parent().unwrap()).unwrap();
    std::fs::write(&rule_path, shipped_rules()).unwrap();
    let build = stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    drop(build);

    // The baseline of the shipped rules: `src/` is `unit`, `tests/` is `library-api`.
    let base = levels_by_file(dir, &home);
    let level_of = |list: &[(String, String)], file: &str| -> String {
        list.iter()
            .find(|(f, _)| f == file)
            .unwrap_or_else(|| panic!("{file} not in {list:?}"))
            .1
            .clone()
    };
    assert_eq!(level_of(&base, "src/ab.rs"), "unit");
    assert_eq!(level_of(&base, "tests/guards/deep.rs"), "library-api");

    // Each glob gives the level `component` to the files it holds for, and the shipped level to the rest.
    let cases: Vec<(&str, Vec<&str>)> = vec![
        ("tests/guards/**", vec!["tests/guards/main.rs", "tests/guards/deep.rs"]),
        ("**/*.e2e.*", vec!["tests/ab.e2e.rs"]),
        ("src/*", vec!["src/lib.rs", "src/ab.rs", "src/abc.rs", "src/e.rs"]),
        ("src/a?.rs", vec!["src/ab.rs"]),
        ("**/e.rs", vec!["src/e.rs", "src/d/e.rs"]),
        ("src/**/e.rs", vec!["src/e.rs", "src/d/e.rs"]),
    ];
    for (glob, held) in &cases {
        // The rule with the path goes before the shipped level rules.
        let first = shipped_rules().replacen(
            "[[level]]",
            &format!("[[level]]\nname = \"component\"\npath = \"{glob}\"\n\n[[level]]"),
            1,
        );
        std::fs::write(&rule_path, &first).unwrap();
        let list = levels_by_file(dir, &home);
        for (file, shipped) in &base {
            let want = if held.contains(&file.as_str()) {
                "component"
            } else {
                shipped.as_str()
            };
            assert_eq!(level_of(&list, file), want, "{glob}: {file}");
        }
    }
}

/// The lines of `stapel pyramid --list` that name a test: level, technique, place and name.
fn test_lines(dir: &Path, home: &Path) -> Vec<String> {
    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let at = text
        .find("level unit")
        .unwrap_or_else(|| panic!("no level line in: {text}"));
    text[..at].lines().map(str::to_string).collect()
}

/// Appends `extra` to the `stapel.toml` of the repository that `stapel init` made in `dir`.
fn append_config(dir: &Path, extra: &str) {
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(extra);
    std::fs::write(&toml, text).unwrap();
}

#[test]
fn project_rules_first() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));

    // A cargo project: the level rule of the project goes ahead of the shipped rule, the technique rule too.
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn top() {}\n");
    write(dir, "tests/guards/main.rs", "#[test]\nfn g_main() {}\n");
    write(dir, "tests/plain.rs", "#[test]\nfn plain() {}\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    assert_eq!(
        test_lines(dir, &home),
        [
            "unit example src/lib.rs:2 top",
            "library-api example tests/guards/main.rs:2 g_main",
            "library-api example tests/plain.rs:2 plain",
        ],
        "shipped rules only"
    );
    append_config(
        dir,
        "\n[[pyramid.level]]\nname = \"component\"\npath = \"tests/guards/**\"\n\
         \n[[pyramid.technique]]\nname = \"golden\"\npath = \"tests/plain.rs\"\n",
    );
    assert_eq!(
        test_lines(dir, &home),
        [
            "unit example src/lib.rs:2 top",
            "component example tests/guards/main.rs:2 g_main",
            "library-api golden tests/plain.rs:2 plain",
        ]
    );

    // A junit project: the technique rule of the project goes ahead of the shipped rules.
    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n\
         \n[[pyramid.technique]]\nname = \"golden\"\ncall_prefix = \"verify\"\n",
    );
    write(
        dir,
        "t.test.ts",
        "it('v', () => { verify(x); });\nit('p', () => { fc.assert(x); });\nit('n', () => { expect(1).toBe(1); });\n",
    );
    common::git_in(dir, &["add", "t.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    assert_eq!(
        test_lines(dir, &home),
        [
            "unit golden t.test.ts:1 v",
            "unit property-based t.test.ts:2 p",
            "unit example t.test.ts:3 n",
        ]
    );
}

#[test]
fn components() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn top() {}\n");
    for name in ["core", "corex"] {
        write(
            dir,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
    }
    write(dir, "crates/core/src/lib.rs", "mod a;\n");
    write(dir, "crates/core/src/a.rs", "#[test]\nfn in_src() {}\n");
    write(dir, "crates/core/tests/b.rs", "#[test]\nfn in_tests() {}\n");
    write(dir, "crates/corex/src/lib.rs", "mod c;\n");
    write(dir, "crates/corex/src/c.rs", "#[test]\nfn in_corex() {}\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let rule = "\n[[pyramid.level]]\nname = \"component\"\ncomponent = true\n";

    // `./` and the trailing `/` of the folder are dropped; `crates/corex/` is no part of `crates/core/`.
    let config = dir.join(".stapel/stapel.toml");
    let plain = std::fs::read_to_string(&config).unwrap();
    append_config(dir, &format!("\n[pyramid]\ncomponents = [\"./crates/core/\"]\n{rule}"));
    let held = test_lines(dir, &home);
    let level_of = |lines: &[String], file: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.contains(&format!(" {file}:")))
            .unwrap_or_else(|| panic!("{file} not in {lines:?}"));
        line.split_whitespace().next().unwrap().to_string()
    };
    assert_eq!(level_of(&held, "crates/core/src/a.rs"), "component");
    assert_eq!(level_of(&held, "crates/core/tests/b.rs"), "component");
    assert_ne!(level_of(&held, "crates/corex/src/c.rs"), "component");
    assert_ne!(level_of(&held, "src/lib.rs"), "component");

    // The rule with no `components` key holds for no test.
    std::fs::write(&config, format!("{plain}\n[pyramid]\n{rule}")).unwrap();
    let none = test_lines(dir, &home);
    assert_eq!(none.len(), 4, "{none:?}");
    for line in &none {
        assert_ne!(line.split_whitespace().next().unwrap(), "component", "{line}");
    }
}

#[test]
fn component_in_rule_file() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn top() {}\n");
    for name in ["core", "corex"] {
        write(
            dir,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
    }
    write(dir, "crates/core/src/lib.rs", "mod a;\n");
    write(dir, "crates/core/src/a.rs", "#[test]\nfn in_src() {}\n");
    write(dir, "crates/core/tests/b.rs", "#[test]\nfn in_tests() {}\n");
    write(dir, "crates/corex/src/lib.rs", "mod c;\n");
    write(dir, "crates/corex/src/c.rs", "#[test]\nfn in_corex() {}\n");
    let shipped = shipped_rules();
    let at = shipped.find("[[level]]").unwrap();
    write(
        dir,
        RULE_FILE,
        &format!(
            "{}[[level]]\nname = \"component\"\ncomponent = true\n\n{}",
            &shipped[..at],
            &shipped[at..]
        ),
    );
    append_config(dir, "\n[pyramid]\ncomponents = [\"crates/core\"]\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    let level_of = |file: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.contains(&format!(" {file}:")))
            .unwrap_or_else(|| panic!("{file} not in {lines:?}"));
        line.split_whitespace().next().unwrap().to_string()
    };
    assert_eq!(level_of("crates/core/src/a.rs"), "component");
    assert_eq!(level_of("crates/core/tests/b.rs"), "component");
    assert_eq!(level_of("crates/corex/src/c.rs"), "unit");
    assert_eq!(level_of("src/lib.rs"), "unit");
}

#[test]
fn project_rule_refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn top() {}\n");
    write(dir, "crates/core/src/lib.rs", "\n");
    write(dir, "afile.txt", "x\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let config = dir.join(".stapel/stapel.toml");
    let plain = std::fs::read_to_string(&config).unwrap();
    let junit = "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n";

    let level = |rule: &str| format!("\n[[pyramid.level]]\n{rule}");
    let technique = |rule: &str| format!("\n[[pyramid.technique]]\n{rule}");
    let components = |list: &str| format!("\n[pyramid]\ncomponents = {list}\n");
    // Each bad setting: the text before it, the text of it and the key the refusal names.
    let cases: Vec<(&str, String, &str)> = vec![
        ("", level("name = \"huge\"\n"), "pyramid.level"),
        ("", technique("name = \"huge\"\n"), "pyramid.technique"),
        ("", level("name = \"unit\"\npattern = \"x\"\n"), "pyramid.level"),
        ("", technique("name = \"golden\"\npattern = \"x\"\n"), "pyramid.technique"),
        ("", level("name = \"unit\"\npath = \"\"\n"), "pyramid.level"),
        ("", level("name = \"unit\"\npath = \"/a\"\n"), "pyramid.level"),
        ("", level("name = \"unit\"\npath = \"a/../b\"\n"), "pyramid.level"),
        ("", level("name = \"unit\"\npath = \"a/[b]\"\n"), "pyramid.level"),
        ("", technique("name = \"golden\"\npath = \"a/[b]\"\n"), "pyramid.technique"),
        ("", level("name = \"unit\"\ncomponent = false\n"), "pyramid.level"),
        (junit, level("name = \"unit\"\nplace = \"src\"\n"), "pyramid.level"),
        (junit, level("name = \"unit\"\nin_macro = \"m\"\n"), "pyramid.level"),
        (
            junit,
            technique("name = \"golden\"\nbinary_mention = true\n"),
            "pyramid.technique",
        ),
        ("", components("[\"\"]"), "pyramid.components"),
        ("", components("[\"/abs\"]"), "pyramid.components"),
        ("", components("[\"../x\"]"), "pyramid.components"),
        ("", components("[\"afile.txt\"]"), "pyramid.components"),
        ("", components("[\"nodir\"]"), "pyramid.components"),
        ("", "\n[pyramid]\nlevel = 1\n".to_string(), "pyramid.level"),
        ("", "\n[pyramid]\nfoo = 1\n".to_string(), "pyramid.foo"),
    ];
    for (before, extra, key) in &cases {
        std::fs::write(&config, format!("{plain}{before}{extra}")).unwrap();
        let out = stapel(dir)
            .args(["pyramid", "--list"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        let out = out.get_output();
        assert!(out.stdout.is_empty(), "{extra}: stdout {:?}", out.stdout);
        let err = String::from_utf8(out.stderr.clone()).unwrap();
        let want = format!("stapel: stapel.toml: {key}: ");
        assert!(
            err.lines()
                .any(|l| l.starts_with(&want) && l.len() > want.len()),
            "{extra}: want {want}<reason> in {err:?}"
        );
    }

    // A folder with `./` and a trailing `/` is accepted.
    std::fs::write(&config, format!("{plain}{}", components("[\"./crates/core/\"]"))).unwrap();
    stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
}

#[test]
fn marks_in_rust() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn plain() {}\n\
         // stapel: level=component\n#[test]\nfn above_attr() {}\n\
         // stapel: level=component\n#[test]\n#[ignore]\nfn above_two() {}\n\
         // stapel: level=component\n/// doc\n#[test]\nfn above_doc() {}\n\
         \x20   // stapel: level=component\n#[test]\nfn indented() {}\n\
         // stapel: level=component\r\n#[test]\nfn carriage() {}\n\
         // stapel: level=component  technique=golden\n#[test]\nfn both() {}\n\
         // stapel: level=component\n\n#[test]\nfn blank_between() {}\n\
         // a note\n#[test]\nfn other_comment() {}\n\
         fn quoted() { let _s = \"\n// stapel: level=component\n\"; }\n\
         #[test]\nfn after_string() {}\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    let kinds_of = |name: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.ends_with(&format!(" {name}")))
            .unwrap_or_else(|| panic!("{name} not in {lines:?}"));
        let mut words = line.split_whitespace();
        format!("{} {}", words.next().unwrap(), words.next().unwrap())
    };
    for name in ["above_attr", "above_two", "above_doc", "indented", "carriage"] {
        assert_eq!(kinds_of(name), "component example", "{name}");
    }
    assert_eq!(kinds_of("both"), "component golden");
    for name in ["plain", "blank_between", "other_comment", "after_string"] {
        assert_eq!(kinds_of(name), "unit example", "{name}");
    }
}

#[test]
fn marks_in_typescript() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    write(
        dir,
        "src/a.test.ts",
        "it('plain', () => {});\n\
         // stapel: level=component\nit('above', () => {});\n\
         \x20   // stapel: level=component\nit('indented', () => {});\n\
         // stapel: level=component\r\nit('carriage', () => {});\n\
         // stapel: level=component  technique=golden\nit('both', () => {});\n\
         describe('d', () => {\n\
         \x20 // stapel: level=component\n\
         \x20 it('nested', () => {});\n\
         });\n\
         // stapel: level=component\n\nit('blank_between', () => {});\n\
         // a note\nit('other_comment', () => {});\n\
         const s = `\n// stapel: level=component\n`;\n\
         it('after_template', () => {});\n",
    );
    common::git_in(dir, &["add", "src/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    let kinds_of = |name: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.ends_with(&format!(" {name}")))
            .unwrap_or_else(|| panic!("{name} not in {lines:?}"));
        let mut words = line.split_whitespace();
        format!("{} {}", words.next().unwrap(), words.next().unwrap())
    };
    for name in ["above", "indented", "carriage", "d nested"] {
        assert_eq!(kinds_of(name), "component example", "{name}");
    }
    assert_eq!(kinds_of("both"), "component golden");
    for name in ["plain", "blank_between", "other_comment", "after_template"] {
        assert_eq!(kinds_of(name), "unit example", "{name}");
    }
}

#[test]
fn mark_before_project_rule() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let rule = "\n[[pyramid.level]]\nname = \"system\"\npath = \"src/**\"\n";
    // The kinds of each test and the `unknown-mark` lines of `stapel pyramid`.
    let report = |dir: &Path| -> (Vec<String>, Vec<String>) {
        let out = stapel(dir)
            .args(["pyramid"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        let unknown = text
            .lines()
            .filter(|l| l.starts_with("unknown-mark"))
            .map(str::to_string)
            .collect();
        (test_lines(dir, &home), unknown)
    };

    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn plain() {}\n\
         // stapel: level=component\n#[test]\nfn marked() {}\n\
         let x = 1; // stapel: level=component\n#[test]\nfn after_code() {}\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    append_config(dir, rule);
    let (lines, unknown) = report(dir);
    assert_eq!(
        lines,
        [
            "system example src/lib.rs:2 plain",
            "component example src/lib.rs:5 marked",
            "system example src/lib.rs:8 after_code",
        ]
    );
    assert_eq!(
        unknown,
        ["unknown-mark src/lib.rs:6 // stapel: level=component"]
    );

    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    append_config(dir, rule);
    write(
        dir,
        "src/a.test.ts",
        "it('plain', () => {});\n\
         // stapel: level=component\nit('marked', () => {});\n\
         const x = 1; // stapel: level=component\nit('after_code', () => {});\n",
    );
    common::git_in(dir, &["add", "src/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let (lines, unknown) = report(dir);
    assert_eq!(
        lines,
        [
            "system example src/a.test.ts:1 plain",
            "component example src/a.test.ts:3 marked",
            "system example src/a.test.ts:5 after_code",
        ]
    );
    assert_eq!(
        unknown,
        ["unknown-mark src/a.test.ts:4 // stapel: level=component"]
    );
}

#[test]
fn unknown_mark() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    // The `unknown-mark` lines of `stapel pyramid`, which must be the last lines of its output.
    let unknown = |dir: &Path| -> Vec<String> {
        let out = stapel(dir)
            .args(["pyramid"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        let all: Vec<String> = text
            .lines()
            .filter(|l| l.starts_with("unknown-mark"))
            .map(str::to_string)
            .collect();
        let tail: Vec<String> = text.lines().rev().take(all.len()).map(str::to_string).collect();
        assert!(
            tail.iter().all(|l| l.starts_with("unknown-mark")),
            "unknown-mark lines are not last in: {text}"
        );
        all
    };
    // `unknown-mark <place>:<line> <text>` for each text, the line being the first line of the source
    // that holds the text.
    let expected = |place: &str, source: &str, texts: &[&str]| -> Vec<String> {
        texts
            .iter()
            .map(|t| {
                let at = source.lines().position(|l| l.trim() == *t).unwrap();
                format!("unknown-mark {place}:{} {t}", at + 1)
            })
            .collect()
    };

    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let rust = "#[test]\nfn plain() {}\n\
         // stapel: level=component  technique=golden\n#[test]\nfn fine() {}\n\
         // stapel: level=huge\n#[test]\nfn huge() {}\n\
         // stapel: technique=\n#[test]\nfn no_value() {}\n\
         // stapel: lvl=unit\n#[test]\nfn other_form() {}\n\
         // stapel: level=unit level=e2e\n#[test]\nfn twice() {}\n\
         // stapel: level=component\n\n#[test]\nfn blank_between() {}\n\
         // stapel: technique=golden\nfn no_test() {}\n\
         // stapel:\n#[test]\nfn empty_mark() {}\n\
         fn quoted() { let _s = \"\n// stapel: level=huge\n\"; }\n\
         fn raw() { let _r = r#\"\n// stapel: level=huge\n\"#; }\n\
         /*\n// stapel: level=huge\n*/\n\
         #[test]\nfn last() {}\n";
    write(dir, "src/lib.rs", rust);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    assert_eq!(
        unknown(dir),
        expected(
            "src/lib.rs",
            rust,
            &[
                "// stapel: level=huge",
                "// stapel: technique=",
                "// stapel: lvl=unit",
                "// stapel: level=unit level=e2e",
                "// stapel: level=component",
                "// stapel: technique=golden",
                "// stapel:",
            ]
        )
    );

    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    let ts = "it('plain', () => {});\n\
         // stapel: level=component\nit('fine', () => {});\n\
         // stapel: level=huge\nit('huge', () => {});\n\
         // stapel: lvl=unit\nit('other_form', () => {});\n\
         // stapel: technique=\nit('no_value', () => {});\n\
         // stapel: level=unit technique=golden technique=example\nit('twice', () => {});\n\
         // stapel: technique=property-based\n\nit('blank_between', () => {});\n\
         // stapel: level=e2e\ndescribe('d', () => {\n  it('inner', () => {});\n});\n\
         const s = `\n// stapel: level=huge\n`;\n\
         /*\n// stapel: level=huge\n*/\n\
         it('last', () => {});\n";
    write(dir, "src/a.test.ts", ts);
    common::git_in(dir, &["add", "src/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    assert_eq!(
        unknown(dir),
        expected(
            "src/a.test.ts",
            ts,
            &[
                "// stapel: level=huge",
                "// stapel: lvl=unit",
                "// stapel: technique=",
                "// stapel: level=unit technique=golden technique=example",
                "// stapel: technique=property-based",
                "// stapel: level=e2e",
            ]
        )
    );
}

#[test]
fn half_known_mark() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    // The level and technique of the test `name` in the lines of `stapel pyramid --list`.
    let kinds_of = |lines: &[String], name: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.ends_with(&format!(" {name}")))
            .unwrap_or_else(|| panic!("{name} not in {lines:?}"));
        let mut words = line.split_whitespace();
        format!("{} {}", words.next().unwrap(), words.next().unwrap())
    };
    // The `unknown-mark` lines of `stapel pyramid`.
    let unknown = |dir: &Path| -> Vec<String> {
        let out = stapel(dir)
            .args(["pyramid"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        text.lines()
            .filter(|l| l.starts_with("unknown-mark"))
            .map(str::to_string)
            .collect()
    };

    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "// stapel: level=component technique=huge\n#[test]\nfn known_level() {}\n\
         // stapel: level=huge technique=golden\n#[test]\nfn known_technique() {}\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    assert_eq!(kinds_of(&lines, "known_level"), "unit example");
    assert_eq!(kinds_of(&lines, "known_technique"), "unit example");
    assert_eq!(
        unknown(dir),
        vec![
            "unknown-mark src/lib.rs:1 // stapel: level=component technique=huge".to_string(),
            "unknown-mark src/lib.rs:4 // stapel: level=huge technique=golden".to_string(),
        ]
    );

    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    write(
        dir,
        "src/a.test.ts",
        "// stapel: level=component technique=huge\nit('known_level', () => {});\n\
         // stapel: level=huge technique=golden\nit('known_technique', () => {});\n",
    );
    common::git_in(dir, &["add", "src/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    assert_eq!(kinds_of(&lines, "known_level"), "unit example");
    assert_eq!(kinds_of(&lines, "known_technique"), "unit example");
    assert_eq!(
        unknown(dir),
        vec![
            "unknown-mark src/a.test.ts:1 // stapel: level=component technique=huge".to_string(),
            "unknown-mark src/a.test.ts:3 // stapel: level=huge technique=golden".to_string(),
        ]
    );
}

#[test]
fn mark_forms() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    // The level and technique of the test `name` in the lines of `stapel pyramid --list`.
    let kinds_of = |lines: &[String], name: &str| -> String {
        let line = lines
            .iter()
            .find(|l| l.ends_with(&format!(" {name}")))
            .unwrap_or_else(|| panic!("{name} not in {lines:?}"));
        let mut words = line.split_whitespace();
        format!("{} {}", words.next().unwrap(), words.next().unwrap())
    };
    // The `unknown-mark` lines of `stapel pyramid`.
    let unknown = |dir: &Path| -> Vec<String> {
        let out = stapel(dir)
            .args(["pyramid"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        text.lines()
            .filter(|l| l.starts_with("unknown-mark"))
            .map(str::to_string)
            .collect()
    };
    let marks = [
        "//stapel: level=component",
        "//  stapel: level=component",
        "// stapel:level=component",
        "// stapel: level=component\ttechnique=golden",
    ];
    let names = ["no_space", "two_spaces", "no_value_space", "tab_pairs"];
    // The `unknown-mark` lines expected for `marks` in `file`, each mark on every `step`-th line.
    let expected = |file: &str, step: usize| -> Vec<String> {
        marks
            .iter()
            .enumerate()
            .map(|(i, mark)| format!("unknown-mark {file}:{} {mark}", 1 + step * i))
            .collect()
    };

    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let mut rust = String::new();
    for (mark, name) in marks.iter().zip(names) {
        rust.push_str(&format!("{mark}\n#[test]\nfn {name}() {{}}\n"));
    }
    write(dir, "src/lib.rs", &rust);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    for name in names {
        assert_eq!(kinds_of(&lines, name), "unit example");
    }
    assert_eq!(unknown(dir), expected("src/lib.rs", 3));

    let repo = common::stapel_repo();
    let dir = repo.path();
    append_config(
        dir,
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    let mut ts = String::new();
    for (mark, name) in marks.iter().zip(names) {
        ts.push_str(&format!("{mark}\nit('{name}', () => {{}});\n"));
    }
    write(dir, "src/a.test.ts", &ts);
    common::git_in(dir, &["add", "src/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lines = test_lines(dir, &home);
    for name in names {
        assert_eq!(kinds_of(&lines, name), "unit example");
    }
    assert_eq!(unknown(dir), expected("src/a.test.ts", 2));
}

#[test]
fn runner_of_raw_toml() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(dir, "e2e/a.test.ts", "it('plain', () => {});\n");
    common::git_in(dir, &["add", "e2e/a.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let config = dir.join(".stapel/stapel.toml");
    let plain = std::fs::read_to_string(&config).unwrap();
    let junit = "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n";
    // `stapel pyramid --list` that exits 2: its stdout is empty; returns its stderr.
    let refused = |dir: &Path| -> String {
        let out = stapel(dir)
            .args(["pyramid", "--list"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        let out = out.get_output();
        assert!(out.stdout.is_empty(), "stdout {:?}", out.stdout);
        String::from_utf8(out.stderr.clone()).unwrap()
    };

    // A typo in `[check]` is refused by the config load (STP-55 XMG-1), after the own refusals.
    std::fs::write(&config, format!("{plain}{junit}tiemout_secs = 5\n")).unwrap();
    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(1);
    let out = out.get_output();
    assert!(out.stdout.is_empty(), "stdout {:?}", out.stdout);
    let err = String::from_utf8(out.stderr.clone()).unwrap();
    assert!(
        err.contains(".stapel/stapel.toml:") && err.contains("unknown field `tiemout_secs`"),
        "{err:?}"
    );

    // With the typo fixed, the junit rules are read.
    std::fs::write(&config, format!("{plain}{junit}")).unwrap();
    let lines = test_lines(dir, &home);
    assert!(
        lines.iter().any(|l| l.starts_with("e2e ") && l.contains(" e2e/a.test.ts:")),
        "no e2e test in {lines:?}"
    );

    // An unknown `[pyramid]` key is refused by name, with no `cargo.toml` to hide behind.
    std::fs::remove_file(dir.join(RULE_FILE)).unwrap();
    std::fs::write(&config, format!("{plain}{junit}\n[pyramid]\nfoo = 1\n")).unwrap();
    let err = refused(dir);
    assert!(
        err.lines().any(|l| l.starts_with("stapel: stapel.toml: pyramid.foo: ")),
        "{err:?}"
    );

    // A `stapel.toml` that is not TOML, and a `pyramid` that is no table.
    std::fs::write(&config, "this is [not toml\n").unwrap();
    let err = refused(dir);
    assert!(err.lines().any(|l| l.starts_with("stapel: stapel.toml: ")), "{err:?}");
    std::fs::write(&config, format!("pyramid = 5\n{plain}{junit}")).unwrap();
    let err = refused(dir);
    assert!(
        err.lines().any(|l| l.starts_with("stapel: stapel.toml: pyramid: ")),
        "{err:?}"
    );
}
