//! Code index: language adapters, blast radius of a change.

pub mod graph;
pub mod scip;
pub mod ts;
pub mod ts_tests;

use std::path::Path;
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};

/// One language: the file extensions it owns, the library that parses it and its built-in query.
pub struct Adapter {
    pub language: &'static str,
    pub extensions: &'static [&'static str],
    pub library: &'static str,
    /// The function of the library that gives this language.
    pub symbol: &'static str,
    pub query: &'static str,
    /// The import resolver of this language: `rust` or `typescript`.
    pub resolver: &'static str,
}

/// The import edges the resolver named by an adapter finds, for the files it owns. The `rust` resolver
/// gives none here: its edges come from the `mod` items and the manifests (`graph::edges`).
pub fn resolve_imports(
    resolver: &str,
    files: &std::collections::BTreeSet<&str>,
    strings: &std::collections::BTreeMap<String, Vec<String>>,
    tsconfigs: &std::collections::BTreeMap<String, Option<String>>,
) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    match resolver {
        "typescript" => ts::import_edges(files, strings, tsconfigs),
        _ => std::collections::BTreeMap::new(),
    }
}

/// Whether `name` is a resolver this crate knows.
pub fn resolver_known(name: &str) -> bool {
    matches!(name, "rust" | "typescript")
}

/// The file names (not paths) of the config files the resolver reads; none for an unknown resolver.
pub fn resolver_config_names(resolver: &str) -> &'static [&'static str] {
    match resolver {
        "typescript" => &["tsconfig.json"],
        _ => &[],
    }
}

/// The largest size in bytes of a config file the resolver reads.
pub fn resolver_config_limit(resolver: &str) -> u64 {
    match resolver {
        "typescript" => ts::MAX_TSCONFIG,
        _ => 0,
    }
}

/// Whether `path` is a source file of the resolver's language.
pub fn resolver_owns(resolver: &str, path: &str) -> bool {
    match resolver {
        "rust" => path.ends_with(".rs"),
        "typescript" => ts::is_ts_path(path),
        _ => false,
    }
}

/// Whether `path` is a test file of the resolver's language by file name alone; `rust` has none here.
pub fn resolver_is_test_file(resolver: &str, path: &str) -> bool {
    match resolver {
        "typescript" => ts::is_test_file(path),
        _ => false,
    }
}

/// The name of the resolver's language family in a message.
pub fn resolver_label(resolver: &str) -> &'static str {
    match resolver {
        "typescript" => "TypeScript or JavaScript",
        _ => "Rust",
    }
}

static ADAPTERS: [Adapter; 3] = [
    Adapter {
        language: "rust",
        extensions: &["rs"],
        library: "rust",
        symbol: "stapel_grammar_language",
        query: include_str!("../queries/rust.scm"),
        resolver: "rust",
    },
    Adapter {
        language: "typescript",
        extensions: &["ts", "mts", "cts"],
        library: "typescript",
        symbol: "stapel_grammar_typescript",
        query: include_str!("../queries/typescript.scm"),
        resolver: "typescript",
    },
    Adapter {
        language: "tsx",
        extensions: &["tsx", "js", "jsx", "mjs", "cjs"],
        library: "typescript",
        symbol: "stapel_grammar_tsx",
        query: include_str!("../queries/typescript.scm"),
        resolver: "typescript",
    },
];

/// The number of the extraction: raised when what is stored for a file changes, so that an old index
/// is parsed again.
pub const EXTRACTOR: u32 = 13;

/// The mention token for the binary named by the package of the file that holds the text:
/// `env!("CARGO_PKG_NAME")` as the argument of `cargo_bin`, and `cargo_bin_cmd!()`. A binary name
/// cannot hold `$`, so it does not clash with a real name.
pub const PACKAGE_TOKEN: &str = "$package";

/// The mention tokens of a file's bytes: the longest run of letters, digits, `_` and `-` after each
/// `CARGO_BIN_EXE_`, and the string between the quotes after each `cargo_bin(` and `cargo_bin!(`
/// followed by white space or none and `"`. In source order, with repeats removed.
pub fn mention_tokens(source: &[u8]) -> Vec<String> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let find_all = |needle: &[u8]| -> Vec<usize> {
        let mut at = Vec::new();
        if source.len() >= needle.len() {
            for i in 0..=source.len() - needle.len() {
                if &source[i..i + needle.len()] == needle {
                    at.push(i + needle.len());
                }
            }
        }
        at
    };
    for start in find_all(b"CARGO_BIN_EXE_") {
        let run: Vec<u8> = source[start..]
            .iter()
            .copied()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
            .collect();
        if !run.is_empty() {
            found.push((start, String::from_utf8_lossy(&run).into_owned()));
        }
    }
    let skip_space = |mut i: usize| -> usize {
        while i < source.len() && matches!(source[i], b' ' | b'\t' | b'\n' | b'\r') {
            i += 1;
        }
        i
    };
    for needle in [
        &b"cargo_bin("[..],
        &b"cargo_bin!("[..],
        &b"cargo_bin_cmd!("[..],
    ] {
        for start in find_all(needle) {
            let i = skip_space(start);
            if needle == b"cargo_bin_cmd!(" && source.get(i) == Some(&b')') {
                found.push((start, PACKAGE_TOKEN.to_string()));
                continue;
            }
            if source[i..].starts_with(b"env!(") {
                let j = skip_space(i + b"env!(".len());
                let name = b"\"CARGO_PKG_NAME\"";
                if source[j..].starts_with(name) {
                    let k = skip_space(j + name.len());
                    if source.get(k) == Some(&b')') {
                        found.push((start, PACKAGE_TOKEN.to_string()));
                    }
                }
                continue;
            }
            if source.get(i) != Some(&b'"') {
                continue;
            }
            let rest = &source[i + 1..];
            if let Some(end) = rest.iter().position(|b| *b == b'"') {
                found.push((start, String::from_utf8_lossy(&rest[..end]).into_owned()));
            }
        }
    }
    found.sort_by_key(|(at, _)| *at);
    let mut out: Vec<String> = Vec::new();
    for (_, token) in found {
        if !out.contains(&token) {
            out.push(token);
        }
    }
    out
}

/// The adapter table: a language is one entry here.
pub fn adapters() -> &'static [Adapter] {
    &ADAPTERS
}

/// A grammar library loaded from a file; it keeps the file mapped while the language is in use.
pub struct Library {
    language: Language,
    _handle: std::sync::Arc<libloading::Library>,
}

impl Library {
    /// Loads the library file and takes the language of its `stapel_grammar_language` function.
    pub fn open(path: &Path) -> Result<Library, String> {
        Library::open_symbol(path, "stapel_grammar_language")
    }

    /// The same with the language of the function `symbol`, for a library that holds several.
    pub fn open_symbol(path: &Path, symbol: &str) -> Result<Library, String> {
        // SAFETY: loading a library runs its initialisers; the file is one that `stapel grammar build`
        // made.
        let handle = unsafe { libloading::Library::new(path) }
            .map_err(|e| format!("cannot load: {e}"))?;
        let name = format!("{symbol}\0");
        // SAFETY: the symbol has the signature of the function the grammar crate exports.
        let make: libloading::Symbol<unsafe extern "C" fn() -> *const ()> =
            unsafe { handle.get(name.as_bytes()) }
                .map_err(|_| format!("no symbol {symbol}"))?;
        let function: unsafe extern "C" fn() -> *const () = *make;
        // SAFETY: the function returns the pointer of a `TSLanguage` that lives as long as the library.
        let language = Language::from(unsafe { tree_sitter_language::LanguageFn::from_raw(function) });
        Ok(Library {
            language,
            _handle: std::sync::Arc::new(handle),
        })
    }
}

/// A definition found in a file: the line (from 1) of its name, its kind and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    pub line: usize,
    pub kind: String,
    pub name: String,
}

/// A module item found in a file, in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleItem {
    pub line: usize,
    /// `mod` for `mod name;`, `inline` for `mod name { }`, `use` for the leaf of a `use` declaration and
    /// `path` for a path of two or more segments in code outside a macro's token tree.
    pub kind: &'static str,
    /// The names of the inline modules that enclose the item.
    pub chain: Vec<String>,
    /// The module name for `mod` and `inline`, else the path with `::` between segments.
    pub path: String,
    /// For `mod` and `inline`: the item carries `#[cfg(test)]`; else false.
    pub test: bool,
    /// For a `mod x;` outside an inline module: the literal of `#[path = "..."]`, else none.
    pub file: Option<String>,
}

/// What one parse found.
pub struct Extract {
    pub modules: Vec<ModuleItem>,
    pub definitions: Vec<Definition>,
    /// The references as `(line, name)`, in source order; a definition's own name is none.
    pub references: Vec<(usize, String)>,
    /// The module strings of imports as `(line, string)`, in source order: only plain literals.
    pub import_strings: Vec<(usize, String)>,
    /// The tests of a TS file (`it` and `test` calls); none for a file of another language.
    pub ts_tests: Vec<ts_tests::TsTest>,
    /// The `// stapel:` line comments of a TS file as `(line, text)`.
    pub ts_marks: Vec<(usize, String)>,
    pub has_errors: bool,
}

/// The library's language and a query compiled against it, made once per run.
pub struct Grammar {
    language: Language,
    query: Query,
    /// Keeps the library file mapped while the language is in use.
    _handle: std::sync::Arc<libloading::Library>,
}

impl Grammar {
    /// The grammar of the adapter's built-in query.
    pub fn new(adapter: &Adapter, library: &Library) -> Result<Grammar, String> {
        Grammar::with_query(library, adapter.query)
    }

    /// A grammar with the given query text: the ABI is checked first, then the query.
    pub fn with_query(library: &Library, query: &str) -> Result<Grammar, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&library.language)
            .map_err(|_| "tree-sitter refused its ABI version".to_string())?;
        let query = Query::new(&library.language, query)
            .map_err(|e| format!("query does not compile: {e}"))?;
        Ok(Grammar {
            language: library.language.clone(),
            query,
            _handle: library._handle.clone(),
        })
    }
}

/// Parses `source` with the grammar and runs its query over the tree.
pub fn extract(grammar: &Grammar, source: &[u8]) -> Result<Extract, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&grammar.language)
        .map_err(|_| "tree-sitter refused its ABI version".to_string())?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| "the parse gave no tree".to_string())?;
    let query = &grammar.query;
    let names = query.capture_names();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, tree.root_node(), source);
    let mut definitions: Vec<Definition> = Vec::new();
    let mut seen = std::collections::HashMap::<usize, usize>::new();
    let mut candidates: Vec<tree_sitter::Node> = Vec::new();
    let mut imports: Vec<tree_sitter::Node> = Vec::new();
    while let Some(m) = matches.next() {
        let mut name = None;
        let mut kind = None;
        for capture in m.captures {
            let label = names[capture.index as usize];
            if label.starts_with('_') {
                continue;
            } else if label == "ref" {
                candidates.push(capture.node);
            } else if label == "import" {
                imports.push(capture.node);
            } else if label == "name" {
                name = Some(capture.node);
            } else {
                kind = Some(label);
            }
        }
        if let (Some(name), Some(kind)) = (name, kind) {
            let at = name.start_byte();
            // A `fn` in an `impl` or `trait` body matches both the general and the method pattern;
            // the method wins.
            if let Some(&i) = seen.get(&at) {
                if kind == "method" {
                    definitions[i].kind = "method".to_string();
                }
                continue;
            }
            seen.insert(at, definitions.len());
            definitions.push(Definition {
                line: name.start_position().row + 1,
                kind: kind.to_string(),
                name: String::from_utf8_lossy(&source[name.byte_range()]).into_owned(),
            });
        }
    }
    definitions.sort_by(|a, b| a.line.cmp(&b.line));
    candidates.sort_by_key(|n| n.start_byte());
    let references = candidates
        .into_iter()
        .filter(|n| !seen.contains_key(&n.start_byte()))
        // The name of a lifetime or a loop label is no reference.
        .filter(|n| !matches!(n.parent().map(|p| p.kind()), Some("lifetime" | "label")))
        .map(|n| {
            (
                n.start_position().row + 1,
                String::from_utf8_lossy(&source[n.byte_range()]).into_owned(),
            )
        })
        .collect();
    let mut modules = Vec::new();
    walk_modules(tree.root_node(), source, &mut Vec::new(), &mut modules);
    imports.sort_by_key(|n| n.start_byte());
    imports.dedup_by_key(|n| n.start_byte());
    let import_strings = imports
        .into_iter()
        .map(|n| (n.start_position().row + 1, text(n, source)))
        .collect();
    let ts_tests = ts_tests::tests(tree.root_node(), source);
    let ts_marks = ts_tests::mark_comments(tree.root_node(), source);
    Ok(Extract {
        ts_marks,
        import_strings,
        ts_tests,
        modules,
        definitions,
        references,
        has_errors: tree.root_node().has_error(),
    })
}

fn text(node: tree_sitter::Node, source: &[u8]) -> String {
    String::from_utf8_lossy(&source[node.byte_range()]).into_owned()
}

/// The segments of a plain path, or none when a segment is not a plain name (a generic or a bracket).
fn segments(node: tree_sitter::Node, source: &[u8]) -> Option<Vec<String>> {
    match node.kind() {
        "identifier" | "type_identifier" | "crate" | "self" | "super" => {
            Some(vec![text(node, source)])
        }
        "scoped_identifier" | "scoped_type_identifier" => {
            let mut all = match node.child_by_field_name("path") {
                Some(path) => segments(path, source)?,
                // A leading `::` stays as an empty first segment.
                None => vec![String::new()],
            };
            all.extend(segments(node.child_by_field_name("name")?, source)?);
            Some(all)
        }
        _ => None,
    }
}

/// One path per leaf of a `use` tree, each with the prefix of the lists that hold it.
fn use_leaves(node: tree_sitter::Node, source: &[u8], prefix: &[String], out: &mut Vec<String>) {
    let with = |extra: Vec<String>| -> String {
        let mut all = prefix.to_vec();
        all.extend(extra);
        all.join("::")
    };
    match node.kind() {
        "identifier" | "crate" | "super" | "scoped_identifier" => {
            if let Some(all) = segments(node, source) {
                out.push(with(all));
            }
        }
        "self" => {
            if !prefix.is_empty() {
                out.push(prefix.join("::"));
            }
        }
        "use_as_clause" => {
            if let Some(path) = node.child_by_field_name("path") {
                use_leaves(path, source, prefix, out);
            }
        }
        "use_wildcard" => match node.named_child(0) {
            Some(path) => {
                if let Some(all) = segments(path, source) {
                    out.push(with(all));
                }
            }
            None => {
                if !prefix.is_empty() {
                    out.push(prefix.join("::"));
                }
            }
        },
        "scoped_use_list" => {
            let mut base = prefix.to_vec();
            if let Some(path) = node.child_by_field_name("path") {
                match segments(path, source) {
                    Some(all) => base.extend(all),
                    None => return,
                }
            }
            if let Some(list) = node.child_by_field_name("list") {
                use_leaves(list, source, &base, out);
            }
        }
        "use_list" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                use_leaves(child, source, prefix, out);
            }
        }
        _ => {}
    }
}

/// Whether the attributes right before a `mod` item hold exactly `#[cfg(test)]`; comments and other
/// attributes between are skipped, any other item ends the search.
fn is_test_module(node: tree_sitter::Node, source: &[u8]) -> bool {
    let mut prev = node.prev_sibling();
    while let Some(p) = prev {
        match p.kind() {
            "line_comment" | "block_comment" => {}
            "attribute_item" => {
                let compact: String = text(p, source)
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if compact == "#[cfg(test)]" {
                    return true;
                }
            }
            _ => return false,
        }
        prev = p.prev_sibling();
    }
    false
}

/// The plain string literal of a `#[path = "..."]` attribute right before a `mod` item; comments and
/// other attributes between are skipped. A raw string or an escape gives none.
fn path_literal(node: tree_sitter::Node, source: &[u8]) -> Option<String> {
    let mut prev = node.prev_sibling();
    while let Some(p) = prev {
        match p.kind() {
            "line_comment" | "block_comment" => {}
            "attribute_item" => {
                let attribute = text(p, source);
                let inner = attribute.trim().strip_prefix("#[")?.strip_suffix(']')?;
                if let Some(rest) = inner.trim().strip_prefix("path") {
                    if let Some(value) = rest.trim_start().strip_prefix('=') {
                        let value = value.trim();
                        let literal = value.strip_prefix('"')?.strip_suffix('"')?;
                        if literal.contains('"') || literal.contains('\\') {
                            return None;
                        }
                        return Some(literal.to_string());
                    }
                }
            }
            _ => return None,
        }
        prev = p.prev_sibling();
    }
    None
}

/// Collects the paths of two or more segments in the token tree of a macro invocation. A run after `$`
/// or `::` gives no path.
fn token_tree_paths(
    node: tree_sitter::Node,
    source: &[u8],
    chain: &[String],
    out: &mut Vec<ModuleItem>,
) {
    fn flush(
        run: &mut Vec<String>,
        line: usize,
        poisoned: bool,
        chain: &[String],
        out: &mut Vec<ModuleItem>,
    ) {
        if !poisoned && run.len() >= 2 {
            out.push(ModuleItem {
                line,
                kind: "path",
                chain: chain.to_vec(),
                path: run.join("::"),
                test: false,
                file: None,
            });
        }
        run.clear();
    }
    let mut run: Vec<String> = Vec::new();
    let mut line = 0;
    let mut poisoned = false;
    let mut after_sep = false;
    let mut prev = "";
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        let kind = child.kind();
        match kind {
            "identifier" | "self" | "super" | "crate" => {
                if after_sep && !run.is_empty() {
                    run.push(text(child, source));
                } else {
                    flush(&mut run, line, poisoned, chain, out);
                    poisoned = prev == "$" || after_sep;
                    line = child.start_position().row + 1;
                    run.push(text(child, source));
                }
                after_sep = false;
            }
            "::" => {
                after_sep = true;
            }
            "token_tree" => {
                flush(&mut run, line, poisoned, chain, out);
                poisoned = false;
                after_sep = false;
                token_tree_paths(child, source, chain, out);
            }
            _ => {
                flush(&mut run, line, poisoned, chain, out);
                poisoned = false;
                after_sep = false;
            }
        }
        prev = kind;
    }
    flush(&mut run, line, poisoned, chain, out);
}

/// Walks the tree for module declarations, `use` leaves and paths in code, and in the token trees of
/// macro invocations; attributes and `macro_rules!` bodies are not entered.
fn walk_modules(
    node: tree_sitter::Node,
    source: &[u8],
    chain: &mut Vec<String>,
    out: &mut Vec<ModuleItem>,
) {
    let line = node.start_position().row + 1;
    match node.kind() {
        "token_tree" | "visibility_modifier" => return,
        "macro_invocation" => {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "token_tree" {
                    token_tree_paths(child, source, chain, out);
                } else {
                    walk_modules(child, source, chain, out);
                }
            }
            return;
        }
        "use_declaration" => {
            if let Some(argument) = node.child_by_field_name("argument") {
                let mut leaves = Vec::new();
                use_leaves(argument, source, &[], &mut leaves);
                for path in leaves {
                    out.push(ModuleItem {
                        line,
                        kind: "use",
                        chain: chain.clone(),
                        path,
                        test: false,
                        file: None,
                    });
                }
            }
            return;
        }
        "mod_item" => {
            if let Some(name) = node.child_by_field_name("name") {
                let name = text(name, source);
                let body = node.child_by_field_name("body");
                out.push(ModuleItem {
                    line,
                    kind: if body.is_some() { "inline" } else { "mod" },
                    chain: chain.clone(),
                    path: name.clone(),
                    test: is_test_module(node, source),
                    file: if body.is_none() && chain.is_empty() {
                        path_literal(node, source)
                    } else {
                        None
                    },
                });
                if let Some(body) = body {
                    chain.push(name);
                    walk_modules(body, source, chain, out);
                    chain.pop();
                }
            }
            return;
        }
        "scoped_identifier" | "scoped_type_identifier" => {
            if let Some(all) = segments(node, source).filter(|all| all.len() >= 2) {
                out.push(ModuleItem {
                    line,
                    kind: "path",
                    chain: chain.clone(),
                    path: all.join("::"),
                    test: false,
                    file: None,
                });
                return;
            }
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_modules(child, source, chain, out);
    }
}
