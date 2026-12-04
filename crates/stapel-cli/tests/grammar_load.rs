//! STP-44: the Rust grammar library parses a sample file, and the adapter table is data. The library
//! comes from the dev-dependency `stapel-grammar-rust`, which cargo builds next to the test binaries;
//! no test runs a nested cargo build.

use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/grammar")
        .join(name)
}

/// The library file that cargo leaves in the `deps` folder next to the test executable.
fn built_library() -> PathBuf {
    let deps = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let path = deps.join(format!("libstapel_grammar_rust.{ext}"));
    assert!(path.is_file(), "no library at {}", path.display());
    path
}

#[test]
fn sample_symbols() {
    let source = std::fs::read(data("sample.rs")).unwrap();
    let expected = std::fs::read_to_string(data("sample.expected")).unwrap();
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, &source).expect("the sample parses");
    assert!(!parsed.has_errors, "the sample has no syntax errors");
    let found: String = parsed
        .definitions
        .iter()
        .map(|d| format!("{} {} {}\n", d.line, d.kind, d.name))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn sample_refs() {
    let source = std::fs::read(data("sample.rs")).unwrap();
    let expected = std::fs::read_to_string(data("sample.refs.expected")).unwrap();
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, &source).expect("the sample parses");
    let found: String = parsed
        .references
        .iter()
        .map(|(line, name)| format!("{line} {name}\n"))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn sample_paths() {
    let source = std::fs::read(data("paths.rs")).unwrap();
    let expected = std::fs::read_to_string(data("paths.expected")).unwrap();
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, &source).expect("the sample parses");
    assert!(!parsed.has_errors, "the sample has no syntax errors");
    let found: String = parsed
        .modules
        .iter()
        .map(|m| {
            let chain = if m.chain.is_empty() {
                "-".to_string()
            } else {
                m.chain.join("::")
            };
            format!("{} {} {} {}\n", m.line, m.kind, chain, m.path)
        })
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn macro_paths() {
    let source = "\
fn f() {
    assert_eq!(crate::a::f(), 1);
    say!(\"{}\", out::line);
    let _ = vec![x::y(z::w)];
    m! { self::a::b }
    m![super::c::d];
    f!(x);
    m!($crate::a::f);
    m!($m::f);
    m!(::std::mem::drop);
    m!();
}
#[serde(with = a::b)]
struct S;
macro_rules! mac {
    () => { a::b::c(); $crate::a::f(); };
}
";
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, source.as_bytes()).expect("the source parses");
    let found: Vec<(usize, &str)> = parsed
        .modules
        .iter()
        .filter(|m| m.kind == "path")
        .map(|m| (m.line, m.path.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (2, "crate::a::f"),
            (3, "out::line"),
            (4, "x::y"),
            (4, "z::w"),
            (5, "self::a::b"),
            (6, "super::c::d"),
        ]
    );
}

#[test]
fn use_trees() {
    let source = "\
use crate::{a::{b, c as d}, e::*, f::{self}};
use a as b;
use crate::{self as c};
use p::{q::{r::{s, t}, u}, v};
";
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, source.as_bytes()).expect("the source parses");
    assert!(!parsed.has_errors, "the source has no syntax errors");
    let found: Vec<(usize, &str)> = parsed
        .modules
        .iter()
        .filter(|m| m.kind == "use")
        .map(|m| (m.line, m.path.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (1, "crate::a::b"),
            (1, "crate::a::c"),
            (1, "crate::e"),
            (1, "crate::f"),
            (2, "a"),
            (3, "crate"),
            (4, "p::q::r::s"),
            (4, "p::q::r::t"),
            (4, "p::q::u"),
            (4, "p::v"),
        ]
    );
}

#[test]
fn reference_kinds() {
    let source = "\
fn a() { NAME(); }
fn b() { a::NAME; }
fn c(x: NAME) {}
fn d() { x.NAME; }
fn e() { S { NAME }; }
use a::NAME;
fn f() { say!(\"{}\", NAME); }
// NAME
/* NAME */
/// NAME
fn g() { \"NAME\"; }
fn h() { r\"NAME\"; }
";
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, source.as_bytes()).expect("the source parses");
    assert!(!parsed.has_errors, "the source has no syntax errors");
    let mut lines: Vec<usize> = parsed
        .references
        .iter()
        .filter(|(_, name)| name == "NAME")
        .map(|(line, _)| *line)
        .collect();
    lines.dedup();
    assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn all_kinds() {
    let source = std::fs::read(data("kinds.rs")).unwrap();
    let expected = std::fs::read_to_string(data("kinds.expected")).unwrap();
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, &source).expect("the sample parses");
    assert!(!parsed.has_errors, "the sample has no syntax errors");
    let found: String = parsed
        .definitions
        .iter()
        .map(|d| format!("{} {} {}\n", d.line, d.kind, d.name))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn query_refusal_reason() {
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    assert!(stapel_index::Grammar::new(adapter, &library).is_ok());
    let reason = match stapel_index::Grammar::with_query(&library, "(no_such_node_kind) @name") {
        Ok(_) => panic!("a query naming a node the grammar has not must be refused"),
        Err(reason) => reason,
    };
    assert!(
        reason.starts_with("query does not compile: "),
        "reason: {reason}"
    );
}

#[test]
fn cfg_test_modules() {
    let source = "\
#[cfg(test)] mod t1;
#[cfg(test)] mod t2 { }
#[cfg(test)]
/// doc
mod t3;
#[cfg(test)]
/** doc */
mod t4;
#[cfg(test)]
// note
mod t5;
#[cfg(test)]
#[allow(x)]
mod t6 { }
mod outer {
    #[cfg(test)]
    // note
    mod t7;
    #[cfg(test)] mod t8 { }
    mod plain;
}
#[cfg(test)] fn f() {}
mod m;
#[cfg(test)] use x;
mod n;
#[cfg(not(test))] mod o;
#[cfg(all(test, unix))] mod p;
#[test] fn g() {}
mod q;
mod r;
";
    let adapter = &stapel_index::adapters()[0];
    let library = stapel_index::Library::open(&built_library()).expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    let parsed = stapel_index::extract(&grammar, source.as_bytes()).expect("the source parses");
    assert!(!parsed.has_errors, "the source has no syntax errors");
    let found: Vec<(&str, bool)> = parsed
        .modules
        .iter()
        .filter(|m| m.kind == "mod" || m.kind == "inline")
        .map(|m| (m.path.as_str(), m.test))
        .collect();
    assert_eq!(
        found,
        [
            ("t1", true),
            ("t2", true),
            ("t3", true),
            ("t4", true),
            ("t5", true),
            ("t6", true),
            ("outer", false),
            ("t7", true),
            ("t8", true),
            ("plain", false),
            ("m", false),
            ("n", false),
            ("o", false),
            ("p", false),
            ("q", false),
            ("r", false),
        ]
    );
}

#[test]
fn adapter_table_is_data() {
    let table = stapel_index::adapters();
    assert_eq!(table.len(), 3);
    let queries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../stapel-index/queries");
    let adapter = &table[0];
    assert_eq!(adapter.language, "rust");
    assert_eq!(adapter.extensions, ["rs"]);
    assert_eq!(adapter.library, "rust");
    assert_eq!(adapter.symbol, "stapel_grammar_language");
    assert_eq!(
        adapter.query,
        std::fs::read_to_string(queries.join("rust.scm")).unwrap()
    );

    let typescript = std::fs::read_to_string(queries.join("typescript.scm")).unwrap();
    let rows: [(&str, &[&str], &str); 2] = [
        ("typescript", &["ts", "mts", "cts"], "stapel_grammar_typescript"),
        ("tsx", &["tsx", "js", "jsx", "mjs", "cjs"], "stapel_grammar_tsx"),
    ];
    // The library cargo builds next to the test executable, for the dev-dependency.
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let library = deps.join(format!("libstapel_grammar_typescript.{ext}"));
    assert!(library.is_file(), "no library at {}", library.display());
    for (adapter, (language, extensions, symbol)) in table[1..].iter().zip(rows) {
        assert_eq!(adapter.language, language);
        assert_eq!(adapter.extensions, extensions);
        assert_eq!(adapter.library, "typescript");
        assert_eq!(adapter.symbol, symbol);
        assert_eq!(adapter.query, typescript);
        let opened = stapel_index::Library::open_symbol(&library, adapter.symbol)
            .expect("the library loads");
        stapel_index::Grammar::new(adapter, &opened)
            .unwrap_or_else(|e| panic!("the query compiles against {language}: {e}"));
    }
}

#[test]
fn adapter_names_its_resolver() {
    let table = stapel_index::adapters();
    let rows = [
        ("rust", "rust"),
        ("typescript", "typescript"),
        ("tsx", "typescript"),
    ];
    assert_eq!(table.len(), rows.len());
    for (adapter, (language, resolver)) in table.iter().zip(rows) {
        assert_eq!(adapter.language, language);
        assert_eq!(adapter.resolver, resolver);
        assert!(stapel_index::resolver_known(adapter.resolver));
    }
    assert!(!stapel_index::resolver_known("no-such-resolver"));
    assert_eq!(
        stapel_index::resolver_config_names("typescript"),
        ["tsconfig.json"]
    );
    assert!(stapel_index::resolver_config_names("rust").is_empty());
    assert!(stapel_index::resolver_owns("typescript", "a/b.tsx"));
    assert!(!stapel_index::resolver_owns("typescript", "a/b.rs"));
    assert!(stapel_index::resolver_is_test_file("typescript", "a/b.test.ts"));
    assert!(!stapel_index::resolver_is_test_file("typescript", "a/b.ts"));
}

#[test]
fn index_names_no_language() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/index.rs");
    let text = std::fs::read_to_string(&path).unwrap();
    for (number, line) in text.lines().enumerate() {
        for (at, _) in line.match_indices("ts::") {
            let whole = line[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
            assert!(
                !whole,
                "index.rs line {} names a language item: {line}",
                number + 1
            );
        }
        assert!(
            !line.contains("stapel_index::ts"),
            "index.rs line {} names a language path: {line}",
            number + 1
        );
        assert!(
            !line.contains("rust_tests as"),
            "index.rs line {} renames rust_tests: {line}",
            number + 1
        );
    }
}

#[test]
fn binary_links_no_grammar() {
    fn walk(manifest: &Path, seen: &mut Vec<PathBuf>, names: &mut Vec<String>) {
        let manifest = manifest.canonicalize().unwrap();
        if seen.contains(&manifest) {
            return;
        }
        seen.push(manifest.clone());
        let text = std::fs::read_to_string(&manifest).unwrap();
        let doc: toml::Table = text.parse().unwrap();
        for section in ["dependencies", "build-dependencies"] {
            let Some(deps) = doc.get(section).and_then(|d| d.as_table()) else {
                continue;
            };
            for (name, spec) in deps {
                names.push(name.clone());
                if let Some(path) = spec.get("path").and_then(|p| p.as_str()) {
                    walk(
                        &manifest.parent().unwrap().join(path).join("Cargo.toml"),
                        seen,
                        names,
                    );
                }
            }
        }
    }
    let mut seen = Vec::new();
    let mut names = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        &mut seen,
        &mut names,
    );
    assert!(names.iter().any(|n| n == "tree-sitter"), "{names:?}");
    // `tree-sitter-language` is the shared ABI type crate, not a grammar.
    let grammars: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with("tree-sitter-") && *n != "tree-sitter-language")
        .collect();
    assert!(grammars.is_empty(), "grammar crates linked: {grammars:?}");
}

/// Parses `source` as the language at `index` of the adapter table (1 `typescript`, 2 `tsx`).
fn parse_typescript(index: usize, source: &[u8]) -> stapel_index::Extract {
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
    let path = deps.join(format!("libstapel_grammar_typescript.{ext}"));
    assert!(path.is_file(), "no library at {}", path.display());
    let adapter = &stapel_index::adapters()[index];
    let library = stapel_index::Library::open_symbol(&path, adapter.symbol)
        .expect("the library loads");
    let grammar = stapel_index::Grammar::new(adapter, &library).expect("the grammar loads");
    stapel_index::extract(&grammar, source).expect("the source parses")
}

fn check_sample(index: usize, name: &str) {
    let source = std::fs::read(data(name)).unwrap();
    let parsed = parse_typescript(index, &source);
    assert!(!parsed.has_errors, "the sample has no syntax errors");
    let definitions: String = parsed
        .definitions
        .iter()
        .map(|d| format!("{} {} {}\n", d.line, d.kind, d.name))
        .collect();
    let references: String = parsed
        .references
        .iter()
        .map(|(line, name)| format!("{line} {name}\n"))
        .collect();
    let imports: String = parsed
        .import_strings
        .iter()
        .map(|(line, text)| format!("{line} {text}\n"))
        .collect();
    let expected = |suffix: &str| std::fs::read_to_string(data(&format!("{name}.{suffix}"))).unwrap();
    assert_eq!(definitions, expected("expected"));
    assert_eq!(references, expected("refs.expected"));
    assert_eq!(imports, expected("imports.expected"));
}

#[test]
fn typescript_imports() {
    let source = "\
import a from \"./a\";
import \"./b\";
export * from \"./c\";
import d = require(\"./d\");
const e = require(\"./e\");
const f = import(\"./f\");
export * as h from \"./h\";
import type T = require(\"./t\");
export { a2 } from \"./i\";
import type { U } from \"./u\";
const n = require(name);
const m = import(`./m${x}`);
const o = x.require(\"./g\");
const p = require(\"./es\\n\");
import q from \"\";
";
    let parsed = parse_typescript(1, source.as_bytes());
    assert!(!parsed.has_errors, "the source has no syntax errors");
    let found: Vec<(usize, &str)> = parsed
        .import_strings
        .iter()
        .map(|(line, text)| (*line, text.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (1, "./a"),
            (2, "./b"),
            (3, "./c"),
            (4, "./d"),
            (5, "./e"),
            (6, "./f"),
            (7, "./h"),
            (8, "./t"),
            (9, "./i"),
            (10, "./u"),
        ]
    );
    // The same forms parse the same in the language that holds `.js` and `.tsx`.
    let again = parse_typescript(2, source.as_bytes());
    assert_eq!(again.import_strings, parsed.import_strings);
}

#[test]
fn typescript_sample() {
    check_sample(1, "sample.ts");
}

#[test]
fn tsx_sample() {
    check_sample(2, "sample.tsx");
}
