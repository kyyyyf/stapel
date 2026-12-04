//! STP-52: `stapel q symbol` and `stapel q refs` on TypeScript, TSX and JavaScript files. The libraries
//! come from the dev-dependencies `stapel-grammar-rust` and `stapel-grammar-typescript`, which cargo
//! builds next to the test executables; a fake `cargo` on `PATH` copies the one the build names where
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

/// A tree with `files` and both libraries built; `ask` runs `stapel q ARGS` in it and returns stdout.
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
fn symbols() {
    // Line numbers are those of the text; a form with no definition has no line.
    let ts = "function f() {}\n\
function* g() {}\n\
declare function h(): void;\n\
function o(a: string): void;\n\
function o(a: number): void;\n\
function o(a: any) {}\n\
class C { m() {} }\n\
abstract class A { abstract am(): void; }\n\
interface I { sig(): void; prop: string }\n\
type T = number;\n\
enum E { X }\n\
namespace N {}\n\
module M {}\n\
namespace P.Q {}\n\
const v = 1;\n\
export const w = () => 1;\n\
let l = 2;\n\
var x = 3;\n\
const ce = class Ex {};\n\
const { d1 } = v;\n\
function outer() { const inner = 1; }\n\
{ const blocked = 1; }\n\
namespace Z { const nested = 1; }\n\
declare module \"mod\" {}\n\
declare global {}\n";
    let tsx = "function App() { return <div />; }\n";
    let js = "class D {}\n";
    let tree = Tree::new(&[("defs.ts", ts), ("app.tsx", tsx), ("d.js", js)]);
    let cases: &[(&str, &str)] = &[
        ("f", "defs.ts:1 function f\n"),
        ("g", "defs.ts:2 function g\n"),
        ("h", "defs.ts:3 function h\n"),
        (
            "o",
            "defs.ts:4 function o\ndefs.ts:5 function o\ndefs.ts:6 function o\n",
        ),
        ("C", "defs.ts:7 class C\n"),
        ("m", "defs.ts:7 method m\n"),
        ("A", "defs.ts:8 class A\n"),
        ("am", "defs.ts:8 method am\n"),
        ("I", "defs.ts:9 interface I\n"),
        ("sig", "defs.ts:9 method sig\n"),
        ("T", "defs.ts:10 type T\n"),
        ("E", "defs.ts:11 enum E\n"),
        ("N", "defs.ts:12 namespace N\n"),
        ("M", "defs.ts:13 namespace M\n"),
        ("P.Q", "defs.ts:14 namespace P.Q\n"),
        ("v", "defs.ts:15 variable v\n"),
        ("w", "defs.ts:16 variable w\n"),
        ("l", "defs.ts:17 variable l\n"),
        ("x", "defs.ts:18 variable x\n"),
        ("ce", "defs.ts:19 variable ce\n"),
        ("Ex", "defs.ts:19 class Ex\n"),
        ("App", "app.tsx:1 function App\n"),
        ("D", "d.js:1 class D\n"),
    ];
    for (name, expected) in cases {
        let (out, code) = tree.ask(&["symbol", name]);
        assert_eq!(&out, expected, "q symbol {name}");
        assert_eq!(code, 0, "q symbol {name}");
    }
    // The forms with no definition give no line, whatever their name.
    for name in [
        "d1", "inner", "blocked", "nested", "mod", "\"mod\"", "global", "prop", "X",
    ] {
        let (out, code) = tree.ask(&["symbol", name]);
        assert_eq!((out.as_str(), code), ("", 1), "q symbol {name}");
    }
}

#[test]
fn refs() {
    let ts = "import { k as j } from \"./m\";\n\
export { k };\n\
k();\n\
let t: k;\n\
o.k;\n\
const s = { k };\n\
const u = { k: 1 };\n\
interface I { k: string }\n\
class D { k = 1 }\n\
const str = \"k\";\n\
// k\n\
const tpl = `k`;\n\
const mix = `${k}`;\n";
    let tsx = "const a = <k />;\nconst b = <div k=\"1\" />;\nconst c = <div>k</div>;\n";
    let js = "k();\nconst n = 'k'; // k\n";
    let tree = Tree::new(&[("a.ts", ts), ("b.tsx", tsx), ("c.js", js)]);

    let (out, code) = tree.ask(&["refs", "k"]);
    assert_eq!(
        out,
        "a.ts:1 import { k as j } from \"./m\";\n\
         a.ts:2 export { k };\n\
         a.ts:3 k();\n\
         a.ts:4 let t: k;\n\
         a.ts:5 o.k;\n\
         a.ts:6 const s = { k };\n\
         a.ts:7 const u = { k: 1 };\n\
         a.ts:8 interface I { k: string }\n\
         a.ts:9 class D { k = 1 }\n\
         a.ts:13 const mix = `${k}`;\n\
         b.tsx:1 const a = <k />;\n\
         b.tsx:2 const b = <div k=\"1\" />;\n\
         c.js:1 k();\n"
    );
    assert_eq!(code, 0);

    let (out, code) = tree.ask(&["refs", "j"]);
    assert_eq!(out, "a.ts:1 import { k as j } from \"./m\";\n");
    assert_eq!(code, 0);
}

/// The files of AC-13.
fn jest_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("src/a.ts", "export const a = 1;\n"),
        ("src/a.test.ts", "import { a } from \"./a\";\n"),
        ("__tests__/b.ts", "import { b } from \"../src/b\";\n"),
        ("src/b.ts", "import { a } from \"./a\";\nexport const b = a;\n"),
        ("src/c.spec.tsx", "export const c = 1;\n"),
        ("src/d.ts", "import { a } from \"./a\";\n"),
    ]
}

#[test]
fn tests_of_file() {
    let tree = Tree::new(&jest_files());
    let (out, code) = tree.ask(&["tests", "src/a.ts"]);
    assert_eq!(out, "test __tests__/b.ts\ntest src/a.test.ts\n");
    assert_eq!(code, 0);

    let (out, code) = tree.ask(&["tests", "src/a.ts", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        serde_json::json!([
            {"kind": "test", "path": "__tests__/b.ts", "line": null},
            {"kind": "test", "path": "src/a.test.ts", "line": null},
        ])
    );
    assert_eq!(code, 0);

    // The default testMatch of jest: `x.spec.js`, a file under `__tests__`, `test.ts` count; `a.test.mts`
    // and the plain `d.ts` do not.
    let mut files = jest_files();
    files.extend([
        ("src/x.spec.js", "import \"./a\";\n"),
        ("__tests__/deep/y.tsx", "import \"../../src/a\";\n"),
        ("src/test.ts", "import \"./a\";\n"),
        ("src/a.test.mts", "import \"./a\";\n"),
    ]);
    let tree = Tree::new(&files);
    let (out, code) = tree.ask(&["tests", "src/a.ts"]);
    assert_eq!(
        out,
        "test __tests__/b.ts\n\
         test __tests__/deep/y.tsx\n\
         test src/a.test.ts\n\
         test src/test.ts\n\
         test src/x.spec.js\n"
    );
    assert_eq!(code, 0);

    // A test file has no line of itself, and no test file imports it.
    let (out, code) = tree.ask(&["tests", "src/a.test.ts"]);
    assert_eq!((out.as_str(), code), ("", 1));
    // `src/b.ts` is reached by `__tests__/b.ts` only.
    let (out, code) = tree.ask(&["tests", "src/b.ts"]);
    assert_eq!((out.as_str(), code), ("test __tests__/b.ts\n", 0));
    // A file nothing imports has no test.
    let (out, code) = tree.ask(&["tests", "src/d.ts"]);
    assert_eq!((out.as_str(), code), ("", 1));
}

#[test]
fn impact_of_files() {
    let tree = Tree::new(&jest_files());
    let (out, code) = tree.ask(&["impact", "src/a.ts"]);
    assert_eq!(
        out,
        "dependent src/b.ts\n\
         dependent src/d.ts\n\
         test __tests__/b.ts\n\
         test src/a.test.ts\n"
    );
    assert_eq!(code, 0);

    let (out, code) = tree.ask(&["impact", "src/a.ts", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        serde_json::json!([
            {"kind": "dependent", "path": "src/b.ts", "line": null},
            {"kind": "dependent", "path": "src/d.ts", "line": null},
            {"kind": "test", "path": "__tests__/b.ts", "line": null},
            {"kind": "test", "path": "src/a.test.ts", "line": null},
        ])
    );
    assert_eq!(code, 0);

    let out = stapel(tree.repo.path())
        .args(["q", "impact", "src/c.spec.tsx"])
        .env("HOME", &tree.home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        stderr.trim().lines().last().unwrap(),
        "stapel: nothing depends on src/c.spec.tsx"
    );

    // A set of two files: the files of the set are no dependents of each other.
    let (out, code) = tree.ask(&["impact", "src/a.ts", "src/d.ts"]);
    assert_eq!(
        out,
        "dependent src/b.ts\ntest __tests__/b.ts\ntest src/a.test.ts\n"
    );
    assert_eq!(code, 0);

    // A cycle: each file reaches the others.
    let tree = Tree::new(&[
        ("src/p.ts", "import \"./q\";\n"),
        ("src/q.ts", "import \"./r\";\n"),
        ("src/r.ts", "import \"./p\";\n"),
    ]);
    let (out, code) = tree.ask(&["impact", "src/p.ts"]);
    assert_eq!(out, "dependent src/q.ts\ndependent src/r.ts\n");
    assert_eq!(code, 0);
}

#[test]
fn not_indexed() {
    let tree = Tree::new(&jest_files());
    for (command, path, line) in [
        (
            "tests",
            "src/gone.ts",
            "stapel: not an indexed TypeScript or JavaScript file: src/gone.ts",
        ),
        (
            "tests",
            "lib/gone.js",
            "stapel: not an indexed TypeScript or JavaScript file: lib/gone.js",
        ),
        (
            "impact",
            "src/gone.ts",
            "stapel: not an indexed TypeScript or JavaScript file: src/gone.ts",
        ),
        (
            "impact",
            "lib/gone.js",
            "stapel: not an indexed TypeScript or JavaScript file: lib/gone.js",
        ),
        (
            "tests",
            "src/gone.rs",
            "stapel: not an indexed Rust file: src/gone.rs",
        ),
        (
            "impact",
            "src/gone.rs",
            "stapel: not an indexed Rust file: src/gone.rs",
        ),
    ] {
        let out = stapel(tree.repo.path())
            .args(["q", command, path])
            .env("HOME", &tree.home)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "q {command} {path}");
        assert_eq!(String::from_utf8(out.stdout).unwrap(), "", "q {command} {path}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert_eq!(
            stderr.trim().lines().last().unwrap(),
            line,
            "q {command} {path}"
        );
    }
}

#[test]
fn mixed_tree() {
    // The Rust fixture of STP-49 `impact_text` plus TypeScript files. `web/app.ts` imports `../src/lib`,
    // which names no TypeScript file, so it makes no edge to `src/lib.rs`.
    let tree = Tree::new(&[
        (
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n"),
        ("src/a.rs", "pub fn f() {}\n"),
        ("src/b.rs", "use crate::a;\n#[cfg(test)]\nmod t;\n"),
        ("src/b/t.rs", "use crate::a;\n"),
        ("src/c.rs", "use crate::a;\n#[cfg(test)]\nmod tests {}\n"),
        ("tests/t.rs", "use demo::a::f;\n"),
        ("tests/u.rs", "mod common;\n"),
        ("tests/common/mod.rs", "use demo::a;\n"),
        (
            "web/app.ts",
            "import { u } from \"./util\";\nimport \"../src/lib\";\n",
        ),
        ("web/util.ts", "export const u = 1;\n"),
        ("web/app.test.ts", "import \"./app\";\n"),
    ]);
    let rust = "dependent src/b.rs\n\
                dependent src/c.rs\n\
                dependent tests/common/mod.rs\n\
                unit src/b/t.rs\n\
                unit src/c.rs:3\n\
                test tests/t.rs\n\
                test tests/u.rs\n";
    let typescript = "dependent web/app.ts\ntest web/app.test.ts\n";

    // The Rust files print the lines of the Rust fixture alone.
    let (out, code) = tree.ask(&["impact", "src/a.rs"]);
    assert_eq!((out.as_str(), code), (rust, 0));
    let (out, code) = tree.ask(&["tests", "src/a.rs"]);
    assert_eq!((out.as_str(), code), ("test tests/t.rs\n", 0));
    // The TypeScript file that names `../src/lib` has no edge to the Rust root.
    let (out, code) = tree.ask(&["impact", "src/lib.rs"]);
    assert_eq!((out.as_str(), code), ("", 1));

    // The TypeScript files print the lines of the TypeScript files alone.
    let (out, code) = tree.ask(&["impact", "web/util.ts"]);
    assert_eq!((out.as_str(), code), (typescript, 0));

    // A mixed set prints the union of both answers.
    let (out, code) = tree.ask(&["impact", "src/a.rs", "web/util.ts"]);
    assert_eq!(
        out,
        "dependent src/b.rs\n\
         dependent src/c.rs\n\
         dependent tests/common/mod.rs\n\
         dependent web/app.ts\n\
         unit src/b/t.rs\n\
         unit src/c.rs:3\n\
         test tests/t.rs\n\
         test tests/u.rs\n\
         test web/app.test.ts\n"
    );
    assert_eq!(code, 0);
}

#[test]
fn nested_definitions() {
    // The same forms at the top level give a definition; inside a function, a block or a namespace body
    // they give none; a method gives one only in a class body.
    let ts = "function top() {\n\
  function fIn() {}\n\
  class CIn { mIn() {} }\n\
  interface IIn {}\n\
  type TIn = number;\n\
  enum EIn { A }\n\
  namespace NIn {}\n\
}\n\
{\n\
  function fBlock() {}\n\
  class CBlock {}\n\
  interface IBlock {}\n\
  type TBlock = number;\n\
  enum EBlock { A }\n\
  namespace NBlock {}\n\
}\n\
namespace Outer {\n\
  function fNs() {}\n\
  class CNs { mNs() {} }\n\
  export class CNsExp { mNsExp() {} }\n\
  interface INs {}\n\
  type TNs = number;\n\
  enum ENs { A }\n\
  namespace NNs {}\n\
  export function fNsExp() {}\n\
}\n\
const obj = { mObj() {}, get gObj() { return 1; } };\n\
export function fExp() {}\n\
export class CExp {}\n\
export namespace NExp {}\n\
declare namespace NDecl {}\n\
export default function fDef() {}\n";
    let tree = Tree::new(&[("nest.ts", ts)]);
    let cases: &[(&str, &str)] = &[
        ("top", "nest.ts:1 function top\n"),
        ("Outer", "nest.ts:17 namespace Outer\n"),
        ("obj", "nest.ts:27 variable obj\n"),
        ("fExp", "nest.ts:28 function fExp\n"),
        ("CExp", "nest.ts:29 class CExp\n"),
        ("NExp", "nest.ts:30 namespace NExp\n"),
        ("NDecl", "nest.ts:31 namespace NDecl\n"),
        ("fDef", "nest.ts:32 function fDef\n"),
    ];
    for (name, expected) in cases {
        let (out, code) = tree.ask(&["symbol", name]);
        assert_eq!(&out, expected, "q symbol {name}");
        assert_eq!(code, 0, "q symbol {name}");
    }
    for name in [
        "fIn", "CIn", "IIn", "TIn", "EIn", "NIn", "fBlock", "CBlock", "IBlock", "TBlock",
        "EBlock", "NBlock", "fNs", "CNs", "INs", "TNs", "ENs", "NNs", "fNsExp", "mObj", "gObj",
        "mIn", "mNs", "mNsExp", "CNsExp",
    ] {
        let (out, code) = tree.ask(&["symbol", name]);
        assert_eq!((out.as_str(), code), ("", 1), "q symbol {name}");
    }
}

#[test]
fn class_signatures() {
    // A method signature in a class body (an overload, a `declare class`) gives a `method`; a top-level
    // `declare const`, `let` or `var`, also after `export`, gives a `variable`.
    let ts = "class Over {\n\
  m(a: string): void;\n\
  m(a: number): void;\n\
  m(a: any) {}\n\
}\n\
declare class Amb {\n\
  sig(): void;\n\
}\n\
export declare class AmbExp {\n\
  sigExp(): void;\n\
}\n\
declare const dc: number;\n\
declare let dl: number;\n\
declare var dv: number;\n\
export declare const edc: number;\n\
export declare let edl: number;\n\
export declare var edv: number;\n";
    let tree = Tree::new(&[("sig.ts", ts)]);
    let cases: &[(&str, &str)] = &[
        ("m", "sig.ts:2 method m\nsig.ts:3 method m\nsig.ts:4 method m\n"),
        ("sig", "sig.ts:7 method sig\n"),
        ("sigExp", "sig.ts:10 method sigExp\n"),
        ("dc", "sig.ts:12 variable dc\n"),
        ("dl", "sig.ts:13 variable dl\n"),
        ("dv", "sig.ts:14 variable dv\n"),
        ("edc", "sig.ts:15 variable edc\n"),
        ("edl", "sig.ts:16 variable edl\n"),
        ("edv", "sig.ts:17 variable edv\n"),
    ];
    for (name, expected) in cases {
        let (out, code) = tree.ask(&["symbol", name]);
        assert_eq!(&out, expected, "q symbol {name}");
        assert_eq!(code, 0, "q symbol {name}");
    }
}
