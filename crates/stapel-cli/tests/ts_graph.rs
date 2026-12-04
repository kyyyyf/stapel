//! STP-52: the import edges of TypeScript and JavaScript files, seen through `stapel q impact`. The
//! libraries come from the dev-dependencies `stapel-grammar-rust` and `stapel-grammar-typescript`, which
//! cargo builds next to the test executables; a fake `cargo` on `PATH` copies the one the build names where
//! `stapel grammar build` looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::Path;

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps = std::env::current_exe()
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

/// A tree with `files` and both libraries built; `ask` runs `stapel q ARGS` in it.
struct Tree {
    repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    home: std::path::PathBuf,
}

impl Tree {
    fn new(files: &[(&str, &str)]) -> Tree {
        let repo = git_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        for (name, text) in files {
            let full = repo.path().join(name);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        stapel(repo.path())
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        Tree {
            repo,
            _scratch: scratch,
            home,
        }
    }

    /// The stdout of `stapel q ARGS` and its exit code.
    fn ask(&self, args: &[&str]) -> (String, i32) {
        let out = stapel(self.repo.path())
            .arg("q")
            .args(args)
            .env("HOME", &self.home)
            .output()
            .unwrap();
        (
            String::from_utf8(out.stdout).unwrap(),
            out.status.code().unwrap(),
        )
    }
}

#[test]
fn relative_imports() {
    let a = "import { b } from \"./b\";\n\
import { c } from \"./c.js\";\n\
import d from \"./d\";\n\
export * from \"../e\";\n\
const g = require(\"./g\");\n";
    // A string with a leading `/`, one that leaves the tree and an empty one give no edge.
    let bad = "import \"/src/h\";\n\
import \"../../src/h\";\n\
import \"\";\n";
    let tree = Tree::new(&[
        ("src/a.ts", a),
        ("src/b.ts", "export const b = 1;\n"),
        ("src/c.ts", "export const c = 1;\n"),
        ("src/c.js", "export const c = 2;\n"),
        ("src/d/index.tsx", "export default 1;\n"),
        ("e.js", "export const e = 1;\n"),
        ("src/g.ts", "export const g = 1;\n"),
        ("src/g.tsx", "export const g = 2;\n"),
        ("src/g.d.ts", "export declare const g: number;\n"),
        ("src/bad.ts", bad),
        ("src/h.ts", "export const h = 1;\n"),
        // `./b` names no file of `x/`: a `.d.ts` file in another folder is no candidate.
        ("x/m.ts", "import \"./b\";\n"),
        ("y/b.d.ts", "export declare const b: number;\n"),
        // A `.js` file that imports `./k.js` reaches `src/k.js`.
        ("src/j.js", "import \"./k.js\";\n"),
        ("src/k.js", "export const k = 1;\n"),
    ]);
    for path in ["src/b.ts", "src/c.ts", "src/d/index.tsx", "e.js", "src/g.ts"] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!(
            (out.as_str(), code),
            ("dependent src/a.ts\n", 0),
            "q impact {path}"
        );
    }
    for path in [
        "src/c.js",
        "src/g.tsx",
        "src/g.d.ts",
        "src/h.ts",
        "y/b.d.ts",
    ] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!((out.as_str(), code), ("", 1), "q impact {path}");
    }
    let (out, code) = tree.ask(&["impact", "src/k.js"]);
    assert_eq!((out.as_str(), code), ("dependent src/j.js\n", 0));
}

#[test]
fn dot_and_slash_imports() {
    let tree = Tree::new(&[
        ("index.ts", "export const root = 1;\n"),
        ("src/index.ts", "export const src = 1;\n"),
        ("src/a.ts", "export const a = 1;\n"),
        ("src/a/index.ts", "export const a = 2;\n"),
        // `.` is the folder of the file, `..` the folder above it.
        ("src/a/t.ts", "import \".\";\nimport \"..\";\n"),
        // `../` from `src/` folds to the root: the candidate is `index.ts`.
        ("src/r.ts", "import \"../\";\n"),
        // A trailing `/` names the folder: `src/a/index.ts`, not `src/a.ts`.
        ("src/s.ts", "import \"./a/\";\n"),
        // `.` is relative also with a `baseUrl`.
        (
            "pkg/tsconfig.json",
            "{\"compilerOptions\": {\"baseUrl\": \"lib\"}}\n",
        ),
        ("pkg/m.ts", "import \".\";\n"),
        ("pkg/index.ts", "export const p = 1;\n"),
        ("pkg/lib/index.ts", "export const q = 1;\n"),
    ]);
    for (path, want) in [
        ("index.ts", "dependent src/r.ts\n"),
        ("src/index.ts", "dependent src/a/t.ts\n"),
        ("src/a/index.ts", "dependent src/a/t.ts\ndependent src/s.ts\n"),
        ("pkg/index.ts", "dependent pkg/m.ts\n"),
    ] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!((out.as_str(), code), (want, 0), "q impact {path}");
    }
    for path in ["src/a.ts", "pkg/lib/index.ts"] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!((out.as_str(), code), ("", 1), "q impact {path}");
    }
}

#[test]
fn tsconfig_paths() {
    let root_config = "// the paths of the project\n\
{\n\
  /* a block comment */\n\
  \"include\": [\"src/**/*\"],\n\
  \"compilerOptions\": {\n\
    \"baseUrl\": \".\",\n\
    \"note\": \"src/**/* // not a comment\",\n\
    \"paths\": {\n\
      \"@/*\": [\"src/*\"],\n\
      \"@app/*\": [\"gone/*\", \"src/app/*\"],\n\
      \"@app/x\": [\"src/x\"],\n\
      \"@s/*\": [\"src/single\"],\n\
    },\n\
  },\n\
}\n";
    let m = "import \"@app/y\";\n\
import \"@app/x\";\n\
import \"@s/q\";\n\
import \"src/z\";\n\
import \"@/w\";\n";
    let pkg_m = "import \"u\";\n\
import \"@app/y\";\n";
    // No `baseUrl`: the targets are relative to the folder of the tsconfig, and `..` is folded.
    let nb_config = "{\"compilerOptions\": {\"paths\": {\"#s/*\": [\"../shared/*\"], \"#l\": [\"local\"]}}}\n";
    let tree = Tree::new(&[
        ("tsconfig.json", root_config),
        ("src/m.ts", m),
        ("src/app/y.ts", "export const y = 1;\n"),
        ("src/app/x.ts", "export const x = 0;\n"),
        ("src/x.ts", "export const x = 1;\n"),
        ("src/single.ts", "export const s = 1;\n"),
        ("src/z.ts", "export const z = 1;\n"),
        ("src/w.ts", "export const w = 1;\n"),
        ("pkg/tsconfig.json", "{\"compilerOptions\": {\"baseUrl\": \"lib\"}}\n"),
        ("pkg/m.ts", pkg_m),
        ("pkg/lib/u.ts", "export const u = 1;\n"),
        ("nb/tsconfig.json", nb_config),
        ("nb/m.ts", "import \"#s/k\";\nimport \"#l\";\n"),
        ("nb/local.ts", "export const l = 1;\n"),
        ("shared/k.ts", "export const k = 1;\n"),
    ]);
    for (path, importer) in [
        ("src/app/y.ts", "src/m.ts"),
        ("src/x.ts", "src/m.ts"),
        ("src/single.ts", "src/m.ts"),
        ("src/z.ts", "src/m.ts"),
        ("src/w.ts", "src/m.ts"),
        ("pkg/lib/u.ts", "pkg/m.ts"),
        ("shared/k.ts", "nb/m.ts"),
        ("nb/local.ts", "nb/m.ts"),
    ] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!(
            (out.as_str(), code),
            (format!("dependent {importer}\n").as_str(), 0),
            "q impact {path}"
        );
    }
    // `@app/x` names `src/x`, not `src/app/x`; `@app/y` of `pkg/m.ts` names nothing.
    let (out, code) = tree.ask(&["impact", "src/app/x.ts"]);
    assert_eq!((out.as_str(), code), ("", 1), "q impact src/app/x.ts");
}

#[test]
fn tsconfig_invalid() {
    let valid = "\"@ok/*\": [\"lib/*\"]";
    let long_key = "@".repeat(5000);
    // The text of a tsconfig of 1,048,576 bytes that is valid, and one of 1,048,577 bytes.
    let padded = |size: usize| {
        let base = format!("{{\"compilerOptions\": {{\"paths\": {{{valid}}}}}}}");
        format!("{base}{}", " ".repeat(size - base.len()))
    };
    // Each case: the text of `dN/tsconfig.json` and whether `@ok/t` must edge.
    let cases: Vec<(String, bool)> = vec![
        // 0: a valid file, for the edge to be seen at all
        (format!("{{\"compilerOptions\": {{\"paths\": {{{valid}}}}}}}"), true),
        // 1: not JSON
        (format!("{{\"compilerOptions\": {{\"paths\": {{{valid}"), false),
        // 2: a JSON array, and a string
        ("[1, 2]".to_string(), false),
        // 3: no `compilerOptions`
        (format!("{{\"paths\": {{{valid}}}}}"), false),
        // 4: `compilerOptions` of another type
        (format!("{{\"compilerOptions\": [{{\"paths\": {{{valid}}}}}]}}"), false),
        // 5: `paths` of another type
        ("{\"compilerOptions\": {\"paths\": \"lib/*\"}}".to_string(), false),
        // 6: `baseUrl` of another type
        (
            format!("{{\"compilerOptions\": {{\"baseUrl\": 5, \"paths\": {{{valid}}}}}}}"),
            false,
        ),
        // 7: a key with two `*` beside a valid key
        (
            format!("{{\"compilerOptions\": {{\"paths\": {{\"@a/*/*\": [\"lib/*\"], {valid}}}}}}}"),
            true,
        ),
        // 8: a target with two `*` beside a valid key
        (
            format!(
                "{{\"compilerOptions\": {{\"paths\": {{\"@b/*\": [\"lib/*/*\"], {valid}}}}}}}"
            ),
            true,
        ),
        // 9: a key longer than the import string beside a valid key
        (
            format!(
                "{{\"compilerOptions\": {{\"paths\": {{\"{long_key}\": [\"lib/t\"], {valid}}}}}}}"
            ),
            true,
        ),
        // 10: a value of another type under a key, beside a valid key
        (
            format!("{{\"compilerOptions\": {{\"paths\": {{\"@c/*\": \"lib/*\", \"@d/*\": [3], {valid}}}}}}}"),
            true,
        ),
        // 11: over 1,048,576 bytes
        (padded(1_048_577), false),
        // 12: exactly 1,048,576 bytes
        (padded(1_048_576), true),
        // 13: a leading BOM
        (
            format!("\u{feff}{{\"compilerOptions\": {{\"paths\": {{{valid}}}}}}}"),
            true,
        ),
        // 14: comments and trailing commas
        (
            format!("// c\n{{/* c */\"compilerOptions\": {{\"paths\": {{{valid},}},}},}}"),
            true,
        ),
        // 15: an unterminated block comment
        (
            format!("{{\"compilerOptions\": {{\"paths\": {{{valid}}}}}}} /* open"),
            false,
        ),
    ];
    let mut files: Vec<(String, String)> = Vec::new();
    for (n, (text, _)) in cases.iter().enumerate() {
        files.push((format!("d{n}/tsconfig.json"), text.clone()));
        files.push((
            format!("d{n}/m.ts"),
            "import \"@ok/t\";\nimport \"@a/t/t\";\nimport \"@b/t\";\n".to_string(),
        ));
        files.push((format!("d{n}/lib/t.ts"), "export const t = 1;\n".to_string()));
        files.push((format!("d{n}/lib/t/t.ts"), "export const t = 2;\n".to_string()));
    }
    // A symlinked tsconfig, a folder named `tsconfig.json`, an ignored tsconfig.
    let valid_text = format!("{{\"compilerOptions\": {{\"paths\": {{{valid}}}}}}}");
    files.push(("real.json".to_string(), valid_text.clone()));
    files.push((".gitignore".to_string(), "dI/tsconfig.json\n".to_string()));
    files.push(("dI/tsconfig.json".to_string(), valid_text.clone()));
    for name in ["dS", "dF", "dI"] {
        files.push((
            format!("{name}/m.ts"),
            "import \"@ok/t\";\n".to_string(),
        ));
        files.push((format!("{name}/lib/t.ts"), "export const t = 1;\n".to_string()));
    }
    files.push(("dF/tsconfig.json/keep.txt".to_string(), "x\n".to_string()));
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let tree = Tree::new(&refs);
    std::os::unix::fs::symlink("../real.json", tree.repo.path().join("dS/tsconfig.json")).unwrap();
    // The answer, its stderr and its exit code.
    let run = |args: &[&str]| {
        let out = stapel(tree.repo.path())
            .arg("q")
            .args(args)
            .env("HOME", &tree.home)
            .output()
            .unwrap();
        (
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
            out.status.code().unwrap(),
        )
    };
    let mut expected: Vec<(String, bool)> = cases
        .iter()
        .enumerate()
        .map(|(n, (_, edge))| (format!("d{n}"), *edge))
        .collect();
    expected.extend([("dS", false), ("dF", false), ("dI", false)].map(|(d, e)| (d.to_string(), e)));
    for (dir, edge) in expected {
        let path = format!("{dir}/lib/t.ts");
        let (out, err, code) = run(&["impact", &path]);
        let want = if edge {
            (format!("dependent {dir}/m.ts\n"), 0)
        } else {
            (String::new(), 1)
        };
        assert_eq!((out, code), want, "q impact {path}");
        // Only the count line of the index run and the answer's own line: a bad tsconfig prints nothing.
        assert!(
            err.lines()
                .all(|l| l.starts_with("index: ") || l.starts_with("stapel: nothing depends on ")),
            "stderr of q impact {path}: {err}"
        );
        // The key and the target with two `*` give no edge to the deeper file.
        if dir != "dS" && dir != "dF" && dir != "dI" {
            let deep = format!("{dir}/lib/t/t.ts");
            let (out, err, code) = run(&["impact", &deep]);
            assert_eq!((out.as_str(), code), ("", 1), "q impact {deep}");
            assert!(
                err.lines().all(
                    |l| l.starts_with("index: ") || l.starts_with("stapel: nothing depends on ")
                ),
                "stderr of q impact {deep}: {err}"
            );
        }
    }
}

#[test]
fn alias_folder_and_numbers() {
    // An alias or `baseUrl` string that ends with `/` names the folder: `d/index.ts`, not `d.ts`.
    let tree = Tree::new(&[
        (
            "tsconfig.json",
            "{\"compilerOptions\": {\"baseUrl\": \".\", \"paths\": {\"@/*\": [\"src/*\"]}}}\n",
        ),
        ("src/m.ts", "import \"@/d/\";\nimport \"src/e/\";\n"),
        ("src/d.ts", "export const d = 1;\n"),
        ("src/d/index.ts", "export const d = 2;\n"),
        ("src/e.ts", "export const e = 1;\n"),
        ("src/e/index.ts", "export const e = 2;\n"),
    ]);
    for (path, want) in [
        ("src/d/index.ts", ("dependent src/m.ts\n", 0)),
        ("src/e/index.ts", ("dependent src/m.ts\n", 0)),
        ("src/d.ts", ("", 1)),
        ("src/e.ts", ("", 1)),
    ] {
        let (out, code) = tree.ask(&["impact", path]);
        assert_eq!((out.as_str(), code), want, "q impact {path}");
    }
    // A number follows the JSON grammar: `-inf`, `nan` and `01` make the file invalid; `1` and `-1.5e3` do not.
    let cases = [("1", true), ("-1.5e3", true), ("-inf", false), ("nan", false), ("01", false)];
    let mut files: Vec<(String, String)> = Vec::new();
    for (n, (number, _)) in cases.iter().enumerate() {
        files.push((
            format!("d{n}/tsconfig.json"),
            format!(
                "{{\"compilerOptions\": {{\"x\": {number}, \"paths\": {{\"@ok/*\": [\"lib/*\"]}}}}}}\n"
            ),
        ));
        files.push((format!("d{n}/m.ts"), "import \"@ok/t\";\n".to_string()));
        files.push((format!("d{n}/lib/t.ts"), "export const t = 1;\n".to_string()));
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let tree = Tree::new(&refs);
    for (n, (number, edge)) in cases.iter().enumerate() {
        let (out, code) = tree.ask(&["impact", &format!("d{n}/lib/t.ts")]);
        let want = if *edge {
            (format!("dependent d{n}/m.ts\n"), 0)
        } else {
            (String::new(), 1)
        };
        assert_eq!((out, code), want, "number {number}");
    }
}

#[test]
fn edges_follow_the_tree() {
    let a = "import \"./b\";\nimport \"./c.js\";\nimport \"@k/x\";\n";
    let tree = Tree::new(&[
        ("tsconfig.json", "{\"compilerOptions\": {\"paths\": {\"@k/*\": [\"one/*\"]}}}\n"),
        ("src/a.ts", a),
        ("src/b.ts", "export const b = 1;\n"),
        ("src/b.js", "export const b = 2;\n"),
        ("src/c.js", "export const c = 1;\n"),
        ("one/x.ts", "export const x = 1;\n"),
        ("two/x.ts", "export const x = 2;\n"),
    ]);
    let want = |path: &str, edge: bool| {
        let (out, code) = tree.ask(&["impact", path]);
        let expected = if edge {
            ("dependent src/a.ts\n", 0)
        } else {
            ("", 1)
        };
        assert_eq!((out.as_str(), code), expected, "q impact {path}");
    };
    // The first answers build the index.
    want("src/b.ts", true);
    want("src/b.js", false);
    want("src/c.js", true);
    want("one/x.ts", true);
    want("two/x.ts", false);
    let root = tree.repo.path();
    // The target is removed: the edge goes to the next candidate.
    std::fs::remove_file(root.join("src/b.ts")).unwrap();
    want("src/b.js", true);
    // A new better candidate is added beside `src/c.js`.
    std::fs::write(root.join("src/c.ts"), "export const c = 2;\n").unwrap();
    want("src/c.ts", true);
    want("src/c.js", false);
    // A `paths` key changes while `src/a.ts` stays as it is.
    std::fs::write(
        root.join("tsconfig.json"),
        "{\"compilerOptions\": {\"paths\": {\"@k/*\": [\"two/*\"]}}}\n",
    )
    .unwrap();
    want("two/x.ts", true);
    want("one/x.ts", false);
}
