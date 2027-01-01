//! `stapel index` (STP-44): lists the files of the working tree, parses the ones an adapter owns with
//! the grammar library of the common folder and stores the definitions in `.stapel/index/`.

use crate::fail::Fail;
use crate::grammar::{common_dir, hex, pinned_version, write_replacing};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Rebuild the code index of this working tree and print the counts.
#[derive(clap::Args)]
pub struct Args {
    /// Run the SCIP indexers of `[precise]` and store their indexes with the commit of HEAD.
    #[arg(long)]
    precise: bool,
}

/// Runs `stapel index`.
pub fn command(args: Args) -> ExitCode {
    if args.precise {
        crate::fail::finish(toplevel().and_then(|top| crate::precise::run(&top)))
    } else {
        crate::fail::finish(run())
    }
}

/// Ask the code index of this working tree.
#[derive(clap::Args)]
pub struct QueryArgs {
    #[command(subcommand)]
    action: QueryAction,
}

#[derive(clap::Subcommand)]
enum QueryAction {
    /// Print `path:line kind name` for each definition named exactly NAME.
    Symbol {
        /// The name; after `--` it may start with a dash.
        name: String,
        /// Print one JSON array of {path, line, kind, name} instead of lines.
        #[arg(long)]
        json: bool,
    },
    /// Print `path:line text` for each source line that holds a reference named exactly NAME.
    Refs {
        /// The name; after `--` it may start with a dash.
        name: String,
        /// Print one JSON array of {path, line, text} instead of lines.
        #[arg(long)]
        json: bool,
    },
    /// Print the tests of the Rust file PATH in path and line order: `unit <path>:<line>` or `unit <path>`,
    /// `test <path>` and `system <path>`.
    Tests {
        /// A Rust file, relative to the current folder.
        path: String,
        /// Print one JSON array of {kind, path, line} instead of lines.
        #[arg(long)]
        json: bool,
    },
    /// Print `dependent <path>` for each Rust file that depends on the Rust files PATH, then their tests
    /// in path and line order: `unit <path>:<line>` or `unit <path>`, `test <path>` and `system <path>`.
    Impact {
        /// Rust files, relative to the current folder.
        #[arg(required = true)]
        paths: Vec<String>,
        /// Print one JSON array of {kind, path, line} instead of lines.
        #[arg(long)]
        json: bool,
        /// Give the dependents through the symbols of the stored precise index.
        #[arg(long)]
        precise: bool,
    },
}

/// Runs `stapel q`.
pub fn query_command(args: QueryArgs) -> ExitCode {
    match args.action {
        QueryAction::Symbol { name, json } => crate::fail::finish(symbol(&name, json)),
        QueryAction::Refs { name, json } => crate::fail::finish(refs(&name, json)),
        QueryAction::Tests { path, json } => crate::fail::finish(tests(&path, json)),
        QueryAction::Impact {
            paths,
            json,
            precise,
        } => crate::fail::finish(impact(&paths, json, precise)),
    }
}
use stapel_core::rust_tests;

/// The state of one library that failed in a run: the reason its files are skipped, which a query prints.
enum Library {
    /// The name of the library that has no record or file.
    Missing(&'static str),
    Refused(PathBuf, String),
}

/// One adapter's library as loaded: the grammar (library and compiled query) and the library's SHA-256.
enum Loaded {
    Grammar(stapel_index::Grammar, String),
    Missing,
    Refused(PathBuf, String),
}

/// Loads the library the record names, with the checks in their order: record, library file, version,
/// hash, load, symbol, ABI.
fn load(adapter: &stapel_index::Adapter) -> Result<Loaded, Fail> {
    let folder = common_dir()?
        .join("stapel/grammars")
        .join(env!("CARGO_PKG_VERSION"));
    let record_path = folder.join(format!("{}-{}.json", adapter.library, pinned_version(adapter.library)));
    let Ok(text) = std::fs::read_to_string(&record_path) else {
        return Ok(Loaded::Missing);
    };
    let Ok(record) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Ok(Loaded::Missing);
    };
    let field = |name: &str| record.get(name).and_then(|v| v.as_str()).map(str::to_string);
    let (Some(version), Some(file), Some(sha)) = (field("version"), field("file"), field("sha256"))
    else {
        return Ok(Loaded::Missing);
    };
    let path = folder.join(&file);
    let Ok(bytes) = std::fs::read(&path) else {
        return Ok(Loaded::Missing);
    };
    let refuse = |reason: String| Ok(Loaded::Refused(path.clone(), reason));
    let pinned = pinned_version(adapter.library);
    if version != pinned {
        return refuse(format!("grammar version {version} is not {pinned}"));
    }
    if hex(&Sha256::digest(&bytes)) != sha {
        return refuse("content hash differs from its record".to_string());
    }
    let library = match stapel_index::Library::open_symbol(&path, adapter.symbol) {
        Ok(l) => l,
        Err(reason) => return refuse(reason),
    };
    let grammar = match stapel_index::Grammar::new(adapter, &library) {
        Ok(g) => g,
        Err(reason) => return refuse(reason),
    };
    Ok(Loaded::Grammar(grammar, sha))
}

/// The top folder of the working tree.
pub(crate) fn toplevel()-> Result<PathBuf, Fail> {
    let out = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| Fail::failed(format!("git did not start: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed("not a git working tree"));
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'),
    ))
}

/// Tracked files present in the tree and untracked files git does not ignore.
fn file_list(top: &Path) -> Result<Vec<String>, Fail> {
    let out = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .current_dir(top)
        .output()
        .map_err(|e| Fail::failed(format!("git did not start: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed("git ls-files failed"));
    }
    let mut files: Vec<String> = out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .filter_map(|p| String::from_utf8(p.to_vec()).ok())
        .filter(|p| !p.starts_with(".stapel/index/"))
        .filter(|p| top.join(p).symlink_metadata().is_ok())
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// A stored module item `[line, kind, chain, path]` read back.
fn module_item(row: &serde_json::Value) -> Option<stapel_index::ModuleItem> {
    let kind = match row[1].as_str()? {
        "mod" => "mod",
        "inline" => "inline",
        "use" => "use",
        "path" => "path",
        _ => return None,
    };
    Some(stapel_index::ModuleItem {
        line: row[0].as_u64()? as usize,
        kind,
        chain: row[2]
            .as_array()?
            .iter()
            .filter_map(|c| c.as_str().map(str::to_string))
            .collect(),
        path: row[3].as_str()?.to_string(),
        test: row[4].as_bool().unwrap_or(false),
        file: row[5].as_str().map(str::to_string),
    })
}

/// The result of one rebuild of the index.
struct Built {
    /// The count line of each language whose library loaded and that has a file: `(language, files, symbols)`.
    counts: Vec<(&'static str, usize, usize)>,
    skipped: usize,
    erroneous: usize,
    stored: serde_json::Map<String, serde_json::Value>,
    /// The libraries that failed, each with its library name, in table order.
    failed: Vec<(&'static str, Library)>,
    /// The module file of each `#[cfg(test)] mod x;`, by the file that declares it.
    test_modules: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    /// The test code files: those that no crate root enters as code.
    test_code_files: std::collections::BTreeSet<String>,
    /// The module file of each `mod x;`, by the file that declares it.
    mod_files: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    /// The module path each `mod x;` declares, by the declaring file and the module file.
    mod_names: std::collections::BTreeMap<String, std::collections::BTreeMap<String, Vec<String>>>,
    /// The test roots of the packages, in path order.
    test_roots: Vec<String>,
    /// The binaries as `(name, file, package folder)` and the folders of the packages.
    binaries: Vec<(String, String, String)>,
    package_dirs: Vec<stapel_index::graph::Package>,
    /// The reach of each file asked for so far.
    reaches: std::cell::RefCell<
        std::collections::BTreeMap<String, std::rc::Rc<std::collections::BTreeSet<String>>>,
    >,
    /// Files parsed in this run, and files of the old index that left the list.
    parsed: usize,
    removed: usize,
}

impl Built {
    /// Whether the test root `root` is a system test of `file`: a binary of the package of `root` has
    /// `file` in its reach, and a file in the module tree or the reach of `root` holds a binary mention of
    /// that binary. The `$package` token of a module tree file is the package of `root`, since cargo
    /// compiles that file into the test; that of a file only in the reach is the package of that file.
    fn is_system_test(&self, root: &str, file: &str) -> bool {
        let Some(dir) = stapel_index::graph::package_dir(root, &self.package_dirs) else {
            return false;
        };
        let mut mentioned: Option<std::collections::BTreeSet<String>> = None;
        for (name, binary, binary_dir) in &self.binaries {
            if binary_dir != dir || !self.reach(binary).contains(file) {
                continue;
            }
            let tokens = mentioned.get_or_insert_with(|| self.mention_tokens(root));
            if tokens.contains(name) {
                return true;
            }
        }
        false
    }

    /// Whether a file in the module tree or the reach of the test root `root` holds a binary mention of
    /// a binary of the package of `root` (the condition `binary_mention` of `stapel pyramid`).
    fn binary_mention(&self, root: &str) -> bool {
        let Some(dir) = stapel_index::graph::package_dir(root, &self.package_dirs) else {
            return false;
        };
        let tokens = self.mention_tokens(root);
        self.binaries
            .iter()
            .any(|(name, _, binary_dir)| binary_dir == dir && tokens.contains(name))
    }

    /// The binary names mentioned in the module tree and the reach of the test root `root`.
    fn mention_tokens(&self, root: &str) -> std::collections::BTreeSet<String> {
        let tree = self.module_tree(root);
        let mut files: Vec<(String, bool)> = tree.iter().map(|f| (f.clone(), true)).collect();
        files.extend(
            self.reach(root)
                .iter()
                .filter(|f| !tree.contains(*f))
                .map(|f| (f.clone(), false)),
        );
        let root_package = self.package_name(root);
        let mut tokens = std::collections::BTreeSet::new();
        for (f, in_tree) in &files {
            let Some(entry) = self.stored.get(f) else {
                continue;
            };
            let own = if *in_tree {
                root_package.clone()
            } else {
                self.package_name(f)
            };
            for token in entry["mentions"].as_array().into_iter().flatten() {
                match token.as_str() {
                    Some(stapel_index::PACKAGE_TOKEN) => tokens.extend(own.clone()),
                    Some(t) => {
                        tokens.insert(t.to_string());
                    }
                    None => {}
                }
            }
        }
        tokens
    }

    /// The name of the package that holds `file`.
    fn package_name(&self, file: &str) -> Option<String> {
        stapel_index::graph::package_dir(file, &self.package_dirs)
            .and_then(|d| self.package_dirs.iter().find(|p| p.dir == d))
            .map(|p| p.name.clone())
    }

    /// The files of the module tree of `file`: the module files that its `mod` items declare, transitively.
    fn module_tree(&self, file: &str) -> std::collections::BTreeSet<String> {
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![file.to_string()];
        while let Some(next) = stack.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            stack.extend(self.mod_files.get(&next).into_iter().flatten().cloned());
        }
        seen
    }

    /// The reach of `file`: the file and every file reached through the stored `uses`.
    fn reach(&self, file: &str) -> std::rc::Rc<std::collections::BTreeSet<String>> {
        if let Some(known) = self.reaches.borrow().get(file) {
            return known.clone();
        }
        let computed = std::rc::Rc::new(self.compute_reach(file));
        self.reaches
            .borrow_mut()
            .insert(file.to_string(), computed.clone());
        computed
    }

    fn compute_reach(&self, file: &str) -> std::collections::BTreeSet<String> {
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![file.to_string()];
        while let Some(next) = stack.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            let imports = self.stored.get(&next).map(|e| &e["uses"]);
            for target in imports.and_then(|i| i.as_array()).into_iter().flatten() {
                if let Some(target) = target.as_str() {
                    stack.push(target.to_string());
                }
            }
        }
        seen
    }

    /// The refusal (exit 2) of the `rust` library alone, when it failed.
    fn rust_library_failure(&self) -> Result<(), Fail> {
        self.failure_of(|name| name == "rust")
    }

    /// One line for each failed library as a refusal (exit 2), in table order.
    fn library_failure(&self) -> Result<(), Fail> {
        self.failure_of(|_| true)
    }

    /// One line for each failed library that `wanted` accepts, as a refusal (exit 2), in table order.
    fn failure_of(&self, wanted: impl Fn(&str) -> bool) -> Result<(), Fail> {
        let lines: Vec<String> = self
            .failed
            .iter()
            .filter(|(name, _)| wanted(name))
            .map(|(_, library)| match library {
                Library::Missing(name) => {
                    format!("no grammar library for {name}: run stapel grammar build")
                }
                Library::Refused(path, reason) => format!(
                    "grammar library {} refused: {reason}; run stapel grammar build",
                    path.display()
                ),
            })
            .collect();
        if lines.is_empty() {
            Ok(())
        } else {
            Err(Fail::refused(lines.join("\nstapel: ")))
        }
    }

    /// The empty answer `message` (exit 1); when a library failed, the refusal (exit 2) that holds
    /// `message` first and then one line for each failed library.
    fn empty_answer(&self, message: String) -> Fail {
        match self.library_failure() {
            Ok(()) => Fail::failed(message),
            Err(refusal) => Fail::refused(format!("{message}\nstapel: {}", refusal.message)),
        }
    }

    /// Whether the file `rel` gets no answer for a failed library: one that library would have parsed,
    /// or one no adapter owns while a library failed.
    fn skipped_for_library(&self, rel: &str) -> bool {
        self.owned_by_failed(rel).unwrap_or(!self.failed.is_empty())
    }

    /// `Some(whether the library of the adapter that owns `rel` failed)`, `None` when no adapter owns it.
    fn owned_by_failed(&self, rel: &str) -> Option<bool> {
        let extension = Path::new(rel).extension().and_then(|e| e.to_str());
        stapel_index::adapters()
            .iter()
            .find(|a| extension.is_some_and(|e| a.extensions.contains(&e)))
            .map(|a| self.failed.iter().any(|(name, _)| *name == a.library))
    }
}

use stapel_index::EXTRACTOR;

/// The SHA-256 of the built-in query file of the adapter.
fn query_hash(adapter: &stapel_index::Adapter) -> String {
    hex(&Sha256::digest(adapter.query.as_bytes()))
}

/// The files of the stored index of `top` and the library hashes it used by library, when it is
/// readable and its stamp (stapel version and extractor number) is
/// that of the running `stapel`.
fn previous(
    top: &Path,
) -> (
    serde_json::Map<String, serde_json::Value>,
    std::collections::BTreeMap<String, String>,
    std::collections::BTreeMap<String, String>,
    bool,
) {
    let Ok(text) = std::fs::read_to_string(top.join(".stapel/index/index.json")) else {
        return Default::default();
    };
    let Ok(document) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Default::default();
    };
    let files = document["files"].as_object().cloned().unwrap_or_default();
    if document["stapel"] != env!("CARGO_PKG_VERSION")
        || document["extractor"] != EXTRACTOR
    {
        return (files, Default::default(), Default::default(), false);
    }
    let stamps = |key: &str| {
        document[key]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(name, sha)| Some((name.clone(), sha.as_str()?.to_string())))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    (files, stamps("libraries"), stamps("queries"), true)
}

/// Brings the index of the tree at `top` up to date and stores it; with `incremental` a file whose
/// content hash is the stored one is not parsed again. Definitions of a language without a usable
/// library are not stored.
fn build(top: &Path, incremental: bool) -> Result<Built, Fail> {
    build_with(top, incremental, true)
}

/// As `build`; with `store` false the index is read and brought up to date in memory, and no file is written.
fn build_with(top: &Path, incremental: bool, store: bool) -> Result<Built, Fail> {
    let files = file_list(top)?;
    let table = stapel_index::adapters();
    let (mut old, old_libraries, old_queries, current) = if incremental {
        previous(top)
    } else {
        Default::default()
    };
    let removed = old
        .keys()
        .filter(|k| files.binary_search(k).is_err())
        .count();
    if !current {
        old.clear();
    }
    let mut parsed_now = 0usize;
    // The index of the adapter that owns the extension of `path`.
    let owner = |path: &str| -> Option<usize> {
        let extension = Path::new(path).extension().and_then(|e| e.to_str())?;
        table
            .iter()
            .position(|a| a.extensions.contains(&extension))
    };
    let candidate = |path: &str| {
        let full = top.join(path);
        full.symlink_metadata()
            .map(|m| m.file_type().is_file() && m.len() <= 1_048_576)
            .unwrap_or(false)
            && std::fs::File::open(&full).is_ok()
    };
    // The adapters that own a candidate file, in table order; each library loads once per adapter, and a
    // failed library skips only the files of its adapters.
    let mut needed = vec![false; table.len()];
    for f in &files {
        if let Some(i) = owner(f).filter(|_| candidate(f)) {
            needed[i] = true;
        }
    }
    let mut grammars: Vec<Option<stapel_index::Grammar>> = table.iter().map(|_| None).collect();
    let mut hashes = std::collections::BTreeMap::<String, String>::new();
    let mut failed: Vec<(&'static str, Library)> = Vec::new();
    for (i, adapter) in table.iter().enumerate() {
        if !needed[i] || failed.iter().any(|(name, _)| *name == adapter.library) {
            continue;
        }
        match load(adapter)? {
            Loaded::Grammar(grammar, sha) => {
                grammars[i] = Some(grammar);
                hashes.insert(adapter.library.to_string(), sha);
            }
            Loaded::Missing => failed.push((adapter.library, Library::Missing(adapter.library))),
            Loaded::Refused(path, reason) => {
                failed.push((adapter.library, Library::Refused(path, reason)));
            }
        }
    }
    // Another library hash, or another query hash of a language of the library: the stored files of
    // the languages of that library are parsed again; the others keep their entries.
    let stale: Vec<bool> = table
        .iter()
        .map(|a| {
            old_libraries.get(a.library) != hashes.get(a.library)
                || table.iter().filter(|b| b.library == a.library).any(|b| {
                    old_queries.get(b.language).map(String::as_str)
                        != Some(query_hash(b).as_str())
                })
        })
        .collect();
    old.retain(|file, _| owner(file).is_some_and(|i| !stale[i]));

    let mut parsed_files = vec![0usize; table.len()];
    let mut symbols = vec![0usize; table.len()];
    let mut skipped = 0usize;
    let mut erroneous = 0usize;
    let mut stored = serde_json::Map::new();
    for file in &files {
        let path = top.join(file);
        let is_file = path
            .symlink_metadata()
            .map(|m| m.file_type().is_file() && m.len() <= 1_048_576)
            .unwrap_or(false);
        let Some((at, library)) = owner(file)
            .filter(|_| is_file)
            .and_then(|i| grammars[i].as_ref().map(|g| (i, g)))
        else {
            skipped += 1;
            continue;
        };
        let Ok(source) = std::fs::read(&path) else {
            skipped += 1;
            continue;
        };
        let sha = hex(&Sha256::digest(&source));
        if let Some(entry) = old.get(file).filter(|e| e["sha256"] == sha.as_str()) {
            parsed_files[at] += 1;
            symbols[at] += entry["definitions"].as_array().map_or(0, |d| d.len());
            if entry["errors"] == true {
                erroneous += 1;
            }
            stored.insert(file.clone(), entry.clone());
            continue;
        }
        let Ok(found) = stapel_index::extract(library, &source) else {
            skipped += 1;
            continue;
        };
        parsed_now += 1;
        parsed_files[at] += 1;
        symbols[at] += found.definitions.len();
        if found.has_errors {
            erroneous += 1;
        }
        let definitions: Vec<serde_json::Value> = found
            .definitions
            .iter()
            .map(|d| serde_json::json!({"line": d.line, "kind": d.kind, "name": d.name}))
            .collect();
        // Name to the sorted lines that hold it; the text of a line is read at the answer.
        let mut references: std::collections::BTreeMap<&str, Vec<usize>> = Default::default();
        for (line, name) in &found.references {
            let lines = references.entry(name.as_str()).or_default();
            if lines.last() != Some(line) {
                lines.push(*line);
            }
        }
        // The module items as `[line, kind, chain, path, test]`, for the import graph and the tests.
        let modules: Vec<serde_json::Value> = found
            .modules
            .iter()
            .map(|m| serde_json::json!([m.line, m.kind, m.chain, m.path, m.test, m.file]))
            .collect();
        let mentions = stapel_index::mention_tokens(&source);
        stored.insert(
            file.clone(),
            serde_json::json!({
                "sha256": sha,
                "errors": found.has_errors,
                "definitions": definitions,
                "references": references,
                "modules": modules,
                "mentions": mentions,
                "import_strings": found.import_strings,
                "ts_tests": found
                    .ts_tests
                    .iter()
                    .map(|t| {
                        serde_json::json!([
                            t.line, t.name, t.calls, t.strings, t.template, t.mark, t.mark_line
                        ])
                    })
                    .collect::<Vec<_>>(),
                "ts_marks": found.ts_marks,
            }),
        );
    }

    // The import graph is computed at every run, from the stored module items and the manifests as
    // they are now, so that a change of another file or of a `Cargo.toml` shows.
    let items: std::collections::BTreeMap<String, Vec<stapel_index::ModuleItem>> = stored
        .iter()
        .map(|(path, entry)| {
            let list = entry["modules"]
                .as_array()
                .map(|rows| rows.iter().filter_map(module_item).collect())
                .unwrap_or_default();
            (path.clone(), list)
        })
        .collect();
    let manifests: std::collections::BTreeMap<String, String> = files
        .iter()
        .filter(|f| *f == "Cargo.toml" || f.ends_with("/Cargo.toml"))
        .filter_map(|f| {
            let full = top.join(f);
            let regular = full.symlink_metadata().ok()?.file_type().is_file();
            let text = regular.then(|| std::fs::read_to_string(&full).ok()).flatten()?;
            Some((f.clone(), text))
        })
        .collect();
    let (graph, mut uses, test_uses) = stapel_index::graph::edges(&items, &manifests);
    // The TS import edges follow the stored import strings and the file list as they are now.
    {
        let names: std::collections::BTreeSet<&str> = stored.keys().map(String::as_str).collect();
        let strings: std::collections::BTreeMap<String, Vec<String>> = stored
            .iter()
            .map(|(path, entry)| {
                let list = entry["import_strings"]
                    .as_array()
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|row| row.get(1).and_then(|s| s.as_str()))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                (path.clone(), list)
            })
            .collect();
        // The tsconfig files of the file list as they are now; a symlink or a large file has no text.
        let mut resolvers: Vec<&str> = table.iter().map(|a| a.resolver).collect();
        resolvers.sort_unstable();
        resolvers.dedup();
        for resolver in resolvers {
            let config_names = stapel_index::resolver_config_names(resolver);
            let limit = stapel_index::resolver_config_limit(resolver);
            let tsconfigs: std::collections::BTreeMap<String, Option<String>> = files
                .iter()
                .filter(|f| {
                    let name = f.rsplit('/').next().unwrap_or(f);
                    config_names.contains(&name)
                })
                .filter_map(|f| {
                    let full = top.join(f);
                    let meta = full.symlink_metadata().ok()?;
                    if meta.file_type().is_dir() {
                        return None;
                    }
                    let text = (meta.file_type().is_file() && meta.len() <= limit)
                        .then(|| std::fs::read(&full).ok())
                        .flatten()
                        .and_then(|bytes| String::from_utf8(bytes).ok());
                    Some((f.clone(), text))
                })
                .collect();
            for (file, targets) in stapel_index::resolve_imports(resolver, &names, &strings, &tsconfigs) {
                uses.entry(file).or_default().extend(targets);
            }
        }
    }
    let mod_files = stapel_index::graph::mod_files(&items, &manifests);
    let mod_names = stapel_index::graph::mod_names(&items, &manifests);
    let test_modules = stapel_index::graph::test_module_files(&items, &manifests);
    let test_code_files = stapel_index::graph::test_code_file_set(&items, &manifests);
    let (test_roots, binaries, package_dirs) = {
        let names: std::collections::BTreeSet<&str> = items.keys().map(String::as_str).collect();
        let packages = stapel_index::graph::packages(&manifests);
        let dirs: Vec<stapel_index::graph::Package> = packages
            .iter()
            .map(|p| stapel_index::graph::Package {
                dir: p.dir.clone(),
                name: p.name.clone(),
                lib_name: None,
                bins: Vec::new(),
            })
            .collect();
        (
            stapel_index::graph::test_roots(&names, &packages),
            stapel_index::graph::binaries(&names, &packages),
            dirs,
        )
    };
    for (path, targets) in graph {
        if let Some(entry) = stored.get_mut(&path) {
            entry["imports"] = serde_json::json!(targets);
        }
    }
    // The code edges apart from the `mod` edges: the reach follows these.
    for (path, entry) in stored.iter_mut() {
        entry["uses"] = serde_json::json!(uses.get(path).cloned().unwrap_or_default());
        entry["test_uses"] = serde_json::json!(test_uses.get(path).cloned().unwrap_or_default());
    }

    if store {
        let folder = top.join(".stapel/index");
        for name in ["index.json", ".gitignore"] {
            stapel_core::safe_write::check(top, &folder.join(name)).map_err(Fail::failed)?;
        }
        std::fs::create_dir_all(&folder)
            .map_err(|e| Fail::failed(format!("cannot make {}: {e}", folder.display())))?;
        let ignore = folder.join(".gitignore");
        if !ignore.is_file() {
            write_replacing(&ignore, b"*\n")?;
        }
        let document = serde_json::json!({
            "stapel": env!("CARGO_PKG_VERSION"),
            "extractor": EXTRACTOR,
            "queries": table
                .iter()
                .map(|a| (a.language.to_string(), serde_json::json!(query_hash(a))))
                .collect::<serde_json::Map<_, _>>(),
            "libraries": hashes,
            "files": stored,
        });
        write_replacing(
            &folder.join("index.json"),
            serde_json::to_string(&document).unwrap().as_bytes(),
        )?;
    }

    let counts = (0..table.len())
        .filter(|i| grammars[*i].is_some())
        .map(|i| (table[i].language, parsed_files[i], symbols[i]))
        .collect();
    Ok(Built {
        counts,
        skipped,
        erroneous,
        stored,
        failed,
        test_modules,
        test_code_files,
        mod_files,
        mod_names,
        test_roots,
        binaries,
        package_dirs,
        reaches: Default::default(),
        parsed: parsed_now,
        removed,
    })
}

/// A test of a compiled file (STP-51): the file, the line of its `fn`, its name and its place.
#[derive(Clone)]
pub(crate) struct FoundTest {
    pub path: String,
    pub line: usize,
    pub name: String,
    pub place: crate::test_kinds::Place,
    /// Whether the test root that owns the file has a binary mention (always false in `src`).
    pub binary_mention: bool,
    /// The macros whose block holds the test (`proptest`), the names it calls and its string literals.
    pub macros: Vec<String>,
    pub calls: Vec<String>,
    pub strings: Vec<String>,
    /// Whether the name holds a template title (a TS `.each` test).
    pub template: bool,
    /// The mark line right above the test, as written (STP-54).
    pub mark: Option<String>,
    /// The line of the mark.
    pub mark_line: Option<usize>,
    /// The package of the file, the cargo target that compiles it (none when no crate root of its own
    /// package does) and the libtest name of the test (STP-53).
    pub package: String,
    pub target: Option<Target>,
    pub libtest: String,
}

/// A line comment that starts with `// stapel:`: the file, the line and the text without trailing white
/// space (STP-54).
pub(crate) struct MarkComment {
    pub path: String,
    pub line: usize,
    pub text: String,
}

/// A cargo target that holds tests, in the order the runs take: library, binaries, test roots.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Target {
    Lib,
    Bin(String),
    Test(String),
}

impl Built {
    /// The module path of `file` from the crate root `root`: the names the `mod` declarations give, on
    /// the first way found.
    fn module_path(&self, root: &str, file: &str) -> Option<Vec<String>> {
        let mut seen: std::collections::BTreeSet<&str> = Default::default();
        let mut queue: std::collections::VecDeque<(&str, Vec<String>)> = Default::default();
        queue.push_back((root, Vec::new()));
        while let Some((at, path)) = queue.pop_front() {
            if !seen.insert(at) {
                continue;
            }
            if at == file {
                return Some(path);
            }
            for (child, names) in self.mod_names.get(at).into_iter().flatten() {
                let mut next = path.clone();
                next.extend(names.iter().cloned());
                queue.push_back((child, next));
            }
        }
        None
    }

    /// The target that compiles `file` of the package folder `dir`, and the module path of the file in
    /// it: a file of `src` goes to the library when its crate root compiles it, else to the first binary
    /// that does; a file of `tests` goes to its test root `owner`.
    fn target_of(
        &self,
        file: &str,
        dir: &str,
        place: crate::test_kinds::Place,
        owner: Option<&str>,
    ) -> Option<(Target, Vec<String>)> {
        use crate::test_kinds::Place;
        if place == Place::Tests {
            let root = owner?;
            let rel = if dir.is_empty() { root } else { &root[dir.len() + 1..] };
            let rel = rel.strip_prefix("tests/")?;
            let name = rel.strip_suffix("/main.rs").or_else(|| rel.strip_suffix(".rs"))?;
            return Some((Target::Test(name.to_string()), self.module_path(root, file)?));
        }
        let lib = if dir.is_empty() {
            "src/lib.rs".to_string()
        } else {
            format!("{dir}/src/lib.rs")
        };
        if self.stored.contains_key(&lib) {
            if let Some(path) = self.module_path(&lib, file) {
                return Some((Target::Lib, path));
            }
        }
        let mut binaries: Vec<&(String, String, String)> = self
            .binaries
            .iter()
            .filter(|(_, _, bin_dir)| bin_dir == dir)
            .collect();
        binaries.sort_by(|a, b| a.0.cmp(&b.0));
        binaries
            .into_iter()
            .find_map(|(name, root, _)| {
                let path = self.module_path(root, file)?;
                Some((Target::Bin(name.clone()), path))
            })
    }
}

/// The tests of the compiled files of the tree at `top`, in path and line order. A file in the module
/// tree of a library or binary crate root has the place `src`, in any folder (a `#[path]` file outside
/// `src/` too, STP-56); else it has the place `tests` and belongs to the first test root, in byte order of
/// the paths, whose module tree holds it. The index is brought up to date first; only a missing or
/// refused `rust` grammar library is refused, as by `stapel q` (STP-52 DRM-1). The second value holds the
/// `// stapel:` line comments of the files read.
pub(crate) fn compiled_tests(
    top: &Path,
    store: bool,
) -> Result<(Vec<FoundTest>, Vec<MarkComment>), Fail> {
    use crate::test_kinds::Place;
    let built = build_with(top, true, store)?;
    // Only the `rust` library stops the count; a failed `typescript` library says nothing here.
    built.rust_library_failure()?;
    // A Rust file of the file list that the index did not store holds no test: a warning counts them.
    let skipped = file_list(top)?
        .iter()
        .filter(|f| f.ends_with(".rs") && !built.stored.contains_key(f.as_str()))
        .count();
    if skipped > 0 {
        let (s, who) = if skipped == 1 { ("", "its") } else { ("s", "their") };
        warn!("warning: {skipped} file{s} skipped by the index; {who} tests are not counted");
    }
    let names: std::collections::BTreeSet<&str> = built.stored.keys().map(String::as_str).collect();
    let mut places: std::collections::BTreeMap<String, Place> = Default::default();
    for root in stapel_index::graph::crate_roots(&names, &built.package_dirs) {
        let in_src = stapel_index::graph::package_dir(&root, &built.package_dirs).is_some_and(|dir| {
            let rel = if dir.is_empty() {
                root.as_str()
            } else {
                &root[dir.len() + 1..]
            };
            rel.starts_with("src/")
        });
        if in_src {
            for file in built.module_tree(&root) {
                places.insert(file, Place::Src);
            }
        }
    }
    let mut mentions: std::collections::BTreeMap<String, bool> = Default::default();
    let mut owners: std::collections::BTreeMap<String, String> = Default::default();
    for root in &built.test_roots {
        let mention = built.binary_mention(root);
        for file in built.module_tree(root) {
            if !places.contains_key(&file) {
                places.insert(file.clone(), Place::Tests);
                mentions.insert(file.clone(), mention);
                owners.insert(file, root.clone());
            }
        }
    }
    let mut found = Vec::new();
    let mut comments = Vec::new();
    for (file, place) in places {
        let binary_mention = mentions.get(&file).copied().unwrap_or(false);
        if !built.stored.contains_key(&file) {
            continue;
        }
        let Ok(source) = std::fs::read_to_string(top.join(&file)) else {
            continue;
        };
        let dir = stapel_index::graph::package_dir(&file, &built.package_dirs).unwrap_or("");
        let package = built
            .package_dirs
            .iter()
            .find(|p| p.dir == dir)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let (target, module) = match built.target_of(&file, dir, place, owners.get(&file).map(String::as_str)) {
            Some((target, module)) => (Some(target), module),
            None => (None, Vec::new()),
        };
        for detail in rust_tests::test_details(&source) {
            let libtest: Vec<&str> = module
                .iter()
                .map(String::as_str)
                .chain(std::iter::once(detail.name.as_str()))
                .collect();
            found.push(FoundTest {
                libtest: libtest.join("::"),
                package: package.clone(),
                target: target.clone(),
                path: file.clone(),
                line: detail.line,
                name: detail.name,
                place,
                binary_mention,
                macros: detail.macros,
                calls: detail.calls,
                strings: detail.strings,
                template: false,
                mark: detail.mark,
                mark_line: detail.mark_line,
            });
        }
        for (line, text) in rust_tests::mark_comments(&source) {
            comments.push(MarkComment {
                path: file.clone(),
                line,
                text,
            });
        }
    }
    found.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    Ok((found, comments))
}

/// The tests of the stored TS test files of the tree at `top` under the junit runner (STP-54), in path and
/// line order, and the `// stapel:` line comments of those files. No Rust file is read, and the library of
/// a language that has no test file is not asked.
pub(crate) fn script_tests(
    top: &Path,
    store: bool,
) -> Result<(Vec<FoundTest>, Vec<MarkComment>), Fail> {
    let built = build_with(top, true, store)?;
    let ts_test_file = |file: &str| {
        let extension = Path::new(file).extension().and_then(|e| e.to_str());
        stapel_index::adapters()
            .iter()
            .find(|a| extension.is_some_and(|e| a.extensions.contains(&e)))
            .is_some_and(|a| {
                a.library == "typescript" && stapel_index::resolver_is_test_file(a.resolver, file)
            })
    };
    // Only the `typescript` library stops the count, and only when a TS test file is stored.
    if built.failed.iter().any(|(name, _)| *name == "typescript")
        && file_list(top)?.iter().any(|f| ts_test_file(f))
    {
        built.failure_of(|name| name == "typescript")?;
    }
    let mut found = Vec::new();
    let mut comments = Vec::new();
    for (file, entry) in &built.stored {
        if !ts_test_file(file) {
            continue;
        }
        for row in entry["ts_marks"].as_array().into_iter().flatten() {
            if let (Some(line), Some(text)) = (row[0].as_u64(), row[1].as_str()) {
                comments.push(MarkComment {
                    path: file.clone(),
                    line: line as usize,
                    text: text.to_string(),
                });
            }
        }
        for row in entry["ts_tests"].as_array().into_iter().flatten() {
            let (Some(line), Some(name)) = (row[0].as_u64(), row[1].as_str()) else {
                continue;
            };
            let list = |at: &serde_json::Value| -> Vec<String> {
                at.as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            };
            found.push(FoundTest {
                path: file.clone(),
                line: line as usize,
                name: name.to_string(),
                place: crate::test_kinds::Place::Src,
                binary_mention: false,
                macros: Vec::new(),
                calls: list(&row[2]),
                strings: list(&row[3]),
                template: row[4].as_bool().unwrap_or(false),
                mark: row[5].as_str().map(str::to_string),
                mark_line: row[6].as_u64().map(|n| n as usize),
                package: String::new(),
                target: None,
                libtest: name.to_string(),
            });
        }
    }
    found.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    Ok((found, comments))
}

/// `stapel index`: rebuilds the whole index and prints the counts.
pub fn run() -> Result<(), Fail> {
    let top = toplevel()?;
    let built = build(&top, false)?;
    for (language, files, symbols) in &built.counts {
        say!("{language}: {files} files, {symbols} symbols");
    }
    say!("skipped: {} files", built.skipped);
    say!("syntax errors: {} files", built.erroneous);
    built.library_failure()
}

/// `stapel q symbol NAME`: one line per definition named exactly NAME.
pub fn symbol(name: &str, json: bool) -> Result<(), Fail> {
    let top = toplevel()?;
    let built = build(&top, true)?;
    if built.parsed > 0 || built.removed > 0 {
        warn!("index: {} parsed, {} removed", built.parsed, built.removed);
    }
    let mut found = 0usize;
    let mut objects: Vec<serde_json::Value> = Vec::new();
    // The map keeps the paths in byte order.
    for (path, entry) in &built.stored {
        let Some(definitions) = entry["definitions"].as_array() else {
            continue;
        };
        let mut lines: Vec<(u64, &str)> = definitions
            .iter()
            .filter(|d| d["name"] == name)
            .map(|d| (d["line"].as_u64().unwrap_or(0), d["kind"].as_str().unwrap_or("")))
            .collect();
        lines.sort();
        for (line, kind) in lines {
            if json {
                objects.push(serde_json::json!({
                    "path": path, "line": line, "kind": kind, "name": name
                }));
            } else {
                say!("{path}:{line} {kind} {name}");
            }
            found += 1;
        }
    }
    if json && (found > 0 || built.library_failure().is_err()) {
        say!("{}", serde_json::to_string(&objects).unwrap());
    }
    built.library_failure()?;
    if found == 0 {
        return Err(Fail::failed(format!("no definition of {name}")));
    }
    Ok(())
}

/// A source line as printed: without its spaces, tabs and carriage returns at both ends, cut to 200
/// characters and `…`.
fn shown(line: &[u8]) -> String {
    let text = String::from_utf8_lossy(line);
    let text = text.trim_matches(|c| c == ' ' || c == '\t' || c == '\r');
    if text.chars().count() > 200 {
        let cut: String = text.chars().take(200).collect();
        format!("{cut}…")
    } else {
        text.to_string()
    }
}

/// `stapel q refs NAME`: one line `path:line text` per source line that holds a reference named NAME.
pub fn refs(name: &str, json: bool) -> Result<(), Fail> {
    let top = toplevel()?;
    let built = build(&top, true)?;
    if built.parsed > 0 || built.removed > 0 {
        warn!("index: {} parsed, {} removed", built.parsed, built.removed);
    }
    let mut found = 0usize;
    let mut objects: Vec<serde_json::Value> = Vec::new();
    let precise = crate::precise::refs(&top, name);
    let mut paths: std::collections::BTreeSet<&String> = built.stored.keys().collect();
    if let Some(p) = &precise {
        for header in &p.headers {
            if json {
                warn!("{header}");
            } else {
                say!("{header}");
            }
        }
        paths.extend(p.files.keys());
    }
    // The paths are in byte order.
    for path in paths {
        let (lines, prefix) = match precise.as_ref().and_then(|p| p.files.get(path)) {
            Some(lines) => (lines.clone(), ""),
            None => {
                let Some(lines) = built.stored.get(path).and_then(|e| e["references"][name].as_array())
                else {
                    continue;
                };
                let mut lines: Vec<usize> = lines
                    .iter()
                    .filter_map(|l| l.as_u64().map(|l| l as usize))
                    .collect();
                lines.sort();
                lines.dedup();
                (lines, if precise.is_some() { "imprecise " } else { "" })
            }
        };
        let Ok(source) = std::fs::read(top.join(path)) else {
            continue;
        };
        let rows: Vec<&[u8]> = source.split(|b| *b == b'\n').collect();
        for line in lines {
            let Some(row) = line.checked_sub(1).and_then(|i| rows.get(i)) else {
                continue;
            };
            let text = shown(row);
            if json {
                let mut object = serde_json::json!({"path": path, "line": line, "text": text});
                if precise.is_some() {
                    object["precise"] = serde_json::json!(prefix.is_empty());
                }
                objects.push(object);
            } else {
                say!("{prefix}{path}:{line} {text}");
            }
            found += 1;
        }
    }
    if json && (found > 0 || built.library_failure().is_err()) {
        say!("{}", serde_json::to_string(&objects).unwrap());
    }
    built.library_failure()?;
    if found == 0 {
        return Err(Fail::failed(format!("no reference to {name}")));
    }
    Ok(())
}

/// PATH resolved against the current folder to a path relative to the top of the tree, `.` and `..`
/// folded; none when it leaves the tree.
fn top_relative(top: &Path, given: &str) -> Option<String> {
    let top = std::fs::canonicalize(top).ok()?;
    let start = std::fs::canonicalize(std::env::current_dir().ok()?).ok()?;
    let joined = start.join(given);
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for part in joined.components() {
        match part {
            std::path::Component::ParentDir => {
                parts.pop();
            }
            std::path::Component::CurDir => {}
            other => parts.push(other.as_os_str().to_os_string()),
        }
    }
    let folded: PathBuf = parts.iter().collect();
    if let Ok(rel) = folded.strip_prefix(&top) {
        return Some(rel.to_str()?.to_string());
    }
    // An absolute PATH through a symlinked folder (`/var` for `/private/var`): resolve the folder part,
    // never the file itself, which may be a symlink.
    let name = folded.file_name()?;
    let parent = std::fs::canonicalize(folded.parent()?).ok()?;
    let rel = parent.join(name);
    let rel = rel.strip_prefix(&top).ok()?;
    Some(rel.to_str()?.to_string())
}

/// The refusal for a PATH that is not indexed: the TypeScript line for a TS extension, else the Rust one.
fn not_indexed_fail(given: &str) -> Fail {
    let resolver = stapel_index::adapters()
        .iter()
        .map(|a| a.resolver)
        .find(|r| *r != "rust" && stapel_index::resolver_owns(r, given))
        .unwrap_or("rust");
    Fail::failed(format!(
        "not an indexed {} file: {given}",
        stapel_index::resolver_label(resolver)
    ))
}

/// A refusal with the library line after it while a library failed: the refusal holds both, its own line
/// first, and exits 2.
fn with_library_line(built: &Built, fail: Fail) -> Fail {
    match built.library_failure() {
        Err(refusal) => Fail::refused(format!("{}\nstapel: {}", fail.message, refusal.message)),
        Ok(()) => fail,
    }
}

/// With `--json` and a failed library, a refusal or an empty answer prints `[]` on stdout before its
/// lines on stderr, as `q symbol` does.
fn empty_json(built: &Built, json: bool) {
    if json && built.library_failure().is_err() {
        say!("[]");
    }
}

/// The `unit` lines of the file `rel`: its inline test modules and the module files of its test modules.
fn unit_lines(built: &Built, rel: &str) -> Vec<(String, Option<u64>, u8)> {
    let mut lines: Vec<(String, Option<u64>, u8)> = Vec::new();
    if let Some(entry) = built.stored.get(rel) {
        for row in entry["modules"].as_array().into_iter().flatten() {
            if row[1] == "inline" && row[4] == true {
                lines.push((rel.to_string(), row[0].as_u64(), 0));
            }
        }
    }
    for file in built.test_modules.get(rel).into_iter().flatten() {
        // A module file that code also declares is a code file, not a unit test.
        if built.test_code_files.contains(file) {
            lines.push((file.clone(), None, 0));
        }
    }
    lines
}

/// The tests of a file named by PATH: its tests, and for a file of test code the `unit` line of the test
/// module file above it.
fn path_test_lines(built: &Built, rel: &str) -> Vec<(String, Option<u64>, u8)> {
    let mut lines = test_lines(built, rel);
    if !built.test_code_files.contains(rel) {
        return lines;
    }
    for modules in built.test_modules.values() {
        for module in modules {
            if built.test_code_files.contains(module) && built.module_tree(module).contains(rel) {
                lines.push((module.clone(), None, 0));
            }
        }
    }
    lines
}

/// Whether the test code of `file` (its test edges and those of the files of its test modules) reaches a
/// file of `set`.
fn test_code_reaches(built: &Built, file: &str, set: &std::collections::BTreeSet<String>) -> bool {
    let mut sources = vec![file.to_string()];
    for module in built.test_modules.get(file).into_iter().flatten() {
        if built.test_code_files.contains(module) {
            sources.extend(built.module_tree(module));
        }
    }
    sources.iter().any(|source| {
        built
            .stored
            .get(source)
            .map(|e| &e["test_uses"])
            .and_then(|t| t.as_array())
            .into_iter()
            .flatten()
            .filter_map(|t| t.as_str())
            .any(|target| built.reach(target).iter().any(|r| set.contains(r)))
    })
}

/// The tests of the file `rel` as `(path, line, rank)`, rank 0 for `unit`, 1 for `test` and 2 for `system`.
fn test_lines(built: &Built, rel: &str) -> Vec<(String, Option<u64>, u8)> {
    let mut lines = unit_lines(built, rel);
    if let Some(resolver) = stapel_index::adapters()
        .iter()
        .map(|a| a.resolver)
        .find(|r| stapel_index::resolver_owns(r, rel))
    {
        // The test files of that language other than `rel` whose reach holds it.
        for file in built.stored.keys() {
            if file != rel
                && stapel_index::resolver_owns(resolver, file)
                && stapel_index::resolver_is_test_file(resolver, file)
                && built.reach(file).contains(rel)
            {
                lines.push((file.clone(), None, 1));
            }
        }
    }
    for root in &built.test_roots {
        if root == rel {
            continue;
        }
        if built.reach(root).contains(rel) || built.module_tree(root).contains(rel) {
            lines.push((root.clone(), None, 1));
        } else if built.is_system_test(root, rel) {
            lines.push((root.clone(), None, 2));
        }
    }
    lines
}

/// `stapel q impact PATH...`: first a `dependent <path>` line for each file that reaches the PATH set,
/// then the tests of the set and of the files that reach it, in path and line order: `unit <path>:<line>`
/// or `unit <path>`, `test <path>` and `system <path>`, each path once with the first of those kinds.
pub fn impact(given: &[String], json: bool, precise: bool) -> Result<(), Fail> {
    let top = toplevel()?;
    let stored = if precise {
        let stored = crate::precise::load_all(&top);
        if stored.is_empty() {
            return Err(Fail::failed("no precise index: run stapel index --precise"));
        }
        Some(stored)
    } else {
        None
    };
    let built = build(&top, true)?;
    if built.parsed > 0 || built.removed > 0 {
        warn!("index: {} parsed, {} removed", built.parsed, built.removed);
    }
    impact_answer(&top, &built, given, json, stored.as_deref())?;
    built.library_failure()
}

/// The files that reach the PATH set `set` and its tests, as `stapel q impact` answers: the dependents in
/// path order, then the test lines `(path, line, rank)` (`unit` 0, `test` 1, `system` 2), each path and
/// line once with its first kind, in path and line order.
fn reach_of(
    built: &Built,
    set: &std::collections::BTreeSet<String>,
) -> (Vec<String>, Vec<(String, Option<u64>, u8)>) {
    let reaching: Vec<&String> = built
        .stored
        .keys()
        .filter(|file| !set.contains(*file) && built.reach(file).iter().any(|r| set.contains(r)))
        .collect();
    // The files with a test line and no line: test roots and test module files.
    let mut tests: Vec<(String, Option<u64>, u8)> = Vec::new();
    for file in set {
        tests.extend(path_test_lines(built, file));
    }
    for file in &reaching {
        tests.extend(test_lines(built, file));
    }
    // A file whose test code reaches the set, though its code does not: only its `unit` lines.
    for file in built.stored.keys() {
        if !set.contains(file) && !reaching.contains(&file) && test_code_reaches(built, file, set) {
            tests.extend(unit_lines(built, file));
        }
    }
    let test_files: std::collections::BTreeSet<&String> = tests
        .iter()
        .filter(|(_, line, _)| line.is_none())
        .map(|(path, _, _)| path)
        .collect();
    let dependents: Vec<String> = reaching
        .iter()
        .filter(|file| !test_files.contains(**file))
        .map(|file| (*file).clone())
        .collect();
    // Each path and line once with its first kind (`unit` before `test` before `system`), in path and
    // line order.
    tests.sort_by(|a, b| (a.2, &a.0, a.1).cmp(&(b.2, &b.0, b.1)));
    let mut seen = std::collections::BTreeSet::new();
    tests.retain(|(path, line, _)| seen.insert((path.clone(), *line)));
    tests.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    (dependents, tests)
}

/// The blast radius of the changed paths of a review pack (STP-55): the counts of the paths and the lines
/// of `stapel q impact` on the indexed ones together.
pub struct Radius {
    pub indexed: usize,
    pub unknown: usize,
    pub not_indexed: usize,
    /// `dependent <path>` lines, then `unit`, `test` and `system` lines, in the order of `stapel q impact`.
    pub lines: Vec<String>,
    /// The path of each `dependent`, `unit` and `test` line, once each, in path order; no `system` test.
    pub area: Vec<String>,
    /// How many of `lines` are `dependent`, `unit`, `test` and `system` lines.
    pub kinds: [usize; 4],
    /// The reason line of `stapel q` when `unknown` > 0.
    pub reason: Option<String>,
    /// The reason when the index cannot be built at all.
    pub unavailable: Option<String>,
}

/// The radius of `changed` (paths relative to `top`, in byte order). A path of a failed library is
/// unknown; when the index cannot be built, `unavailable` holds the reason.
pub fn radius(top: &Path, changed: &[String]) -> Radius {
    let mut none = Radius {
        indexed: 0,
        unknown: 0,
        not_indexed: changed.len(),
        lines: Vec::new(),
        area: Vec::new(),
        kinds: [0; 4],
        reason: None,
        unavailable: None,
    };
    let built = match build(top, true) {
        Ok(built) => built,
        Err(fail) => {
            none.unavailable = Some(fail.message);
            return none;
        }
    };
    let unknown = changed
        .iter()
        .filter(|rel| built.owned_by_failed(rel) == Some(true))
        .count();
    if unknown > 0 {
        let reasons: Vec<String> = match built.library_failure() {
            Err(refusal) => refusal.message.split("\nstapel: ").map(str::to_string).collect(),
            Ok(()) => Vec::new(),
        };
        none.reason = Some(reasons.join("; "));
    }
    none.unknown = unknown;
    none.not_indexed = changed.len() - unknown;
    let set: std::collections::BTreeSet<String> = changed
        .iter()
        .filter(|rel| !built.skipped_for_library(rel) && built.stored.contains_key(*rel))
        .cloned()
        .collect();
    if set.is_empty() {
        return none;
    }
    let (dependents, tests) = reach_of(&built, &set);
    let mut kinds = [dependents.len(), 0, 0, 0];
    let mut lines: Vec<String> = dependents.iter().map(|d| format!("dependent {d}")).collect();
    let mut area: std::collections::BTreeSet<String> = dependents.iter().cloned().collect();
    for (path, line, rank) in tests {
        if rank < 2 {
            area.insert(path.clone());
        }
        let kind = ["unit", "test", "system"][rank as usize];
        kinds[1 + rank as usize] += 1;
        lines.push(match line {
            Some(line) => format!("{kind} {path}:{line}"),
            None => format!("{kind} {path}"),
        });
    }
    Radius {
        indexed: set.len(),
        unknown,
        not_indexed: changed.len() - unknown - set.len(),
        lines,
        area: area.into_iter().collect(),
        kinds,
        reason: none.reason,
        unavailable: None,
    }
}

fn impact_answer(
    top: &Path,
    built: &Built,
    given: &[String],
    json: bool,
    precise: Option<&[crate::precise::Stored]>,
) -> Result<(), Fail> {
    let mut set = std::collections::BTreeSet::new();
    let mut skipped = false;
    let mut answered: Vec<&String> = Vec::new();
    let mut not_indexed: Option<Fail> = None;
    for one in given {
        let Some(rel) = top_relative(top, one) else {
            not_indexed.get_or_insert_with(|| not_indexed_fail(one));
            continue;
        };
        if built.skipped_for_library(&rel) {
            // A file of a failed library gets no answer; the others still do.
            if built.owned_by_failed(&rel) == Some(true) {
                skipped = true;
            } else {
                // A PATH no adapter owns is not indexed, in its place among the PATHs.
                not_indexed.get_or_insert_with(|| not_indexed_fail(one));
            }
            continue;
        }
        if !built.stored.contains_key(&rel) {
            not_indexed.get_or_insert_with(|| not_indexed_fail(one));
            continue;
        }
        answered.push(one);
        set.insert(rel);
    }
    if let Some(fail) = not_indexed {
        empty_json(built, json);
        return Err(with_library_line(built, fail));
    }
    if skipped && set.is_empty() {
        if json {
            say!("[]");
        }
        return built.library_failure();
    }
    let (mut dependents, tests) = reach_of(built, &set);
    let mut imprecise: Vec<String> = Vec::new();
    if let Some(stored) = precise {
        let precise_found = crate::precise::dependents(top, stored, &set);
        imprecise = crate::precise::imprecise_dependents(top, stored, &set, &precise_found, &dependents);
        dependents = precise_found;
    }
    let mut dependents: Vec<(String, bool)> = dependents
        .into_iter()
        .map(|d| (d, false))
        .chain(imprecise.into_iter().map(|d| (d, true)))
        .collect();
    dependents.sort();
    if dependents.is_empty() && tests.is_empty() {
        empty_json(built, json);
        return Err(built.empty_answer(format!(
            "nothing depends on {}",
            answered.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ")
        )));
    }
    let mut objects: Vec<serde_json::Value> = Vec::new();
    for (file, imprecise) in dependents {
        if json {
            let mut object = serde_json::json!({"kind": "dependent", "path": file, "line": null});
            if precise.is_some() {
                object["precise"] = serde_json::json!(!imprecise);
            }
            objects.push(object);
        } else if imprecise {
            say!("imprecise dependent {file}");
        } else {
            say!("dependent {file}");
        }
    }
    for (path, line, rank) in tests {
        let kind = ["unit", "test", "system"][rank as usize];
        if json {
            let mut object = serde_json::json!({"kind": kind, "path": path, "line": line});
            if precise.is_some() {
                object["precise"] = serde_json::json!(true);
            }
            objects.push(object);
            continue;
        }
        match line {
            Some(line) => say!("{kind} {path}:{line}"),
            None => say!("{kind} {path}"),
        }
    }
    if json {
        say!("{}", serde_json::to_string(&objects).unwrap());
    }
    Ok(())
}

/// `stapel q tests PATH`: the tests of PATH in path and line order, one line each: `unit <path>:<line>`
/// or `unit <path>` for a test module of PATH (an inline one, a module file, or for a file of test code the
/// test module file above it; no `unit` line for another file that reaches PATH through test code),
/// `test <path>` for a test root that reaches PATH and `system <path>` for a test root that runs a binary
/// whose reach holds PATH.
pub fn tests(given: &str, json: bool) -> Result<(), Fail> {
    let top = toplevel()?;
    let built = build(&top, true)?;
    if built.parsed > 0 || built.removed > 0 {
        warn!("index: {} parsed, {} removed", built.parsed, built.removed);
    }
    tests_answer(&top, &built, given, json)?;
    built.library_failure()
}

fn tests_answer(top: &Path, built: &Built, given: &str, json: bool) -> Result<(), Fail> {
    let not_indexed = || {
        empty_json(built, json);
        with_library_line(built, not_indexed_fail(given))
    };
    let rel = top_relative(top, given).ok_or_else(not_indexed)?;
    if built.skipped_for_library(&rel) {
        if built.owned_by_failed(&rel) == Some(true) {
            // A file of a failed library gets no answer.
            if json {
                say!("[]");
            }
            return built.library_failure();
        }
        return Err(not_indexed());
    }
    if !built.stored.contains_key(&rel) {
        return Err(not_indexed());
    }
    let mut lines = path_test_lines(&built, &rel);
    lines.sort();
    lines.dedup_by(|b, a| a.0 == b.0 && a.1 == b.1);
    let lines: Vec<(String, Option<u64>, &str)> = lines
        .into_iter()
        .map(|(path, line, rank)| (path, line, match rank {
            0 => "unit",
            1 => "test",
            _ => "system",
        }))
        .collect();
    if lines.is_empty() {
        empty_json(built, json);
        return Err(built.empty_answer(format!("no tests of {given}")));
    }
    if json {
        let objects: Vec<serde_json::Value> = lines
            .iter()
            .map(|(path, line, kind)| serde_json::json!({"kind": kind, "path": path, "line": line}))
            .collect();
        say!("{}", serde_json::to_string(&objects).unwrap());
        return Ok(());
    }
    for (path, line, kind) in lines {
        match line {
            Some(line) => say!("{kind} {path}:{line}"),
            None => say!("{kind} {path}"),
        }
    }
    Ok(())
}
