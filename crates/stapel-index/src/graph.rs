//! The import graph of the Rust files of a working tree: which indexed file uses which.

use crate::ModuleItem;
use std::collections::{BTreeMap, BTreeSet};

/// A package of a `Cargo.toml` with a `[package]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The folder of the manifest, `""` for the top folder, else without a trailing slash.
    pub dir: String,
    pub name: String,
    /// The `[lib] name`, when set.
    pub lib_name: Option<String>,
    /// The `[[bin]]` tables with a string `name` and a string `path`, as `(name, path)`.
    pub bins: Vec<(String, String)>,
}

/// The packages of the manifests (path of `Cargo.toml` to its text); a manifest that is not TOML or
/// has no `[package]` table gives none.
pub fn packages(manifests: &BTreeMap<String, String>) -> Vec<Package> {
    let mut out = Vec::new();
    for (path, text) in manifests {
        let Ok(value) = text.parse::<toml::Table>() else {
            continue;
        };
        let Some(package) = value.get("package").and_then(|p| p.as_table()) else {
            continue;
        };
        let Some(name) = package.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let dir = path
            .strip_suffix("Cargo.toml")
            .unwrap_or("")
            .trim_end_matches('/')
            .to_string();
        let lib = value.get("lib").and_then(|l| l.as_table());
        out.push(Package {
            dir,
            name: name.to_string(),
            lib_name: lib
                .and_then(|l| l.get("name"))
                .and_then(|n| n.as_str())
                .map(str::to_string),
            bins: value
                .get("bin")
                .and_then(|b| b.as_array())
                .map(|tables| {
                    tables
                        .iter()
                        .filter_map(|t| {
                            let t = t.as_table()?;
                            let name = t.get("name")?.as_str()?;
                            let path = t.get("path")?.as_str()?;
                            Some((name.to_string(), path.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        });
    }
    out
}

fn join(dir: &str, rel: &str) -> String {
    if dir.is_empty() {
        rel.to_string()
    } else {
        format!("{dir}/{rel}")
    }
}

/// Whether `rel` (relative to a package folder) is a crate root by the layout of Cargo.
fn is_layout_root(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        ["src", "lib.rs"] | ["src", "main.rs"] | ["build.rs"] => true,
        ["src", "bin", f] | ["tests", f] | ["benches", f] | ["examples", f] => f.ends_with(".rs"),
        ["src", "bin", _, "main.rs"]
        | ["tests", _, "main.rs"]
        | ["benches", _, "main.rs"]
        | ["examples", _, "main.rs"] => true,
        _ => false,
    }
}

/// The crate root files among `files`, in path order.
pub fn crate_roots(files: &BTreeSet<&str>, packages: &[Package]) -> Vec<String> {
    let mut roots = BTreeSet::new();
    for package in packages {
        let prefix = if package.dir.is_empty() {
            String::new()
        } else {
            format!("{}/", package.dir)
        };
        for file in files {
            if let Some(rel) = file.strip_prefix(&prefix) {
                if is_layout_root(rel) {
                    roots.insert(file.to_string());
                }
            }
        }
    }
    roots.into_iter().collect()
}

/// The test roots among `files`: `tests/<n>.rs` and `tests/<n>/main.rs` of a package, in path order.
pub fn test_roots(files: &BTreeSet<&str>, packages: &[Package]) -> Vec<String> {
    let mut roots = BTreeSet::new();
    for package in packages {
        let prefix = if package.dir.is_empty() {
            String::new()
        } else {
            format!("{}/", package.dir)
        };
        for file in files {
            let Some(rel) = file.strip_prefix(&prefix) else {
                continue;
            };
            let parts: Vec<&str> = rel.split('/').collect();
            let is_test = match parts.as_slice() {
                ["tests", f] => f.ends_with(".rs"),
                ["tests", _, "main.rs"] => true,
                _ => false,
            };
            if is_test {
                roots.insert(file.to_string());
            }
        }
    }
    roots.into_iter().collect()
}

/// The folder of the package that holds `file`: the longest folder of a package that is a prefix of it.
pub fn package_dir<'a>(file: &str, packages: &'a [Package]) -> Option<&'a str> {
    packages
        .iter()
        .filter(|p| p.dir.is_empty() || file.strip_prefix(p.dir.as_str()).is_some_and(|r| r.starts_with('/')))
        .map(|p| p.dir.as_str())
        .max_by_key(|d| d.len())
}

/// The binaries among `files` as `(name, file, package folder)`: `src/main.rs` named by the package
/// name as written, `src/bin/<n>.rs` and `src/bin/<n>/main.rs` named `<n>`.
pub fn binaries(files: &BTreeSet<&str>, packages: &[Package]) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for file in files {
        let Some(dir) = package_dir(file, packages) else {
            continue;
        };
        let rel = if dir.is_empty() {
            *file
        } else {
            &file[dir.len() + 1..]
        };
        let parts: Vec<&str> = rel.split('/').collect();
        let table = packages
            .iter()
            .find(|p| p.dir == dir)
            .and_then(|p| p.bins.iter().find(|(_, path)| path == rel))
            .map(|(name, _)| name.clone());
        let name = match parts.as_slice() {
            ["src", "main.rs"] => table.or_else(|| {
                packages
                    .iter()
                    .find(|p| p.dir == dir)
                    .map(|p| p.name.clone())
            }),
            ["src", "bin", f] => table.or_else(|| f.strip_suffix(".rs").map(str::to_string)),
            ["src", "bin", n, "main.rs"] => table.or_else(|| Some(n.to_string())),
            _ => None,
        };
        if let Some(name) = name {
            out.push((name, file.to_string(), dir.to_string()));
        }
    }
    out
}

/// The files whose `mod` items resolve like those of a crate root: the crate roots and the module files
/// that a `#[path]` names, which cargo reads like `mod.rs` files.
fn mod_roots(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    files: &BTreeSet<&str>,
    roots: &[String],
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = roots.iter().cloned().collect();
    for (file, list) in items {
        for item in list.iter().filter(|i| i.kind == "mod" && i.file.is_some()) {
            if let Some(target) = module_file(files, file, false, item) {
                out.insert(target);
            }
        }
    }
    out
}

/// The module file of `name` declared in `file` inside the inline modules `chain`: `name.rs` before
/// `name/mod.rs`, in the folder of the module that holds the declaration.
fn module_file(
    files: &BTreeSet<&str>,
    file: &str,
    is_root: bool,
    item: &ModuleItem,
) -> Option<String> {
    let chain = &item.chain;
    let name = &item.path;
    let (parent, base) = file.rsplit_once('/').unwrap_or(("", file));
    if let Some(literal) = &item.file {
        // `#[path]` names the file relative to the folder of the declaring file, `..` folded.
        let mut parts: Vec<&str> = if parent.is_empty() {
            Vec::new()
        } else {
            parent.split('/').collect()
        };
        for part in literal.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                other => parts.push(other),
            }
        }
        if literal.is_empty() || literal.starts_with('/') {
            return None;
        }
        return Some(parts.join("/")).filter(|c| files.contains(c.as_str()));
    }
    let stem = base.strip_suffix(".rs").unwrap_or(base);
    let mut dir = if is_root || base == "mod.rs" {
        parent.to_string()
    } else {
        join(parent, stem)
    };
    for inline in chain {
        dir = join(&dir, inline);
    }
    [format!("{}.rs", join(&dir, name)), join(&join(&dir, name), "mod.rs")]
        .into_iter()
        .find(|c| files.contains(c.as_str()))
}

/// The module file of each `#[cfg(test)] mod x;` of each file, by the file that declares it; a
/// declaration with no file gives none.
pub fn test_module_files(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeSet<String>> {
    let files: BTreeSet<&str> = items.keys().map(String::as_str).collect();
    let roots = mod_roots(items, &files, &crate_roots(&files, &packages(manifests)));
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, list) in items {
        for item in list.iter().filter(|i| i.kind == "mod" && i.test) {
            if let Some(target) =
                module_file(&files, file, roots.contains(file), item)
                    .filter(|target| target != file)
            {
                out.entry(file.clone()).or_default().insert(target);
            }
        }
    }
    out
}

/// The module file of each `mod x;` of each file, by the file that declares it: the `mod` edges, which
/// build the module tree and are no dependency. A declaration with no file gives none.
pub fn mod_files(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeSet<String>> {
    let files: BTreeSet<&str> = items.keys().map(String::as_str).collect();
    let roots = mod_roots(items, &files, &crate_roots(&files, &packages(manifests)));
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, list) in items {
        for item in list.iter().filter(|i| i.kind == "mod") {
            if let Some(target) =
                module_file(&files, file, roots.contains(file), item)
                    .filter(|target| target != file)
            {
                out.entry(file.clone()).or_default().insert(target);
            }
        }
    }
    out
}

/// The module path of each `mod x;` edge as the declaring file writes it: the names of the inline modules
/// that enclose the declaration, then its module name; by the declaring file and the module file.
pub fn mod_names(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeMap<String, Vec<String>>> {
    let files: BTreeSet<&str> = items.keys().map(String::as_str).collect();
    let roots = mod_roots(items, &files, &crate_roots(&files, &packages(manifests)));
    let mut out: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for (file, list) in items {
        for item in list.iter().filter(|i| i.kind == "mod") {
            if let Some(target) =
                module_file(&files, file, roots.contains(file), item)
                    .filter(|target| target != file)
            {
                let mut path = item.chain.clone();
                path.push(item.path.clone());
                out.entry(file.clone())
                    .or_default()
                    .entry(target)
                    .or_insert(path);
            }
        }
    }
    out
}

/// The files each file uses and declares: the `use` and path edges with the `mod` edges.
pub fn imports(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeSet<String>> {
    edges(items, manifests).0
}

/// The test code files of a tree: see `test_code_files`.
pub fn test_code_file_set(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let files: BTreeSet<&str> = items.keys().map(String::as_str).collect();
    let roots = mod_roots(items, &files, &crate_roots(&files, &packages(manifests)));
    test_code_files(items, &files, &roots)
}

/// The files of test code: no `mod` declaration of them is made in code, so each is the module file of a
/// `#[cfg(test)] mod x;` or lies below one. A file that no `mod` declares is code.
fn test_code_files(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    files: &BTreeSet<&str>,
    roots: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for (file, list) in items {
        for item in list.iter().filter(|i| i.kind == "mod") {
            if let Some(target) =
                module_file(files, file, roots.contains(file), item)
                    .filter(|target| target != file)
            {
                declared.insert(target);
            }
        }
    }
    let mut code: BTreeSet<String> = items
        .keys()
        .filter(|f| !declared.contains(*f))
        .cloned()
        .collect();
    let mut stack: Vec<String> = code.iter().cloned().collect();
    while let Some(file) = stack.pop() {
        for item in items[&file].iter().filter(|i| i.kind == "mod") {
            if item.test || in_test_module(&items[&file], &item.chain) {
                continue;
            }
            if let Some(target) =
                module_file(files, &file, roots.contains(&file), item)
                    .filter(|target| *target != file)
            {
                if code.insert(target.clone()) {
                    stack.push(target);
                }
            }
        }
    }
    items
        .keys()
        .filter(|f| !code.contains(*f))
        .cloned()
        .collect()
}

/// Whether the inline modules `chain` of a file hold a `#[cfg(test)]` module.
fn in_test_module(list: &[ModuleItem], chain: &[String]) -> bool {
    list.iter().any(|i| {
        i.kind == "inline"
            && i.test
            && i.chain.len() < chain.len()
            && chain[..i.chain.len()] == i.chain[..]
            && chain[i.chain.len()] == i.path
    })
}

/// The files each file uses and declares, then the files each file uses through its `use` leaves and
/// its paths only (the code edges; the `mod` edges are no dependency). `items` holds the module items
/// of every indexed file, `manifests` the text of the `Cargo.toml` files of the tree. The walk of each
/// crate root enters a file at most once.
pub fn edges(
    items: &BTreeMap<String, Vec<ModuleItem>>,
    manifests: &BTreeMap<String, String>,
) -> (
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<String, BTreeSet<String>>,
) {
    let files: BTreeSet<&str> = items.keys().map(String::as_str).collect();
    let packages = packages(manifests);
    let mut graph: BTreeMap<String, BTreeSet<String>> = items
        .keys()
        .map(|k| (k.clone(), BTreeSet::new()))
        .collect();
    let roots = crate_roots(&files, &packages);
    let mod_roots = mod_roots(items, &files, &roots);
    // The library roots by library name; a name of two libraries gives no start.
    let mut libs: BTreeMap<String, Option<String>> = BTreeMap::new();
    for package in &packages {
        let root = join(&package.dir, "src/lib.rs");
        if !files.contains(root.as_str()) {
            continue;
        }
        let name = package
            .lib_name
            .as_deref()
            .unwrap_or(&package.name)
            .replace('-', "_");
        match libs.entry(name) {
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert(Some(root));
            }
            std::collections::btree_map::Entry::Occupied(mut o) => {
                if o.get().as_ref() != Some(&root) {
                    o.insert(None);
                }
            }
        }
    }
    let libs: BTreeMap<String, String> = libs
        .into_iter()
        .filter_map(|(name, root)| root.map(|r| (name, r)))
        .collect();
    // The entered files of every crate root.
    let mut all_entered: BTreeMap<String, BTreeMap<String, Option<Module>>> = BTreeMap::new();
    for root in &roots {
        let root = root.clone();
        // The files entered from this root, each with the module that declared it.
        let mut entered: BTreeMap<String, Option<Module>> = BTreeMap::new();
        entered.insert(root.clone(), None);
        let mut stack = vec![root.clone()];
        while let Some(file) = stack.pop() {
            let Some(list) = items.get(&file) else {
                continue;
            };
            for item in list.iter().filter(|i| i.kind == "mod") {
                let Some(target) =
                    module_file(&files, &file, mod_roots.contains(&file), item)
                else {
                    continue;
                };
                if target == file {
                    continue;
                }
                graph.entry(file.clone()).or_default().insert(target.clone());
                if !entered.contains_key(&target) {
                    entered.insert(
                        target.clone(),
                        Some(Module {
                            file: file.clone(),
                            chain: item.chain.clone(),
                        }),
                    );
                    stack.push(target);
                }
            }
        }
        all_entered.insert(root, entered);
    }
    // A file outside every module tree keeps only the module files of its `mod` declarations.
    for (file, list) in items {
        if all_entered.values().any(|entered| entered.contains_key(file)) {
            continue;
        }
        for item in list.iter().filter(|i| i.kind == "mod") {
            if let Some(target) = module_file(&files, file, false, item)
                .filter(|target| target != file)
            {
                graph.entry(file.clone()).or_default().insert(target);
            }
        }
    }
    let mut uses = BTreeMap::new();
    let mut test_uses = BTreeMap::new();
    let test_files = test_code_files(items, &files, &mod_roots);
    for (root, entered) in &all_entered {
        let tree = Tree {
            files: &files,
            items,
            root,
            entered,
            libs: &libs,
            all_entered: &all_entered,
            mod_roots: &mod_roots,
        };
        for file in entered.keys() {
            for item in items[file].iter().filter(|i| i.kind == "use" || i.kind == "path") {
                let at = Module {
                    file: file.clone(),
                    chain: item.chain.clone(),
                };
                if let Some(target) = tree.target(&at, &item.path) {
                    if target != *file {
                        graph.entry(file.clone()).or_default().insert(target.clone());
                        let test =
                            test_files.contains(file) || in_test_module(&items[file], &item.chain);
                        let into = if test { &mut test_uses } else { &mut uses };
                        into.entry(file.clone())
                            .or_insert_with(BTreeSet::new)
                            .insert(target);
                    }
                }
            }
        }
    }
    (graph, uses, test_uses)
}

/// A module: a file and the chain of inline modules in it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Module {
    file: String,
    chain: Vec<String>,
}

/// The module tree of one crate root.
struct Tree<'a> {
    files: &'a BTreeSet<&'a str>,
    items: &'a BTreeMap<String, Vec<ModuleItem>>,
    root: &'a str,
    /// Each entered file with the module that declared it; the root has none.
    entered: &'a BTreeMap<String, Option<Module>>,
    /// The library root of each library name that one package has.
    libs: &'a BTreeMap<String, String>,
    /// The entered files of every crate root, by root.
    all_entered: &'a BTreeMap<String, BTreeMap<String, Option<Module>>>,
    /// The crate roots and the module files that a `#[path]` names.
    mod_roots: &'a BTreeSet<String>,
}

impl Tree<'_> {
    fn parent(&self, module: &Module) -> Option<Module> {
        if let Some((_, rest)) = module.chain.split_last() {
            return Some(Module {
                file: module.file.clone(),
                chain: rest.to_vec(),
            });
        }
        self.entered.get(&module.file).cloned().flatten()
    }

    /// The child module named `name` of `module`: an inline module or the module file of a `mod x;`.
    fn child(&self, module: &Module, name: &str) -> Option<Module> {
        let list = self.items.get(&module.file)?;
        for item in list
            .iter()
            .filter(|i| i.chain == module.chain && i.path == name)
        {
            match item.kind {
                "inline" => {
                    let mut chain = module.chain.clone();
                    chain.push(name.to_string());
                    return Some(Module {
                        file: module.file.clone(),
                        chain,
                    });
                }
                "mod" => {
                    if let Some(file) = module_file(
                        self.files,
                        &module.file,
                        self.mod_roots.contains(&module.file),
                        item,
                    ) {
                        return Some(Module {
                            file,
                            chain: Vec::new(),
                        });
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// The file a path written in `at` leads to, when its start is `crate`, `self` or `super`.
    fn target(&self, at: &Module, path: &str) -> Option<String> {
        let mut segments = path.split("::");
        let mut current = match segments.next()? {
            "crate" => Module {
                file: self.root.to_string(),
                chain: Vec::new(),
            },
            "self" => at.clone(),
            "super" => self.parent(at)?,
            // A leading `::` starts from a library name, not from a child module.
            "" => {
                let name = segments.next()?;
                return self.library(name, segments);
            }
            first => {
                if let Some(child) = self.child(at, first) {
                    return Some(self.descend(child, segments));
                }
                return self.library(first, segments);
            }
        };
        let mut rest = segments.peekable();
        if path.starts_with("self") || path.starts_with("super") {
            while rest.peek() == Some(&"super") {
                rest.next();
                current = self.parent(&current)?;
            }
        }
        Some(self.descend(current, rest))
    }

    /// The file a path leads to that starts at the library `name` of a package.
    fn library<'s>(&self, name: &str, segments: impl Iterator<Item = &'s str>) -> Option<String> {
        let root = self.libs.get(name)?;
        let tree = Tree {
            files: self.files,
            items: self.items,
            root,
            entered: self.all_entered.get(root)?,
            libs: self.libs,
            all_entered: self.all_entered,
            mod_roots: self.mod_roots,
        };
        let start = Module {
            file: root.clone(),
            chain: Vec::new(),
        };
        Some(tree.descend(start, segments))
    }

    /// The file of the deepest child module that the segments name in turn.
    fn descend<'s>(&self, mut current: Module, segments: impl Iterator<Item = &'s str>) -> String {
        for segment in segments {
            match self.child(&current, segment) {
                Some(next) => current = next,
                None => break,
            }
        }
        current.file
    }
}
