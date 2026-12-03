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
